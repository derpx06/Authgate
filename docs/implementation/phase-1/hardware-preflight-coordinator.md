# Fake-Backed Hardware Preflight Coordinator

Status: verified
PRD: FACEUNLOCK-001 sections: Privilege separation and public interfaces; Authentication transaction; Enrollment, template format, and privacy
Plan: Phase 1 daemon coordination; `.superpowers/sdd/task-3-brief.md`

## Delivered behavior

`authgated` now coordinates a hardware-preflight transaction through a narrow
adapter contract. A request reserves the daemon's process-local camera-operation
slot, then checks cancellation, authorization, and its deadline before an
adapter can acquire a camera. After acquisition it runs one bounded inspection
step and returns the adapter's redacted `HardwarePreflightReport` unchanged.

Verification and preflight use the same operation gate. A pending transaction
therefore prevents the other operation from starting, and dropping or
completing a transaction releases the gate through an RAII permit.

## Interfaces and persistent data

`HardwarePreflightRequest`, `HardwarePreflightAdapters`, and
`HardwarePreflightTransaction` define the internal daemon seam. The
`AuthgateDaemon::hardware_preflight_with` facade exposes the same fake-backed
behavior to daemon callers. Busy startup is mapped to a closed `NotReady`
report whose individual checks are all `Unavailable`.

This is an in-process Rust interface, not a live system-bus method. A later
protocol-only slice adds a typed redacted D-Bus projection, but no callable
preflight member or signal. This coordinator still adds no camera
implementation, model runtime, enrollment record, vault mutation, or system
configuration.

## Security and recovery behavior

Authorization refusal occurs before camera acquisition. Cancellation and
deadline checks occur before acquisition and between subsequent adapter steps.
Refused, canceled, timed-out, camera-unavailable, and busy outcomes return
terminal reports with no partial observations or biometric detail.

The shared operation lease prevents concurrent fake-backed verification and
preflight camera ownership inside one daemon process. The permit is released on
all returns and when a transaction is abandoned. Existing verification outcomes
and their password-fallback semantics are unchanged.

## Verification evidence

- Command: `cargo test -p authgated`
- Result: passed; 27 unit tests and 0 doc tests passed, 0 failed.
- Command: `cargo fmt --all --check`
- Result: passed with no formatting differences.
- Command: `cargo test -p authgate-protocol -p authgate-camera -p authgate-vision -p authgate-vault -p authgate-test-support -p authgated -p authgate-helper -p authgatectl -p pam-authgate`
- Result: passed; 55 unit tests and 0 doc tests passed, 0 failed.
- Command: `cargo check -p authgate`
- Result: passed; the `authgate` GTK crate completed the dev-profile check.
- Command: `git diff --check`
- Result: passed with no whitespace errors.

## Documentation updates made

This verified implementation record documents the new internal coordination
seam and its limitations. The PRD, architecture guide, threat model, roadmap,
ADRs, and `AGENTS.md` remain unchanged because the governing preflight,
single-camera, timeout, and password-fallback requirements were already
recorded and this slice does not broaden them.

## Known limitations / next gate

The adapters are synchronous fakes. The coordinator can enforce a deadline only
between adapter calls; it cannot preempt an adapter or hardware-driver call that
blocks indefinitely. Production adapters must supply bounded I/O or run behind
an independently cancellable boundary before this becomes a live camera path.

No active-seat lookup, caller ownership, caller-disconnect handling, actual
camera/model inspection, system-bus export, preview, enrollment, GUI, CLI,
helper, or PAM integration is delivered here. Those remain separately reviewed
gates.
