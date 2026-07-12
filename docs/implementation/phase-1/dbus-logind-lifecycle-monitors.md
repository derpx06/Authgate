# D-Bus and logind Lifecycle Monitors

Status: verified
PRD: FACEUNLOCK-001 sections: Privilege separation and public interfaces; Authentication transaction; Testing decisions
Plan: Phase 1 production cancellation monitors before camera-owning D-Bus methods

## Delivered behavior

The `authgated` executable now creates one shared `TransactionRegistry` for the
served daemon and its lifecycle monitors. It runs three long-lived system-bus
subscriptions:

- `org.freedesktop.DBus.NameOwnerChanged` detects disappearance of a bound
  D-Bus unique name;
- `org.freedesktop.login1.Manager.SessionRemoved` cancels a removed logind
  session's transactions;
- `org.freedesktop.login1.Manager.SeatRemoved` cancels a removed physical
  seat's transactions.

A name change counts as caller disconnect only when the name is a unique name,
the old owner equals that unique name, and the new owner is absent. Well-known
name changes, acquisitions, and replacements do not cancel client work.

All three monitor futures are safety-critical. Subscription failure, malformed
signal arguments, or stream closure returns an error from the daemon main
future so the process exits instead of serving with incomplete lifecycle
coverage.

## Security and data behavior

Signal handlers pass only unique-name, session-ID, or seat-ID identifiers to
the transaction registry. They do not open a camera, inspect frames, access a
template, expose a score, persist data, change PAM, or log biometric material.
Cancellation reaches the shared flag already consumed by verification and
preflight transactions.

## Verification evidence

- Command: `cargo test -p authgated task10_tests`
- Result: passed; 2 focused signal-decoding and targeted-cancellation tests
  passed and 0 failed.
- Command: `cargo test -p authgated`
- Result: passed; 52 tests passed, 2 host-dependent tests were ignored by
  default, and 0 failed.
- Command: `cargo test -p authgated lifecycle::tests::live_system_bus_allows_required_lifecycle_subscriptions -- --ignored --exact`
- Result: passed on the development Manjaro/GNOME host; D-Bus and logind allowed
  all three required signal subscriptions.
- Command: `cargo check -p authgated`
- Result: passed without warnings.

## Environment finding

`timeout 3s cargo run -p authgated` reached the real system bus but was refused
permission to own `org.authgate.Authgate1`. This is expected for an uninstalled
development checkout: the repository does not yet install the daemon's
system-bus policy and systemd service unit. The monitor subscriptions themselves
were verified separately. Packaging must install and validate the narrow bus
policy before a live daemon launch can be claimed.

## Documentation updates made

The architecture and threat model now record the exact monitored signals,
strict unique-name disappearance rule, and fail-stop behavior.

## Known limitations / next gate

The next slice is installable system-service scaffolding: a hardened systemd
unit, system D-Bus activation/service declaration and policy, staged-install
metadata validation, and a private/temporary-bus launch test. Session `Active`
property transitions must also be revalidated at the future camera-operation
boundary before any camera-owning D-Bus method is exported.
