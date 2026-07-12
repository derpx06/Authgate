# Live D-Bus Readiness Service

Status: verified
PRD: FACEUNLOCK-001 sections: Privilege separation and public interfaces; Daemon module boundaries; Testing decisions
Plan: Phase 1 daemon verification transaction kernel; ADR-001

## Delivered behavior

`authgated` now has a real zbus interface named `org.authgate.Authgate1` at
`/org/authgate/Authgate1`. Protocol version 1 exports two read-only methods:
`GetProtocolVersion`, which returns the public wire version, and `GetStatus`,
which returns the existing redacted `SystemStatus` value.

The `authgated` executable now connects to the system bus, claims the daemon
name, serves the interface, and remains alive. `authgate-protocol` owns the
generated asynchronous client proxy and protocol-version constant so future
GTK/CLI clients do not duplicate method names or paths.

## Interfaces and persistent data

The status types used by the method have native zvariant signatures. Closed
status enums serialize as strings, while optional strings use zvariant's
zero-or-one array representation. A private Unix peer-to-peer D-Bus test sends
both method calls through real zbus serialization without relying on a desktop
session bus.

This slice adds no persistent data, state-changing method, transaction record,
camera/model access, enrollment, vault mutation, or privileged configuration.

## Security and recovery behavior

Only redacted readiness is exported. The existing test rejects status debug
output containing frame, embedding, secret, raw-score, plaintext, or key
vocabulary, and the wire round trip confirms the nested status remains inert:
no camera is selected, no enrollment exists, and no PAM service is enabled.

Camera-owning operations are deliberately not exported yet. Peer credential
resolution, local active-seat authorization, transaction ownership,
caller-disconnect cancellation, and bounded production adapters must land
before preflight, enrollment, testing, or verification can become live D-Bus
methods. Failure to start or reach this daemon does not change PAM because no
PAM integration exists or is enabled.

## Verification evidence

- Command: `cargo test -p authgated task5_tests`
- Result: passed; 2 focused tests passed, including a private D-Bus wire round trip.
- Command: `cargo fmt --all --check`
- Result: passed with no formatting differences.
- Command: `cargo test -p authgate-protocol -p authgate-camera -p authgate-vision -p authgate-vault -p authgate-test-support -p authgated -p authgate-helper -p authgatectl -p pam-authgate`
- Result: passed; 57 unit tests and 0 doc tests passed, 0 failed.
- Command: `cargo check -p authgate`
- Result: passed; the GTK crate completed the dev-profile check.
- Command: `sh Authgate/tests/validate-install-metadata.sh`
- Result: passed; the GNOME application identity and install metadata remain consistent.
- Command: `git diff --check`
- Result: passed with no whitespace errors.

## Documentation updates made

The architecture guide now records the delivered protocol-v1 read-only methods
and replaces its stale pre-ADR transport wording. The PRD, threat model,
roadmap, ADR-001, and `AGENTS.md` remain unchanged because system D-Bus and the
redacted status boundary were already required and no phase or support claim is
complete.

## Known limitations / next gate

No systemd unit, D-Bus policy, package ownership, service hardening, signal
shutdown handling, or installed system-bus smoke test is delivered here. The
system-bus connection path compiles, while transport behavior is verified over
a private peer connection; installation and system-bus activation remain a
packaging slice.

The next daemon gate is credential and local active-seat authorization with
caller-owned bounded transaction registration. Until then, the live interface
must remain read-only.
