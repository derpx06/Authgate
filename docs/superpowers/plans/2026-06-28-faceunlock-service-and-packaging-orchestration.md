# Face Unlock Service and Packaging Orchestration Implementation Plan

> **For agentic workers:** REQUIRED SUB-SKILL: Use superpowers:subagent-driven-development (recommended) or superpowers:executing-plans to implement this plan task-by-task. Steps use checkbox (`- [ ]`) syntax for tracking.

**Goal:** Build Face Unlock as separately packaged system components that are orchestrated by the Authgate GTK app while preserving daemon-only biometric ownership, password fallback, and reversible privileged setup.

**Architecture:** Authgate is the unprivileged control panel. `authgated` is the only biometric engine and camera/template owner. `authgate-helper` is the only privileged setup/repair actor, `pam_authgate.so` is a small PAM bridge, and native packages install all system files without enabling PAM automatically.

**Tech Stack:** Rust, systemd, local authenticated IPC selected by ADR, V4L2/UVC, ONNX Runtime, GTK4/libadwaita, PAM C ABI/Rust FFI boundary, Polkit, TPM2 where available, native Debian/Fedora/Arch packaging.

## Global Constraints

- Password authentication must remain permanently available; never remove or bypass `pam_unix`.
- Package install must be inert: no PAM service is enabled automatically.
- Authgate must never directly open camera devices, run ONNX inference, read templates, decrypt embeddings, edit PAM, or handle TPM keys.
- `authgated` is the only owner of camera access, ONNX runtime execution, liveness/embedding work, template vault access, TPM/fallback key handling, and verification transactions.
- `authgate-helper` must expose only allowlisted privileged actions; it must not accept shell strings, arbitrary file paths, arbitrary URLs, or unsigned bundles.
- Every PAM integration must be previewed, backed up, validated, and rolled back on failure.
- Distro-specific package and PAM behavior must be adapter-based; do not hardcode one universal Linux PAM snippet.
- Exact IPC transport, crypto crate, model-pack format, PAM ABI strategy, and distro PAM profiles require ADRs before implementation.
- Treat `human/` as unrelated upstream source; do not modify it.

---

## Component Model

### Runtime Components

```text
Authgate
  GTK/libadwaita setup and diagnostics app.
  Unprivileged.
  Talks to daemon/helper only through stable APIs.

authgated
  Privileged system daemon.
  Owns camera, ONNX Runtime, liveness, embeddings, vault, TPM/key handling, verification, and health.

authgate-helper
  Polkit-authorized privileged helper.
  Owns package install requests, systemd actions, PAM preview/apply/rollback, backup/restore, and repair.

pam_authgate.so
  Small PAM module.
  Requests one bounded daemon verification transaction and maps every non-success to password fallback.

authgatectl
  CLI for status, doctor, disable, restore-backup, and repair.
```

### Package Set

```text
authgate
  Authgate GTK app, desktop file, app metadata, icons, translations.

authgate-core
  authgated, authgate-helper, authgatectl, pam_authgate.so,
  systemd unit, Polkit policy, default configuration, log/repair tooling.

authgate-runtime
  ONNX Runtime, camera/preprocessing runtime libraries, shared runtime support.

authgate-model-pack-basic
  Signed detector, recognizer/embedding, liveness models, manifest, compatibility metadata.

authgate-hardware-ir
  Optional future package for IR/depth support and hardware-specific adapters.
```

## Production Install Flow

Package installation installs files but does not enable authentication:

```text
native package manager installs packages
  -> binaries, units, policies, configs, models placed on disk
  -> authgated may be installed but not trusted for PAM yet
  -> no camera selected
  -> no user enrolled
  -> no PAM service modified
```

First-run setup is interactive:

```text
User opens Authgate
  -> app queries status
  -> app shows missing runtime/model/daemon/camera/enrollment/service states
  -> privileged setup buttons call authgate-helper through Polkit
  -> biometric/enrollment/test actions call authgated
  -> service enablement requires preview, backup, validation, explicit confirmation
```

Per-distro package entry points:

