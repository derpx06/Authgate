# Face Unlock Service Build Plan

Status: planning
PRD: `FACEUNLOCK-001`
Related:
- `docs/architecture/faceunlock-v1.md`
- `docs/security/threat-model-v1.md`
- `docs/project/production-timeline.md`

## Purpose

This document explains how to build the Face Unlock services properly: what each service owns, how it starts, how it talks to other components, what must be tested before it is trusted, and what must never cross its boundary.

The core design rule is simple:

```text
Authgate orchestrates.
authgated verifies.
authgate-helper mutates the system.
pam_authgate.so bridges PAM to the daemon.
authgatectl recovers and diagnoses.
```

No single component should become a hidden "does everything" application.

## Service Inventory

| Component | Runs as | Main responsibility | Must not do |
|---|---|---|---|
| Authgate | normal desktop user | setup UI, diagnostics, enrollment UI, service enablement preview | camera ownership, ONNX inference, PAM writes, key/template access |
| `authgated` | system daemon | camera, vision, vault, TPM/key provider, verification, health | package installs, PAM edits, arbitrary admin actions |
| `authgate-helper` | privileged Polkit helper | allowlisted setup, package/model actions, systemd actions, PAM backup/rollback/repair | biometric verification, camera frames, templates, arbitrary shell |
| `pam_authgate.so` | PAM stack process | one bounded verification request | ML, camera, templates, PAM file modification |
| `authgatectl` | user/root CLI | status, doctor, disable, restore-backup, repair | direct PAM surgery outside helper policy |

## Planned Repository Layout

```text
Authgate/
  GTK/libadwaita setup app.

crates/authgate-protocol/
  Shared request, response, status, and error types.

crates/authgated/
  Daemon binary and daemon orchestration.

crates/authgate-camera/
  V4L2 discovery, persistent identity, leases, scoped previews.

crates/authgate-vision/
  Model-pack validation, preprocessing contract, ONNX observations.

crates/authgate-vault/
  Encrypted template records and key-provider boundary.

crates/authgate-helper/
  Polkit-authorized action registry and setup/repair orchestration.

crates/pam-authgate/
  PAM module ABI boundary.

crates/authgatectl/
  CLI status and recovery tool.

packaging/
  Debian, Fedora, Arch, runtime, model-pack packaging metadata.
```

## Common Protocol

The `authgate-protocol` crate should be created before real daemon, CLI, or app integration. It is the public language of the system.

Core types:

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
HelperActionPreview
RepairStatus
```

Rules:

- Protocol types are redacted by construction.
- No protocol type can contain raw frames, embeddings, keys, plaintext templates, raw confidence scores, or raw liveness scores.
- Every verification outcome except `Verified` means "continue normal password path."
- Status types can say "ready", "missing", "degraded", or "unavailable"; they must not leak near-match information.

Build order:

1. Define protocol types.
2. Test non-success outcomes.
3. Test redaction boundaries.
4. Use protocol types in fake daemon/helper/CLI/app.
5. Only then implement real IPC.

## Authgate App Plan

Authgate is the user's control panel. It should make setup feel integrated while staying unprivileged.

### Responsibilities

Authgate owns:

```text
first-run setup flow
read-only status dashboard
model/runtime guidance
camera selection UI
enrollment UI
verification test UI
security-mode copy
PAM service enablement preview UI
diagnostics and repair entry points
```

Authgate talks to:

```text
authgated
  Status
  Enroll
  Delete
  test verification
  scoped preview session

authgate-helper
  package/runtime/model install request
  daemon start/restart request
  PAM preview/apply/disable/repair request
