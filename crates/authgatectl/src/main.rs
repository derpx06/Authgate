use authgate_protocol::dbus::{AuthgateProxyBlocking, PROTOCOL_VERSION};
use authgate_protocol::{CameraState, EnrollmentState, Readiness, SystemStatus};
use thiserror::Error;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Error)]
enum CliError {
    #[error("authgated is unavailable; password authentication remains available")]
    DaemonUnavailable,
    #[error("authgated uses an incompatible protocol; update Authgate components together")]
    IncompatibleProtocol,
}

trait StatusSource {
    fn protocol_version(&self) -> Result<u32, CliError>;
    fn status(&self) -> Result<SystemStatus, CliError>;
}

struct DbusStatusSource {
    connection: zbus::blocking::Connection,
}

impl DbusStatusSource {
    fn connect() -> Result<Self, CliError> {
        zbus::blocking::Connection::system()
            .map(|connection| Self { connection })
            .map_err(|_| CliError::DaemonUnavailable)
    }

    fn proxy(&self) -> Result<AuthgateProxyBlocking<'_>, CliError> {
        AuthgateProxyBlocking::new(&self.connection).map_err(|_| CliError::DaemonUnavailable)
    }
}

impl StatusSource for DbusStatusSource {
    fn protocol_version(&self) -> Result<u32, CliError> {
        self.proxy()?
            .get_protocol_version()
            .map_err(|_| CliError::DaemonUnavailable)
    }

    fn status(&self) -> Result<SystemStatus, CliError> {
        self.proxy()?
            .get_status()
            .map_err(|_| CliError::DaemonUnavailable)
    }
}

fn main() {
    let command = std::env::args()
        .nth(1)
        .unwrap_or_else(|| "status".to_string());
    match command.as_str() {
        "doctor" | "status" => {
            match DbusStatusSource::connect().and_then(|source| execute(&command, &source)) {
                Ok(output) => print!("{output}"),
                Err(error) => {
                    eprintln!("{error}");
                    std::process::exit(1);
                }
            }
        }
        _ => {
            eprintln!("usage: authgatectl [status|doctor]");
            std::process::exit(2);
        }
    }
}

fn execute(command: &str, source: &impl StatusSource) -> Result<String, CliError> {
    if source.protocol_version()? != PROTOCOL_VERSION {
        return Err(CliError::IncompatibleProtocol);
    }

    let status = source.status()?;
    Ok(match command {
        "doctor" => render_doctor(&status),
        "status" => render_status(&status),
        _ => unreachable!("main validates command names"),
    })
}

fn render_status(status: &SystemStatus) -> String {
    let mut lines = vec![
        format!("daemon: {}", readiness(status.daemon.state)),
        format!("runtime: {}", readiness(status.runtime.state)),
        format!("model-pack: {}", readiness(status.model_pack.state)),
        format!("camera: {}", camera_state(status.camera.state)),
        format!("enrollment: {}", enrollment_state(status.enrollment.state)),
    ];

    lines.extend(status.pam_services.iter().map(|service| {
        format!(
            "pam:{}: {}",
            service.service,
            if service.enabled {
                "enabled"
            } else {
                "disabled"
            }
        )
    }));
    lines.join("\n") + "\n"
}

fn render_doctor(status: &SystemStatus) -> String {
    let mut output = String::from("Authgate doctor\n");
    output.push_str(&render_status(status));
    output.push_str("result: setup incomplete; password authentication remains available\n");
    output
}

#[cfg(test)]
fn fake_status() -> SystemStatus {
    let mut status = SystemStatus::fresh_install();
    status.daemon.state = Readiness::Ready;
    status
}

fn readiness(state: Readiness) -> &'static str {
    match state {
        Readiness::Ready => "ready",
        Readiness::Missing => "missing",
        Readiness::Degraded => "degraded",
        Readiness::Unavailable => "unavailable",
        Readiness::Disabled => "disabled",
    }
}

fn camera_state(state: CameraState) -> &'static str {
    match state {
        CameraState::Unconfigured => "unconfigured",
        CameraState::Selected => "selected",
        CameraState::Missing => "missing",
        CameraState::Unavailable => "unavailable",
    }
}

fn enrollment_state(state: EnrollmentState) -> &'static str {
    match state {
        EnrollmentState::Missing => "missing",
        EnrollmentState::Present => "present",
        EnrollmentState::Invalid => "invalid",
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[derive(Debug, Clone)]
    struct FakeStatusSource {
        version: Result<u32, CliError>,
        status: Result<SystemStatus, CliError>,
    }

    impl StatusSource for FakeStatusSource {
        fn protocol_version(&self) -> Result<u32, CliError> {
            self.version.clone()
        }

        fn status(&self) -> Result<SystemStatus, CliError> {
            self.status.clone()
        }
    }

    fn ready_fake() -> FakeStatusSource {
        FakeStatusSource {
            version: Ok(authgate_protocol::dbus::PROTOCOL_VERSION),
            status: Ok(fake_status()),
        }
    }

    #[test]
    fn status_command_reports_daemon_status() {
        let output = execute("status", &ready_fake()).unwrap();

        assert!(output.contains("daemon: ready"));
        assert!(output.contains("runtime: missing"));
        assert!(output.contains("model-pack: missing"));
        assert!(output.contains("camera: unconfigured"));
        assert!(output.contains("pam:sudo: disabled"));
    }

    #[test]
    fn doctor_output_is_redacted() {
        let output = execute("doctor", &ready_fake()).unwrap();
        let lower = output.to_lowercase();

        for forbidden in [
            "frame",
            "embedding",
            "secret",
            "raw_score",
            "plaintext",
            "key",
        ] {
            assert!(!lower.contains(forbidden));
        }
    }

    #[test]
    fn incompatible_protocol_is_refused_without_fetching_status() {
        let source = FakeStatusSource {
            version: Ok(authgate_protocol::dbus::PROTOCOL_VERSION + 1),
            status: Err(CliError::DaemonUnavailable),
        };

        assert_eq!(
            execute("status", &source).unwrap_err(),
            CliError::IncompatibleProtocol
        );
    }

    #[test]
    fn daemon_failure_maps_to_generic_password_safe_message() {
        let source = FakeStatusSource {
            version: Err(CliError::DaemonUnavailable),
            status: Err(CliError::DaemonUnavailable),
        };

        let message = execute("doctor", &source).unwrap_err().to_string();

        assert_eq!(
            message,
            "authgated is unavailable; password authentication remains available"
        );
        for forbidden in ["dbus", "socket", "address", "peer", "stack"] {
            assert!(!message.to_lowercase().contains(forbidden));
        }
    }
}
