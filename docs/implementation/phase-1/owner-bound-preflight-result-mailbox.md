# Owner-Bound Preflight Result Mailbox

Status: verified
PRD: FACEUNLOCK-001 sections: Privilege separation and public interfaces; Authentication transaction; Enrollment, template format, and privacy; Testing Decisions
Plan: Phase 1 daemon verification transaction kernel; `.superpowers/sdd/task-15-brief.md`

## Delivered behavior

`TransactionRegistry` can now atomically complete an active
`HardwarePreflight` entry into a volatile terminal mailbox. The transition and
all cancellation paths share one registry lock, so completion and cancellation
have exactly one winner.

Before the active entry is removed, the daemon converts its
`HardwarePreflightReport` into `authgate_protocol::dbus::PreflightReport`.
The mailbox stores that redacted projection plus the pre-existing caller
binding; it does not store a domain report. Only an exact match of D-Bus unique
name, UID, PID, logind session, and seat may consume the report, and a
successful consume removes it. Non-preflight entries cannot enter this
mailbox.

`BoundHardwarePreflight::finish` uses the atomic completion transition. If
completion loses to prior cancellation or expiry, it continues to return the
existing redacted canceled domain outcome and publishes no terminal report.
A late explicit owner cancellation cannot erase a terminal report after
completion has won.

## Interfaces and persistent data

`complete_preflight_owned` and `take_preflight_report_owned` are
crate-internal `TransactionRegistry` seams. They add no D-Bus proxy method,
service member, signal, policy grant, protocol-version change, CLI command,
GTK behavior, persistent record, camera access, model operation, vault access,
PAM change, or helper action.

The terminal mailbox is in-memory only. Its payload is the existing typed
redacted D-Bus projection, not frames, images, embeddings, templates, keys,
raw scores, landmarks, or model internals.

## Security and recovery behavior

Caller disconnect, session loss, seat loss, and explicit expiry remove matching
active registrations and purge matching undelivered terminal reports. A report
at or after its bound expiry is also removed by an owner take attempt. The
registry continues to reject mismatched owners without consuming the report.

This work does not change authentication, password fallback, PAM installation,
or recovery behavior. No PAM service is enabled or modified.

The current in-process scaffold has no production monotonic-clock source or
periodic expiry driver. `BoundHardwarePreflight::finish` deliberately retains
the previous behavior of supplying its stored start timestamp to the registry;
the fake coordinator separately reports elapsed-time terminal outcomes. As a
result, untaken terminal reports are cleaned on explicit expiry, lifecycle
loss, or a later expiry-checking owner operation, not by a delivered background
timer. A real public operation must supply and test a trusted current monotonic
time before this mailbox is exposed.

## Verification evidence

- Command: `cargo test -p authgated task15_tests`
- Result: RED before implementation; exited 101 because
  `complete_preflight_owned` and `take_preflight_report_owned` did not exist.
- Command: `cargo fmt --all && cargo test -p authgated task15_tests`
- Result: passed; 9 focused mailbox, ownership, expiry, lifecycle, and
  completion-versus-cancellation tests passed, 0 failed.
- Command: `cargo test -p authgated`
- Result: passed; 72 unit tests passed, 0 failed, and 2 documented live-host
  tests were explicitly ignored by the default run; all doc tests passed.
- Command: `cargo fmt --all --check`
- Result: passed with no formatting differences.
- Command: `cargo test -p authgate-protocol -p authgate-camera -p authgate-vision -p authgate-vault -p authgate-test-support -p authgated -p authgate-helper -p authgatectl -p pam-authgate`
- Result: passed; 107 unit tests passed, 0 failed, and 2 documented live-host
  tests were explicitly ignored by the default run; all selected doc tests
  passed.
- Command: `cargo check -p authgate`
- Result: passed; the GTK application completed the dev-profile check.
- Command: `sh Authgate/tests/validate-install-metadata.sh`
- Result: passed; application install metadata is internally consistent.
- Command: `sh packaging/tests/validate-core-service.sh`
- Result: passed; core service metadata is valid and PAM-inert.
- Command: `git diff --check`
- Result: passed with no whitespace errors.

## Documentation updates made

The architecture guide now distinguishes active transactions from the internal
one-shot redacted preflight mailbox and records its current expiry limitation.
The threat model records atomic mailbox cleanup at the request-race boundary.
Earlier Phase 1 records now distinguish the internal mailbox from an absent
public result query or completion signal.

## Known limitations / next gate

There is no public `BeginHardwarePreflight`, result query, completion signal,
or cancellation member. No daemon service resolves a D-Bus sender at this
delivery seam, and no private-bus authorization round trip, trusted production
clock, periodic expiry driver, camera, model, vault, PAM, or GTK operation is
implemented here.

The next useful contract slice must choose and test an actual authorized
D-Bus delivery shape without turning a transaction ID into a bearer credential
or exposing anything beyond the typed redacted report.
