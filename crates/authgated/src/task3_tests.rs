use std::sync::mpsc::{channel, Receiver, Sender};
use std::sync::Arc;

use authgate_protocol::{
    CheckResult, HardwarePreflightReport, PreflightOutcome, SecurityMode, VerifyOutcome,
    VerifyRequest,
};

use crate::camera_operation::CameraOperationGate;
use crate::dbus::AuthgateDaemon;
use crate::preflight::{
    HardwarePreflightAdapters, HardwarePreflightCoordinator, HardwarePreflightRequest,
    PreflightBusy,
};
use crate::transaction::{
    Authorization, CameraStep, ChallengeStep, MatchStep, Risk, VerificationAdapters,
    VerifyCoordinator, VisionStep,
};
use crate::FakeHealthProvider;

fn preflight_request() -> HardwarePreflightRequest {
    HardwarePreflightRequest {
        owner_uid: 1_000,
        timeout_ms: 2_000,
    }
}

fn verify_request() -> VerifyRequest {
    VerifyRequest {
        local_user: "alice".to_string(),
        pam_service: "sudo".to_string(),
        mode: SecurityMode::Balanced,
        timeout_ms: 2_000,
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

fn assert_redacted_terminal(report: &HardwarePreflightReport, overall: PreflightOutcome) {
    assert_eq!(report.overall, overall);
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

#[derive(Debug)]
struct FakePreflightAdapters {
    elapsed_ms: u32,
    authorization: Authorization,
    camera: CameraStep,
    report: HardwarePreflightReport,
    authorization_attempts: u32,
    camera_attempts: u32,
    inspection_attempts: u32,
}

impl Default for FakePreflightAdapters {
    fn default() -> Self {
        Self {
            elapsed_ms: 0,
            authorization: Authorization::Granted,
            camera: CameraStep::Acquired,
            report: ready_report(),
            authorization_attempts: 0,
            camera_attempts: 0,
            inspection_attempts: 0,
        }
    }
}

impl HardwarePreflightAdapters for FakePreflightAdapters {
    fn elapsed_ms(&self) -> u32 {
        self.elapsed_ms
    }

    fn authorize(&mut self, _request: &HardwarePreflightRequest) -> Authorization {
        self.authorization_attempts += 1;
        self.authorization
    }

    fn acquire_camera(&mut self) -> CameraStep {
        self.camera_attempts += 1;
        self.camera
    }

    fn inspect_hardware(&mut self) -> HardwarePreflightReport {
        self.inspection_attempts += 1;
        self.report.clone()
    }
}

#[test]
fn ready_report_is_returned_unchanged_after_camera_acquisition() {
    let coordinator =
        HardwarePreflightCoordinator::with_camera_gate(CameraOperationGate::default());
    let transaction = coordinator.start(preflight_request()).unwrap();
    let expected = ready_report();
    let mut adapters = FakePreflightAdapters {
        report: expected.clone(),
        ..FakePreflightAdapters::default()
    };

    assert_eq!(transaction.run(&mut adapters), expected);
    assert_eq!(adapters.camera_attempts, 1);
    assert_eq!(adapters.inspection_attempts, 1);
}

#[test]
fn authorization_refusal_returns_refused_before_camera_acquisition() {
    let coordinator =
        HardwarePreflightCoordinator::with_camera_gate(CameraOperationGate::default());
    let transaction = coordinator.start(preflight_request()).unwrap();
    let mut adapters = FakePreflightAdapters {
        authorization: Authorization::Refused,
        ..FakePreflightAdapters::default()
    };

    let report = transaction.run(&mut adapters);

    assert_redacted_terminal(&report, PreflightOutcome::Refused);
    assert_eq!(adapters.camera_attempts, 0);
    assert_eq!(adapters.inspection_attempts, 0);
}

#[test]
fn expired_request_returns_timed_out_before_camera_acquisition() {
    let coordinator =
        HardwarePreflightCoordinator::with_camera_gate(CameraOperationGate::default());
    let transaction = coordinator.start(preflight_request()).unwrap();
    let mut adapters = FakePreflightAdapters {
        elapsed_ms: 2_000,
        ..FakePreflightAdapters::default()
    };

    let report = transaction.run(&mut adapters);

    assert_redacted_terminal(&report, PreflightOutcome::TimedOut);
    assert_eq!(adapters.camera_attempts, 0);
    assert_eq!(adapters.inspection_attempts, 0);
}

#[test]
fn canceled_transaction_returns_canceled_before_authorization_or_camera() {
    let coordinator =
        HardwarePreflightCoordinator::with_camera_gate(CameraOperationGate::default());
    let transaction = coordinator.start(preflight_request()).unwrap();
    transaction.cancel();
    let mut adapters = FakePreflightAdapters::default();

    let report = transaction.run(&mut adapters);

    assert_redacted_terminal(&report, PreflightOutcome::Canceled);
    assert_eq!(adapters.authorization_attempts, 0);
    assert_eq!(adapters.camera_attempts, 0);
    assert_eq!(adapters.inspection_attempts, 0);
}

#[test]
fn unavailable_camera_returns_not_ready_without_running_inspection() {
    let coordinator =
        HardwarePreflightCoordinator::with_camera_gate(CameraOperationGate::default());
    let transaction = coordinator.start(preflight_request()).unwrap();
    let mut adapters = FakePreflightAdapters {
        camera: CameraStep::Unavailable,
        ..FakePreflightAdapters::default()
    };

    let report = transaction.run(&mut adapters);

    assert_redacted_terminal(&report, PreflightOutcome::NotReady);
    assert_eq!(adapters.camera_attempts, 1);
    assert_eq!(adapters.inspection_attempts, 0);
}

#[test]
fn verification_blocks_preflight_on_the_shared_camera_gate() {
    let gate = CameraOperationGate::default();
    let verification = VerifyCoordinator::with_camera_gate(gate.clone());
    let preflight = HardwarePreflightCoordinator::with_camera_gate(gate);
    let _active_verification = verification.start(verify_request()).unwrap();

    assert!(matches!(
        preflight.start(preflight_request()),
        Err(PreflightBusy)
    ));
}

#[test]
fn preflight_blocks_verification_on_the_shared_camera_gate() {
    let gate = CameraOperationGate::default();
    let verification = VerifyCoordinator::with_camera_gate(gate.clone());
    let preflight = HardwarePreflightCoordinator::with_camera_gate(gate);
    let _active_preflight = preflight.start(preflight_request()).unwrap();

    assert_eq!(
        verification.start(verify_request()).unwrap_err(),
        VerifyOutcome::Busy
    );
}

#[test]
fn dropping_preflight_transaction_releases_the_shared_camera_gate() {
    let gate = CameraOperationGate::default();
    let verification = VerifyCoordinator::with_camera_gate(gate.clone());
    let preflight = HardwarePreflightCoordinator::with_camera_gate(gate);
    let active_preflight = preflight.start(preflight_request()).unwrap();

    drop(active_preflight);

    assert!(verification.start(verify_request()).is_ok());
}

#[test]
fn terminal_preflight_releases_the_shared_camera_gate() {
    let gate = CameraOperationGate::default();
    let verification = VerifyCoordinator::with_camera_gate(gate.clone());
    let preflight = HardwarePreflightCoordinator::with_camera_gate(gate);
    let transaction = preflight.start(preflight_request()).unwrap();
    let mut adapters = FakePreflightAdapters {
        camera: CameraStep::Unavailable,
        ..FakePreflightAdapters::default()
    };

    let report = transaction.run(&mut adapters);

    assert_eq!(report.overall, PreflightOutcome::NotReady);
    assert!(verification.start(verify_request()).is_ok());
}

#[test]
fn daemon_preflight_interface_returns_hardware_preflight_report() {
    let daemon = AuthgateDaemon::new(FakeHealthProvider::default());
    let expected = ready_report();
    let mut adapters = FakePreflightAdapters {
        report: expected.clone(),
        ..FakePreflightAdapters::default()
    };

    let report = daemon.hardware_preflight_with(preflight_request(), &mut adapters);

    assert_eq!(report, expected);
}

#[derive(Debug)]
struct BlockingVerificationAdapters {
    entered: Sender<()>,
    release: Receiver<()>,
}

impl VerificationAdapters for BlockingVerificationAdapters {
    fn elapsed_ms(&self) -> u32 {
        0
    }

    fn authorize(&mut self, _request: &VerifyRequest) -> Authorization {
        self.entered.send(()).unwrap();
        self.release.recv().unwrap();
        Authorization::Granted
    }

    fn acquire_camera(&mut self) -> CameraStep {
        CameraStep::Acquired
    }

    fn observe_face(&mut self) -> VisionStep {
        VisionStep::Accepted { risk: Risk::Low }
    }

    fn match_template(&mut self) -> MatchStep {
        MatchStep::Matched
    }

    fn run_challenge(&mut self) -> ChallengeStep {
        ChallengeStep::Passed
    }
}

#[test]
fn busy_daemon_preflight_maps_to_not_ready_with_redacted_checks() {
    let daemon = Arc::new(AuthgateDaemon::new(FakeHealthProvider::default()));
    let (entered_tx, entered_rx) = channel();
    let (release_tx, release_rx) = channel();
    let verify_daemon = Arc::clone(&daemon);
    let verify_thread = std::thread::spawn(move || {
        let mut adapters = BlockingVerificationAdapters {
            entered: entered_tx,
            release: release_rx,
        };
        verify_daemon.verify_with(verify_request(), &mut adapters)
    });
    entered_rx.recv().unwrap();
    let mut adapters = FakePreflightAdapters::default();

    let report = daemon.hardware_preflight_with(preflight_request(), &mut adapters);

    assert_redacted_terminal(&report, PreflightOutcome::NotReady);
    assert_eq!(adapters.authorization_attempts, 0);
    assert_eq!(adapters.camera_attempts, 0);
    assert_eq!(adapters.inspection_attempts, 0);
    release_tx.send(()).unwrap();
    assert_eq!(verify_thread.join().unwrap(), VerifyOutcome::Verified);
}
