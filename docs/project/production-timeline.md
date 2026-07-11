# Face Unlock Production Timeline

Status: planning
PRD: `FACEUNLOCK-001`
Related plans:
- `docs/superpowers/plans/2026-06-26-faceunlock-v1-roadmap.md`
- `docs/superpowers/plans/2026-06-28-faceunlock-service-and-packaging-orchestration.md`

## Purpose

This document is the human-readable delivery timeline for turning Face Unlock from the current GTK starter shell into a production Linux biometric authentication product.

The timeline is deliberately conservative. Face Unlock touches PAM, systemd, Polkit, camera devices, biometric templates, ONNX models, and account authentication. The project must prove recovery, rollback, password fallback, and security boundaries before it can claim production support.

## Product Shape

Face Unlock is delivered as several cooperating components, not one large app:

```text
Authgate
  GTK/libadwaita setup, diagnostics, and control app.
  Unprivileged.

authgated
  Privileged system daemon.
  Owns camera, ONNX Runtime, liveness, embeddings, template vault, TPM/key handling, health, and verification transactions.

authgate-helper
  Polkit-authorized privileged setup and repair helper.
  Owns native package actions, systemd actions, PAM previews, backups, rollback, and repair.

pam_authgate.so
  Small PAM module.
  Talks to authgated for one bounded verification result.

authgatectl
  CLI status, diagnostics, disable, restore-backup, and repair tool.
```

Authgate should feel like the main product to users, but internally it is a control panel. It must not directly open cameras, run ONNX inference, edit PAM, read templates, decrypt embeddings, or handle TPM keys.

## Package Shape

Production packages should be split so heavy runtime assets and security-sensitive components are explicit:

```text
authgate
  GTK app, desktop file, app metadata, icons, translations.

authgate-core
  authgated, authgate-helper, authgatectl, pam_authgate.so,
  systemd unit, Polkit policy, default configs, repair tooling.

authgate-runtime
  ONNX Runtime, camera/preprocessing runtime libraries, shared runtime support.

authgate-model-pack-basic
  Signed detector, recognizer/embedding, liveness models, manifest, hashes, compatibility metadata.

authgate-hardware-ir
  Optional later package for IR/depth support.
```

Package install must be inert:

- It may install files, units, policies, binaries, models, and configs.
- It must not enable face authentication for any PAM service.
- It must not enroll a user.
- It must not select a camera.
- It must not remove or weaken password authentication.

## Timeline Overview

| Stage | Name | Main outcome | Production risk reduced |
|---|---|---|---|
| 0 | Foundation | Repo, crates, package boundaries, ADR queue | Prevents ad hoc architecture |
| 1 | Protocol and fake health | Stable status/verification types | Lets app/CLI build against real contracts |
| 2 | Authgate dashboard | App shows safe setup state | Makes UI useful without unsafe privileges |
| 3 | Helper skeleton | Allowlisted privileged actions | Prevents root shell/helper sprawl |
| 4 | CLI recovery | Terminal recovery surface | Ensures GUI is not required for repair |
| 5 | Daemon transaction kernel | Fake-backed verification state machine | Proves failure-to-password behavior |
| 6 | Vault and enrollment domain | Encrypted template lifecycle | Protects biometric material |
| 7 | Camera manager | Persistent camera identity and scoped preview | Prevents auto-switch/background camera use |
| 8 | Vision/runtime/model packs | Signed ONNX runtime path | Prevents arbitrary models/runtime drift |
| 9 | Enrollment and local test | User can enroll/test without PAM | Proves biometric path before login risk |
| 10 | sudo integration | First PAM service with rollback | Proves contained PAM integration |
| 11 | Login/lock certification | GDM/SDDM support with VM evidence | Expands only after recovery is proven |
| 12 | Native packaging | deb/rpm/pacman packages | Removes scripts/pip/cargo from user installs |
| 13 | Release assurance | Benchmarks, audits, docs, SBOM | Makes claims publishable |

## Stage 0: Foundation

Goal: create the project structure and decision process before implementing biometric behavior.

Create or stabilize:

```text
Authgate/
crates/authgate-protocol/
crates/authgated/
crates/authgate-helper/
crates/authgatectl/
crates/pam-authgate/
crates/authgate-camera/
crates/authgate-vision/
crates/authgate-vault/
packaging/
docs/adr/
docs/implementation/
```

Required ADR queue:

- IPC and caller authorization.
- Polkit helper action model.
- PAM integration and rollback strategy.
- Model-pack trust/signature format.
- ONNX Runtime packaging strategy.
- Template vault cryptography.
- Native packaging strategy.
- Test VM strategy.

Exit criteria:

