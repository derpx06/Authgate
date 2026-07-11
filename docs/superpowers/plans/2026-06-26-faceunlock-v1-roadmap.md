# Face Unlock v1 Delivery Roadmap

> **For agentic workers:** This is the master delivery plan. Do not implement all phases in one pass. Before beginning a phase, create its scoped implementation plan, use test-first development, and satisfy its exit gate. The canonical requirements are in `.scratch/faceunlock/PRD.md`.

**Goal:** Deliver a recoverable, local Linux face-authentication service whose password fallback and privileged boundaries are proven before any PAM service is enabled.

**Architecture:** A Rust system daemon owns the camera, vision pipeline, verification state machine, encrypted template vault, and health API. Small PAM and GUI clients communicate through a local authenticated interface. A separate Polkit helper performs only allowlisted installation and reversible PAM setup actions.

**Tech Stack:** Rust, systemd, a local authenticated IPC transport selected by ADR, V4L2/UVC, ONNX Runtime, GTK4/libadwaita, PAM C ABI/Rust FFI boundary, Polkit, TPM2 where available, native Debian/Fedora/Arch packaging.

## Global Constraints

- Keep password authentication permanently available; never remove or bypass `pam_unix`.
- Restrict verification to the active local seat; reject remote, background, inactive-seat, and concurrent requests.
- The daemon is the only camera owner and opens it only during a bounded authorized operation.
- Every verification has a whole-request timeout and fails closed to the existing PAM password path.
- Keep all biometric processing local. Never store raw images by default; never log frames, embeddings, scores, or keys.
- Use signed/allowlisted packages and model packs only. No generic in-app updater or arbitrary shell execution.
- Do not enable any PAM service until its VM rollback, repair, and password-fallback tests pass.
- Do not claim RGB spoof resistance equivalent to IR/depth. RGB passwordless use is explicit, warning-gated Convenience Mode.
- Treat `human/` as unrelated upstream source; do not modify it.

---

## Delivery model

The PRD spans a security-sensitive product with independent subsystems. This roadmap deliberately creates nine vertical delivery phases. Each phase produces an independently reviewable artifact; later phases may use mock adapters only until they meet their own evidence gate. A phase may not be merged merely because its happy path works.

| Phase | Outcome | Must be true before proceeding |
|---|---|---|
| 0 | Evidence and repository foundation | Support matrix, licensing, interface decisions, and security-review process are recorded. |
| 1 | Daemon transaction kernel | A fake-backed daemon proves active-seat, timeout, cancellation, serialization, and terminal-result behavior. |
| 2 | Template vault and enrollment domain | Versioned encrypted records, atomic replacement, deletion, and key-provider fallback are tested. |
| 3 | Camera and vision runtime | Stable camera binding and signed model-pack validation work; no PAM integration yet. |
| 4 | Liveness, verification, and benchmarks | Mode policy, challenge flow, and model acceptance evidence meet published gates. |
| 5 | GTK and CLI user experience | Unprivileged setup/enrollment/diagnostics operate only through daemon contracts. |
| 6 | Privileged setup and recovery | Polkit helper safely stages/reverts changes; repair restores password-only state. |
| 7 | PAM integrations and packages | Service-specific adapters are validated in disposable distro images before opt-in enablement. |
| 8 | Release assurance | Hardware matrix, privacy/security review, upgrade/rollback, and documentation are release-ready. |

## Phase 0 — Foundation, evidence, and decision records

### Deliverables

- Create the Rust workspace and package layout without implementing a biometric path.
- Establish a directory map for daemon, protocol types, camera adapter, vision adapter, vault adapter, PAM module, helper, CLI, GTK app, test fixtures, packaging, and documentation.
- Add CI that formats, lints, unit-tests, audits dependencies, and builds the unprivileged/privileged components separately.
- Record ADRs for: local IPC transport/authorization, cryptographic crate and AEAD primitive, model-pack signature format, Rust PAM ABI boundary, native packaging strategy, and selected test-VM approach.
- Create a support matrix identifying Debian/Ubuntu, Fedora/RHEL, Arch, GDM, SDDM, LightDM status, V4L2 requirements, and tested CPU/camera tiers.

### Required investigation

- Verify current PAM configuration mechanisms and supported safe drop-in behavior per target distribution before designing any generated profile.
- Verify Polkit action and helper hardening patterns for system-wide package/config changes.
- Verify ONNX Runtime distribution, Rust bindings, model license terms, and ABI packaging implications per target distribution.
- Determine whether D-Bus or a Unix socket best supplies peer identity, service context, cancellation, and system-daemon access. The ADR must specify the authorization checks, not simply the transport name.

### Exit gate