```text
Debian/Ubuntu: apt/dpkg packages
Fedora/RHEL: dnf/rpm packages
Arch/Manjaro: pacman packages
```

Authgate may guide those package-manager operations, but it does not download arbitrary artifacts or run arbitrary commands.

## Serial Implementation Plan

### Task 1: Workspace and Package Boundary Scaffold

**Files:**
- Modify: `Cargo.toml`
- Create: `crates/authgate-protocol/Cargo.toml`
- Create: `crates/authgate-protocol/src/lib.rs`
- Create: `crates/authgated/Cargo.toml`
- Create: `crates/authgated/src/lib.rs`
- Create: `crates/authgate-helper/Cargo.toml`
- Create: `crates/authgate-helper/src/lib.rs`
- Create: `crates/authgatectl/Cargo.toml`
- Create: `crates/authgatectl/src/main.rs`
- Create: `crates/pam-authgate/Cargo.toml`
- Create: `crates/pam-authgate/src/lib.rs`
- Create: `packaging/README.md`

**Interfaces:**
- Produces a root Rust workspace for system crates.
- Keeps `Authgate/` as a separate GTK app project until a later packaging decision integrates build orchestration.

- [ ] Create crate directories with empty Rust targets.
- [ ] Add only common safe dependencies: `serde`, `thiserror`, `tracing`.
- [ ] Do not add ONNX, V4L2, crypto, TPM, PAM, or IPC dependencies yet.
- [ ] Run: `cargo check -p authgate-protocol`.
- [ ] Expected: system scaffold compiles without touching `Authgate`.

### Task 2: Protocol and Status Contract

**Files:**
- Modify: `crates/authgate-protocol/src/lib.rs`
- Test: `crates/authgate-protocol/src/lib.rs`

**Interfaces:**
- Produces: `SystemStatus`, `DaemonStatus`, `RuntimeStatus`, `ModelPackStatus`, `CameraStatus`, `EnrollmentStatus`, `PamServiceStatus`.
- Produces: `VerifyRequest`, `VerifyOutcome`, `SecurityMode`.

- [ ] Write failing tests proving non-success verification outcomes continue to password authentication.
- [ ] Write failing tests proving `SystemStatus` contains no raw frames, embeddings, keys, raw scores, or template contents.
- [ ] Implement minimal serializable protocol types.
- [ ] Run: `cargo test -p authgate-protocol`.
- [ ] Expected: protocol tests pass.

### Task 3: Fake `authgated` Health Service

**Files:**
- Modify: `crates/authgated/src/lib.rs`
- Create: `crates/authgated/src/main.rs`
- Test: `crates/authgated/src/lib.rs`

**Interfaces:**
- Consumes: `authgate_protocol::SystemStatus`.
- Produces a fake daemon status provider for Authgate/CLI development.

- [ ] Write failing test for default health: daemon present, runtime missing, model missing, camera unconfigured, enrollment missing, PAM disabled.
- [ ] Implement fake in-memory health provider.
- [ ] Add a dev-only CLI output mode that prints redacted status.
- [ ] Run: `cargo test -p authgated`.
- [ ] Expected: fake status is deterministic and redacted.

### Task 4: Authgate Status Dashboard Against Fake Data

**Files:**
- Modify: `Authgate/Cargo.toml`
- Modify: `Authgate/src/window.ui`
- Modify: `Authgate/src/window.rs`
- Create: `Authgate/src/status.rs`

**Interfaces:**
- Consumes a local status DTO matching `authgate-protocol`.
- Produces an unprivileged UI that shows readiness without direct camera/model/template access.

- [ ] Add UI rows for daemon, runtime, model pack, camera, enrollment, and PAM services.
- [ ] Use fake local status first; do not connect real IPC yet.
- [ ] Ensure UI copy does not claim authentication is implemented.
- [ ] Run: `cargo check --manifest-path Authgate/Cargo.toml`.
- [ ] Expected: app compiles and remains unprivileged.

### Task 5: IPC ADR Before Real App-Daemon Communication

**Files:**
- Create: `docs/adr/ADR-001-local-ipc-and-caller-authorization.md`

