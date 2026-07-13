use std::sync::{Arc, Barrier};

use authgate_protocol::{
    dbus::{PreflightCheckState, PreflightReport},
    CheckResult, HardwarePreflightReport, PreflightOutcome,
};

use crate::caller::{authorize_self_service, AuthorizedCaller, ResolvedCaller, SessionClass};
use crate::dbus::AuthgateDaemon;
use crate::monotonic_clock::TestMonotonicClock;
use crate::preflight::{HardwarePreflightAdapters, HardwarePreflightRequest};
use crate::preflight_session::PreflightStartRequest;
use crate::transaction::{Authorization, CameraStep};
use crate::transaction_registry::{TransactionKind, TransactionRegistry};
use crate::FakeHealthProvider;

const START_MS: u64 = 100;
const TIMEOUT_MS: u64 = 1_000;

fn owner() -> AuthorizedCaller {
    AuthorizedCaller {
        unique_name: ":1.42".to_string(),
        uid: 1_000,
        pid: 4_242,
        session_id: "3".to_string(),
        seat_id: "seat0".to_string(),
    }
}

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

fn resolved_owner() -> ResolvedCaller {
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

fn ready_report() -> HardwarePreflightReport {
    HardwarePreflightReport {
        rgb_camera: CheckResult::Pass,
        ir_camera: CheckResult::NotRequired,
        model_pack: CheckResult::Pass,
        detector: CheckResult::Pass,
        exactly_one_face: CheckResult::Pass,
        framing: CheckResult::Pass,
        lighting: CheckResult::Pass,
        sharpness: CheckResult::Pass,
        face_size: CheckResult::Pass,
        passive_liveness: CheckResult::Pass,
        recognition_pipeline: CheckResult::Pass,
        challenge_tracking: CheckResult::NotRequired,
        overall: PreflightOutcome::Ready,
    }
}

fn register_preflight(registry: &TransactionRegistry, owner: &AuthorizedCaller) -> String {
    registry
        .register(
            owner,
            owner.uid,
            TransactionKind::HardwarePreflight,
            START_MS,
            TIMEOUT_MS,
        )
        .unwrap()
        .handle
        .id
}

fn assert_ready_wire_report(report: PreflightReport) {
    assert_eq!(report.overall, PreflightOutcome::Ready);
    assert_eq!(report.rgb_camera.state(), PreflightCheckState::Pass);
    assert_eq!(report.ir_camera.state(), PreflightCheckState::NotRequired);
}

#[test]
fn completed_preflight_report_is_redacted_and_taken_once_by_its_owner() {
    let registry = TransactionRegistry::default();
    let owner = owner();
    let id = register_preflight(&registry, &owner);

    assert!(registry.complete_preflight_owned(&id, &owner, START_MS + 1, &ready_report()));
    assert_eq!(registry.active_count(), 0);
    assert_ready_wire_report(
        registry
            .take_preflight_report_owned(&id, &owner, START_MS + 1)
            .expect("exact owner receives the completed redacted report"),
    );
    assert!(registry
        .take_preflight_report_owned(&id, &owner, START_MS + 1)
        .is_none());
}

#[test]
fn only_the_exact_bound_caller_can_take_a_completed_preflight_report() {
    let registry = TransactionRegistry::default();
    let owner = owner();
    let id = register_preflight(&registry, &owner);
    assert!(registry.complete_preflight_owned(&id, &owner, START_MS + 1, &ready_report()));

    for impostor in [
        caller(":1.99", 1_000, 4_242, "3", "seat0"),
        caller(":1.42", 1_001, 4_242, "3", "seat0"),
        caller(":1.42", 1_000, 9_999, "3", "seat0"),
        caller(":1.42", 1_000, 4_242, "4", "seat0"),
        caller(":1.42", 1_000, 4_242, "3", "seat1"),
    ] {
        assert!(registry
            .take_preflight_report_owned(&id, &impostor, START_MS + 1)
            .is_none());
    }

    assert_ready_wire_report(
        registry
            .take_preflight_report_owned(&id, &owner, START_MS + 1)
            .expect("impostors must not consume the exact owner's result"),
    );
}

#[test]
fn cancellation_and_expiry_before_completion_store_no_terminal_report() {
    let owner = owner();

    let registry = TransactionRegistry::default();
    let id = register_preflight(&registry, &owner);
    assert!(registry.cancel_owned(&id, &owner, START_MS + 1));
    assert!(!registry.complete_preflight_owned(&id, &owner, START_MS + 1, &ready_report()));
    assert!(registry
        .take_preflight_report_owned(&id, &owner, START_MS + 1)
        .is_none());

    let registry = TransactionRegistry::default();
    let id = register_preflight(&registry, &owner);
    assert_eq!(registry.expire(START_MS + TIMEOUT_MS), 1);
    assert!(!registry.complete_preflight_owned(
        &id,
        &owner,
        START_MS + TIMEOUT_MS,
        &ready_report()
    ));
    assert!(registry
        .take_preflight_report_owned(&id, &owner, START_MS + TIMEOUT_MS)
        .is_none());

    let registry = TransactionRegistry::default();
    let registered = registry
        .register(
            &owner,
            owner.uid,
            TransactionKind::HardwarePreflight,
            START_MS,
            TIMEOUT_MS,
        )
        .unwrap();
    assert!(!registry.complete_preflight_owned(
        &registered.handle.id,
        &owner,
        START_MS + TIMEOUT_MS,
        &ready_report()
    ));
    assert!(registered.cancellation.is_canceled());

    let registry = TransactionRegistry::default();
    let id = register_preflight(&registry, &owner);
    assert!(registry.complete_preflight_owned(&id, &owner, START_MS + 1, &ready_report()));
    assert!(registry
        .take_preflight_report_owned(&id, &owner, START_MS + TIMEOUT_MS)
        .is_none());
}

#[test]
fn only_active_hardware_preflights_can_publish_terminal_reports() {
    let registry = TransactionRegistry::default();
    let owner = owner();
    let id = registry
        .register(
            &owner,
            owner.uid,
            TransactionKind::Enrollment,
            START_MS,
            TIMEOUT_MS,
        )
        .unwrap()
        .handle
        .id;

    assert!(!registry.complete_preflight_owned(&id, &owner, START_MS + 1, &ready_report()));
    assert!(registry.binding_owned(&id, &owner, START_MS + 1).is_some());
    assert!(registry.finish_owned(&id, &owner, START_MS + 1));
}

fn assert_pre_completion_lifecycle_loss_publishes_no_terminal_report(
    remove: impl FnOnce(&TransactionRegistry, &AuthorizedCaller) -> usize,
) {
    let registry = TransactionRegistry::default();
    let owner = owner();
    let registered = registry
        .register(
            &owner,
            owner.uid,
            TransactionKind::HardwarePreflight,
            START_MS,
            TIMEOUT_MS,
        )
        .unwrap();

    assert_eq!(remove(&registry, &owner), 1);
    assert!(registered.cancellation.is_canceled());
    assert!(!registry.complete_preflight_owned(
        &registered.handle.id,
        &owner,
        START_MS + 1,
        &ready_report()
    ));
    assert!(registry
        .take_preflight_report_owned(&registered.handle.id, &owner, START_MS + 1)
        .is_none());
}

#[test]
fn lifecycle_loss_before_completion_publishes_no_terminal_report() {
    assert_pre_completion_lifecycle_loss_publishes_no_terminal_report(|registry, owner| {
        registry.cancel_disconnected(&owner.unique_name)
    });
    assert_pre_completion_lifecycle_loss_publishes_no_terminal_report(|registry, owner| {
        registry.cancel_session(&owner.session_id)
    });
    assert_pre_completion_lifecycle_loss_publishes_no_terminal_report(|registry, owner| {
        registry.cancel_seat(&owner.seat_id)
    });
}

#[test]
fn lifecycle_loss_purges_completed_preflight_reports_but_completion_beats_late_cancel() {
    let owner = owner();

    let registry = TransactionRegistry::default();
    let id = register_preflight(&registry, &owner);
    assert!(registry.complete_preflight_owned(&id, &owner, START_MS + 1, &ready_report()));
    assert_eq!(registry.cancel_disconnected(":1.42"), 1);
    assert!(registry
        .take_preflight_report_owned(&id, &owner, START_MS + 1)
        .is_none());

    let registry = TransactionRegistry::default();
    let id = register_preflight(&registry, &owner);
    assert!(registry.complete_preflight_owned(&id, &owner, START_MS + 1, &ready_report()));
    assert_eq!(registry.cancel_session("3"), 1);
    assert!(registry
        .take_preflight_report_owned(&id, &owner, START_MS + 1)
        .is_none());

    let registry = TransactionRegistry::default();
    let id = register_preflight(&registry, &owner);
    assert!(registry.complete_preflight_owned(&id, &owner, START_MS + 1, &ready_report()));
    assert_eq!(registry.cancel_seat("seat0"), 1);
    assert!(registry
        .take_preflight_report_owned(&id, &owner, START_MS + 1)
        .is_none());

    let registry = TransactionRegistry::default();
    let id = register_preflight(&registry, &owner);
    assert!(registry.complete_preflight_owned(&id, &owner, START_MS + 1, &ready_report()));
    assert_eq!(registry.expire(START_MS + TIMEOUT_MS), 1);
    assert!(registry
        .take_preflight_report_owned(&id, &owner, START_MS + TIMEOUT_MS)
        .is_none());

    let registry = TransactionRegistry::default();
    let id = register_preflight(&registry, &owner);
    assert!(registry.complete_preflight_owned(&id, &owner, START_MS + 1, &ready_report()));
    assert!(!registry.cancel_owned(&id, &owner, START_MS + 1));
    assert_ready_wire_report(
        registry
            .take_preflight_report_owned(&id, &owner, START_MS + 1)
            .expect("a late explicit cancellation must not erase a completed report"),
    );
}

#[test]
fn lifecycle_loss_purges_matching_active_and_completed_preflights_together() {
    let registry = TransactionRegistry::default();
    let owner = owner();
    let completed_id = register_preflight(&registry, &owner);
    let active = registry
        .register(
            &owner,
            owner.uid,
            TransactionKind::HardwarePreflight,
            START_MS,
            TIMEOUT_MS,
        )
        .unwrap();
    assert!(registry.complete_preflight_owned(
        &completed_id,
        &owner,
        START_MS + 1,
        &ready_report()
    ));

    assert_eq!(registry.cancel_disconnected(&owner.unique_name), 2);
    assert!(active.cancellation.is_canceled());
    assert_eq!(registry.active_count(), 0);
    assert!(registry
        .take_preflight_report_owned(&completed_id, &owner, START_MS + 1)
        .is_none());
}

#[test]
fn completion_and_cancellation_race_have_exactly_one_terminal_winner() {
    let registry = Arc::new(TransactionRegistry::default());
    let owner = owner();
    let id = register_preflight(&registry, &owner);
    let barrier = Arc::new(Barrier::new(2));

    let completion_registry = Arc::clone(&registry);
    let completion_owner = owner.clone();
    let completion_id = id.clone();
    let completion_barrier = Arc::clone(&barrier);
    let completion = std::thread::spawn(move || {
        completion_barrier.wait();
        completion_registry.complete_preflight_owned(
            &completion_id,
            &completion_owner,
            START_MS + 1,
            &ready_report(),
        )
    });

    let cancellation_registry = Arc::clone(&registry);
    let cancellation_owner = owner.clone();
    let cancellation_id = id.clone();
    let cancellation = std::thread::spawn(move || {
        barrier.wait();
        cancellation_registry.cancel_owned(&cancellation_id, &cancellation_owner, START_MS + 1)
    });

    let completed = completion.join().unwrap();
    let canceled = cancellation.join().unwrap();
    assert_eq!(u8::from(completed) + u8::from(canceled), 1);

    let report = registry.take_preflight_report_owned(&id, &owner, START_MS + 1);
    assert_eq!(report.is_some(), completed);
    if let Some(report) = report {
        assert_ready_wire_report(report);
    }
}

#[derive(Debug, Default)]
struct ReadyAdapters;

impl HardwarePreflightAdapters for ReadyAdapters {
    fn elapsed_ms(&self) -> u32 {
        0
    }

    fn authorize(&mut self, _request: &HardwarePreflightRequest) -> Authorization {
        Authorization::Granted
    }

    fn acquire_camera(&mut self) -> CameraStep {
        CameraStep::Acquired
    }

    fn inspect_hardware(&mut self) -> HardwarePreflightReport {
        ready_report()
    }
}

#[test]
fn bound_preflight_completion_publishes_only_the_wire_report_and_cancellation_publishes_nothing() {
    let registry = Arc::new(TransactionRegistry::default());
    let daemon = AuthgateDaemon::with_transaction_registry_and_clock(
        FakeHealthProvider,
        Arc::clone(&registry),
        Arc::new(TestMonotonicClock::new(START_MS)),
    );
    let caller = resolved_owner();
    let owner = authorize_self_service(&caller, 1_000).unwrap();
    let session = daemon
        .begin_hardware_preflight(
            &caller,
            PreflightStartRequest { target_uid: 1_000 },
            TIMEOUT_MS,
        )
        .unwrap();
    let id = session.handle().id.clone();
    let mut adapters = ReadyAdapters;

    assert_eq!(session.run(&mut adapters), ready_report());
    assert_ready_wire_report(
        registry
            .take_preflight_report_owned(&id, &owner, START_MS + 1)
            .expect("normal completion publishes a redacted terminal report"),
    );

    let session = daemon
        .begin_hardware_preflight(
            &caller,
            PreflightStartRequest { target_uid: 1_000 },
            TIMEOUT_MS,
        )
        .unwrap();
    let id = session.handle().id.clone();
    assert!(registry.cancel_owned(&id, &owner, START_MS + 1));
    let mut adapters = ReadyAdapters;

    assert_eq!(
        session.run(&mut adapters).overall,
        PreflightOutcome::Canceled
    );
    assert!(registry
        .take_preflight_report_owned(&id, &owner, START_MS + 1)
        .is_none());
}