- Architecture/security docs are accepted; no unreviewed “root daemon can do anything” interface exists.
- Every planned privileged action has an allowlist entry and a denial test design.
- No source in `human/` is referenced as project code.

## Phase 1 — Daemon verification transaction kernel

### Deliverables

- Define stable request, result, error, health, security-mode, and transaction-state types.
- Implement the transaction coordinator with injected fake seat, clock, camera, vision, vault, and challenge adapters.
- Implement terminal outcome semantics and caller-owned cancellation.
- Implement request serialization such that one camera/verification request can be active at a time.
- Implement redacted structured event logging and health state skeleton.

### Essential acceptance tests

- Remote/inactive-seat request returns refusal before camera acquisition.
- Timeout starts before camera open and returns timeout even if an adapter stops responding.
- Missing/enrolled-camera mismatch, camera loss, zero/multiple faces, poor quality, liveness failure, match failure, challenge failure, cancellation, and model error all terminate without success.
- A second request cannot obtain camera access until the first becomes terminal; its behavior is explicit and documented (bounded queue or busy result).
- Result/error mapping contains no sensitive similarity/liveness score or embedding.

### Exit gate

- The public verification transaction contract is stable enough for PAM, GUI, and CLI clients.
- Deterministic tests cover every terminal state and prove no request can become unbounded.

## Phase 2 — Vault and enrollment domain

### Deliverables

- Implement template-record schema/versioning, authenticated encryption, metadata validation, atomic write/replace, logical deletion, and model-version compatibility checks.
- Implement TPM-backed key wrapper/provider and root-only fallback provider behind one key-provider interface.
- Implement enrollment candidate assembly rules: exactly one face, sample sufficiency, liveness pass, quality gate, multiple normalized embeddings, and aggregate quality metadata.
- Add daemon enrollment transaction that requires prior local account authorization supplied by the calling authentication context.

### Essential acceptance tests

- Tampered ciphertext/metadata fails authentication and does not leak plaintext.
- TPM unavailable selects the warning-bearing fallback provider; fallback file permission expectations are verified.
- Failed new enrollment leaves prior template available; successful replacement is atomic.
- Delete removes record, metadata, and cached descriptors; no raw image field exists in normal schema.
- GUI/PAM/CLI-facing serialization cannot contain plaintext embeddings or key material.

### Exit gate

- An audited crypto ADR is accepted and vault tests include tamper, migration, replacement, and permission cases.
- End-to-end fake enrollment can create, verify against, replace, and delete a record without image persistence.

## Phase 3 — Camera manager and signed vision runtime

### Deliverables

- Implement V4L2/UVC camera discovery, persistent identity resolution, selected-device health checks, exclusive lease, and scoped preview lifecycle.
- Implement signed model-pack manifest parsing, signature validation, install-state inspection, runtime/model/preprocessing compatibility checks, and safe rejection of invalid packs.
- Implement ONNX adapters for detection, quality inputs, alignment, liveness inputs, and embedding extraction using test doubles until a selected pack meets Phase 4 evidence.
- Feed camera/vision readiness into shared health status.

### Essential acceptance tests

- Device enumeration changes do not alter selected identity; a different camera is never silently selected.
- Camera is not open outside an authorized operation and preview closes after its short-lived session.
- Corrupt, unsigned, mismatched, expired/incompatible, or unlicensed model manifests are rejected before runtime use.
- A missing selected camera makes `Verify` unavailable and preserves password fallback behavior.

### Exit gate

- Hardware-in-the-loop test documents at least one V4L2 RGB and one available IR/depth path if hardware exists; otherwise the IR path remains unavailable rather than simulated as supported.
- Model packages can be validated locally without internet access.

## Phase 4 — Verification policy, liveness, and benchmark evidence

### Deliverables

- Implement multi-frame face verification and mode policy: Fast, Balanced default, Strict.
- Implement risk-band evaluation and randomized, trackable active challenges (blink, head turns, up/down; smile only after evidence supports it).
- Implement RGB Convenience Mode consent record/warning and enforce its stronger thresholds, multiple-frame rule, and short timeout.
- Create reproducible benchmark tooling and signed/controlled test-data policy.

### Essential acceptance tests

- Fast never requests an active challenge; Balanced does only in the uncertainty band; Strict always does.
- Challenge selection is randomized within allowed options, bounded to the configured budget, and tracking loss fails safely.
- RGB passwordless operation cannot start without recorded explicit consent; all normal password paths remain available.
- Benchmark reports p50/p95 latency, memory, false-accept/false-reject measures, liveness attack cases, camera class, lighting conditions, and model/runtime hashes.

### Exit gate

