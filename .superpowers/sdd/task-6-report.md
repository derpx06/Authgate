# Task 6 Report: CLI D-Bus Status Consumer

Status: DONE

## Commit hash(es)

- `50a9df33d9971b983fe0fe73f0ee3758167f20c8` — blocking protocol proxy,
  fail-safe CLI status source, version gate, redacted errors, tests, and docs.

## RED evidence

- `cargo test -p authgatectl` failed with missing `StatusSource`, `CliError`,
  and `execute` symbols before the fake local status was replaced.

## GREEN evidence

- Four CLI tests pass: daemon status rendering, doctor redaction, protocol
  mismatch refusal, and generic daemon failure.
- Running `authgatectl status` without an installed daemon exits 1 with only
  the daemon-unavailable/password-available message.
- The full 59-test suite and all established GTK/metadata checks pass.

## Boundary

- `status` and `doctor` are live D-Bus consumers; all other planned CLI verbs
  remain unimplemented.
- No CLI command mutates packages, services, enrollment, vault, or PAM.