**Interfaces:**
- Decides D-Bus or Unix socket for daemon/helper/client communication.
- Must specify peer identity, active-seat binding, request ownership, cancellation, and authorization checks.

- [ ] Compare D-Bus and Unix socket peer-credential behavior on target distros.
- [ ] Record selected transport and caller authorization model.
- [ ] Include denial cases: SSH, remote desktop, inactive seat, background caller, wrong user, expired request.
- [ ] Do not implement real IPC before this ADR is accepted.

### Task 6: Helper Action Registry Skeleton

**Files:**
- Modify: `crates/authgate-helper/src/lib.rs`
- Test: `crates/authgate-helper/src/lib.rs`

**Interfaces:**
- Produces `HelperAction` enum with only allowlisted actions.
- Produces dry-run results for package install, daemon start/restart, PAM preview, backup restore, repair.

- [ ] Write failing tests proving arbitrary shell commands, arbitrary paths, arbitrary URLs, and unsigned bundles are not representable.
- [ ] Implement `HelperAction`.
- [ ] Implement fake dry-run responses.
- [ ] Run: `cargo test -p authgate-helper`.
- [ ] Expected: action registry exists but performs no system mutation.

### Task 7: Polkit Helper Design and Policy ADR

**Files:**
- Create: `docs/adr/ADR-002-polkit-helper-action-model.md`

**Interfaces:**
- Defines how Authgate/CLI request privileged actions.
- Defines which actions require administrator authentication.
- Defines preview-before-mutation behavior.

- [ ] Record helper action list.
- [ ] Record Polkit action IDs and privilege expectations.
- [ ] Record denial tests for unauthorized callers.
- [ ] Record that helper never performs biometric verification.

### Task 8: Packaging Layout

**Files:**
- Create: `packaging/debian/README.md`
- Create: `packaging/fedora/README.md`
- Create: `packaging/arch/README.md`
- Create: `packaging/model-packs/README.md`

**Interfaces:**
- Defines package names and installed file ownership.
- Produces distro-specific packaging notes without claiming tested support.

- [ ] Document `authgate`, `authgate-core`, `authgate-runtime`, `authgate-model-pack-basic`.
- [ ] Document post-install inert state: no PAM service enabled, no enrollment, no camera selected.
- [ ] Document how helper requests native package-manager install for missing runtime/model packs.
- [ ] Add warning that actual package recipes require Phase 7 VM evidence.

### Task 9: PAM Integration ADR and Disposable VM Plan

**Files:**
- Create: `docs/adr/ADR-003-pam-integration-test-strategy.md`

**Interfaces:**
- Defines first certified target as `sudo`.
- Defines VM matrix and rollback/pass-fallback evidence required before enabling services.

- [ ] Record per-distro investigation targets: Debian/Ubuntu PAM, Fedora/RHEL authselect, Arch PAM files.
- [ ] Record backup/preview/apply/rollback sequence.
- [ ] Record that `pam_unix` removal or password fallback removal is forbidden.
- [ ] Record `authgatectl repair` acceptance criteria.

### Task 10: CLI Recovery Skeleton

**Files:**
- Modify: `crates/authgatectl/src/main.rs`
- Test: `crates/authgatectl/src/main.rs`

**Interfaces:**
- Produces commands: `status`, `doctor`, `disable`, `restore-backup`, `repair`.
- Initially uses fake status/helper responses.

- [ ] Write failing tests for command parsing.
- [ ] Implement command parser with no privileged mutation yet.
- [ ] Run: `cargo test -p authgatectl`.
- [ ] Expected: CLI exposes recovery surface early.

### Task 11: Daemon Transaction Kernel

**Files:**
- Modify: `crates/authgated/src/lib.rs`
- Create: `crates/authgated/src/transaction.rs`
- Test: `crates/authgated/src/transaction.rs`

**Interfaces:**
- Consumes protocol `VerifyRequest`.
- Produces terminal `VerifyOutcome`.
- Uses fake seat, clock, camera, vision, vault, and challenge adapters.

