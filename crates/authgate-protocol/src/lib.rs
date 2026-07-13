//! Shared redacted protocol types for Face Unlock components.
//!
//! This crate is the public language between Authgate, `authgated`,
//! `authgate-helper`, `pam_authgate.so`, and `authgatectl`.
//! It must not expose frames, embeddings, keys, plaintext templates, or raw
//! biometric scores.

use serde::{Deserialize, Serialize};
use zvariant::Type;

pub mod dbus {
    use super::{CheckResult, HardwarePreflightReport, PreflightOutcome, SafeReason, SystemStatus};
    use serde::{Deserialize, Serialize};
    use zvariant::Type;

    pub const PROTOCOL_VERSION: u32 = 1;

    #[zbus::proxy(
        interface = "org.authgate.Authgate1",
        default_service = "org.authgate.Authgate1",
        default_path = "/org/authgate/Authgate1",
        gen_blocking = true
    )]
    pub trait Authgate {
        fn get_protocol_version(&self) -> zbus::Result<u32>;
        fn get_status(&self) -> zbus::Result<SystemStatus>;
    }

    /// D-Bus-safe state for one hardware-preflight check.
    ///
    /// This intentionally has a uniform shape rather than serializing the
    /// mixed-shape domain `CheckResult` enum directly. It is wire vocabulary
    /// only: no preflight method or completion signal is exported yet.
    #[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Type)]
    #[serde(rename_all = "kebab-case")]
    #[zvariant(signature = "s")]
    pub enum PreflightCheckState {
        Pass,
        Fail,
        Unavailable,
        NotConfigured,
        NotRequired,
    }

    /// Redacted D-Bus-safe value for one hardware-preflight check.
    #[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, Type)]
    #[serde(try_from = "PreflightCheckParts")]
    pub struct PreflightCheck {
        state: PreflightCheckState,
        reason: Option<SafeReason>,
    }

    #[derive(Deserialize)]
    struct PreflightCheckParts {
        state: PreflightCheckState,
        reason: Option<SafeReason>,
    }

    impl PreflightCheck {
        fn new(
            state: PreflightCheckState,
            reason: Option<SafeReason>,
        ) -> Result<Self, &'static str> {
            match (state, reason) {
                (PreflightCheckState::Fail, Some(reason)) => Ok(Self {
                    state,
                    reason: Some(reason),
                }),
                (PreflightCheckState::Fail, None) => {
                    Err("a failed preflight check requires a safe reason")
                }
                (_, Some(_)) => Err("only a failed preflight check may contain a safe reason"),
                (state, None) => Ok(Self {
                    state,
                    reason: None,
                }),
            }
        }

        pub fn state(&self) -> PreflightCheckState {
            self.state
        }

        pub fn reason(&self) -> Option<SafeReason> {
            self.reason
        }
    }

    impl TryFrom<PreflightCheckParts> for PreflightCheck {
        type Error = &'static str;

        fn try_from(parts: PreflightCheckParts) -> Result<Self, Self::Error> {
            Self::new(parts.state, parts.reason)
        }
    }

    impl From<CheckResult> for PreflightCheck {
        fn from(check: CheckResult) -> Self {
            match check {
                CheckResult::Pass => Self::new(PreflightCheckState::Pass, None),
                CheckResult::Fail { reason } => Self::new(PreflightCheckState::Fail, Some(reason)),
                CheckResult::Unavailable => Self::new(PreflightCheckState::Unavailable, None),
                CheckResult::NotConfigured => Self::new(PreflightCheckState::NotConfigured, None),
                CheckResult::NotRequired => Self::new(PreflightCheckState::NotRequired, None),
            }
            .expect("domain preflight checks always map to valid D-Bus checks")
        }
    }

    /// Redacted D-Bus-safe projection of a completed hardware preflight.
    #[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, Type)]
    pub struct PreflightReport {
        pub rgb_camera: PreflightCheck,
        pub ir_camera: PreflightCheck,
        pub model_pack: PreflightCheck,
        pub detector: PreflightCheck,
        pub exactly_one_face: PreflightCheck,
        pub framing: PreflightCheck,
        pub lighting: PreflightCheck,
        pub sharpness: PreflightCheck,
        pub face_size: PreflightCheck,
        pub passive_liveness: PreflightCheck,
        pub recognition_pipeline: PreflightCheck,
        pub challenge_tracking: PreflightCheck,
        pub overall: PreflightOutcome,
    }

    impl From<&HardwarePreflightReport> for PreflightReport {
        fn from(report: &HardwarePreflightReport) -> Self {
            Self {
                rgb_camera: report.rgb_camera.into(),
                ir_camera: report.ir_camera.into(),
                model_pack: report.model_pack.into(),
                detector: report.detector.into(),
                exactly_one_face: report.exactly_one_face.into(),
                framing: report.framing.into(),
                lighting: report.lighting.into(),
                sharpness: report.sharpness.into(),
                face_size: report.face_size.into(),
                passive_liveness: report.passive_liveness.into(),
                recognition_pipeline: report.recognition_pipeline.into(),
                challenge_tracking: report.challenge_tracking.into(),
                overall: report.overall,
            }
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Type)]
#[serde(rename_all = "kebab-case")]
#[zvariant(signature = "s")]
pub enum Readiness {
    Ready,
    Missing,
    Degraded,
    Unavailable,
    Disabled,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum SecurityMode {
    Fast,
    Balanced,
    Strict,
}

impl Default for SecurityMode {
    fn default() -> Self {
        Self::Balanced
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Type)]
#[serde(rename_all = "kebab-case")]
#[zvariant(signature = "s")]
pub enum SafeReason {
    NoFaceDetected,
    MultipleFacesDetected,
    MoveCloser,
    MoveBack,
    ImproveLighting,
    HoldStill,
    IrCameraUnavailable,
    LivenessCheckFailed,
    RecognitionObservationUnavailable,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum CheckResult {
    Pass,
    Fail { reason: SafeReason },
    Unavailable,
    NotConfigured,
    NotRequired,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Type)]
#[serde(rename_all = "kebab-case")]
#[zvariant(signature = "s")]
pub enum PreflightOutcome {
    Ready,
    NotReady,
    Canceled,
    TimedOut,
    Refused,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct HardwarePreflightReport {
    pub rgb_camera: CheckResult,
    pub ir_camera: CheckResult,
    pub model_pack: CheckResult,
    pub detector: CheckResult,
    pub exactly_one_face: CheckResult,
    pub framing: CheckResult,
    pub lighting: CheckResult,
    pub sharpness: CheckResult,
    pub face_size: CheckResult,
    pub passive_liveness: CheckResult,
    pub recognition_pipeline: CheckResult,
    pub challenge_tracking: CheckResult,
    pub overall: PreflightOutcome,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum EnrollmentPose {
    Straight,
    Left,
    Right,
    Up,
    Down,
    Neutral,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum CandidateDisposition {
    ReadyToCommit,
    NeedsRetest,
    NeedsRecapture,
    Rejected,
    Canceled,
    TimedOut,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct CandidateTestReport {
    pub live_camera: CheckResult,
    pub ir_camera: CheckResult,
    pub face_detected: bool,
    pub exactly_one_face: bool,
    pub quality_pass: bool,
    pub passive_liveness_pass: bool,
    pub pose_coverage_pass: bool,
    pub recognition_match: bool,
    pub challenge: CheckResult,
    pub total_duration_ms: u32,
    pub ready_to_commit: bool,
    pub disposition: CandidateDisposition,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct SavedEnrollmentTestReport {
    pub rgb_camera: CheckResult,
    pub ir_camera: CheckResult,
    pub face_detected: bool,
    pub exactly_one_face: bool,
    pub quality_pass: bool,
    pub passive_liveness_pass: bool,
    pub face_recognized: bool,
    pub challenge: CheckResult,
    pub total_duration_ms: u32,
    pub overall: VerifyOutcome,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, Type)]
pub struct TransactionHandle {
    pub id: String,
    pub owner_uid: u32,
    pub expires_monotonic_ms: u64,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct VerifyRequest {
    pub local_user: String,
    pub pam_service: String,
    pub mode: SecurityMode,
    pub timeout_ms: u32,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum VerifyOutcome {
    Verified,
    Rejected,
    Unavailable,
    TimedOut,
    Canceled,
    NotEnrolled,
    Busy,
    Refused,
}

impl VerifyOutcome {
    pub const NON_SUCCESS: [Self; 7] = [
        Self::Rejected,
        Self::Unavailable,
        Self::TimedOut,
        Self::Canceled,
        Self::NotEnrolled,
        Self::Busy,
        Self::Refused,
    ];

    pub fn continues_password_path(self) -> bool {
        !matches!(self, Self::Verified)
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, Type)]
pub struct DaemonStatus {
    pub state: Readiness,
    pub version: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, Type)]
pub struct RuntimeStatus {
    pub state: Readiness,
    pub detail: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, Type)]
pub struct ModelPackStatus {
    pub state: Readiness,
    pub active_pack: Option<String>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Type)]
#[serde(rename_all = "kebab-case")]
#[zvariant(signature = "s")]
pub enum CameraState {
    Unconfigured,
    Selected,
    Missing,
    Unavailable,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, Type)]
pub struct CameraStatus {
    pub state: CameraState,
    pub selected_label: Option<String>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Type)]
#[serde(rename_all = "kebab-case")]
#[zvariant(signature = "s")]
pub enum EnrollmentState {
    Missing,
    Present,
    Invalid,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, Type)]
pub struct EnrollmentStatus {
    pub state: EnrollmentState,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, Type)]
