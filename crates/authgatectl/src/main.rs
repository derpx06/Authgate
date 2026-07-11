use authgate_protocol::{CameraState, EnrollmentState, Readiness, SystemStatus};

fn main() {
    let command = std::env::args()
        .nth(1)
        .unwrap_or_else(|| "status".to_string());
    match command.as_str() {
        "doctor" => print!("{}", render_doctor()),
        "status" => print!("{}", render_status()),
        _ => {
            eprintln!("usage: authgatectl [status|doctor]");
            std::process::exit(2);
        }
    }
}

fn render_status() -> String {
    let status = fake_status();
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

fn render_doctor() -> String {
    let mut output = String::from("Authgate doctor\n");
    output.push_str(&render_status());
    output.push_str("result: setup incomplete; password authentication remains available\n");
    output
}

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

    #[test]
    fn status_output_reports_inert_fresh_install() {
        let output = render_status();

        assert!(output.contains("daemon: ready"));
        assert!(output.contains("runtime: missing"));
        assert!(output.contains("model-pack: missing"));
        assert!(output.contains("camera: unconfigured"));
        assert!(output.contains("pam:sudo: disabled"));
    }

    #[test]
    fn doctor_output_is_redacted() {
        let output = render_doctor();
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
}
