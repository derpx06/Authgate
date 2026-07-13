# Task 15 report: owner-bound preflight result mailbox

Status: DONE
Implementation commits: `378b7cd` (`feat(authgated): add owner-bound preflight result mailbox`), `413ce7a` (`test(authgated): cover preflight lifecycle loss`)

## Implemented

- Added an in-memory terminal mailbox to `TransactionRegistry` for completed
  hardware preflights only.
- Atomically moves a still-owned active preflight entry into that mailbox under
  the existing registry mutex, retaining only
  `authgate_protocol::dbus::PreflightReport` plus its existing caller binding.
- Exact unique D-Bus name, UID, PID, session, and seat ownership is required
  to consume the report, and consumption is one-time.
- Purges undelivered reports on expiry, caller disconnect, session removal, and
  seat removal; a cancellation that arrives before completion wins, while a
  late explicit owner cancel does not erase a completed report.
- Bound hardware-preflight finalization now uses the atomic completion path and
  fails closed to the existing canceled report when it loses.
- Kept the mailbox crate-internal. No public D-Bus method/signal/policy/version,
  clock policy, camera, model, vault, PAM, package, helper, CLI, or GTK
  behavior changed.

## TDD evidence

### RED

Command: `cargo test -p authgated task15_tests`

Result before implementation: exit 101. The registry had no
`complete_preflight_owned` or `take_preflight_report_owned` methods.

### GREEN

Command: `cargo fmt --all && cargo test -p authgated task15_tests`

Result after implementation and review follow-up: exit 0; 9 focused tests
passed, 0 failed. They cover redacted one-time delivery, all bound owner facts,
non-preflight refusal, cancellation/expiry/lifecycle loss before completion,
purging completed reports, completion-versus-cancel racing, and the bound
preflight integration path.

## Full verification

The final run used formatting, the prescribed selected-workspace test suite,
the GTK check, both metadata validators, and whitespace validation.

Result: exit 0. The selected workspace suite passed 107 unit tests with 0
failures and 2 explicitly ignored live-host tests; all selected doc tests
passed. GTK check, application metadata validation, core service/PAM-inert
validation, formatting, and whitespace validation passed.

## Documentation

- Added canonical record:
  `docs/implementation/phase-1/owner-bound-preflight-result-mailbox.md`.
- Updated architecture and threat-model documentation for the redacted mailbox,
  exact-owner handoff, lifecycle cleanup, and current lack of a production
  clock/expiry driver.
- Reconciled earlier Phase 1 records so they distinguish the internal mailbox
  from still-absent public D-Bus result delivery.

## Review

- Initial spec/security review: approved with one minor coverage request for
  pre-completion disconnect/session/seat cases.
- Follow-up spec/security review: APPROVED after the table-driven regression
  test covered all three cases.
- Standards review: APPROVED. Its optional clippy check found only an unchanged
  baseline `SecurityMode` default lint in `authgate-protocol`, not a Task 15
  regression.

## Remaining concerns / next gate

- The internal mailbox still has no callable D-Bus result query, completion
  signal, cancellation member, trusted production clock, or periodic expiry
  driver.
- A future public delivery slice must resolve the actual D-Bus sender, use a
  trusted current monotonic time, keep handles non-bearer, and preserve the
  redacted-only payload.
