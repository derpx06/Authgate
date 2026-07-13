# Face Unlock v1 Architecture Guide

## Read this first

Face Unlock authenticates a local Linux account; it does not identify people generally, monitor a camera continuously, or replace passwords. The system must be designed so a failed biometric path is boring: PAM continues to its existing password path and the machine remains recoverable.

The requirements source is [FACEUNLOCK-001](../../.scratch/faceunlock/PRD.md). This guide translates those requirements into stable component boundaries for implementation agents.

## System map

```text
GTK/libadwaita app ── scoped local IPC ──┐
pam_authgate.so ── authenticated IPC ──┼──> authgated (system daemon)
authgatectl ────── authenticated IPC ──┘       ├─ camera manager
                                                  ├─ vision pipeline
Polkit helper <── Polkit ── GTK / CLI              ├─ verification engine
   ├─ package/model actions                        ├─ crypto vault
   ├─ systemd actions                               └─ health monitor
   └─ PAM transaction / repair
```

Only `authgated` accesses camera frames or decrypted embeddings. The GUI can render a preview only from a short-lived daemon-managed setup/test session. PAM remains deliberately tiny: it turns a daemon result into PAM control flow and does not contain models, crypto, or V4L2 behavior.

`authgatectl status` and `authgatectl doctor` use the shared blocking protocol-v1
D-Bus proxy. They verify the daemon protocol version before accepting status;
connection, method, or version failures remain generic and do not expose
transport internals or alter password authentication.

## Component contracts

### `authgated`

Runs as the privileged system service over system D-Bus, as selected by ADR-001. Protocol version 1 currently exposes only the read-only `GetProtocolVersion` and redacted `GetStatus` methods. Later camera-owning methods must bind callers to local process identity, requested Linux account, active seat, PAM service, and transaction expiry before they are exported. Long operations are cancellable transactions, not an indefinitely blocking global call.

`authgate-protocol` also contains an unexported, typed D-Bus projection for a
completed hardware-preflight report. It converts the mixed-shape domain
`CheckResult` into a uniform redacted check state plus an optional safe reason,
and preserves every named check and the terminal outcome. The crate-internal
preflight mailbox retains only this projection, never the domain report. It
adds no proxy member, daemon method, signal, policy grant, or protocol-version
change. The projection carries neither biometric material nor raw scores, and
its transaction handle remains an identifier rather than a bearer credential;
any later result/finish/cancel path must still perform the exact-owner registry
check.

`Verify` is the highest-value seam. Its observable outcomes must distinguish successful verification from rejected face/liveness, unavailable hardware, expired request, canceled request, and unavailable/not-enrolled configuration. PAM must map every non-success to continuation of normal password authentication.

Self-service setup operations require one resolved caller record whose D-Bus
UID agrees with the logind session UID and requested target UID. The session
must be local, active, attached to a non-empty physical seat, and have logind
class `user`. Greeter and lock-screen classes are not accepted by self-service;
they require separately tested PAM-service policies. Internal refusal details
map to one generic public refusal.

The system-bus resolver obtains the sender's UID and PID from
`org.freedesktop.DBus`, resolves the PID with logind's exact
`GetSessionByPID` member, and reads `Id`, `User`, `Seat`, `Class`, `Active`, and
`Remote` from that session object. A missing sender, unavailable credentials,
unknown PID/session, malformed property, or bus failure produces no caller and
cannot fall back to process environment variables or UID-only authorization.

After authorization, the daemon transaction registry binds the operation to
the caller's D-Bus unique name, UID, PID, logind session ID, physical seat,
target UID, operation kind, and monotonic expiry. Transaction IDs are
identifiers rather than bearer credentials: observe, cancel, finish, commit,
and discard paths must re-resolve and exactly match the bound caller. Expiry,
caller disconnect, session loss, or seat loss removes matching active
registrations and purges matching undelivered terminal preflight reports;
active removal trips the same cancellation flag read by the preflight and
verification state machines. The daemon samples a process-lifetime monotonic
clock under the registry state lock at registration, completion, abandonment,
and internal result take; untrusted callers cannot supply lifecycle time or
preempt between a timestamp sample and an expiry decision. Generic completed transactions are removed
without being retroactively marked canceled. A completed hardware preflight
instead moves under the same registry lock from its active entry to a volatile
terminal mailbox carrying the complete binding and only the redacted
`PreflightReport`. Its exact owner may consume that report once. A late
explicit cancellation acts only on active entries, so it cannot erase a report
whose completion already won. The daemon executable subscribes to D-Bus
`NameOwnerChanged` and logind `SessionRemoved` and `SeatRemoved` for the life
of the process. A subscription or decoding failure terminates the daemon so it
cannot continue with stale ownership coverage. Session `Active` transitions
still require revalidation at the future camera-operation boundary; no
camera-owning method is exported yet.

