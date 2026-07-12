# Task 10 Report: D-Bus and logind Lifecycle Monitors

Status: DONE

## Commit hash(es)

- `d95192a` — shared daemon registry, D-Bus caller-disappearance monitor,
  logind session/seat-removal monitors, fail-stop service behavior, tests, and
  canonical documentation.

## RED evidence

- `cargo test -p authgated task10_tests` failed because no lifecycle signal
  module or decoder existed.
- A direct uninstalled daemon launch was refused ownership of the well-known
  system-bus name, exposing the missing package-installed bus policy gate.

## GREEN evidence

- Two focused tests prove strict unique-name disappearance decoding and
  targeted registry cancellation.
- A host-dependent test passed after installing all three subscriptions on the
  live Manjaro/GNOME system bus and logind.
- The full suite passed with 82 tests, 2 host-dependent tests ignored by
  default, and 0 failures. GTK and install-metadata checks also passed.

## Boundary

- The uninstalled checkout cannot yet own `org.authgate.Authgate1`; a narrow
  system-bus policy and hardened systemd package unit are the next gate.
- Future camera methods must revalidate logind `Active` at the hardware seam.
