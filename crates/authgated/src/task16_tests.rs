use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::Arc;

use authgate_protocol::{
    dbus::PreflightReport, CheckResult, HardwarePreflightReport, PreflightOutcome,
};

use crate::caller::{AuthorizedCaller, ResolvedCaller, SessionClass};
use crate::dbus::AuthgateDaemon;
use crate::monotonic_clock::MonotonicClock;
use crate::preflight::{HardwarePreflightAdapters, HardwarePreflightRequest};
use crate::preflight_session::PreflightStartRequest;
use crate::transaction::{Authorization, CameraStep};
use crate::transaction_registry::{TransactionKind, TransactionRegistry};
use crate::FakeHealthProvider;

const START_MS: u64 = 100;
const TIMEOUT_MS: u64 = 1_000;

#[derive(Debug)]
struct FakeMonotonicClock {
    now_ms: AtomicU64,
}

impl FakeMonotonicClock {
    fn new(now_ms: u64) -> Self {
        Self {
            now_ms: AtomicU64::new(now_ms),
        }
    }

    fn set(&self, now_ms: u64) {
        self.now_ms.store(now_ms, Ordering::SeqCst);
    }
}

impl MonotonicClock for FakeMonotonicClock {
    fn now_monotonic_ms(&self) -> u64 {
        self.now_ms.load(Ordering::SeqCst)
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

fn exact_owner() -> AuthorizedCaller {
    AuthorizedCaller {
        unique_name: ":1.42".to_string(),
        uid: 1_000,
        pid: 4_242,
        session_id: "3".to_string(),
        seat_id: "seat0".to_string(),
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

fn daemon_with_clock(clock: Arc<FakeMonotonicClock>) -> (AuthgateDaemon, Arc<TransactionRegistry>) {
    let registry = Arc::new(TransactionRegistry::default());
    let daemon = AuthgateDaemon::with_transaction_registry_and_clock(
        FakeHealthProvider,
        Arc::clone(&registry),
        clock,
    );
    (daemon, registry)
}

fn begin_ready_preflight(
    daemon: &AuthgateDaemon,
    caller: &ResolvedCaller,
) -> crate::preflight_session::BoundHardwarePreflight {
    daemon
        .begin_hardware_preflight(
            caller,
            PreflightStartRequest { target_uid: 1_000 },
            TIMEOUT_MS,
        )
        .expect("the local active owner begins a preflight")
}

fn assert_ready(report: PreflightReport) {
    assert_eq!(report.overall, PreflightOutcome::Ready);
}

#[test]
fn shared_daemon_clock_binds_preflight_deadline_at_start() {
    let clock = Arc::new(FakeMonotonicClock::new(START_MS));
    let (daemon, registry) = daemon_with_clock(clock);
    let caller = resolved_owner();
    let session = begin_ready_preflight(&daemon, &caller);

    let binding = registry
        .binding_owned(&session.handle().id, &exact_owner(), START_MS)
        .expect("the start registration is owned by the resolved caller");
    assert_eq!(binding.expires_monotonic_ms, START_MS + TIMEOUT_MS);
}

#[test]
fn completion_after_the_daemon_clock_deadline_fails_closed_without_a_result() {
    let clock = Arc::new(FakeMonotonicClock::new(START_MS));
    let (daemon, _registry) = daemon_with_clock(Arc::clone(&clock));
    let caller = resolved_owner();
    let session = begin_ready_preflight(&daemon, &caller);
    let id = session.handle().id.clone();
    clock.set(START_MS + TIMEOUT_MS);
    let mut adapters = ReadyAdapters;

    assert_eq!(
        session.run(&mut adapters).overall,
        PreflightOutcome::Canceled
    );
    assert!(daemon
        .take_hardware_preflight_report(&caller, &id)
        .is_none());
}

#[test]
fn registry_transition_time_at_the_deadline_rejects_completion_and_purges_a_report() {
    let registry = TransactionRegistry::default();
    let owner = exact_owner();
    let first = registry
        .register_with_now(
            &owner,
            owner.uid,
            TransactionKind::HardwarePreflight,
            || START_MS,
            TIMEOUT_MS,
        )
        .expect("a valid daemon-owned start time registers the preflight");

    assert!(!registry.complete_preflight_owned_with_now(
        &first.handle.id,
        &owner,
        || START_MS + TIMEOUT_MS,
        &ready_report(),
    ));

    let second = registry
        .register_with_now(
            &owner,
            owner.uid,
            TransactionKind::HardwarePreflight,
            || START_MS,
            TIMEOUT_MS,
        )
        .expect("the expired entry no longer reserves the registry");
    assert!(registry.complete_preflight_owned_with_now(
        &second.handle.id,
        &owner,
        || START_MS,
        &ready_report(),
    ));
    assert!(registry
        .take_preflight_report_owned_with_now(&second.handle.id, &owner, || {
            START_MS + TIMEOUT_MS
        })
        .is_none());
}

#[test]
fn owner_takes_a_predeadline_result_once_and_expiry_purges_an_untaken_result() {
    let clock = Arc::new(FakeMonotonicClock::new(START_MS));
    let (daemon, _registry) = daemon_with_clock(Arc::clone(&clock));
    let caller = resolved_owner();
    let session = begin_ready_preflight(&daemon, &caller);
    let id = session.handle().id.clone();
    let mut adapters = ReadyAdapters;

    assert_eq!(session.run(&mut adapters), ready_report());
    assert_ready(
        daemon
            .take_hardware_preflight_report(&caller, &id)
            .expect("the exact local owner takes the redacted report"),
    );
    assert!(daemon
        .take_hardware_preflight_report(&caller, &id)
        .is_none());

    let session = begin_ready_preflight(&daemon, &caller);
    let id = session.handle().id.clone();
    let mut adapters = ReadyAdapters;
    assert_eq!(session.run(&mut adapters), ready_report());
    clock.set(START_MS + TIMEOUT_MS);
    assert!(daemon
        .take_hardware_preflight_report(&caller, &id)
        .is_none());
}

#[test]
fn refused_or_mismatched_resolved_callers_cannot_consume_a_valid_result() {
    let clock = Arc::new(FakeMonotonicClock::new(START_MS));
    let (daemon, _registry) = daemon_with_clock(clock);
    let owner = resolved_owner();
    let session = begin_ready_preflight(&daemon, &owner);
    let id = session.handle().id.clone();
    let mut adapters = ReadyAdapters;
    assert_eq!(session.run(&mut adapters), ready_report());

    let mut remote = owner.clone();
    remote.remote = true;
    assert!(daemon
        .take_hardware_preflight_report(&remote, &id)
        .is_none());

    let mut inactive = owner.clone();
    inactive.active = false;
    assert!(daemon
        .take_hardware_preflight_report(&inactive, &id)
        .is_none());

    let mut background = owner.clone();
    background.class = SessionClass::Background;
    assert!(daemon
        .take_hardware_preflight_report(&background, &id)
        .is_none());

    let mut changed_pid = owner.clone();
    changed_pid.pid = 9_999;
    assert!(daemon
        .take_hardware_preflight_report(&changed_pid, &id)
        .is_none());

    assert_ready(
        daemon
            .take_hardware_preflight_report(&owner, &id)
            .expect("a refused or mismatched caller must not consume the report"),
    );
}