```

### Forbidden Behavior

Authgate must never:

```text
open /dev/video*
load ONNX Runtime
load model files
read template files
receive plaintext embeddings
receive vault keys
edit /etc/pam.d/*
run apt/dnf/pacman directly
run arbitrary shell commands
run as root for normal setup
```

### Initial UI Milestones

1. Static starter window.
2. Fake setup dashboard.
3. Real daemon status.
4. Real helper dry-run previews.
5. Daemon-managed camera preview.
6. Enrollment flow.
7. PAM service preview and opt-in.
8. Repair/restore UI.

### App Tests

Authgate tests should prove:

- UI can render missing/ready/degraded states.
- There is no direct camera access code.
- There is no direct PAM write code.
- It can handle daemon/helper unavailable states.
- It can show recovery instructions without requiring authentication success.

## `authgated` Plan

`authgated` is the biometric authority. It should be a systemd-managed daemon with a narrow local API.

### Responsibilities

`authgated` owns:

```text
authenticated local IPC endpoint
active-seat policy checks
camera leases
daemon-managed previews
vision pipeline orchestration
template vault access
TPM/fallback key-provider access
verification transaction state machine
enrollment transaction state machine
redacted health status
structured redacted logs
```

### Internal Modules

```text
daemon/main
  process startup, config loading, systemd integration, IPC server startup

authz
  caller identity, local active seat, requested account/service checks

transaction
  Verify state machine, cancellation, timeout, terminal outcomes

enrollment
  enrollment state machine and candidate record validation

health
  redacted system readiness and self-test state

camera adapter
  selected camera lookup, lease acquisition, preview lifecycle

vision adapter
  detection, quality, liveness, embedding observations

vault adapter
  template open/read/write/delete through vault boundary
```

### Verification Transaction

```text
request received
-> bind caller identity and requested local user
-> reject nonlocal/inactive-seat/remote/background request
-> create whole-request timeout
-> acquire selected camera lease
-> collect frames within budget
-> require exactly one face
-> pass quality gate
-> pass passive liveness
-> compare multi-frame embeddings
-> evaluate security mode and risk
-> run active challenge if required
-> return terminal outcome
-> release camera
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

Only `verified` can satisfy PAM. Everything else returns control to password.

### Daemon Tests

Required before real PAM:

- Remote/inactive-seat request rejects before camera acquisition.
- Timeout starts before camera acquisition.
- Missing camera returns unavailable.
- Mismatched camera never auto-switches.
- Camera busy behavior is explicit.
- Zero faces, multiple faces, poor quality, liveness fail, match fail, challenge fail, model error, and cancellation never verify.
- Public results contain no raw scores, embeddings, or sensitive traces.

## Camera Service Boundary

Camera behavior should live behind `authgate-camera`, used only by `authgated`.

### Responsibilities

```text
V4L2/UVC discovery
persistent camera identity resolution
/dev/v4l/by-id preference
metadata validation
exclusive lease
health checks
scoped preview sessions
capture session cleanup
```

### Rules

- Never save `/dev/videoN` as identity.
- Never silently switch to another camera.
- Never keep a background camera stream.
- Missing, changed, unhealthy, or busy camera returns unavailable.
- Preview is allowed only for enrollment, test, and diagnostics.

### Tests

- Device enumeration change does not alter selected identity.
- Replacement device is not silently accepted as enrolled camera.
- Preview closes at operation end.
- Failed health check does not retry indefinitely.

## Vision Service Boundary

Vision behavior should live behind `authgate-vision`, used only by `authgated`.

### Responsibilities

```text
model-pack manifest parsing
signature/hash validation
runtime compatibility checks
preprocessing contract checks
face detection observation
quality observation
alignment
passive liveness observation
embedding extraction observation
model/template version compatibility
```

### Rules

- Model names are not fixed until benchmark and license evidence exists.
- Invalid model packs are rejected before inference.
- Vision returns observations; it does not decide PAM authorization.
- Vision does not decrypt templates.

### Tests

- Unsigned/corrupt/incompatible model packs are rejected.
- Fixture inference path is deterministic.
- Model/template version mismatch returns unavailable, not success.
- No raw frame or embedding appears in logs.

## Vault Service Boundary

Vault behavior should live behind `authgate-vault`, used only by `authgated`.

### Responsibilities

```text
template record schema
authenticated encryption
metadata validation
TPM-wrapped/sealed master key provider
root-only fallback key provider
atomic replacement
logical deletion
template migration
```

### Rules

- The vault is the only component that handles plaintext embeddings.
- No raw images are stored by default.
- Re-enrollment validates a candidate before replacing the prior record.
- Failed replacement preserves the known-good template.
- Root-only fallback must trigger a clear weaker-protection warning.

### Tests

- Tampered ciphertext fails authentication.
- Tampered metadata fails safely.
- Fallback key permissions are checked.
- Delete removes record, metadata, and caches.
- No public serialization includes embeddings or keys.

## `authgate-helper` Plan

The helper is the only privileged setup and repair actor. It should be narrow, boring, and auditable.

### Responsibilities

```text
native package/runtime/model install actions
signed offline bundle install actions
systemd enable/disable/start/restart actions
PAM profile analysis
PAM preview generation
backup creation
syntax/non-destructive validation
PAM apply
rollback
disable
restore-backup
repair
doctor support
```

### Action Registry

Represent actions as an enum, not strings:

```text
InstallRuntime
InstallModelPack { pack_id }
StartDaemon
RestartDaemon
PreviewPamService { service }
ApplyPamService { service, preview_id }
DisablePamService { service }
RestoreBackup { backup_id }
RepairPasswordOnly
Doctor
```

Forbidden:

```text
RunShell(String)
InstallFromUrl(String)
WriteFile(PathBuf)
EditPamFile(PathBuf)
InstallUnsignedBundle(PathBuf)
```

### Polkit Model

Every mutation requires Polkit authorization. Read-only previews may be available to standard local users if they do not reveal sensitive data.

Mutation examples:

```text
install runtime
install model pack
start/restart daemon
apply PAM change
disable PAM service
restore backup
repair password-only state
```

### PAM Transaction

```text
detect distro and PAM management mechanism
inspect current config
refuse unknown layout
confirm daemon/model/camera/enrollment/self-test readiness
generate preview
show files, diff/snippet, affected services, backup path
authorize through Polkit
create backup
stage change
validate syntax/non-destructive behavior
apply change
on any failure restore backup
report final state
```

### Helper Tests

- Unauthorized caller cannot mutate anything.
- Unknown PAM layout is refused.
- Unknown service is refused.
- Failure at every stage restores prior state.
- `repair` returns to password-only behavior.
- Helper API cannot express arbitrary shell or file writes.

## `pam_authgate.so` Plan

The PAM module should be intentionally small.

### Responsibilities

```text
read PAM user/service context
construct one Verify request
call authgated with deadline
map Verified to configured PAM success behavior
map every non-success to ordinary password continuation
return promptly on daemon absence
```

### Forbidden Behavior

```text
camera access
ONNX/model loading
template access
vault access
PAM file modification
retry loops
threshold decisions
active challenge logic
```

### Tests

- Daemon unavailable returns password fallback path.
- Timeout returns password fallback path.
- Rejected/unavailable/canceled/not-enrolled/busy return password fallback path.
- PAM module never removes password authentication.

## `authgatectl` Plan

The CLI is the recovery and support surface.

### Commands

```bash
authgatectl status
authgatectl doctor
authgatectl disable --service sudo
authgatectl repair
authgatectl restore-backup --latest
authgatectl restore-backup --id <backup-id>
```

### Responsibilities

```text
display daemon/helper/package health
show redacted diagnostics
invoke helper repair/disable/restore
work when GUI is unavailable
provide recovery instructions
```

### Tests

- Command parsing is deterministic.
- Status output is redacted.
- Repair command calls helper action, not direct PAM edits.
- CLI handles daemon/helper unavailable states.

## IPC Plan

The IPC choice must be made by ADR before production implementation. The ADR must decide between D-Bus and a credential-authenticated Unix socket.

Required IPC properties:

```text
local-only
peer identity available
request tied to Linux account
service context included for PAM
active-seat authorization
cancellable transactions
bounded timeouts
redacted errors
no unauthenticated network surface
```

Separate logical APIs:

```text
Daemon API
  Status
  Verify
  Enroll
  Delete
  StartPreview
  CancelTransaction

Helper API
  PreviewAction
  AuthorizeAndApplyAction
  RestoreBackup
  Repair
  Doctor
```

## systemd Plan

`authgated` should be installed as a system service.

Service behavior:

```text
installed by package
started/enabled by helper or package policy only after safe preconditions are understood
does not enable PAM by itself
logs redacted structured events
does not run continuous camera monitoring
```

Hardening targets to investigate:

```text
dedicated service user/group where compatible with camera/key access
minimal filesystem write paths
private temporary directory
restricted device access except required camera paths
system call filtering where practical
no network requirement for core operation
```

Exact unit hardening values require distro testing.

## Packaging Plan

Package install should be native and predictable.

Package families:

```text
Debian/Ubuntu
  .deb packages, apt repository, dpkg triggers where needed.

Fedora/RHEL
  .rpm packages, dnf repository, authselect-aware integration.

Arch/Manjaro
  pacman packages, repository or early AUR package.
```

Package split:

```text
authgate
authgate-core
authgate-runtime
authgate-model-pack-basic
authgate-hardware-ir
```

Post-install state:

```text
files installed
systemd unit installed
Polkit policy installed
PAM module installed
models installed only if model package selected
no PAM service enabled
no user enrolled
no camera selected
password fallback untouched
```

Users should not need:

```text
Rust toolchain
Cargo
Python
pip
source builds
random install scripts
```

## Distro Adapter Plan

PAM and package behavior must be adapter-based.

Adapters:

```text
Debian/Ubuntu
  apt/dpkg package operations.
  PAM management investigation required.

Fedora/RHEL
  dnf/rpm package operations.
  authselect integration investigation required.

Arch/Manjaro
  pacman package operations.
  direct PAM profile/drop-in investigation required.
```

No adapter can be marked supported until:

- Preview works.
- Backup works.
- Syntax/non-destructive validation works.
- Rollback works.
- `disable`, `restore-backup`, and `repair` work.
- Password-only recovery is proven in a disposable VM.

## Build Sequence

Implement services in this order:

1. `authgate-protocol` status and outcome types.
2. Fake `authgated` health provider.
3. Authgate dashboard against fake status.
4. `authgate-helper` action registry skeleton.
5. `authgatectl` fake-backed status/doctor/repair CLI.
6. IPC ADR.
7. Helper/Polkit ADR.
8. Fake daemon verification transaction.
9. Vault crypto ADR and vault skeleton.
10. Camera skeleton with fake adapter.
11. Vision/model-pack ADRs and fake vision adapter.
12. Real camera health checks.
13. Real model-pack validation.
14. Real enrollment without PAM.
15. `sudo` PAM integration in disposable VMs.
16. Native packaging.
17. Login/lock-screen certification.

This sequence keeps Authgate useful early while preventing risky code from moving into the GUI.

## Production Readiness Gates

Before claiming production support:

- Authgate and `authgatectl doctor` show matching redacted health.
- Daemon verifies only local active-seat requests.
- Every verification has a bounded timeout.
- Every non-success returns to password.
- Camera opens only during explicit operations.
- Templates are encrypted and never exposed to GUI/PAM/CLI.
- Helper mutations require Polkit and preview.
- PAM integration has backup, validation, rollback, disable, restore, and repair.
- Packages install inertly.
- Distro support claims have VM evidence.
- Model packs are signed, benchmarked, and licensed.
- Logs do not expose frames, embeddings, keys, raw scores, or secret paths.

## Immediate Next Step

The next practical implementation slice should be:

```text
authgate-protocol + fake authgated health + Authgate status dashboard
```

That slice creates a visible app experience and a stable service contract without touching PAM, camera hardware, ONNX, TPM, or biometric templates.

