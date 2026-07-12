use crate::caller::AuthorizedCaller;
use crate::preflight::{
    HardwarePreflightAdapters, HardwarePreflightCoordinator, HardwarePreflightRequest,
};
use crate::transaction::{Authorization, CameraStep};
use crate::transaction_registry::{RegistrationError, TransactionKind, TransactionRegistry};
use authgate_protocol::{HardwarePreflightReport, PreflightOutcome};

fn caller(
    unique_name: &str,
    uid: u32,
    pid: u32,
    session_id: &str,
    seat_id: &str,
) -> AuthorizedCaller {
    AuthorizedCaller {
        unique_name: unique_name.to_string(),
        uid,
        pid,
        session_id: session_id.to_string(),
        seat_id: seat_id.to_string(),
    }
}

fn alice() -> AuthorizedCaller {
    caller(":1.42", 1_000, 4_242, "3", "seat0")
}

#[test]
fn registration_binds_every_authoritative_owner_fact_and_expiry() {
    let registry = TransactionRegistry::default();
    let owner = alice();

    let registered = registry
        .register(
            &owner,
            1_000,
            TransactionKind::HardwarePreflight,
            10_000,
            2_500,
        )
        .unwrap();

    assert_eq!(registered.handle.owner_uid, 1_000);
    assert_eq!(registered.handle.expires_monotonic_ms, 12_500);
    assert!(!registered.cancellation.is_canceled());

    let binding = registry
        .binding_owned(&registered.handle.id, &owner, 10_001)
        .unwrap();
    assert_eq!(binding.unique_name, ":1.42");
    assert_eq!(binding.uid, 1_000);
    assert_eq!(binding.pid, 4_242);
    assert_eq!(binding.session_id, "3");
    assert_eq!(binding.seat_id, "seat0");
    assert_eq!(binding.target_uid, 1_000);
    assert_eq!(binding.kind, TransactionKind::HardwarePreflight);
    assert_eq!(binding.expires_monotonic_ms, 12_500);
}

#[test]
fn invalid_or_overflowing_deadlines_are_rejected_without_registration() {
    let registry = TransactionRegistry::default();
    let owner = alice();

    assert_eq!(
        registry
            .register(&owner, 1_000, TransactionKind::Enrollment, 10_000, 0)
            .unwrap_err(),
        RegistrationError::InvalidDeadline
    );
    assert_eq!(
        registry
            .register(&owner, 1_000, TransactionKind::Enrollment, u64::MAX, 1,)
            .unwrap_err(),
        RegistrationError::InvalidDeadline
    );
    assert_eq!(registry.active_count(), 0);
}

#[test]
fn handles_are_unique_within_the_daemon_lifetime() {
    let registry = TransactionRegistry::default();
    let owner = alice();

    let first = registry
        .register(&owner, 1_000, TransactionKind::Preview, 100, 1_000)
        .unwrap();
    let second = registry
        .register(&owner, 1_000, TransactionKind::Enrollment, 100, 1_000)
        .unwrap();

    assert_ne!(first.handle.id, second.handle.id);
    assert_eq!(registry.active_count(), 2);
}

#[test]
fn only_the_exact_bound_caller_can_observe_cancel_or_finish() {
    let registry = TransactionRegistry::default();
    let owner = alice();
    let impostor = caller(":1.99", 1_000, 9_999, "3", "seat0");
    let changed_process = caller(":1.42", 1_000, 9_999, "3", "seat0");
    let registered = registry
        .register(&owner, 1_000, TransactionKind::CandidateTest, 100, 1_000)
        .unwrap();

    assert!(registry
        .binding_owned(&registered.handle.id, &impostor, 101)
        .is_none());
    assert!(!registry.cancel_owned(&registered.handle.id, &changed_process, 101));
    assert!(!registry.finish_owned(&registered.handle.id, &impostor, 101));
    assert!(!registered.cancellation.is_canceled());
    assert_eq!(registry.active_count(), 1);

    assert!(registry.cancel_owned(&registered.handle.id, &owner, 101));
    assert!(registered.cancellation.is_canceled());
    assert_eq!(registry.active_count(), 0);
}