The current in-process hardware-preflight start seam composes those checks in
one lifecycle: it receives an explicit requested target UID, authorizes that
target against a resolved self-service caller, registers the complete
caller/seat/target binding with a daemon-supplied monotonic budget, and only
then reserves the shared camera-operation slot. The returned bound object owns
both the coordinator transaction and its registry entry. Normal completion
atomically moves that entry into the redacted, one-shot mailbox only if it
still owns the active entry; if cancellation, expiry, caller loss, session
loss, or seat loss removes the entry first, that loss wins and the operation
returns the redacted canceled outcome. Lifecycle loss also purges a completed
but untaken report. Abandonment cancels the shared token before releasing the
slot. Invalid deadlines, authorization refusal, and a busy slot leave no new
registration or lease behind. This is not yet a public D-Bus method and does
not choose a production timeout. The mailbox is crate-internal: no client can
query it or receive a completion signal. `BoundHardwarePreflight::finish`
samples the daemon-owned process-lifetime monotonic clock under the registry
state lock, as do start, abandonment, and internal owner take; no caller
supplies a lifecycle timestamp or can create a stale pre-lock expiry decision.
There is no periodic expiry driver yet. Consequently, an untaken
mailbox is purged by an explicit expiry check, lifecycle loss, or a later owner
operation that checks its expiry, not by a delivered background timer. The future
`BeginHardwarePreflight(target_uid)` operation must resolve the real message
sender and pass its requested target to this seam; the seam performs the exact
self-service target check before any registry or camera-gate work.

### Camera manager

The manager resolves an enrolled persistent identity, preferring stable V4L2 identifiers and validating hardware metadata. It never treats `/dev/videoN` as identity. It opens one selected camera only during a daemon-owned transaction and serializes access. A missing, mismatched, unhealthy, or busy selected camera becomes an unavailable result; it never falls back to another webcam.

The camera manager enforces local active-seat policy before opening hardware. It is also responsible for preview lifetime: previews are permitted only for enrollment, camera test, and diagnostics, are tied to the requesting local user/session, and are closed at operation end.

### Vision pipeline

The vision pipeline owns detector invocation, exactly-one-face enforcement, image quality assessment, alignment, passive liveness, embedding extraction, and model/template compatibility. It receives frames and returns structured observations; it does not determine PAM policy, access keys, or emit authentication success.

Model packs are versioned and signed. A model-pack manifest must identify detector, recognizer, liveness model, preprocessing contract, supported runtime version, and compatibility/version data. Candidate model names in the PRD are inputs to benchmarking, not a locked technical choice.

### Verification engine

The engine is the authentication state machine. It creates the total timeout before camera acquisition, obtains observations, applies the selected security mode, performs multi-frame embedding verification, evaluates risk, optionally runs a randomized challenge, and emits one terminal outcome.

The engine owns policy only; it requests vault operations and vision observations through interfaces. It does not read files directly or know GTK/PAM details. Any failure, timeout, cancellation, tracking loss, or uncertain challenge outcome terminates safely; it must never make a second unbounded attempt or lower a threshold.

### Crypto vault

The vault maintains one versioned encrypted template record per Linux account. A record contains several normalized embeddings and required metadata (template/schema version, model version, enrollment time, aggregate quality) but no raw photos by default. Only the vault decrypts template material.

The master key is random and device-specific. TPM 2.0, when available, protects the wrapped/sealed master key; templates remain authenticated-encrypted files on disk. Without TPM, a random master key is root-only (`0600`) and setup warns about missing hardware protection and recommends LUKS. Final AEAD primitive and Rust crate require an ADR based on maintained audited libraries.

Re-enrollment is prepare → validate → atomic replace. A failed replacement preserves the prior record. Delete removes the encrypted record, metadata, and caches; no SSD secure-overwrite guarantee is claimed.

### Health monitor

