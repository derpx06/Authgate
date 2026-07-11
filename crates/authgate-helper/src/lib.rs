//! Privileged setup and recovery helper scaffold.
//!
//! The helper will expose only allowlisted package, systemd, PAM preview,
//! rollback, restore, repair, and diagnostic actions. It must never perform
//! biometric verification or accept arbitrary shell commands.

use authgate_protocol::HelperActionPreview;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PamService {
    Sudo,
    Gdm,
    Sddm,
    Polkit,
}

impl PamService {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Sudo => "sudo",
            Self::Gdm => "gdm",
            Self::Sddm => "sddm",
            Self::Polkit => "polkit",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum HelperAction {
    InstallRuntime,
    InstallModelPack,
    StartDaemon,
    RestartDaemon,
    PreviewPamChange { service: PamService },
    ApplyPamChange { service: PamService },
    DisableService { service: PamService },
    RestoreLatestBackup,
    RepairPasswordOnly,
    Doctor,
}

impl HelperAction {
    pub const ALL: [Self; 10] = [
        Self::InstallRuntime,
        Self::InstallModelPack,
        Self::StartDaemon,
        Self::RestartDaemon,
        Self::PreviewPamChange {
            service: PamService::Sudo,
        },
        Self::ApplyPamChange {
            service: PamService::Sudo,
        },
        Self::DisableService {
            service: PamService::Sudo,
        },
        Self::RestoreLatestBackup,
        Self::RepairPasswordOnly,
        Self::Doctor,
    ];

    pub fn preview(self) -> HelperActionPreview {
        match self {
            Self::InstallRuntime => preview(
                "install-runtime",
                "Install the vision runtime package",
                true,
                true,
                [],
            ),
            Self::InstallModelPack => preview(
                "install-model-pack",
                "Install an allowlisted signed model pack",
                true,
                true,
                [],
            ),
            Self::StartDaemon => preview(
                "start-daemon",
                "Start authgated through the service manager",
                true,
                true,
                [],
            ),
            Self::RestartDaemon => preview(
                "restart-daemon",
                "Restart authgated through the service manager",
                true,
                true,
                [],
            ),
            Self::PreviewPamChange { service } => preview(
                "preview-pam-change",
                "Generate a non-mutating PAM integration preview",
                true,
                false,
                [service.as_str()],
            ),
            Self::ApplyPamChange { service } => preview(
                "apply-pam-change",
                "Apply a previously previewed and backed-up PAM integration",
                true,
                true,
                [service.as_str()],
            ),
            Self::DisableService { service } => preview(
                "disable-service",
                "Disable an Authgate PAM integration for one service",
                true,
                true,
                [service.as_str()],
            ),
            Self::RestoreLatestBackup => preview(
                "restore-latest-backup",
                "Restore the latest PAM backup",
                true,
                true,
                [],
            ),
            Self::RepairPasswordOnly => preview(
                "repair-password-only",
                "Return PAM configuration to password-only Authgate state",
                true,
                true,
                [],
            ),
            Self::Doctor => preview(
                "doctor",
                "Inspect system readiness without mutating configuration",
                false,
                false,
                [],
            ),
        }
    }
}

fn preview<const N: usize>(
    action: &str,
    summary: &str,
    requires_admin: bool,
    mutates_system: bool,
    affected_services: [&str; N],
) -> HelperActionPreview {
    HelperActionPreview {
        action: action.to_string(),
        summary: summary.to_string(),
        requires_admin,
        mutates_system,
        affected_services: affected_services.into_iter().map(str::to_string).collect(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn scaffold_helper_crate_is_available() {
        assert_eq!("authgate-helper", env!("CARGO_PKG_NAME"));
    }

    #[test]
    fn helper_actions_are_allowlisted() {
        let actions = HelperAction::ALL;

        assert!(actions.contains(&HelperAction::InstallRuntime));
        assert!(actions.contains(&HelperAction::InstallModelPack));
        assert!(actions.contains(&HelperAction::RepairPasswordOnly));
        assert_eq!(actions.len(), 10);
    }

    #[test]
    fn pam_mutation_actions_return_admin_preview() {
        let preview = HelperAction::PreviewPamChange {
            service: PamService::Sudo,
        }
        .preview();

        assert!(preview.requires_admin);
        assert!(!preview.mutates_system);
        assert_eq!(preview.affected_services, vec!["sudo"]);
    }

    #[test]
    fn action_names_do_not_expose_generic_execution_surface() {
        for action in HelperAction::ALL {
            let name = action.preview().action.to_lowercase();
            for forbidden in ["shell", "command", "exec", "url", "path"] {
                assert!(
                    !name.contains(forbidden),
                    "{name} must not expose generic {forbidden} behavior"
                );
            }
        }
    }
}
