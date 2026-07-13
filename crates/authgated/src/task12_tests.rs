use std::sync::Arc;

use authgate_protocol::{
    CheckResult, HardwarePreflightReport, PreflightOutcome, TransactionHandle,
};

use crate::caller::{authorize_self_service, ResolvedCaller, SessionClass};
use crate::dbus::AuthgateDaemon;
use crate::preflight::{HardwarePreflightAdapters, HardwarePreflightRequest};
use crate::preflight_session::{BeginHardwarePreflightError, PreflightStartRequest};
use crate::transaction::{Authorization, CameraStep};
use crate::transaction_registry::{TransactionKind, TransactionRegistry};
use crate::FakeHealthProvider;

const START_MS: u64 = 10_000;
const TIMEOUT_MS: u64 = 2_500;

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

fn preflight_start_request() -> PreflightStartRequest {
    PreflightStartRequest { target_uid: 1_000 }
}

fn daemon_with_registry() -> (AuthgateDaemon, Arc<TransactionRegistry>) {
    let registry = Arc::new(TransactionRegistry::default());
    let daemon =
        AuthgateDaemon::with_transaction_registry(FakeHealthProvider, Arc::clone(&registry));
    (daemon, registry)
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

#[derive(Debug, Default)]
struct CountingAdapters {
    authorization_attempts: u32,
    camera_attempts: u32,
    inspection_attempts: u32,
}

impl HardwarePreflightAdapters for CountingAdapters {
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
        self.inspection_attempts += 1;
        ready_report()
    }
}

fn assert_canceled_report_is_redacted(report: &HardwarePreflightReport) {
    assert_eq!(report.overall, PreflightOutcome::Canceled);
    for check in [
        report.rgb_camera,
        report.ir_camera,
        report.model_pack,
        report.detector,
        report.exactly_one_face,
        report.framing,
        report.lighting,
        report.sharpness,
        report.face_size,
        report.passive_liveness,
        report.recognition_pipeline,
        report.challenge_tracking,
    ] {
        assert_eq!(check, CheckResult::Unavailable);
    }
}

#[test]
fn authorized_begin_binds_the_complete_caller_and_daemon_deadline() {
    let (daemon, registry) = daemon_with_registry();
    let resolved = local_caller();
    let owner = authorize_self_service(&resolved, resolved.bus_uid).unwrap();

    let session = daemon
        .begin_hardware_preflight(&resolved, preflight_start_request(), START_MS, TIMEOUT_MS)
        .unwrap();

    let expected_handle = TransactionHandle {
        id: session.handle().id.clone(),
        owner_uid: 1_000,
        expires_monotonic_ms: START_MS + TIMEOUT_MS,
    };
    assert_eq!(session.handle(), &expected_handle);
    let binding = registry
        .binding_owned(&session.handle().id, &owner, START_MS)
        .unwrap();
    assert_eq!(binding.unique_name, ":1.42");
    assert_eq!(binding.uid, 1_000);
    assert_eq!(binding.pid, 4_242);
    assert_eq!(binding.session_id, "3");
    assert_eq!(binding.seat_id, "seat0");
    assert_eq!(binding.target_uid, 1_000);
    assert_eq!(binding.kind, TransactionKind::HardwarePreflight);
    assert_eq!(binding.expires_monotonic_ms, START_MS + TIMEOUT_MS);
}

#[test]
fn every_self_service_refusal_is_generic_and_reserves_nothing() {
    let valid = local_caller();
    let mut cases = Vec::new();

    let mut identity_mismatch = valid.clone();
    identity_mismatch.session_uid = 1_001;
    cases.push(identity_mismatch);
    let mut remote = valid.clone();
    remote.remote = true;
    cases.push(remote);
    let mut inactive = valid.clone();
    inactive.active = false;
    cases.push(inactive);
    let mut no_seat = valid.clone();
    no_seat.seat_id.clear();
    cases.push(no_seat);
    for class in [
        SessionClass::Greeter,
        SessionClass::LockScreen,
        SessionClass::Background,
    ] {
        let mut unsupported = valid.clone();
        unsupported.class = class;
        cases.push(unsupported);
    }

    for refused in cases {
        let (daemon, registry) = daemon_with_registry();
        assert_eq!(
            daemon
                .begin_hardware_preflight(
                    &refused,
                    preflight_start_request(),
                    START_MS,
                    TIMEOUT_MS,
                )
                .unwrap_err(),
            BeginHardwarePreflightError::Refused
        );
        assert_eq!(registry.active_count(), 0);

        let available = daemon
            .begin_hardware_preflight(&valid, preflight_start_request(), START_MS, TIMEOUT_MS)
            .expect("a refusal must not reserve the camera-operation gate");
        drop(available);
        assert_eq!(registry.active_count(), 0);
    }
}

