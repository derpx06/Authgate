# Foundation Contract

Status: verified
PRD: FACEUNLOCK-001 sections: privilege separation, public interfaces, daemon
transaction testing seam, PAM fallback, package inertness
Plan: Phase 0 foundation and Phase 1 protocol preparation

## Delivered behavior

- Added redacted protocol DTOs for system health, verification requests and
  outcomes, security modes, helper previews, and repair status.
- Added scaffold crates for the planned camera, vision, vault, and shared test
  support boundaries.
- Added a fake `authgated` health provider that reports a safe fresh install:
  daemon present, runtime/model/camera/enrollment incomplete, and all PAM
  services disabled.
- Added fake-backed `authgatectl status` and `authgatectl doctor` output.
- Added an allowlisted helper action registry with dry-run previews only.

## Interfaces and persistent data

- `authgate-protocol` now owns the first shared public status and verification
  vocabulary.
- `authgate-helper` exposes representable helper actions but performs no
  privileged mutation.
- `authgatectl` renders local fake status only; it does not contact a daemon or
  modify the system.
- No persistent data format, IPC service, PAM profile, camera access, model
  runtime, template vault, or GNOME integration was introduced in this slice.

## Security and recovery behavior

- Every `VerifyOutcome` except `Verified` is defined to continue the password
  path.
- Status and doctor surfaces are tested for redaction of frame, embedding, key,
  plaintext, raw-score, and secret terminology.
- Helper action names are tested to avoid a generic shell, command execution,
  arbitrary path, or arbitrary URL surface.
- Package/PAM behavior remains inert: no PAM service is enabled and no system
  configuration is changed.

## Verification evidence

- Command: `cargo fmt --all --check`
- Result: passed

- Command: `cargo test -p authgate-protocol -p authgate-camera -p authgate-vision -p authgate-vault -p authgate-test-support -p authgated -p authgate-helper -p authgatectl -p pam-authgate`
- Result: passed; 17 unit tests passed, doctests had 0 tests

- Command: `cargo check -p authgate`
- Result: passed

## Documentation updates made

- Added `docs/adr/ADR-001-local-ipc-and-caller-authorization.md` selecting
  system D-Bus as the v1 local IPC direction before real IPC implementation.
- Updated `AGENTS.md` verified commands to include the new scaffold crates.

## Known limitations / next gate

- This slice is not biometric authentication. It has no real daemon IPC,
  camera, ONNX/model-pack runtime, encrypted vault, PAM integration, GNOME
  extension, Polkit policy, package metadata, or rollback implementation.
- The next gate is the daemon transaction kernel with fake seat, peer, clock,
  camera, vision, vault, and challenge adapters.