- [ ] Write failing tests for active-seat refusal before camera acquisition.
- [ ] Write failing tests for timeout before camera open.
- [ ] Write failing tests for camera unavailable, no face, multiple faces, poor quality, liveness fail, match fail, challenge fail, cancellation, and model error.
- [ ] Implement coordinator with fake adapters only.
- [ ] Run: `cargo test -p authgated`.
- [ ] Expected: every terminal state is deterministic and non-success continues to password.

### Task 12: Vision Runtime and Model-Pack ADRs

**Files:**
- Create: `docs/adr/ADR-004-model-pack-trust-format.md`
- Create: `docs/adr/ADR-005-onnx-runtime-packaging.md`

**Interfaces:**
- Decides signed model manifest fields, signature format, compatibility checks, offline bundle rules.
- Decides ONNX Runtime packaging strategy per distro.

- [ ] Record candidate detector/recognizer/liveness model selection criteria, not final model claims.
- [ ] Record model-pack rejection cases: unsigned, incompatible runtime, invalid manifest, wrong license, stale hash.
- [ ] Record that Authgate may show install choices but never downloads arbitrary models.

### Task 13: Camera and Vision Crate Introduction

**Files:**
- Create: `crates/authgate-camera/Cargo.toml`
- Create: `crates/authgate-camera/src/lib.rs`
- Create: `crates/authgate-vision/Cargo.toml`
- Create: `crates/authgate-vision/src/lib.rs`

**Interfaces:**
- Camera crate owns persistent V4L2 identity, health checks, leases, preview lifecycle.
- Vision crate owns model manifest validation and later ONNX observations.

- [ ] Add crates after ADRs exist.
- [ ] Implement fake adapters first.
- [ ] Do not open real `/dev/video*` until camera tests and hardware plan exist.
- [ ] Run crate tests.

### Task 14: Vault and Crypto ADR Before Template Storage

**Files:**
- Create: `docs/adr/ADR-006-template-vault-cryptography.md`
- Create: `crates/authgate-vault/Cargo.toml`
- Create: `crates/authgate-vault/src/lib.rs`

**Interfaces:**
- Decides AEAD primitive/crate, nonce lifecycle, record format, migration, key-provider interface.
- Vault crate becomes the only component allowed to handle plaintext embeddings.

- [ ] Record TPM-wrapped master key and root-only fallback behavior.
- [ ] Record fallback warning and LUKS recommendation.
- [ ] Implement tests before storing any template records.

### Task 15: End-to-End Development Milestone

**Files:**
- Modify: `docs/implementation/README.md`
- Create: `docs/implementation/phase-0/service-and-package-boundaries.md`

**Interfaces:**
- Records verified behavior only after commands pass.

- [ ] Run protocol/daemon/helper/CLI tests.
- [ ] Run Authgate check.
- [ ] Record exact commands and results.
- [ ] Mark implementation record `in-progress` unless all Phase 0 gates are satisfied.

## User-Facing Production Story

```text
1. User installs native packages.
2. User opens Authgate.
3. Authgate checks installed system components.
4. Missing privileged setup goes through authgate-helper and Polkit.
5. Authgate requests daemon-managed camera preview/enrollment.
6. authgated stores encrypted templates and reports redacted health.
7. User chooses a PAM service such as sudo.
8. Helper previews diff and backup.
9. User confirms and authorizes.
10. Helper applies and validates the integration.
11. Any failure rolls back to password-only behavior.
12. Runtime authentication goes PAM -> pam_authgate.so -> authgated -> password fallback on every non-success.
```

## Execution Order Summary

1. Scaffold workspace and crates.
2. Define protocol/status types.
3. Build fake daemon status.
4. Show fake status in Authgate.
5. Write IPC ADR.
6. Build helper action skeleton.
7. Write Polkit/helper ADR.
8. Document package layout.
9. Write PAM test strategy ADR.
10. Build CLI skeleton.
11. Build fake transaction kernel.
12. Write model/runtime ADRs.
13. Add camera/vision fake crates.
14. Write vault crypto ADR and add vault crate.
15. Record verified implementation slice.

This order intentionally gives Authgate a useful setup-dashboard role early while preventing it from absorbing camera, ONNX, PAM, Polkit, TPM, or vault responsibilities.