- Workspace and package boundaries are clear.
- No implementation requires root to test basic contract code.
- No ONNX, camera, PAM, TPM, or crypto crate is chosen without ADR evidence.

## Stage 1: Protocol And Fake Health

Goal: define the public contract that GUI, CLI, PAM, and daemon share.

Core protocol types:

```text
SystemStatus
DaemonStatus
RuntimeStatus
ModelPackStatus
CameraStatus
EnrollmentStatus
PamServiceStatus
VerifyRequest
VerifyOutcome
SecurityMode
```

Fake status should represent a fresh install:

```text
daemon: present/running or missing
runtime: missing
model pack: missing
camera: not configured
enrollment: missing
PAM services: disabled
```

Exit criteria:

- Non-success verification outcomes cannot be interpreted as PAM success.
- Status output contains no images, embeddings, keys, templates, raw match scores, or liveness scores.
- `cargo test -p authgate-protocol` passes.

## Stage 2: Authgate Setup Dashboard

Goal: make the app a safe control panel before wiring real privileged behavior.

Authgate should show:

```text
Daemon
Runtime
Model pack
Camera
Enrollment
Security mode
PAM services
Repair readiness
```

Buttons may initially be disabled or fake-backed:

```text
Install runtime
Install model pack
Start daemon
Select camera
Enroll
Test face unlock
Enable sudo
Repair
```

Exit criteria:

- Authgate compiles and runs as an unprivileged app.
- It does not access `/dev/video*`.
- It does not call package managers directly.
- It does not edit PAM.
- It does not claim real authentication is active.

## Stage 3: Polkit Helper Skeleton

Goal: define privileged setup as an allowlisted API.

Initial helper actions:

```text
install_runtime
install_model_pack
start_daemon
restart_daemon
preview_pam_change
apply_pam_change
disable_service
restore_backup
repair_password_only
doctor
```

Forbidden helper inputs:

```text
arbitrary shell command
arbitrary URL
arbitrary file path
unsigned bundle
unknown package name
unknown PAM service
```

Exit criteria:

- Tests prove forbidden operations are not representable.
- Dry-run preview exists before mutation.
- No real PAM writes happen yet.

## Stage 4: CLI Recovery

Goal: make recovery possible without GUI.

Commands:

```bash
authgatectl status
authgatectl doctor
authgatectl disable --service sudo
authgatectl repair
authgatectl restore-backup --latest
```

Exit criteria:

- CLI can print redacted status.
- CLI exposes recovery commands even if they are fake-backed.
- CLI command parsing is tested.

## Stage 5: Daemon Transaction Kernel

Goal: prove the authentication state machine with fake adapters.

Transaction flow:

```text
PAM request
-> active-seat check
-> whole-request timeout starts
-> selected camera acquisition
-> exactly-one-face detection
-> quality gate
-> passive liveness
-> embedding verification
-> optional challenge
-> terminal outcome
```

Terminal outcomes:

```text
verified
rejected
unavailable
timed-out
canceled
not-enrolled
busy
```

Exit criteria:

- Remote/inactive-seat requests fail before camera acquisition.
- Timeout begins before camera open.
- Every failure returns non-success.
- Concurrent requests are serialized or explicitly rejected.
- No public result exposes sensitive scores or embeddings.

## Stage 6: Vault And Enrollment Domain

Goal: safely manage biometric templates.

Build:

```text
versioned template record
encrypted record format
atomic replacement
logical deletion
model-version compatibility
TPM key provider
root-only fallback key provider
```

Rules:

- No raw images by default.
- Plaintext embeddings never leave the vault boundary.
- Failed re-enrollment preserves the previous template.
- Fallback key mode warns about missing TPM/FDE protection.

Exit criteria:

- Crypto ADR accepted.
- Tamper detection tested.
- Atomic replacement tested.
- Deletion removes record, metadata, and caches.

## Stage 7: Camera Manager

Goal: handle cameras safely and predictably.

Build:

```text
V4L2 discovery
persistent identity resolution
/dev/v4l/by-id preference
hardware metadata validation
exclusive camera lease
camera health checks
scoped preview lifecycle
```

Rules:

- Never use `/dev/videoN` as the saved identity.
- Never auto-switch to another camera.
- Never background-monitor.
- Open camera only during enrollment, test, diagnostics, or verification.

Exit criteria:

- Device enumeration changes do not alter selected identity.
- Preview sessions close after use.
- Missing selected camera returns unavailable and preserves password fallback.

## Stage 8: Vision Runtime And Model Packs

Goal: introduce ONNX and models through signed, testable packages.

Model pack contents:

