# Daemon Transaction Kernel

Status: verified
PRD: FACEUNLOCK-001 sections: verification transaction, password fallback,
active-seat-only refusal, timeout, cancellation, camera serialization, policy
modes
Plan: Phase 1 daemon verification transaction kernel

## Delivered behavior

- Added an in-process `authgated::transaction` module for one bounded
  verification transaction.
- Added a `VerifyCoordinator` that allows one active verification at a time and
  returns `Busy` for concurrent starts.
- Added a `VerifyTransaction` interface that runs through injected
  authorization, camera, vision, template-match, and challenge adapters.
- Added Fast/Balanced/Strict challenge policy at the transaction seam:
  Fast skips active challenge, Balanced challenges uncertain risk, Strict
  always challenges.
- Added deterministic tests for authorization refusal, timeout before camera
  acquisition, cancellation, busy serialization, successful verification, and
  mapped non-success terminal outcomes.

## Interfaces and persistent data

- New interface: `VerifyCoordinator::start(VerifyRequest)`.
- New interface: `VerifyTransaction::run(&mut impl VerificationAdapters)`.
- New adapter seam: `VerificationAdapters` supplies fake or future production
  authorization, camera, vision, vault/match, and challenge behavior.
- No persistent data, D-Bus service, camera device access, model runtime, vault
  storage, or PAM integration was introduced in this slice.

## Security and recovery behavior

- Authorization refusal happens before camera acquisition.
- Timeout is checked before camera acquisition.
- Cancellation can terminate before camera acquisition.
- A second active verification cannot start while the first transaction is
  active.
- All non-success outcomes continue the password path through
  `VerifyOutcome::continues_password_path()`.

## Verification evidence

- Command: `cargo test -p authgated`
- Result: passed; 11 unit tests passed, doctests had 0 tests

## Documentation updates made

- Added this implementation record.

## Known limitations / next gate

- This is the daemon transaction kernel only. It is not yet exposed through
  system D-Bus and does not yet resolve real D-Bus peer credentials,
  logind active-seat state, real camera leases, ONNX observations, encrypted
  templates, or challenge tracking.
- The next gate is to add the D-Bus daemon skeleton and fake peer/seat adapters
  around this same transaction interface.
