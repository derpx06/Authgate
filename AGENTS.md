# Project Memory

## Purpose

Face Unlock is a local Linux biometric authentication service—not a face-recognition demo. It provides Rust-backed face enrollment and verification for carefully opt-in PAM services while password authentication remains permanently usable.

The canonical product record is `.scratch/faceunlock/PRD.md`. Read it before changing product behavior. Architecture and security context live in `docs/architecture/faceunlock-v1.md` and `docs/security/threat-model-v1.md`.

## Architecture map

- `authgated`: privileged Rust system daemon; only owner of camera access and decrypted biometric templates.
- `pam_authgate.so`: small PAM client; requests one bounded daemon transaction and performs no ML.
- GTK/libadwaita app: unprivileged setup, enrollment, testing, settings, and diagnostics; requests preview only through the daemon.
- Polkit helper: narrow, allowlisted setup/repair operations; never generic shell execution or biometric verification.
- `authgatectl`: status, doctor, disable, restore-backup, and repair client.
- Packages: `authgate-core`, required vision runtime, independently signed model packs, optional hardware extensions.

## Non-negotiable security rules

- Password fallback is never removed; no PAM service is enabled automatically.
- Authentication is local active-seat only. Refuse SSH, remote desktop, inactive-seat, background, and concurrent requests.
- The daemon opens the explicitly enrolled persistent camera identity only during a transaction, enrollment, test, or diagnostics. Never auto-switch cameras or run background monitoring.
- GUI/PAM/CLI never read keys, plaintext templates, or raw camera frames. Raw images are not retained by default.
- Every verification is time-bounded and fails safely to password on any error, loss, cancellation, or uncertainty. Never silently lower thresholds or retry indefinitely.
- All privileged changes use the Polkit helper, show preview and backups, validate, and roll back on failure.
- RGB passwordless PAM use is disabled by default and requires acknowledged Convenience Mode. IR/depth is preferred. Strict mode requires an active challenge on every face attempt; a password remains available after face failure.

## Working agreement

- Establish the daemon verification transaction contract before PAM or GUI work. Test at this public behavior seam, not against private implementation details.
- Treat model selection, liveness calibration, crypto-crate selection, IPC transport, numeric defaults, and per-distro PAM syntax as evidence-gated ADRs. Do not invent them ad hoc.
- Do not modify `human/`; it is a separate upstream Git checkout (`vladmandic/human`) and is not this project’s source tree.
- Do not log embeddings, camera frames, keys, or decrypted template data. Never read or record secrets.
- Any PAM integration work must include disposable-VM rollback and password-only recovery tests before a service can be enabled.

## Documentation map

- `.scratch/faceunlock/PRD.md`: complete v1 requirements and decisions.
- `docs/architecture/faceunlock-v1.md`: components, data flow, interfaces, package model, and states.
- `docs/security/threat-model-v1.md`: assets, trust boundaries, threats, mitigations, and assurance claims.
- `docs/superpowers/plans/2026-06-26-faceunlock-v1-roadmap.md`: phased delivery order and gates.
- `docs/implementation/`: verified vertical-slice records; create one as each implementation slice lands.
- `docs/adr/`: evidence-backed implementation decisions that constrain the PRD.

## Documentation maintenance

Use the project-local `maintaining-faceunlock-docs` skill after any implementation, configuration, security, packaging, model, PAM, or recovery change that changes product behavior, an interface, a privileged/security boundary, supported-service claim, persistent data, or recovery behavior. A no-op development scaffold or static UI shell does not require a new record unless the user requests one.

## Verified commands

The repository contains the unprivileged `authgate` GTK starter shell plus no-op Authgate system-component scaffolds. These scaffolds perform no authentication, camera access, PAM changes, privileged mutations, or system changes.

Verify the scaffold with:

- `cargo fmt --all --check`
- `cargo test -p authgate-protocol -p authgate-camera -p authgate-vision -p authgate-vault -p authgate-test-support -p authgated -p authgate-helper -p authgatectl -p pam-authgate`
- `cargo check -p authgate`
- `sh Authgate/tests/validate-install-metadata.sh`
