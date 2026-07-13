use authgate_protocol::{
    dbus::PreflightReport, HardwarePreflightReport, PreflightOutcome, SystemStatus, VerifyOutcome,
    VerifyRequest,
};
use std::sync::Arc;

use crate::caller::{authorize_self_service, ResolvedCaller};
use crate::camera_operation::CameraOperationGate;
use crate::monotonic_clock::{MonotonicClock, ProcessMonotonicClock};
use crate::preflight::{
    terminal_report, HardwarePreflightAdapters, HardwarePreflightCoordinator,
    HardwarePreflightRequest,
};
use crate::preflight_session::{
    begin_hardware_preflight, BeginHardwarePreflightError, BoundHardwarePreflight,
    PreflightStartRequest,
};
use crate::transaction::{VerificationAdapters, VerifyCoordinator};
use crate::transaction_registry::TransactionRegistry;
use crate::FakeHealthProvider;

pub const BUS_NAME: &str = "org.authgate.Authgate1";
pub const OBJECT_PATH: &str = "/org/authgate/Authgate1";
pub const INTERFACE_NAME: &str = "org.authgate.Authgate1";

#[derive(Debug)]
pub struct AuthgateDaemon {
    health: FakeHealthProvider,
    verify_coordinator: VerifyCoordinator,
    preflight_coordinator: HardwarePreflightCoordinator,
    transaction_registry: Arc<TransactionRegistry>,
    clock: Arc<dyn MonotonicClock>,
}

impl AuthgateDaemon {
    pub fn new(health: FakeHealthProvider) -> Self {
        Self::with_transaction_registry(health, Arc::new(TransactionRegistry::default()))
    }

    pub fn with_transaction_registry(
        health: FakeHealthProvider,
        transaction_registry: Arc<TransactionRegistry>,
    ) -> Self {
        Self::with_transaction_registry_and_clock(
            health,
            transaction_registry,
            Arc::new(ProcessMonotonicClock::default()),
        )
    }

    pub(crate) fn with_transaction_registry_and_clock(
        health: FakeHealthProvider,
        transaction_registry: Arc<TransactionRegistry>,
        clock: Arc<dyn MonotonicClock>,
    ) -> Self {
        let camera_gate = CameraOperationGate::default();
        Self {
            health,
            verify_coordinator: VerifyCoordinator::with_camera_gate(camera_gate.clone()),
            preflight_coordinator: HardwarePreflightCoordinator::with_camera_gate(camera_gate),
            transaction_registry,
            clock,
        }
    }

    pub fn transaction_registry(&self) -> Arc<TransactionRegistry> {
        Arc::clone(&self.transaction_registry)
    }

    pub fn status(&self) -> SystemStatus {
        self.health.system_status()
    }

    pub fn verify_with<A: VerificationAdapters>(
        &self,
        request: VerifyRequest,
        adapters: &mut A,
    ) -> VerifyOutcome {
        match self.verify_coordinator.start(request) {
            Ok(transaction) => transaction.run(adapters),
            Err(outcome) => outcome,
        }
    }

    pub fn hardware_preflight_with<A: HardwarePreflightAdapters>(
        &self,
        request: HardwarePreflightRequest,
        adapters: &mut A,
    ) -> HardwarePreflightReport {
        match self.preflight_coordinator.start(request) {
            Ok(transaction) => transaction.run(adapters),
            Err(_) => terminal_report(PreflightOutcome::NotReady),
        }
    }

    pub fn begin_hardware_preflight(
        &self,
        caller: &ResolvedCaller,
        request: PreflightStartRequest,
        timeout_ms: u64,
    ) -> Result<BoundHardwarePreflight, BeginHardwarePreflightError> {
        begin_hardware_preflight(
            &self.preflight_coordinator,
            Arc::clone(&self.transaction_registry),
            Arc::clone(&self.clock),
            caller,
            request,
            timeout_ms,
        )
    }

