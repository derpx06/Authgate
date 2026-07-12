# CLI D-Bus Status and Doctor

Status: verified
PRD: FACEUNLOCK-001 sections: Privilege separation and public interfaces; Camera binding and diagnostics; Testing decisions
Plan: Phase 1 read-only D-Bus consumer following the live readiness service

## Delivered behavior

`authgatectl status` and `authgatectl doctor` now connect to the system bus and
use the generated blocking `authgate-protocol` proxy. The CLI first checks the
daemon's protocol version, then renders the returned `SystemStatus`. It no
longer constructs a fake ready daemon locally.

The current commands report daemon, runtime, model-pack, camera, enrollment,
and per-service enabled state. `doctor` adds the existing explicit statement
that setup is incomplete and password authentication remains available.

## Interfaces and persistent data

A small internal `StatusSource` seam separates D-Bus transport from rendering
and permits deterministic behavior tests. `CliError` has only two public-safe
conditions: daemon unavailable and incompatible protocol. Underlying zbus
errors, addresses, peer details, and stack information are discarded.

This read-only client creates no persistent data and performs no helper,
package, service, camera, enrollment, vault, or PAM mutation.

## Security and recovery behavior

An incompatible protocol is refused before status is fetched. A system-bus
connection failure, proxy failure, or method failure exits unsuccessfully with
the single message: `authgated is unavailable; password authentication remains
available`. The CLI does not claim readiness from stale local defaults when the
daemon cannot be reached.

No recovery mutation is implemented by this slice. The existing `doctor`
command remains diagnostic only, and password authentication is untouched.

## Verification evidence

- Command: `cargo test -p authgatectl`
- Result: passed; 4 tests passed and 0 failed.
- Command: `cargo run -q -p authgatectl -- status`
- Result: expected safe failure with exit 1 on a machine without the installed daemon; output contained only the generic daemon-unavailable/password-available message.
- Command: `cargo fmt --all --check`
- Result: passed with no formatting differences.
- Command: `cargo test -p authgate-protocol -p authgate-camera -p authgate-vision -p authgate-vault -p authgate-test-support -p authgated -p authgate-helper -p authgatectl -p pam-authgate`
- Result: passed; 59 unit tests and 0 doc tests passed, 0 failed.
- Command: `cargo check -p authgate`
- Result: passed; the GTK crate completed the dev-profile check.
- Command: `sh Authgate/tests/validate-install-metadata.sh`
- Result: passed; the GNOME application identity and install metadata remain consistent.

## Documentation updates made

The architecture guide now records that status and doctor use the shared
versioned D-Bus proxy and fail generically. The PRD, threat model, roadmap,
ADR-001, and `AGENTS.md` remain unchanged because the CLI status/doctor boundary
was already required and no support or phase-completion claim changed.

## Known limitations / next gate

Only `status` and `doctor` exist. Camera listing/testing, enrollment,
replacement, candidate testing, saved-enrollment testing, deletion, security
mode, integration preview/enable/disable, backups, restoration, and repair are
not implemented. The daemon currently returns scaffold readiness rather than
real runtime/camera/vault health.

The GTK app is not yet using this proxy. Camera-owning CLI or GUI methods remain
blocked on peer credentials, local active-seat authorization, transaction
ownership, and bounded production adapters.
