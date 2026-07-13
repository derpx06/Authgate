# Daemon-Owned Monotonic Preflight Lifecycle

Status: verified
PRD: FACEUNLOCK-001 sections: Privilege separation and public interfaces; Authentication transaction; Testing Decisions
Plan: Phase 1 daemon verification transaction kernel; Secure daemon foundation Macro 1

## Delivered behavior

`authgated` now owns a process-lifetime monotonic clock for its in-process
hardware-preflight lifecycle. Registration samples the clock inside the daemon;
completion, abandonment, and internal redacted-result take sample the same
clock again. A caller can supply only the requested timeout budget, never a
start, finish, or current timestamp.

The daemon also has a crate-internal, re-authorized one-shot result accessor.
It first applies the existing local, active-seat self-service policy to the
resolved caller and then asks the registry for the exact original owner. Every
refusal, mismatch, expiration, absence, and repeat consume is `None`; this
does not reveal whether a transaction ID exists. A successful result remains
the existing typed redacted `PreflightReport` and is consumed once.

## Interfaces and persistent data

`MonotonicClock`, `ProcessMonotonicClock`, and the daemon clock-injection
constructor are Rust-internal seams. `AuthgateDaemon::begin_hardware_preflight`
no longer accepts a caller-supplied start timestamp. Its internal take method
adds no D-Bus member, proxy member, signal, policy grant, CLI command, GTK
behavior, persistent record, camera operation, model operation, vault access,
PAM action, or helper action.

No biometric material, raw frame, embedding, template, key, landmark, or raw
score crosses this seam or is stored by it.

## Security and recovery behavior

Completion at or after the daemon-owned deadline fails closed to the existing
redacted canceled domain outcome and publishes no terminal report. An untaken
completed report is purged when the daemon-owned clock observes expiry during
an internal owner take. Refused or mismatched callers cannot consume a valid
owner's result.

This work does not implement authentication, alter password fallback, modify
PAM, or create a recovery operation. No PAM service is enabled or modified.

## Verification evidence

- Command: `cargo test -p authgated task16_tests`
- Result: RED before implementation; exited 1 because the monotonic-clock
  module did not exist.
- Command: `cargo test -p authgated task16_tests`
- Result: passed; 4 trusted-time, deadline, one-shot, expiry, and ownership
  tests passed, 0 failed.
- Command: `cargo test -p authgated`
- Result: passed; 76 unit tests passed, 0 failed, and 2 documented live-host
  tests were explicitly ignored by the default run; all doc tests passed.
- Command: `cargo fmt --all --check`
- Result: passed with no formatting differences.
- Command: `git diff --check`
- Result: passed with no whitespace errors.

## Documentation updates made

The architecture guide now states that lifecycle timestamps are daemon-owned.
The threat model records that a caller cannot select transaction lifecycle
time. The preceding mailbox record no longer describes the trusted-clock gap
as current behavior.

## Known limitations / next gate

There is still no public preflight D-Bus operation, result member, completion
signal, cancellation member, private-bus authorization round trip, or periodic
expiry driver. The next delivery slice must resolve an actual D-Bus sender and
expose only the typed redacted result while retaining exact-owner checks and
generic non-oracular failure behavior.
