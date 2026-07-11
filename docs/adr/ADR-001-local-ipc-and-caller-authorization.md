# ADR-001: Local IPC and Caller Authorization

Status: accepted
Date: 2026-07-07
PRD reference: FACEUNLOCK-001

## Context

Authgate needs one local authenticated interface between the unprivileged GTK
app, `authgatectl`, `pam_authgate.so`, future GNOME Shell integration, and the
privileged `authgated` daemon. The interface must identify local callers,
support bounded requests and cancellation, fit Linux desktop integration, and
avoid exposing camera frames, embeddings, keys, plaintext templates, or raw
biometric scores.

The cloned prior-art projects all point toward the same integration shape:
Visage uses a daemon-owned hardware model with PAM calling the daemon over
D-Bus, Facelock documents a system-bus daemon contract, and Gaze uses D-Bus for
daemon, CLI, GUI, and GNOME Shell extension integration. Authgate keeps the
same Linux integration point but applies stricter PRD rules for active-seat
authorization, redaction, and password fallback.

## Decision

Authgate v1 will use the system D-Bus as the local IPC transport for
`authgated` public operations.

The daemon will expose redacted operations equivalent to `Status`, `Verify`,
`Enroll`, `Delete`, cancellation, and scoped preview/session management. Exact
method names and wire signatures will be defined when the daemon kernel is
implemented, using `authgate-protocol` as the source of truth.

Caller authorization requirements:

- Every call resolves the D-Bus peer credentials before performing work.
- Verification binds caller identity, requested Linux account, PAM service, and
  request expiry.
- Verification refuses SSH, remote-desktop, inactive-seat, background, and
  wrong-user contexts before opening the camera.
- Long-running operations use daemon-owned transaction IDs and explicit
  cancellation.
- PAM receives only terminal verification outcomes. Every outcome except
  `Verified` continues the normal password path.
- GUI, CLI, PAM, and GNOME Shell clients never receive raw frames, embeddings,
  keys, plaintext templates, raw liveness scores, or raw match scores.

## Evidence

- Visage prior art: system D-Bus fits daemon-owned hardware and a thin PAM
  module.
- Facelock prior art: system-bus daemon contracts are a practical Linux PAM
  integration boundary.
- Gaze prior art: GNOME Shell extension integration can call a daemon over
  D-Bus from the shell process.
- Project architecture requires `authgated` to be the only camera and template
  owner while clients remain thin and unprivileged.

## Security and recovery impact

System D-Bus gives a standard way to integrate Linux desktop clients and PAM
with a privileged daemon while keeping camera, model runtime, vault, and policy
inside `authgated`. The transport choice does not by itself grant
authorization; every security decision remains in daemon-side caller checks and
transaction policy.

PAM integration remains gated: no PAM service may be enabled until daemon
authorization, timeout behavior, rollback, repair, and password fallback are
verified in disposable VM/container tests.

## Consequences

- Real IPC implementation will add `zbus` only when the daemon kernel slice
  starts.
- GNOME Shell extension work can reuse the D-Bus integration pattern from Gaze
  while targeting Authgate-specific method names.
- A local Unix socket is not the default v1 transport, but narrowly scoped
  helper-private sockets remain possible if a later ADR proves they are needed.
- D-Bus policy files and systemd activation become part of the packaging gate.

## Validation plan

- Unit-test `authgate-protocol` redaction and verification outcome semantics.
- Unit-test daemon authorization with fake peer, seat, clock, camera, vision,
  vault, and challenge adapters before touching real hardware.
- PAM tests must prove daemon unavailable, timeout, and non-success outcomes
  continue the password path.
- GNOME/lock-screen and PAM service enablement remain disabled until rollback
  and repair tests pass in disposable environments.