```text
detector model
embedding model
liveness model
manifest
hashes
signature
runtime compatibility metadata
license/provenance metadata
threshold metadata
```

Rejected cases:

```text
unsigned pack
bad signature
wrong runtime version
bad hash
incompatible preprocessing contract
unknown license/provenance
unsupported model/template version
```

Exit criteria:

- Model-pack ADR accepted.
- ONNX Runtime packaging ADR accepted.
- Invalid packs are rejected before runtime use.
- Benchmarks start tracking p50/p95 latency and memory.

## Stage 9: Enrollment And Local Test

Goal: allow a user to enroll and test without enabling PAM.

Flow:

```text
prove current Linux identity
select camera
daemon-managed preview
guided 5-15 second capture
quality/liveness/sample sufficiency checks
candidate template
validate candidate
atomic vault write
test verification
```

Exit criteria:

- Enrollment requires current account authorization.
- Exactly one face is required.
- Weak capture is rejected.
- Replacement enrollment preserves old template on failure.
- Authgate never receives keys, templates, or raw frames.

## Stage 10: sudo PAM Integration

Goal: certify the first PAM service on the safest recovery surface.

Start with `sudo`, not login.

Integration flow:

```text
helper detects distro
helper detects PAM management mechanism
helper checks daemon/model/camera/enrollment/self-test
helper previews generated change and backup path
admin confirms through Polkit
helper creates backup
helper validates syntax/non-destructive behavior
helper applies change
failure rolls back
```

Required tests:

```text
password-only baseline
biometric success
daemon unavailable
no template
timeout
camera unavailable
liveness failure
challenge failure
disable
restore-backup
repair
```

Exit criteria:

- `sudo` remains password-capable in every failure case.
- `pam_unix` is never removed.
- `authgatectl repair` restores password-only state.

## Stage 11: Login And Lock Certification

Goal: expand only after sudo is proven.

Targets:

```text
GNOME/GDM login
GNOME lock screen
KDE/SDDM login
KDE lock screen
LightDM only where tested
```

Exit criteria:

- Disposable VM evidence exists per claimed distro/display-manager pair.
- Manual hardware-in-the-loop evidence exists where camera/display behavior requires it.
- Recovery works from a terminal without GUI.

## Stage 12: Native Packaging

Goal: deliver without random scripts, pip, or user-side Rust builds.

Distro artifacts:

```text
Debian/Ubuntu: .deb packages and apt repository
Fedora/RHEL: .rpm packages and dnf repository
Arch/Manjaro: pacman packages, repository, or early AUR package
```

User install should look like:

```bash
sudo apt install authgate authgate-core authgate-runtime authgate-model-pack-basic
sudo dnf install authgate authgate-core authgate-runtime authgate-model-pack-basic
sudo pacman -S authgate authgate-core authgate-runtime authgate-model-pack-basic
```

Exit criteria:

- Users do not need Rust, Cargo, Python, pip, or source builds.
- Packages are signed.
- Install/uninstall/update paths are documented.
- Post-install state remains inert until the user opts in through Authgate or CLI.

## Stage 13: Release Assurance

Goal: make the release supportable and honest.

Required release evidence:

```text
SBOM
license audit
dependency audit
package signature process
security review
log redaction review
IPC fuzzing
template metadata fuzzing
malformed model-pack tests
PAM rollback tests
hardware benchmark matrix
privacy notice
recovery guide
vulnerability disclosure process
```

Performance targets:

```text
p95 verification below 1.5 seconds after camera warm-up on supported mid-range x86_64
resident memory below 350 MB on baseline system
published false-accept/false-reject and liveness limitations per model pack
```

Exit criteria:

- Claims match evidence.
- RGB limitations are clearly documented.
- No universal camera/display-manager/security claim is made without tests.

## Recommended Immediate Work

Start with these five tasks:

1. Finish the root workspace and crate scaffold.
2. Implement `authgate-protocol` status and verification outcome types.
3. Implement fake `authgated` health output.
4. Make Authgate show a fake setup/status dashboard.
5. Write IPC and helper ADRs before real daemon/helper communication.

This gives a useful app experience early while keeping risky system behavior behind tested service boundaries.

## Completion Definition

The project is production-ready only when all of these are true:

- Native packages exist for each claimed distro family.
- Package install is inert and reversible.
- Authgate and `authgatectl doctor` agree on redacted health state.
- Enrollment works without exposing templates, keys, or raw frames to the app.
- `sudo` integration passes rollback and password-fallback tests.
- Login/lock integration is certified only for tested display-manager/distro pairs.
- Model packs are signed and benchmarked.
- Recovery works without the GUI.
- Security docs, ADRs, implementation records, and user docs match shipped behavior.

