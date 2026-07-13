use std::sync::Arc;

use crate::caller::{authorize_self_service, ResolvedCaller, SessionClass};
use crate::dbus::AuthgateDaemon;
use crate::monotonic_clock::TestMonotonicClock;
use crate::preflight_session::{BeginHardwarePreflightError, PreflightStartRequest};
use crate::transaction_registry::TransactionRegistry;
use crate::FakeHealthProvider;

const START_MS: u64 = 10_000;
const TIMEOUT_MS: u64 = 2_000;

fn local_caller() -> ResolvedCaller {
    ResolvedCaller {
        unique_name: ":1.42".to_string(),
        bus_uid: 1_000,
        pid: 4_242,
        session_id: "3".to_string(),
        session_uid: 1_000,
        seat_id: "seat0".to_string(),
        class: SessionClass::User,
        active: true,
        remote: false,
    }
}

fn daemon_with_registry() -> (AuthgateDaemon, Arc<TransactionRegistry>) {
    let registry = Arc::new(TransactionRegistry::default());
    let daemon = AuthgateDaemon::with_transaction_registry_and_clock(
        FakeHealthProvider,
        Arc::clone(&registry),
        Arc::new(TestMonotonicClock::new(START_MS)),
    );
    (daemon, registry)
}

#[test]
fn matching_explicit_target_is_bound_into_the_preflight_registry_entry() {
    let (daemon, registry) = daemon_with_registry();
    let caller = local_caller();
    let request = PreflightStartRequest { target_uid: 1_000 };
    let owner = authorize_self_service(&caller, request.target_uid).unwrap();

    let session = daemon
        .begin_hardware_preflight(&caller, request, TIMEOUT_MS)
        .unwrap();
    let binding = registry
        .binding_owned(&session.handle().id, &owner, START_MS)
        .expect("matching caller owns the registered preflight");

    assert_eq!(binding.target_uid, 1_000);
    drop(session);
}

#[test]
fn another_explicit_target_is_refused_before_registry_or_camera_gate_use() {
    let (daemon, registry) = daemon_with_registry();
    let caller = local_caller();

    assert_eq!(
        daemon
            .begin_hardware_preflight(
                &caller,
                PreflightStartRequest { target_uid: 1_001 },
                TIMEOUT_MS,
            )
            .unwrap_err(),
        BeginHardwarePreflightError::Refused
    );
    assert_eq!(registry.active_count(), 0);

    let replacement = daemon
        .begin_hardware_preflight(
            &caller,
            PreflightStartRequest { target_uid: 1_000 },
            TIMEOUT_MS,
        )
        .expect("a refusal must not reserve the camera-operation gate");
    drop(replacement);
}

#[test]
fn every_non_self_service_caller_is_generically_refused_before_starting() {
    let invalid_callers = [
        ResolvedCaller {
            session_uid: 1_001,
            ..local_caller()
        },
        ResolvedCaller {
            remote: true,
            ..local_caller()
        },
        ResolvedCaller {
            active: false,
            ..local_caller()
        },
        ResolvedCaller {
            seat_id: String::new(),
            ..local_caller()
        },
        ResolvedCaller {
            class: SessionClass::Greeter,
            ..local_caller()
        },
        ResolvedCaller {
            class: SessionClass::LockScreen,
            ..local_caller()
        },
        ResolvedCaller {
            class: SessionClass::Background,
            ..local_caller()
        },
    ];

    for caller in invalid_callers {
        let (daemon, registry) = daemon_with_registry();
        assert_eq!(
            daemon
                .begin_hardware_preflight(
                    &caller,
                    PreflightStartRequest {
                        target_uid: caller.bus_uid,
                    },
                    TIMEOUT_MS,
                )
                .unwrap_err(),
            BeginHardwarePreflightError::Refused
        );
        assert_eq!(registry.active_count(), 0);

        let replacement = daemon
            .begin_hardware_preflight(
                &local_caller(),
                PreflightStartRequest { target_uid: 1_000 },
                TIMEOUT_MS,
            )
            .expect("a refusal must not reserve the camera-operation gate");
        drop(replacement);
    }
}