Health is a shared read-only daemon view, used by GTK diagnostics and `authgatectl doctor`. It exposes readiness, not sensitive contents: model-pack/runtime status, selected-camera identity and availability, enrollment/template presence, self-test outcomes, and last successful verification metadata subject to privacy review. It must not expose images, embeddings, keys, or confidence traces useful as an authentication oracle.

### PAM module

The module sends one daemon verification request and maps its result to the pre-designed PAM stack behavior. It must be minimally dependent, bounded, fail-safe when the daemon is absent, and incapable of modifying PAM files. Service profile syntax and control flags are distro/display-manager specific and require tested adapters; do not copy a generic snippet into all systems.

### Polkit setup helper

This is the second privileged boundary. Its verbs are explicit: install allowlisted signed packages/offline bundles, enable/disable/restart systemd units, stage/validate/apply/revert generated PAM integration, and run repair/backup restoration. Every state-changing verb requires Polkit authorization and a preview. It has no arbitrary command execution interface and never processes frames or templates.

## Verification state machine

```text
Requested
  -> active-seat check
  -> timeout starts (whole request budget)
  -> selected camera acquired
  -> exactly-one-face detection
  -> quality gate
  -> passive liveness
  -> multi-frame face verification
  -> risk evaluation
  -> [challenge if policy/risk requires it]
  -> verified | rejected | unavailable | timed-out | canceled
```

Fast uses passive liveness only. Balanced (default) invokes a randomized short challenge only in the uncertainty band. Strict requires a randomized active challenge on every face attempt; a password is an alternative after face failure, not a prerequisite for starting the face attempt. RGB Convenience Mode is disabled by default and must show its weaker replay-resistance warning; it requires passive liveness, multiple-frame confirmation, high thresholds, a short timeout, and explicit consent. IR/depth is the recommended passwordless path. All paths preserve password fallback.

## Enrollment state machine

```text
authenticated local user
  -> requested enrollment
  -> selected camera + scoped preview
  -> camera/model preflight
  -> guided one-person multi-angle capture (5–15 seconds)
  -> quality/liveness/sample sufficiency evaluation
  -> construct candidate record
  -> mandatory live candidate test
  -> atomic vault replacement
  -> post-commit live test
  -> eligible for deliberate service enablement or keep integration disabled
```

Enrollment requires the account’s existing password or another already-approved PAM credential. Root’s other-user enrollment is a separate, explicit administrative flow. Preflight and capture expose only redacted readiness and safe corrective guidance. The UI guides exactly one person through normal frontal, left/right, up/down poses and neutral expression, reporting actionable quality feedback rather than silently storing weak samples. A failed live candidate test prevents commit and preserves the prior record. A failed post-commit live test keeps PAM integration disabled; password authentication remains available.

## Package and runtime model

- The unprivileged GTK application uses application ID
  `org.authgate.Authgate`, the matching resource base
  `/org/authgate/Authgate`, and a same-named desktop launcher and session-bus
  activation service. These are separate from the privileged daemon's system
  D-Bus name, `org.authgate.Authgate1`.
- Core package: GTK app, daemon, PAM module, Polkit helper, CLI, unit/config/log/repair tooling.
- Vision runtime package: ONNX Runtime, camera/preprocessing dependencies, common runtime libraries.
- Model pack: signed versioned detector/recognizer/liveness assets plus manifest. It is optional at core installation, required for operation.
- Hardware extension: optional IR/vendor optimization support; never an implicit arbitrary plugin download.

The app can guide native `apt`/`dnf`/`pacman` actions through the privileged helper. It does not own a generic updater or retrieve arbitrary URLs.

The current distro-neutral `authgate-core` inputs place `authgated` in
`/usr/libexec`, install a `Type=dbus` systemd unit for
`org.authgate.Authgate1`, and install matching system-bus activation and policy
files. Root alone may own the name. The default policy grants local callers the
current redacted `GetProtocolVersion` and `GetStatus` methods plus standard peer
and introspection calls; it does not grant unrestricted access to future
methods. The unit creates private runtime/state directories and applies
filesystem, namespace, network, kernel, and privilege hardening without adding
PAM installation hooks.

## Delivery invariant

No package may enable a PAM service until the same release has disposable-VM tests proving that `disable`, `restore-backup`, and `repair` leave the target service password-capable. No model pack may be marketed or enabled for a security mode until it passes the defined benchmark, liveness, compatibility, and licensing gates.