- A selected model pack meets the baseline mid-range x86_64 p95 <1.5s (post-warm-up) and <350MB resident-memory target or is not declared supported.
- Security claims match measured attack/liveness evidence. No universal-accuracy marketing language exists.

## Phase 5 — GTK app and CLI

### Deliverables

- Build GTK/libadwaita first-run flow: health check, model-pack guidance, camera selection, security-mode explanation, enrollment, verification test, diagnostics, and per-service enablement preview.
- Build CLI status/doctor/disable/restore-backup/repair views against the same daemon/helper status contracts.
- Implement accessible user-facing copy explaining local-only processing, templates, TPM/fallback posture, RGB risk, password fallback, failures, and recovery.

### Essential acceptance tests

- GUI requests preview through daemon IPC only; no direct V4L2 access is present.
- Enrollment displays corrective quality feedback and preserves prior template after failure.
- Diagnostics and `doctor` agree on readiness values and redact secrets.
- User must explicitly select/acknowledge RGB Convenience Mode; Balanced is preselected.

### Exit gate

- A standard user can complete model install guidance, camera test, enrollment, verification test, and deletion with no elevated GTK process.

## Phase 6 — Polkit setup helper and recovery

### Deliverables

- Implement a fixed action registry for package/model installation, systemd control, PAM profile analysis/staging, backup creation, validation, apply/rollback, restore, disable, repair, and doctor.
- Add Polkit policy with least privilege and administrative authentication for every mutation.
- Implement distribution/PAM-management detection and an immutable backup manifest.
- Provide dry-run previews with changed files/profiles, generated changes, affected services, and backup location.

### Essential acceptance tests

- Unauthorized callers cannot mutate packages, services, PAM files, or backups.
- Unknown PAM layout is refused rather than overwritten.
- Injected failure at every stage restores original configuration and leaves password authentication intact.
- `repair` removes all Face Unlock entries, restores backup, makes required service restart decision, and reports password-only recovery result.

### Exit gate

- Disposable VM tests prove a bad/partial installation can be repaired without a graphical session.
- No helper API accepts a shell string, arbitrary file path, arbitrary URL, or unsigned bundle.

## Phase 7 — PAM profiles, display managers, and native packages

### Deliverables

- Implement PAM module ABI and service-specific profile generators/adapters, beginning with `sudo`.
- Add staged certification for GDM and SDDM login/lock flows; LightDM remains gated on tested distro profiles.
- Build native core/runtime/model packages for Debian/Ubuntu, Fedora/RHEL, and Arch and support signed offline model bundles.
- Add post-install state that is inert until the user chooses a model pack, enrolls, and opts into a service.

### Essential acceptance tests

- For each certified service and distro image: password-only baseline, biometric success, no template, daemon unavailable, timeout, camera unavailable, liveness/challenge failure, disabled mode, rollback, and repair all preserve access.
- `sudo` is first certified because it offers a contained recovery surface; login/lock certification follows only after its own display-manager tests pass.
- Package install alone cannot enable biometric PAM behavior.

### Exit gate

- Each claimed compatibility entry has CI/VM evidence plus manual hardware-in-the-loop evidence where camera/display behavior requires it.
- Recovery commands work from a terminal with the GUI unavailable.

## Phase 8 — Release assurance and operations

### Deliverables

- Publish support matrix, hardware-tier benchmarks, security-mode guide, privacy notice, troubleshooting/recovery guide, model-pack release process, and vulnerability disclosure process.
- Run dependency/license/SBOM generation, reproducible package checks where feasible, privilege review, log/privacy review, and targeted external security review.
- Define upgrade/migration behavior for daemon, model packs, template schema, TPM/fallback transitions, and PAM profiles, always with rollback compatibility.

### Exit gate

- Release notes state exactly what hardware/services are certified and which are experimental.
- Upgrade and rollback preserve password-only recovery.
- Security claims have evidence references; no claim is based only on model-paper accuracy.

## Required scoped implementation plans

Create separate detailed, task-by-task plans before code for the following: Phase 0+1 together, Phase 2, Phase 3+4, Phase 5, Phase 6, Phase 7 for `sudo`, Phase 7 for GDM, Phase 7 for SDDM, native packaging, and Phase 8. The exact file list, interfaces, failing tests, commands, and commits belong in those scoped plans after the Phase 0 ADRs establish the workspace and chosen libraries.

## Plan self-review

- Coverage: all PRD areas map to one or more phase deliverables and gates.
- Scope: PAM integration deliberately occurs late; no early phase can alter a live PAM stack.
- Ambiguity: currently undecided technical choices are named evidence-gated ADRs, never informal placeholders.
- Safety: every phase includes failure behavior and a reason it cannot silently expand privilege or weaken password recovery.
