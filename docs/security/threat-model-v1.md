# Face Unlock v1 Security and Privacy Model

## Security claim

Face Unlock is a local convenience/biometric factor with explicit assurance tiers. It never claims that an RGB webcam provides the same spoof resistance as IR/depth or dedicated secure biometric hardware. Password authentication remains usable in every supported configuration.

## Protected assets

- PAM account integrity: an attacker must not receive authentication success as another local user.
- Password fallback: deployment must not lock a user out or remove `pam_unix` behavior.
- Biometric templates and embeddings: confidential and integrity-protected at rest and in memory.
- Master encryption key: accessible only inside the daemon/vault boundary.
- Camera stream: used only for short authorized operations and never persistently stored by default.
- PAM configuration and backups: protected from unsafe edits and recoverable transactionally.
- Model-pack/runtime integrity: only signed/allowlisted packages/bundles are accepted.

## Trust boundaries

1. **Unprivileged desktop clients → daemon.** GTK, CLI, and PAM clients receive no frame/embedding/key access. Authenticated local IPC must identify caller and reject nonlocal/inactive-seat requests. The development Flatpak manifest grants the GTK client only the named `org.authgate.Authgate1` system-bus conversation, not network or direct camera-device access.
2. **Daemon → camera.** The daemon alone opens the persistent selected camera identity. It enforces duration, serialization, active seat, and no auto-switch.
3. **Daemon → vault/key material.** Plaintext embeddings never cross this boundary. TPM protects the master key when present; root-only fallback is explicitly weaker.
4. **User/admin → Polkit helper.** Every privileged mutation is allowlisted, previewed, authorized, validated, backed up, and rolled back.
5. **Package source → runtime/model assets.** Distro signatures or explicitly approved signed offline bundles establish integrity. No arbitrary in-app download channel exists.
6. **PAM service → daemon result.** PAM receives only a bounded transaction outcome. It must treat daemon errors as non-success and preserve its existing password route.

## Threats and mandatory mitigations

| Threat | Required response |
|---|---|
| Photo/video/replay against face auth | Passive liveness on every attempt; randomized active challenge in Balanced uncertainty and always in Strict; public RGB limitation warning; explicit RGB opt-in; password fallback. |
| Remote process abuses face verification | Local active-seat check before camera access; reject SSH, remote desktop, inactive/background sessions; bind each request to the caller's D-Bus name, UID, PID, logind session, physical seat, target UID, operation kind, and monotonic expiry; exact-owner checks guard later operations. |
| Authorized client disconnects or loses its active session/seat during capture | Long-lived D-Bus caller-disappearance and logind session/seat-removal monitors remove matching active registrations, trip the same cancellation token consumed by capture state machines before subsequent hardware work, and purge matching undelivered redacted preflight reports. Monitor failure terminates the daemon. Active-property revalidation remains required at the future camera-operation boundary. |
| Attacker substitutes another webcam | Persistent camera identity; never auto-switch; mismatch/unavailable becomes password fallback; post-login recovery is deliberate. |
| Camera hang/model stall creates denial or bypass | Whole-transaction timeout begins before camera; cancellation and terminal failure outcomes; no infinite retry or degraded threshold. |
| Weak/attacker-led enrollment | Existing account credential required; exactly one face; guided multi-sample quality/liveness gates; atomic replacement; distinct root-admin flow. |
| Stolen disk reveals templates | Authenticated encrypted template records; TPM-protected master key if available; root-only fallback plus LUKS warning; no raw frames by default. |
| Unprivileged GUI steals biometric material | GUI uses scoped daemon preview and status only; no direct camera/key/template permission. |
| PAM configuration locks user out | Per-service opt-in; preflight; preview; backups; syntax/non-destructive validation; automatic rollback; `doctor`, `disable`, `restore-backup`, `repair`. |
| Malicious package/model | Native signed package managers or verified signed local bundles only; manifest/runtime/model compatibility validation. |
| Logs become biometric leak or oracle | Structured redacted logs; never log frames, embeddings, keys, raw scores, or detailed denial reasons available to untrusted clients. |
| Race between requests | Daemon serializes camera and verification work; transaction IDs and cancellation ownership prevent request/result confusion. The in-process preflight start seam authorizes and registers before reserving the shared slot, removes a failed busy registration, and makes abandonment cancel registry state before the slot is released. A daemon-owned process-lifetime monotonic clock is sampled under the registry state lock at registration, completion, abandonment, and internal owner take, so callers cannot choose lifecycle time or race a pre-lock timestamp into a post-deadline state change. Under one registry lock, a completed preflight either loses to cancellation/expiry or moves to an exact-owner, one-shot, redacted terminal mailbox; lifecycle loss and explicit expiry purge that mailbox. It remains an internal scaffold with no public result endpoint or periodic expiry driver. |

## Explicit non-goals and residual risks

- Face authentication does not defend against an attacker who has already obtained root or can alter the running kernel/daemon.
- Fallback key protection without TPM relies materially on system permissions and disk encryption; UI must say so.
- RGB liveness remains susceptible to more capable presentation attacks than specialized hardware. Convenience Mode is a user choice, not a high-assurance claim.
- A password fallback protects availability, not an unattended unlocked session; ordinary Linux session-security guidance still applies.
- SSD secure overwrite cannot be promised. Logical deletion plus encrypted-at-rest records limits practical recovery.

## Logging and disclosure policy

Log only event category, timestamp, service class, transaction terminal state, health category, and configuration action/audit identity where appropriate. Do not log Linux facial images, frame-derived embeddings, master keys, raw liveness/match scores, challenge responses, or full camera device paths if that becomes identifying beyond diagnostic need. User-visible errors are actionable but should not reveal whether a candidate face nearly matched.

## Security review gates

Before any PAM service is declared supported: review IPC authorization, transaction state/cancellation, package/model signature flow, vault permissions, logs, PAM control behavior, rollback behavior, and hostile-camera/replay tests. Before enabling a model pack: verify license, reproducible hash/signature, preprocessing contract, latency/memory target, false-accept/false-reject reporting, liveness attack results, and mode-specific documented limitations.