pub struct PamServiceStatus {
    pub service: String,
    pub enabled: bool,
    pub state: Readiness,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, Type)]
pub struct SystemStatus {
    pub daemon: DaemonStatus,
    pub runtime: RuntimeStatus,
    pub model_pack: ModelPackStatus,
    pub camera: CameraStatus,
    pub enrollment: EnrollmentStatus,
    pub pam_services: Vec<PamServiceStatus>,
}

impl SystemStatus {
    pub fn fresh_install() -> Self {
        Self {
            daemon: DaemonStatus {
                state: Readiness::Missing,
                version: None,
            },
            runtime: RuntimeStatus {
                state: Readiness::Missing,
                detail: Some("vision runtime package is not installed".to_string()),
            },
            model_pack: ModelPackStatus {
                state: Readiness::Missing,
                active_pack: None,
            },
            camera: CameraStatus {
                state: CameraState::Unconfigured,
                selected_label: None,
            },
            enrollment: EnrollmentStatus {
                state: EnrollmentState::Missing,
            },
            pam_services: ["sudo", "gdm", "sddm", "polkit"]
                .into_iter()
                .map(|service| PamServiceStatus {
                    service: service.to_string(),
                    enabled: false,
                    state: Readiness::Disabled,
                })
                .collect(),
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct HelperActionPreview {
    pub action: String,
    pub summary: String,
    pub requires_admin: bool,
    pub mutates_system: bool,
    pub affected_services: Vec<String>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum RepairStatus {
    NotNeeded,
    PreviewReady,
    Repaired,
    Refused,
}

#[cfg(test)]
mod task13_tests;

#[cfg(test)]
mod tests {
    use super::*;
    use serde::{de::DeserializeOwned, Serialize};
    use serde_json::{json, Value};

    fn assert_json_round_trip<T>(value: &T, expected: Value)
    where
        T: std::fmt::Debug + PartialEq + Serialize + DeserializeOwned,
    {
        let serialized = serde_json::to_value(value).expect("public protocol value serializes");
        assert_eq!(serialized, expected);

        let decoded: T =
            serde_json::from_value(serialized).expect("public protocol value deserializes");
        assert_eq!(&decoded, value);
    }

    fn ready_preflight_report() -> HardwarePreflightReport {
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

    fn ready_candidate_test_report() -> CandidateTestReport {
        CandidateTestReport {
            live_camera: CheckResult::Pass,
            ir_camera: CheckResult::NotRequired,
            face_detected: true,
            exactly_one_face: true,
            quality_pass: true,
            passive_liveness_pass: true,
            pose_coverage_pass: true,
            recognition_match: true,
            challenge: CheckResult::NotRequired,
            total_duration_ms: 1_250,
            ready_to_commit: true,
            disposition: CandidateDisposition::ReadyToCommit,
        }
    }

    fn verified_saved_enrollment_test_report() -> SavedEnrollmentTestReport {
        SavedEnrollmentTestReport {
            rgb_camera: CheckResult::Pass,
            ir_camera: CheckResult::NotRequired,
            face_detected: true,
            exactly_one_face: true,
            quality_pass: true,
            passive_liveness_pass: true,
            face_recognized: true,
            challenge: CheckResult::NotRequired,
            total_duration_ms: 980,
            overall: VerifyOutcome::Verified,
        }
    }

    #[test]
    fn scaffold_protocol_crate_is_available() {
        assert_eq!("authgate-protocol", env!("CARGO_PKG_NAME"));
    }

    #[test]
    fn only_verified_stops_password_fallback() {
        for outcome in VerifyOutcome::NON_SUCCESS {
            assert!(
                outcome.continues_password_path(),
                "{outcome:?} must continue to password authentication"
            );
        }

        assert!(!VerifyOutcome::Verified.continues_password_path());
    }

    #[test]
    fn fresh_install_status_is_inert_and_redacted() {
        let status = SystemStatus::fresh_install();

        assert_eq!(status.daemon.state, Readiness::Missing);
        assert_eq!(status.runtime.state, Readiness::Missing);
        assert_eq!(status.model_pack.state, Readiness::Missing);
        assert_eq!(status.camera.state, CameraState::Unconfigured);
        assert_eq!(status.enrollment.state, EnrollmentState::Missing);
        assert!(status.pam_services.iter().all(|service| !service.enabled));

        let debug = format!("{status:?}").to_lowercase();
        for forbidden in [
            "frame",
            "embedding",
            "secret",
            "raw_score",
            "plaintext",
            "key",
        ] {
            assert!(
                !debug.contains(forbidden),
                "status debug output leaked forbidden word {forbidden}"
            );
        }
    }

    #[test]
    fn safe_reasons_have_stable_kebab_case_representation() {
        let cases = [
            (SafeReason::NoFaceDetected, "no-face-detected"),
            (SafeReason::MultipleFacesDetected, "multiple-faces-detected"),
            (SafeReason::MoveCloser, "move-closer"),
            (SafeReason::MoveBack, "move-back"),
            (SafeReason::ImproveLighting, "improve-lighting"),
            (SafeReason::HoldStill, "hold-still"),
            (SafeReason::IrCameraUnavailable, "ir-camera-unavailable"),
            (SafeReason::LivenessCheckFailed, "liveness-check-failed"),
            (
                SafeReason::RecognitionObservationUnavailable,
                "recognition-observation-unavailable",
            ),
        ];

        for (reason, expected) in cases {
            assert_json_round_trip(&reason, json!(expected));
        }
    }

    #[test]
    fn check_results_have_stable_kebab_case_representation() {
        let cases = [
            (CheckResult::Pass, json!("pass")),
            (
                CheckResult::Fail {
                    reason: SafeReason::MoveCloser,
                },
                json!({ "fail": { "reason": "move-closer" } }),
            ),
            (CheckResult::Unavailable, json!("unavailable")),
            (CheckResult::NotConfigured, json!("not-configured")),
            (CheckResult::NotRequired, json!("not-required")),
        ];

        for (result, expected) in cases {
            assert_json_round_trip(&result, expected);
        }
    }

    #[test]
    fn preflight_outcomes_have_stable_kebab_case_representation() {
        let cases = [
            (PreflightOutcome::Ready, "ready"),
            (PreflightOutcome::NotReady, "not-ready"),
            (PreflightOutcome::Canceled, "canceled"),
            (PreflightOutcome::TimedOut, "timed-out"),
            (PreflightOutcome::Refused, "refused"),
        ];

        for (outcome, expected) in cases {
            assert_json_round_trip(&outcome, json!(expected));
        }
    }

    #[test]
    fn fully_ready_preflight_report_uses_the_public_redacted_schema() {
        let report = ready_preflight_report();

        assert_json_round_trip(
            &report,
            json!({
                "rgb_camera": "pass",
                "ir_camera": "not-required",
                "model_pack": "pass",
                "detector": "pass",
                "exactly_one_face": "pass",
                "framing": "pass",
                "lighting": "pass",
                "sharpness": "pass",
                "face_size": "pass",
                "passive_liveness": "pass",
                "recognition_pipeline": "pass",
                "challenge_tracking": "not-required",
                "overall": "ready",
            }),
        );
    }

    #[test]
    fn failed_preflight_report_exposes_only_safe_corrective_reasons() {
        let report = HardwarePreflightReport {
            rgb_camera: CheckResult::Pass,
            ir_camera: CheckResult::Unavailable,
            model_pack: CheckResult::Pass,
            detector: CheckResult::Pass,
            exactly_one_face: CheckResult::Fail {
                reason: SafeReason::MultipleFacesDetected,
            },
            framing: CheckResult::Fail {
                reason: SafeReason::MoveBack,
            },
            lighting: CheckResult::Fail {
                reason: SafeReason::ImproveLighting,
            },
            sharpness: CheckResult::Fail {
                reason: SafeReason::HoldStill,
            },
            face_size: CheckResult::NotConfigured,
            passive_liveness: CheckResult::Fail {
                reason: SafeReason::LivenessCheckFailed,
            },
            recognition_pipeline: CheckResult::Fail {
                reason: SafeReason::RecognitionObservationUnavailable,
            },
            challenge_tracking: CheckResult::NotRequired,
            overall: PreflightOutcome::NotReady,
        };

        let serialized = serde_json::to_value(&report).expect("failed report serializes");
        assert_eq!(
            serialized,
            json!({
                "rgb_camera": "pass",
                "ir_camera": "unavailable",
                "model_pack": "pass",
                "detector": "pass",
                "exactly_one_face": {
                    "fail": { "reason": "multiple-faces-detected" }
                },
                "framing": { "fail": { "reason": "move-back" } },
                "lighting": { "fail": { "reason": "improve-lighting" } },
                "sharpness": { "fail": { "reason": "hold-still" } },
                "face_size": "not-configured",
                "passive_liveness": {
                    "fail": { "reason": "liveness-check-failed" }
                },
                "recognition_pipeline": {
                    "fail": { "reason": "recognition-observation-unavailable" }
                },
                "challenge_tracking": "not-required",
                "overall": "not-ready",
            }),
        );

        let decoded: HardwarePreflightReport =
            serde_json::from_value(serialized).expect("failed report deserializes");
        assert_eq!(decoded, report);
    }

    #[test]
    fn transaction_handle_round_trips_without_extra_context() {
        let handle = TransactionHandle {
            id: "preflight-01".to_string(),
            owner_uid: 1000,
            expires_monotonic_ms: 42_000,
        };

        assert_json_round_trip(
            &handle,
            json!({
                "id": "preflight-01",
                "owner_uid": 1000,
                "expires_monotonic_ms": 42_000,
            }),
        );
    }

    #[test]
    fn public_preflight_values_are_redacted_in_debug_and_serialized_forms() {
        let report = ready_preflight_report();
        let reasons = [
            SafeReason::NoFaceDetected,
            SafeReason::MultipleFacesDetected,
            SafeReason::MoveCloser,
            SafeReason::MoveBack,
            SafeReason::ImproveLighting,
            SafeReason::HoldStill,
            SafeReason::IrCameraUnavailable,
            SafeReason::LivenessCheckFailed,
            SafeReason::RecognitionObservationUnavailable,
        ];
        let results = [
            CheckResult::Pass,
            CheckResult::Fail {
                reason: SafeReason::NoFaceDetected,
            },
            CheckResult::Unavailable,
            CheckResult::NotConfigured,
            CheckResult::NotRequired,
        ];
        let outcomes = [
            PreflightOutcome::Ready,
            PreflightOutcome::NotReady,
            PreflightOutcome::Canceled,
            PreflightOutcome::TimedOut,
            PreflightOutcome::Refused,
        ];
        let handle = TransactionHandle {
            id: "preflight-02".to_string(),
            owner_uid: 1000,
            expires_monotonic_ms: 84_000,
        };
        let public_values = (&report, reasons, results, outcomes, &handle);
        let values = format!(
            "{public_values:?} {}",
            serde_json::to_string(&public_values).expect("public preflight values serialize"),
        )
        .to_lowercase();

        for forbidden in [
            "landmark",
            "tensor",
            "confidence",
            "score",
            "threshold",
            "plaintext",
            "secret",
            "key",
        ] {
            assert!(
                !values.contains(forbidden),
                "public preflight output leaked forbidden word {forbidden}"
            );
        }
    }

    #[test]
    fn enrollment_poses_have_stable_kebab_case_representation() {
        let cases = [
            (EnrollmentPose::Straight, "straight"),
            (EnrollmentPose::Left, "left"),
            (EnrollmentPose::Right, "right"),
            (EnrollmentPose::Up, "up"),
            (EnrollmentPose::Down, "down"),
            (EnrollmentPose::Neutral, "neutral"),
        ];

        for (pose, expected) in cases {
            assert_json_round_trip(&pose, json!(expected));
        }
    }

    #[test]
    fn candidate_dispositions_have_stable_kebab_case_representation() {
        let cases = [
            (CandidateDisposition::ReadyToCommit, "ready-to-commit"),
            (CandidateDisposition::NeedsRetest, "needs-retest"),
            (CandidateDisposition::NeedsRecapture, "needs-recapture"),
            (CandidateDisposition::Rejected, "rejected"),
            (CandidateDisposition::Canceled, "canceled"),
            (CandidateDisposition::TimedOut, "timed-out"),
        ];

        for (disposition, expected) in cases {
            assert_json_round_trip(&disposition, json!(expected));
        }
    }

    #[test]
    fn ready_candidate_report_round_trips_through_the_public_schema() {
        let report = ready_candidate_test_report();

        assert_json_round_trip(
            &report,
            json!({
                "live_camera": "pass",
                "ir_camera": "not-required",
                "face_detected": true,
                "exactly_one_face": true,
                "quality_pass": true,
                "passive_liveness_pass": true,
                "pose_coverage_pass": true,
                "recognition_match": true,
                "challenge": "not-required",
                "total_duration_ms": 1_250,
                "ready_to_commit": true,
                "disposition": "ready-to-commit",
            }),
        );
    }

    #[test]
    fn needs_recapture_candidate_report_round_trips_through_the_public_schema() {
        let report = CandidateTestReport {
            live_camera: CheckResult::Pass,
            ir_camera: CheckResult::Unavailable,
            face_detected: true,
            exactly_one_face: true,
            quality_pass: false,
            passive_liveness_pass: true,
            pose_coverage_pass: false,
            recognition_match: false,
            challenge: CheckResult::NotRequired,
            total_duration_ms: 1_600,
            ready_to_commit: false,
            disposition: CandidateDisposition::NeedsRecapture,
        };

        assert_json_round_trip(
            &report,
            json!({
                "live_camera": "pass",
                "ir_camera": "unavailable",
                "face_detected": true,
                "exactly_one_face": true,
                "quality_pass": false,
                "passive_liveness_pass": true,
                "pose_coverage_pass": false,
                "recognition_match": false,
                "challenge": "not-required",
                "total_duration_ms": 1_600,
                "ready_to_commit": false,
                "disposition": "needs-recapture",
            }),
        );
    }

    #[test]
    fn verified_saved_enrollment_report_round_trips_without_password_fallback() {
        let report = verified_saved_enrollment_test_report();

        assert_json_round_trip(
            &report,
            json!({
                "rgb_camera": "pass",
                "ir_camera": "not-required",
                "face_detected": true,
                "exactly_one_face": true,
                "quality_pass": true,
                "passive_liveness_pass": true,
                "face_recognized": true,
                "challenge": "not-required",
                "total_duration_ms": 980,
                "overall": "verified",
            }),
        );
        assert!(!report.overall.continues_password_path());
    }

    #[test]
    fn failed_saved_enrollment_report_round_trips_and_continues_password_path() {
        let report = SavedEnrollmentTestReport {
            rgb_camera: CheckResult::Pass,
            ir_camera: CheckResult::Unavailable,
            face_detected: true,
            exactly_one_face: true,
            quality_pass: true,
            passive_liveness_pass: false,
            face_recognized: false,
            challenge: CheckResult::Fail {
                reason: SafeReason::LivenessCheckFailed,
            },
            total_duration_ms: 1_475,
            overall: VerifyOutcome::Rejected,
        };

        assert_json_round_trip(
            &report,
            json!({
                "rgb_camera": "pass",
                "ir_camera": "unavailable",
                "face_detected": true,
                "exactly_one_face": true,
                "quality_pass": true,
                "passive_liveness_pass": false,
                "face_recognized": false,
                "challenge": {
                    "fail": { "reason": "liveness-check-failed" }
                },
                "total_duration_ms": 1_475,
                "overall": "rejected",
            }),
        );
        assert!(report.overall.continues_password_path());
    }

    #[test]
    fn candidate_and_saved_enrollment_reports_are_redacted() {
        let reports = (
            ready_candidate_test_report(),
            verified_saved_enrollment_test_report(),
        );
        let debug = format!("{reports:?}").to_lowercase();
        let serialized = serde_json::to_string(&reports)
            .expect("candidate and saved-enrollment reports serialize")
            .to_lowercase();

        for forbidden in [
            "landmark",
            "tensor",
            "confidence",
            "score",
            "threshold",
            "plaintext",
            "secret",
            "key",
            "embedding",
            "profile",
            "face_name",
        ] {
            assert!(
                !debug.contains(forbidden),
                "report debug output leaked forbidden word {forbidden}"
            );
            assert!(
                !serialized.contains(forbidden),
                "serialized report leaked forbidden word {forbidden}"
            );
        }
    }
}
