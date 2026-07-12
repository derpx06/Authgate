use std::sync::Arc;

use crate::caller::AuthorizedCaller;
use crate::lifecycle::{apply_lifecycle_event, disconnected_unique_name, LifecycleEvent};
use crate::transaction_registry::{TransactionKind, TransactionRegistry};

fn caller(unique_name: &str, uid: u32, session_id: &str, seat_id: &str) -> AuthorizedCaller {
    AuthorizedCaller {
        unique_name: unique_name.to_string(),
        uid,
        pid: uid + 10_000,
        session_id: session_id.to_string(),
        seat_id: seat_id.to_string(),
    }
}

#[test]
fn only_a_unique_name_disappearance_decodes_as_caller_disconnect() {
    assert_eq!(
        disconnected_unique_name(":1.42", Some(":1.42"), None),
        Some(":1.42")
    );
    assert_eq!(
        disconnected_unique_name(":1.42", Some(":1.42"), Some(":1.99")),
        None
    );
    assert_eq!(disconnected_unique_name(":1.42", None, Some(":1.42")), None);
    assert_eq!(
        disconnected_unique_name("org.example.Client", Some(":1.42"), None),
        None
    );
    assert_eq!(disconnected_unique_name(":1.42", None, None), None);
}

#[test]
fn decoded_lifecycle_events_cancel_only_matching_registry_entries() {
    let registry = Arc::new(TransactionRegistry::default());
    let alice = caller(":1.42", 1_000, "3", "seat0");
    let bob = caller(":1.77", 1_001, "4", "seat0");
    let carol = caller(":1.88", 1_002, "5", "seat1");
    let alice_tx = registry
        .register(&alice, alice.uid, TransactionKind::Enrollment, 10, 1_000)
        .unwrap();
    let bob_tx = registry
        .register(&bob, bob.uid, TransactionKind::Preview, 10, 1_000)
        .unwrap();
    let carol_tx = registry
        .register(&carol, carol.uid, TransactionKind::Verification, 10, 1_000)
        .unwrap();

    assert_eq!(
        apply_lifecycle_event(
            &registry,
            LifecycleEvent::CallerDisconnected(":1.42".into())
        ),
        1
    );
    assert!(alice_tx.cancellation.is_canceled());
    assert!(!bob_tx.cancellation.is_canceled());
    assert!(!carol_tx.cancellation.is_canceled());

    assert_eq!(
        apply_lifecycle_event(&registry, LifecycleEvent::SessionRemoved("4".into())),
        1
    );
    assert!(bob_tx.cancellation.is_canceled());
    assert!(!carol_tx.cancellation.is_canceled());

    assert_eq!(
        apply_lifecycle_event(&registry, LifecycleEvent::SeatRemoved("seat1".into())),
        1
    );
    assert!(carol_tx.cancellation.is_canceled());
    assert_eq!(registry.active_count(), 0);
}
