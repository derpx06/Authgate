//! Shared redacted protocol types for Face Unlock components.
//!
//! This crate is the public language between Authgate, `authgated`,
//! `authgate-helper`, `pam_authgate.so`, and `authgatectl`.
//! It must not expose frames, embeddings, keys, plaintext templates, or raw
//! biometric scores.

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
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

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct DaemonStatus {
    pub state: Readiness,
    pub version: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct RuntimeStatus {
    pub state: Readiness,
    pub detail: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ModelPackStatus {
    pub state: Readiness,
    pub active_pack: Option<String>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum CameraState {
    Unconfigured,
    Selected,
    Missing,
    Unavailable,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct CameraStatus {
    pub state: CameraState,
    pub selected_label: Option<String>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum EnrollmentState {
    Missing,
    Present,
    Invalid,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct EnrollmentStatus {
    pub state: EnrollmentState,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct PamServiceStatus {
    pub service: String,
    pub enabled: bool,
    pub state: Readiness,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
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
mod tests {
    use super::*;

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
}