    /// Takes one redacted preflight result for its original, still-authorized
    /// local owner. This is intentionally not a D-Bus operation yet.
    #[allow(dead_code)] // Reserved for the next private-bus delivery slice.
    pub(crate) fn take_hardware_preflight_report(
        &self,
        caller: &ResolvedCaller,
        transaction_id: &str,
    ) -> Option<PreflightReport> {
        let owner = authorize_self_service(caller, caller.bus_uid).ok()?;
        self.transaction_registry
            .take_preflight_report_owned_with_now(transaction_id, &owner, || {
                self.clock.now_monotonic_ms()
            })
    }

    pub fn cancel(&self, _transaction_id: u64) -> bool {
        false
    }

    #[cfg(test)]
    fn start_for_test(
        &self,
        request: VerifyRequest,
    ) -> Result<crate::transaction::VerifyTransaction, VerifyOutcome> {
        self.verify_coordinator.start(request)
    }
}

impl Default for AuthgateDaemon {
    fn default() -> Self {
        Self::new(FakeHealthProvider::default())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::transaction::{
        Authorization, CameraStep, ChallengeStep, MatchStep, Risk, VisionStep,
    };
    use crate::FakeHealthProvider;
    use authgate_protocol::{Readiness, SecurityMode};

    #[derive(Debug)]
    struct FakeAdapters {
        elapsed_ms: u32,
        auth: Authorization,
        camera: CameraStep,
        vision: VisionStep,
        matcher: MatchStep,
        challenge: ChallengeStep,
    }

    impl Default for FakeAdapters {
        fn default() -> Self {
            Self {
                elapsed_ms: 0,
                auth: Authorization::Granted,
                camera: CameraStep::Acquired,
                vision: VisionStep::Accepted { risk: Risk::Low },
                matcher: MatchStep::Matched,
                challenge: ChallengeStep::Passed,
            }
        }
    }

    impl VerificationAdapters for FakeAdapters {
        fn elapsed_ms(&self) -> u32 {
            self.elapsed_ms
        }

        fn authorize(&mut self, _request: &VerifyRequest) -> Authorization {
            self.auth
        }

        fn acquire_camera(&mut self) -> CameraStep {
            self.camera
        }

        fn observe_face(&mut self) -> VisionStep {
            self.vision
        }

        fn match_template(&mut self) -> MatchStep {
            self.matcher
        }

        fn run_challenge(&mut self) -> ChallengeStep {
            self.challenge
        }
    }

    fn request() -> VerifyRequest {
        VerifyRequest {
            local_user: "alice".to_string(),
            pam_service: "sudo".to_string(),
            mode: SecurityMode::Balanced,
            timeout_ms: 2_000,
        }
    }

    #[test]
    fn dbus_identity_constants_are_valid() {
        let _ = zbus::names::WellKnownName::try_from(BUS_NAME).unwrap();
        let _ = zbus::zvariant::ObjectPath::try_from(OBJECT_PATH).unwrap();
        assert_eq!(INTERFACE_NAME, BUS_NAME);
    }

    #[test]
    fn status_returns_redacted_fake_health() {
        let daemon = AuthgateDaemon::new(FakeHealthProvider::default());
        let status = daemon.status();

        assert_eq!(status.daemon.state, Readiness::Ready);
        let debug = format!("{status:?}").to_lowercase();
        for forbidden in [
            "frame",
            "embedding",
            "secret",
            "raw_score",
            "plaintext",
            "key",
        ] {
            assert!(!debug.contains(forbidden));
        }
    }

    #[test]
    fn verify_delegates_to_transaction_kernel() {
        let daemon = AuthgateDaemon::new(FakeHealthProvider::default());
        let mut adapters = FakeAdapters::default();

        assert_eq!(
            daemon.verify_with(request(), &mut adapters),
            VerifyOutcome::Verified
        );
    }

    #[test]
    fn verify_reports_busy_when_transaction_is_already_active() {
        let daemon = AuthgateDaemon::new(FakeHealthProvider::default());
        let _active = daemon.start_for_test(request()).unwrap();
        let mut adapters = FakeAdapters::default();

        assert_eq!(
            daemon.verify_with(request(), &mut adapters),
            VerifyOutcome::Busy
        );
    }

    #[test]
    fn cancel_unknown_transaction_returns_false() {
        let daemon = AuthgateDaemon::new(FakeHealthProvider::default());

        assert!(!daemon.cancel(999));
    }
}