#[test]
fn completing_an_owned_transaction_removes_it_without_canceling_completed_work() {
    let registry = TransactionRegistry::default();
    let owner = alice();
    let registered = registry
        .register(
            &owner,
            1_000,
            TransactionKind::SavedEnrollmentTest,
            100,
            1_000,
        )
        .unwrap();

    assert!(registry.finish_owned(&registered.handle.id, &owner, 101));
    assert!(!registered.cancellation.is_canceled());
    assert!(registry
        .binding_owned(&registered.handle.id, &owner, 101)
        .is_none());
}

#[test]
fn expiry_cancels_and_removes_the_transaction() {
    let registry = TransactionRegistry::default();
    let owner = alice();
    let registered = registry
        .register(&owner, 1_000, TransactionKind::Verification, 100, 500)
        .unwrap();

    assert!(registry
        .binding_owned(&registered.handle.id, &owner, 599)
        .is_some());
    assert_eq!(registry.expire(600), 1);
    assert!(registered.cancellation.is_canceled());
    assert_eq!(registry.active_count(), 0);
}

#[test]
fn caller_disconnect_cancels_only_that_dbus_owners_transactions() {
    let registry = TransactionRegistry::default();
    let first_owner = alice();
    let second_owner = caller(":1.77", 1_001, 7_777, "4", "seat1");
    let first = registry
        .register(&first_owner, 1_000, TransactionKind::Enrollment, 100, 1_000)
        .unwrap();
    let second = registry
        .register(&second_owner, 1_001, TransactionKind::Preview, 100, 1_000)
        .unwrap();

    assert_eq!(registry.cancel_disconnected(":1.42"), 1);
    assert!(first.cancellation.is_canceled());
    assert!(!second.cancellation.is_canceled());
    assert_eq!(registry.active_count(), 1);
}

#[test]
fn session_or_seat_loss_cancels_only_matching_transactions() {
    let registry = TransactionRegistry::default();
    let alice = alice();
    let bob = caller(":1.77", 1_001, 7_777, "4", "seat0");
    let carol = caller(":1.88", 1_002, 8_888, "5", "seat1");
    let first = registry
        .register(&alice, 1_000, TransactionKind::Enrollment, 100, 1_000)
        .unwrap();
    let second = registry
        .register(&bob, 1_001, TransactionKind::Preview, 100, 1_000)
        .unwrap();
    let third = registry
        .register(&carol, 1_002, TransactionKind::Verification, 100, 1_000)
        .unwrap();

    assert_eq!(registry.cancel_session("3"), 1);
    assert!(first.cancellation.is_canceled());
    assert!(!second.cancellation.is_canceled());
    assert!(!third.cancellation.is_canceled());

    assert_eq!(registry.cancel_seat("seat0"), 1);
    assert!(second.cancellation.is_canceled());
    assert!(!third.cancellation.is_canceled());
    assert_eq!(registry.active_count(), 1);
}

#[derive(Debug, Default)]
struct CountingPreflightAdapters {
    authorization_attempts: u32,
    camera_attempts: u32,
}

impl HardwarePreflightAdapters for CountingPreflightAdapters {
    fn elapsed_ms(&self) -> u32 {
        0
    }

    fn authorize(&mut self, _request: &HardwarePreflightRequest) -> Authorization {
        self.authorization_attempts += 1;
        Authorization::Granted
    }

    fn acquire_camera(&mut self) -> CameraStep {
        self.camera_attempts += 1;
        CameraStep::Acquired
    }

    fn inspect_hardware(&mut self) -> HardwarePreflightReport {
        panic!("a disconnected caller must never reach hardware inspection")
    }
}

#[test]
fn registry_cancellation_stops_a_bound_preflight_before_authorization_or_camera() {
    let registry = TransactionRegistry::default();
    let owner = alice();
    let registered = registry
        .register(
            &owner,
            1_000,
            TransactionKind::HardwarePreflight,
            100,
            1_000,
        )
        .unwrap();
    let coordinator = HardwarePreflightCoordinator::with_camera_gate(Default::default());
    let transaction = coordinator
        .start_with_cancellation(
            HardwarePreflightRequest {
                owner_uid: 1_000,
                timeout_ms: 1_000,
            },
            registered.cancellation,
        )
        .unwrap();

    assert_eq!(registry.cancel_disconnected(":1.42"), 1);
    let mut adapters = CountingPreflightAdapters::default();
    let report = transaction.run(&mut adapters);

    assert_eq!(report.overall, PreflightOutcome::Canceled);
    assert_eq!(adapters.authorization_attempts, 0);
    assert_eq!(adapters.camera_attempts, 0);
}
