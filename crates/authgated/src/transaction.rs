use authgate_protocol::{SecurityMode, VerifyOutcome, VerifyRequest};
use std::sync::atomic::{AtomicU64, Ordering};

use crate::camera_operation::{CameraOperationGate, CameraOperationPermit};
use crate::transaction_registry::CancellationFlag;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Authorization {
    Granted,
    Refused,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CameraStep {
    Acquired,
    Unavailable,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Risk {
    Low,
    Uncertain,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum VisionStep {
    Accepted { risk: Risk },
    NoFace,
    MultipleFaces,
    PoorQuality,
    LivenessFailed,
    ModelError,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum MatchStep {
    Matched,
    NoMatch,
    NotEnrolled,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ChallengeStep {
    Passed,
    Failed,
    TrackingLost,
}

pub trait VerificationAdapters {
    fn elapsed_ms(&self) -> u32;
    fn authorize(&mut self, request: &VerifyRequest) -> Authorization;
    fn acquire_camera(&mut self) -> CameraStep;
    fn observe_face(&mut self) -> VisionStep;
    fn match_template(&mut self) -> MatchStep;
    fn run_challenge(&mut self) -> ChallengeStep;
}

#[derive(Debug, Default)]
pub struct VerifyCoordinator {
    camera_gate: CameraOperationGate,
    next_id: AtomicU64,
}

impl VerifyCoordinator {
    pub(crate) fn with_camera_gate(camera_gate: CameraOperationGate) -> Self {
        Self {
            camera_gate,
            next_id: AtomicU64::new(0),
        }
    }

    pub fn start(&self, request: VerifyRequest) -> Result<VerifyTransaction, VerifyOutcome> {
        self.start_with_cancellation(request, CancellationFlag::default())
    }

    pub(crate) fn start_with_cancellation(
        &self,
        request: VerifyRequest,
        cancellation: CancellationFlag,
    ) -> Result<VerifyTransaction, VerifyOutcome> {
        let camera_permit = self.camera_gate.try_acquire().ok_or(VerifyOutcome::Busy)?;

        let transaction_id = self.next_id.fetch_add(1, Ordering::SeqCst) + 1;
        Ok(VerifyTransaction {
            transaction_id,
            request,
            _camera_permit: camera_permit,
            cancellation,
        })
    }
}

#[derive(Debug)]
pub struct VerifyTransaction {
    transaction_id: u64,
    request: VerifyRequest,
    _camera_permit: CameraOperationPermit,
    cancellation: CancellationFlag,
}

impl VerifyTransaction {
    pub fn transaction_id(&self) -> u64 {
        self.transaction_id
    }

    pub fn cancel(&self) {
        self.cancellation.cancel();
    }

    pub fn run<A: VerificationAdapters>(self, adapters: &mut A) -> VerifyOutcome {
        self.run_inner(adapters)
    }

    fn run_inner<A: VerificationAdapters>(&self, adapters: &mut A) -> VerifyOutcome {
        if self.is_canceled() {
            return VerifyOutcome::Canceled;
        }
        if adapters.authorize(&self.request) == Authorization::Refused {
            return VerifyOutcome::Refused;
        }
        if self.expired(adapters) {
            return VerifyOutcome::TimedOut;
        }
        if self.is_canceled() {
            return VerifyOutcome::Canceled;
        }

        if adapters.acquire_camera() == CameraStep::Unavailable {
            return VerifyOutcome::Unavailable;
        }
        if self.expired(adapters) {
            return VerifyOutcome::TimedOut;
        }
        if self.is_canceled() {
            return VerifyOutcome::Canceled;
        }

        let risk = match adapters.observe_face() {
            VisionStep::Accepted { risk } => risk,
            VisionStep::ModelError => return VerifyOutcome::Unavailable,
            VisionStep::NoFace
            | VisionStep::MultipleFaces
            | VisionStep::PoorQuality
            | VisionStep::LivenessFailed => return VerifyOutcome::Rejected,
        };
        if self.expired(adapters) {
            return VerifyOutcome::TimedOut;
        }

        match adapters.match_template() {
            MatchStep::Matched => {}
            MatchStep::NoMatch => return VerifyOutcome::Rejected,
            MatchStep::NotEnrolled => return VerifyOutcome::NotEnrolled,
        }
        if self.expired(adapters) {
            return VerifyOutcome::TimedOut;
        }

        if self.requires_challenge(risk) {
            match adapters.run_challenge() {
                ChallengeStep::Passed => {}
                ChallengeStep::Failed | ChallengeStep::TrackingLost => {
                    return VerifyOutcome::Rejected;
                }
            }
        }

        if self.expired(adapters) {
            VerifyOutcome::TimedOut
        } else if self.is_canceled() {
            VerifyOutcome::Canceled
        } else {
            VerifyOutcome::Verified
        }
    }

    fn requires_challenge(&self, risk: Risk) -> bool {
        match self.request.mode {
            SecurityMode::Fast => false,
            SecurityMode::Balanced => risk == Risk::Uncertain,
            SecurityMode::Strict => true,
        }
    }

    fn expired<A: VerificationAdapters>(&self, adapters: &A) -> bool {
        adapters.elapsed_ms() >= self.request.timeout_ms
    }

    fn is_canceled(&self) -> bool {
        self.cancellation.is_canceled()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn request(mode: SecurityMode) -> VerifyRequest {
        VerifyRequest {
            local_user: "alice".to_string(),
            pam_service: "sudo".to_string(),
            mode,
            timeout_ms: 2_000,
        }
    }

    #[derive(Debug)]
    struct FakeAdapters {
        elapsed_ms: u32,
        auth: Authorization,
        camera: CameraStep,
        vision: VisionStep,
        matcher: MatchStep,
        challenge: ChallengeStep,
        camera_attempts: u32,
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
                camera_attempts: 0,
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
            self.camera_attempts += 1;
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

    #[test]
    fn verified_when_all_gates_pass() {
        let coordinator = VerifyCoordinator::default();
        let transaction = coordinator.start(request(SecurityMode::Balanced)).unwrap();
        let mut adapters = FakeAdapters::default();

        assert_eq!(transaction.run(&mut adapters), VerifyOutcome::Verified);
        assert_eq!(adapters.camera_attempts, 1);
    }

    #[test]
    fn refused_authorization_happens_before_camera_acquisition() {
        let coordinator = VerifyCoordinator::default();
        let transaction = coordinator.start(request(SecurityMode::Balanced)).unwrap();
        let mut adapters = FakeAdapters {
            auth: Authorization::Refused,
            ..FakeAdapters::default()
        };

        assert_eq!(transaction.run(&mut adapters), VerifyOutcome::Refused);
        assert_eq!(adapters.camera_attempts, 0);
    }

    #[test]
    fn timeout_starts_before_camera_acquisition() {
        let coordinator = VerifyCoordinator::default();
        let transaction = coordinator.start(request(SecurityMode::Balanced)).unwrap();
        let mut adapters = FakeAdapters {
            elapsed_ms: 2_000,
            ..FakeAdapters::default()
        };

        assert_eq!(transaction.run(&mut adapters), VerifyOutcome::TimedOut);
        assert_eq!(adapters.camera_attempts, 0);
    }

    #[test]
    fn second_transaction_is_busy_until_first_finishes() {
        let coordinator = VerifyCoordinator::default();
        let first = coordinator.start(request(SecurityMode::Balanced)).unwrap();

        assert_eq!(
            coordinator
                .start(request(SecurityMode::Balanced))
                .unwrap_err(),
            VerifyOutcome::Busy
        );

        let mut adapters = FakeAdapters::default();
        assert_eq!(first.run(&mut adapters), VerifyOutcome::Verified);
        assert!(coordinator.start(request(SecurityMode::Balanced)).is_ok());
    }

    #[test]
    fn cancellation_returns_canceled_before_camera_acquisition() {
        let coordinator = VerifyCoordinator::default();
        let transaction = coordinator.start(request(SecurityMode::Balanced)).unwrap();
        transaction.cancel();
        let mut adapters = FakeAdapters::default();

        assert_eq!(transaction.run(&mut adapters), VerifyOutcome::Canceled);
        assert_eq!(adapters.camera_attempts, 0);
    }

    #[test]
    fn terminal_failures_map_to_password_fallback_outcomes() {
        let cases = [
            (
                FakeAdapters {
                    camera: CameraStep::Unavailable,
                    ..FakeAdapters::default()
                },
                VerifyOutcome::Unavailable,
            ),
            (
                FakeAdapters {
                    vision: VisionStep::NoFace,
                    ..FakeAdapters::default()
                },
                VerifyOutcome::Rejected,
            ),
            (
                FakeAdapters {
                    vision: VisionStep::MultipleFaces,
                    ..FakeAdapters::default()
                },
                VerifyOutcome::Rejected,
            ),
            (
                FakeAdapters {
                    vision: VisionStep::PoorQuality,
                    ..FakeAdapters::default()
                },
                VerifyOutcome::Rejected,
            ),
            (
                FakeAdapters {
                    vision: VisionStep::LivenessFailed,
                    ..FakeAdapters::default()
                },
                VerifyOutcome::Rejected,
            ),
            (
                FakeAdapters {
                    vision: VisionStep::ModelError,
                    ..FakeAdapters::default()
                },
                VerifyOutcome::Unavailable,
            ),
            (
                FakeAdapters {
                    matcher: MatchStep::NotEnrolled,
                    ..FakeAdapters::default()
                },
                VerifyOutcome::NotEnrolled,
            ),
            (
                FakeAdapters {
                    matcher: MatchStep::NoMatch,
                    ..FakeAdapters::default()
                },
                VerifyOutcome::Rejected,
            ),
        ];

        for (mut adapters, expected) in cases {
            let coordinator = VerifyCoordinator::default();
            let transaction = coordinator.start(request(SecurityMode::Balanced)).unwrap();
            let outcome = transaction.run(&mut adapters);

            assert_eq!(outcome, expected);
            assert!(outcome.continues_password_path());
        }
    }

    #[test]
    fn strict_mode_requires_challenge_success() {
        let coordinator = VerifyCoordinator::default();
        let transaction = coordinator.start(request(SecurityMode::Strict)).unwrap();
        let mut adapters = FakeAdapters {
            challenge: ChallengeStep::Failed,
            ..FakeAdapters::default()
        };

        assert_eq!(transaction.run(&mut adapters), VerifyOutcome::Rejected);
    }

    #[test]
    fn balanced_mode_challenges_uncertain_risk() {
        let coordinator = VerifyCoordinator::default();
        let transaction = coordinator.start(request(SecurityMode::Balanced)).unwrap();
        let mut adapters = FakeAdapters {
            vision: VisionStep::Accepted {
                risk: Risk::Uncertain,
            },
            challenge: ChallengeStep::TrackingLost,
            ..FakeAdapters::default()
        };

        assert_eq!(transaction.run(&mut adapters), VerifyOutcome::Rejected);
    }
}