#[test]
fn invalid_deadlines_leave_no_registry_entry_or_camera_lease() {
    for (start_ms, timeout_ms) in [
        (START_MS, 0),
        (START_MS, u64::from(u32::MAX) + 1),
        (u64::MAX, 1),
    ] {
        let (daemon, registry) = daemon_with_registry();
        assert_eq!(
            daemon
                .begin_hardware_preflight(
                    &local_caller(),
                    preflight_start_request(),
                    start_ms,
                    timeout_ms,
                )
                .unwrap_err(),
            BeginHardwarePreflightError::InvalidDeadline
        );
        assert_eq!(registry.active_count(), 0);

        let available = daemon
            .begin_hardware_preflight(
                &local_caller(),
                preflight_start_request(),
                START_MS,
                TIMEOUT_MS,
            )
            .expect("an invalid deadline must not reserve the camera-operation gate");
        drop(available);
    }
}

#[test]
fn busy_begin_cleans_only_the_unstarted_registry_entry() {
    let (daemon, registry) = daemon_with_registry();
    let first = daemon
        .begin_hardware_preflight(
            &local_caller(),
            preflight_start_request(),
            START_MS,
            TIMEOUT_MS,
        )
        .unwrap();
    let first_id = first.handle().id.clone();

    assert_eq!(
        daemon
            .begin_hardware_preflight(
                &local_caller(),
                preflight_start_request(),
                START_MS,
                TIMEOUT_MS,
            )
            .unwrap_err(),
        BeginHardwarePreflightError::Busy
    );
    assert_eq!(registry.active_count(), 1);
    let owner = authorize_self_service(&local_caller(), 1_000).unwrap();
    assert!(registry
        .binding_owned(&first_id, &owner, START_MS)
        .is_some());
}

#[test]
fn dropping_a_bound_preflight_cancels_registry_state_and_releases_the_gate() {
    let (daemon, registry) = daemon_with_registry();
    let session = daemon
        .begin_hardware_preflight(
            &local_caller(),
            preflight_start_request(),
            START_MS,
            TIMEOUT_MS,
        )
        .unwrap();
    let cancellation = session.cancellation_flag();

    drop(session);

    assert!(cancellation.is_canceled());
    assert_eq!(registry.active_count(), 0);
    let replacement = daemon
        .begin_hardware_preflight(
            &local_caller(),
            preflight_start_request(),
            START_MS,
            TIMEOUT_MS,
        )
        .expect("dropping the bound preflight must release the camera gate");
    drop(replacement);
}

#[test]
fn successful_run_finishes_without_marking_the_transaction_canceled() {
    let (daemon, registry) = daemon_with_registry();
    let session = daemon
        .begin_hardware_preflight(
            &local_caller(),
            preflight_start_request(),
            START_MS,
            TIMEOUT_MS,
        )
        .unwrap();
    let cancellation = session.cancellation_flag();
    let mut adapters = CountingAdapters::default();

    let report = session.run(&mut adapters);

    assert_eq!(report, ready_report());
    assert_eq!(adapters.authorization_attempts, 1);
    assert_eq!(adapters.camera_attempts, 1);
    assert_eq!(adapters.inspection_attempts, 1);
    assert!(!cancellation.is_canceled());
    assert_eq!(registry.active_count(), 0);
}

#[test]
fn exact_owner_cancellation_reaches_preflight_before_any_adapter_call() {
    let (daemon, registry) = daemon_with_registry();
    let resolved = local_caller();
    let owner = authorize_self_service(&resolved, resolved.bus_uid).unwrap();
    let session = daemon
        .begin_hardware_preflight(&resolved, preflight_start_request(), START_MS, TIMEOUT_MS)
        .unwrap();
    let id = session.handle().id.clone();

    assert!(registry.cancel_owned(&id, &owner, START_MS + 1));
    let mut adapters = CountingAdapters::default();
    let report = session.run(&mut adapters);

    assert_canceled_report_is_redacted(&report);
    assert_eq!(adapters.authorization_attempts, 0);
    assert_eq!(adapters.camera_attempts, 0);
    assert_eq!(adapters.inspection_attempts, 0);
    assert_eq!(registry.active_count(), 0);
}

#[test]
fn cancellation_that_wins_finalization_overrides_a_ready_report() {
    let (daemon, registry) = daemon_with_registry();
    let resolved = local_caller();
    let owner = authorize_self_service(&resolved, resolved.bus_uid).unwrap();
    let session = daemon
        .begin_hardware_preflight(&resolved, preflight_start_request(), START_MS, TIMEOUT_MS)
        .unwrap();
    let id = session.handle().id.clone();

    assert!(registry.cancel_owned(&id, &owner, START_MS + 1));
    let report = session.finish(ready_report());

    assert_canceled_report_is_redacted(&report);
    assert_eq!(registry.active_count(), 0);
}
