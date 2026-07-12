# Caller-Bound Transaction Registry

Status: verified
PRD: FACEUNLOCK-001 sections: Privilege separation and public interfaces; Authentication transaction; Testing decisions
Plan: Phase 1 transaction ownership kernel before camera-owning D-Bus methods

## Delivered behavior

`TransactionRegistry` creates a bounded `TransactionHandle` only from an
already authorized caller. Each private binding retains the caller's D-Bus
unique name, UID, PID, logind session ID, physical seat, requested target UID,
operation kind, and monotonic expiry. Zero-duration and overflowing deadlines
are rejected before registration.

Handle IDs are unique process-local identifiers, not bearer secrets. Owner
operations compare every bound caller field. A different D-Bus name or a
changed PID, session, or seat cannot inspect, cancel, or finish an entry, and
unknown and non-owned handles both produce no owner-visible result.

## Lifecycle and cancellation

The registry supports four terminal cleanup paths:

- owner cancellation removes the entry and marks its cancellation flag;
- owner completion removes the entry without marking completed work canceled;
- monotonic expiry removes and cancels expired entries;
- caller disconnect, session loss, or seat loss removes and cancels every
  matching entry while leaving unrelated owners untouched.

Verification and hardware-preflight transactions now consume the registry's
shared cancellation flag. A focused integration test proves that disconnect
cancellation stops a bound preflight before authorization, camera acquisition,
or hardware inspection. Existing locally created transactions use the same flag
type, preserving their prior behavior.

The registry stores transient metadata and atomic cancellation flags only. It
does not open cameras, create enrollment candidates, persist templates, change
PAM, or contain model data.

## Verification evidence

- Command: `cargo test -p authgated task9_tests`
- Result: passed; 9 ownership, deadline, cleanup, and state-machine integration
  tests passed and 0 failed.
- Command: `cargo test -p authgated`
- Result: passed; 50 tests passed, 1 host-dependent logind test was ignored by
  default, and 0 failed.
- Command: `cargo check -p authgated`
- Result: passed without warnings.

## Documentation updates made

The architecture guide records the exact transaction binding and lifecycle.
The threat model now distinguishes initial active-seat authorization from
mid-transaction disconnect/session/seat cancellation.

## Known limitations / next gate

The daemon service does not yet subscribe to system-bus `NameOwnerChanged` or
logind session/seat lifecycle signals. The registry provides closed event
entry points, but production monitor tasks must drive them and be covered by a
private-bus integration test before any camera-owning D-Bus method is exported.

No numeric authentication timeout default is selected here. Service-specific
2–5 second defaults remain evidence-gated by the PRD and future benchmarks.
