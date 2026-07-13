# Redacted Hardware Preflight Protocol Contract

Status: verified
PRD: FACEUNLOCK-001 sections: Privilege separation and public interfaces; Authentication transaction; Enrollment, template format, and privacy; PAM and recovery integration
Plan: Phase 1 daemon verification transaction kernel; `.superpowers/sdd/task-1-brief.md`

## Delivered behavior

`authgate-protocol` now defines the closed, Serde-enabled preflight vocabulary:
`SafeReason`, `CheckResult`, `PreflightOutcome`, `HardwarePreflightReport`, and
`TransactionHandle`. Enum variants serialize with stable kebab-case names, and
the structured failure result carries only a `SafeReason`.

The report names the public check `recognition_pipeline`. Tests cover every enum
variant, ready and failed reports, a transaction handle, round trips, and the
required redaction vocabulary.

## Interfaces and persistent data

The Rust types in `crates/authgate-protocol/src/lib.rs` are the public schema for
this slice. Later Phase 1 slices define an unexported, typed and redacted D-Bus
projection for preflight checks, reports, and transaction handles, then use it
in an internal one-shot owner-bound mailbox. No callable preflight method or
signal is defined, and the existing `VerifyRequest` is unchanged.

This slice creates no persistent data and adds no vault schema, file, or system
configuration. `serde_json` is test-only.

## Security and recovery behavior

Preflight results expose readiness and safe corrective reasons without raw
biometric values. Tests reject public debug or serialized output containing
`landmark`, `tensor`, `confidence`, `score`, `threshold`, `plaintext`, `secret`,
or `key`.

This protocol-only slice does not open a camera, load a model, commit an
enrollment, alter PAM, or perform a privileged mutation. Preflight non-readiness
does not remove the existing password path.

## Verification evidence

- Command: `cargo test -p authgate-protocol`
- Result: passed; 10 unit tests and 0 doc tests passed, 0 failed.
- Command: `cargo fmt --all --check`
- Result: passed with no formatting differences.
- Command: `cargo test -p authgate-protocol -p authgate-camera -p authgate-vision -p authgate-vault -p authgate-test-support -p authgated -p authgate-helper -p authgatectl -p pam-authgate`
- Result: passed; 37 unit tests and 0 doc tests passed, 0 failed.
- Command: `cargo check -p authgate`
- Result: passed; the `authgate` GTK crate completed the dev-profile check.

## Documentation updates made

The PRD, architecture guide, and `AGENTS.md` now agree that Strict requires an
active challenge on every face attempt while password remains an alternative
after face failure. The PRD and architecture also record the camera/model
preflight, guided one-person multi-angle candidate, mandatory live candidate
test before atomic commit, and post-commit live test before service enablement.

## Known limitations / next gate

No live camera, model, D-Bus method, enrollment, helper, CLI, or PAM behavior is
delivered here. Later internal lifecycle slices add the redacted result
projection and atomic mailbox but still do not export it. The next gate is a
separately reviewed callable D-Bus contract that binds the existing typed
projection to authorization, lifecycle, and completion semantics before any
real camera or model adapter is connected.
