# FACEUNLOCK-001 — Linux Face Unlock v1

Status: ready-for-agent

Labels: ready-for-agent

## Problem Statement

Linux users lack a modern, local, and safely integrated facial-authentication system. Existing demonstrations can recognize faces, but a proper desktop authentication product must handle privileged boundaries, PAM semantics, camera ownership, model integrity, biometric-template protection, recovery from failed configuration, and the uneven behavior of Linux distributions and display managers.

The user needs a polished Linux face-unlock system that can enroll a face, verify it locally, and optionally satisfy authentication for `sudo`, supported login/lock-screen flows, and optional Polkit flows—without removing normal password authentication or risking a lockout. It must work across Debian/Ubuntu, Fedora/RHEL, and Arch-based systems; use Rust and GTK/libadwaita; be offline-first; avoid Python and cloud services; and make its security limits conspicuous rather than magical.

## Solution

Build **Face Unlock**, a modular, native Linux biometric-authentication service:

- A Rust system daemon, `authgated`, is the single owner of camera access during face-authentication, enrollment, testing, and diagnostics. It runs the complete vision pipeline, controls authentication transactions, owns the encrypted template vault, and exposes only narrow local APIs.
- A small `pam_authgate.so` asks the daemon whether one bounded authentication transaction has verified the requested local user. It never runs AI and never owns a camera.
- A GTK/libadwaita setup application manages onboarding, camera selection, enrollment, testing, security policy, diagnostics, and clearly previewed opt-in integration. It remains unprivileged and obtains camera previews only through `authgated`.
- A narrow Polkit-protected setup helper performs allowlisted package installation, model-pack installation, systemd actions, transactional PAM integration, backups, rollback, and repair. It is not a generic shell executor and never performs face verification.
- `authgatectl` provides status, diagnostics, disablement, backup restoration, and repair from a terminal or recovery session.

Face Unlock is local and offline. It stores encrypted biometric template records, never raw facial imagery by default, never silently lowers security thresholds, and always preserves a password fallback.

## User Stories

1. As a Linux desktop user, I want to install Face Unlock using native packages for my distribution, so that the system integrates with my OS instead of requiring a Python environment or an opaque updater.
2. As a Debian/Ubuntu user, I want supported package-manager installation and updates through `apt`/`dpkg`, so that the system follows my platform’s normal trust model.
3. As a Fedora/RHEL user, I want supported package-manager installation and updates through `dnf`/`rpm`, so that the system follows my platform’s normal trust model.
4. As an Arch user, I want supported package-manager installation and updates through `pacman`, so that the system follows my platform’s normal trust model.
5. As a security-conscious user, I want the core package to install without an arbitrary model download, so that application installation is predictable and auditable.
6. As a new user, I want first-run setup to identify a missing trusted model pack and guide me through an approved package-manager or signed offline installation, so that I can finish setup safely.
7. As a user, I want the GTK app to show only signed, allowlisted model-pack choices, so that I cannot accidentally install an untrusted biometric model.
8. As a user, I want to choose an enrolled camera explicitly, so that the system never guesses which camera should authenticate me.
9. As a user with multiple webcams, I want Face Unlock to use only my selected camera, so that a newly attached or maliciously substituted camera is not silently used.
10. As a user, I want the selected camera recorded by a stable hardware identity rather than a volatile `/dev/videoN` path, so that normal device enumeration changes do not break security policy.
11. As a user, I want Face Unlock to return to password authentication when my enrolled camera is unavailable or unhealthy, so that a hardware problem never locks me out.
12. As a user whose camera has changed, I want a post-login notification and deliberate recovery options, so that I can reconnect it, select a replacement, or re-enroll without surprise.
13. As a privacy-conscious user, I want the camera inactive except during an explicit enrollment, test, diagnostic, or PAM request, so that the product never becomes background monitoring.
14. As a user, I want the setup app to provide live preview only for enrollment, camera testing, and diagnostics, so that I can assess camera quality without granting the GUI uncontrolled camera access.
15. As a user, I want to select Fast, Balanced, or Strict face-authentication policy during setup, so that convenience and resistance to spoofing are an informed choice.
16. As a user, I want Balanced to be the default policy, so that passive liveness is seamless in clear cases and an active check appears only for uncertain risk.
17. As a user choosing Fast mode, I want passive liveness on every attempt with no active challenge, so that I can opt knowingly into a convenience-oriented experience.
18. As a user choosing Balanced mode, I want uncertain liveness/risk results to request a randomized short challenge, so that the system improves replay resistance without making every unlock tedious.
19. As a user choosing Strict mode, I want a randomized active challenge for every face-authentication attempt, so that I can prefer stronger assurance over speed.
20. As a user using IR/depth hardware, I want a recommended passwordless biometric path with passive liveness, so that supported hardware receives the strongest intended experience.
21. As a user using an RGB webcam, I want Convenience Mode to be disabled by default and explained plainly, so that I understand the greater photo/video replay risk before enabling it.
22. As an RGB Convenience Mode user, I want passive liveness, multiple-frame verification, high confidence thresholds, and a short request timeout, so that convenience does not mean no security controls.
23. As a high-security user, I want Strict mode to require a randomized active challenge on every face-authentication attempt while password remains available after face failure, so that stronger face checks still preserve a familiar recovery path.
24. As a user, I want password authentication to remain available in every mode and for every enabled service, so that no security setting can remove my recovery path.
25. As a user, I want to enroll only after proving my current Linux identity, so that an unattended session cannot silently receive an attacker’s face template.
26. As a root administrator, I want an explicit administrative enrollment flow for another local account, so that managed systems retain a clear accountable exception.
27. As an enrolling user, I want guided feedback through a 5–15 second multi-pose capture, so that I can provide a durable template instead of receiving unexplained failures.
28. As an enrolling user, I want real-time guidance about lighting, blur, occlusion, distance, face count, pose, and liveness, so that I can correct a problem while capturing.
29. As an enrolling user, I want enrollment to require exactly one face, satisfactory quality, enough good samples, and liveness success, so that weak templates are not stored.
30. As a user, I want one encrypted template record per Linux account containing several normalized embeddings from different poses, so that verification is robust without retaining raw images.
31. As a user, I want replacement enrollment to validate a new record before atomically replacing my old one, so that a failed re-enrollment keeps the known-good template intact.
32. As a privacy-conscious user, I want raw camera frames and facial images excluded from storage by default, so that local biometric retention is minimized.
33. As a developer diagnosing an opt-in issue, I want an explicit debugging mode for encrypted diagnostic images, so that sensitive captures are never retained by accident.
34. As a user, I want templates encrypted at rest with authenticated encryption and versioned metadata, so that tampering is detectable and future migrations are possible.
35. As a user with TPM 2.0, I want the daemon’s device-specific master key sealed/wrapped by the TPM, so that offline theft has hardware-backed resistance.
36. As a user without TPM 2.0, I want a strong root-only key fallback and a clear full-disk-encryption warning, so that the product remains usable without concealing the weaker storage posture.
37. As a user, I want no decrypted template or encryption key exposed to the GTK app, so that the desktop UI is not part of the biometric secret boundary.
38. As a user, I want face verification only at the local active physical seat, so that SSH, remote desktop, inactive sessions, and background processes cannot use biometric checks as an oracle.
39. As a user, I want concurrent authentication requests serialized and bounded, so that camera contention and timing races cannot produce undefined authentication behavior.
40. As a user authenticating through PAM, I want each attempt to have a strict end-to-end timeout, so that an unavailable camera or stalled inference immediately returns control to password authentication.
41. As a user, I want timeouts, detection failure, quality failure, camera loss, failed liveness, failed challenge, and model failure to fail safely to normal password authentication, so that no condition becomes a hidden retry loop or an accidental grant.
42. As a user, I want randomized blink/head-pose challenges when risk is uncertain, so that prerecorded replay content is harder to prepare.
43. As a user, I want challenge tracking to fail safely if tracking is lost or the time budget expires, so that the system never guesses.
44. As a user, I want to enable `sudo`, supported login, supported lock screen, and optional Polkit integration separately, so that biometric authentication is limited to the services I explicitly trust it to affect.
45. As a user, I want no PAM service enabled automatically, so that installing Face Unlock does not change authentication behavior without consent.
46. As an administrator, I want to preview files/profiles, generated changes, affected services, and backup locations before a PAM change, so that privileged setup is reviewable.
47. As an administrator, I want administrator authentication through Polkit before every privileged setup or repair action, so that the GTK app itself never needs root privileges.
48. As an administrator, I want the setup helper to recognize distribution-supported PAM management mechanisms such as authselect or pam-config, so that integration respects local policy.
49. As an administrator, I want setup to refuse PAM modification unless the daemon, models, selected camera, enrollment state, and self-test are healthy, so that a broken biometric configuration is never installed.
50. As an administrator, I want every PAM edit backed up, syntactically validated, and rolled back automatically on failure, so that password-only authentication survives unexpected configuration.
51. As an administrator, I want Face Unlock never to overwrite unknown PAM configuration, remove `pam_unix`, edit unrelated entries, or leave partial configuration, so that it behaves as a safe additive integration.
52. As a user recovering from an error, I want `authgatectl doctor`, `disable`, `restore-backup`, and `repair`, so that I can inspect or restore a password-only system without editing PAM by hand.
53. As a user, I want daemon health shown consistently in GTK diagnostics and `authgatectl doctor`, so that graphical and CLI support surfaces agree.
54. As a user, I want diagnostics to report selected camera identity, serial/model, connection type, camera status, model/runtime health, template presence, and last successful verification, so that I can reason about readiness without exposing biometric secrets.
55. As a user, I want model/runtime/camera self-tests before service enablement, so that configuration checks test the real authentication path rather than only file presence.
56. As a maintainer, I want published hardware-tier benchmarks rather than universal-accuracy claims, so that performance and security promises remain honest across cameras and CPUs.
57. As a user on a supported mid-range x86_64 system, I want p95 verification below 1.5 seconds after camera warm-up and resident memory below 350 MB, so that face authentication feels practical.
58. As a user, I want matching and liveness thresholds documented per security mode and calibrated to a stated false-accept target, so that convenience does not silently alter the assurance claim.
59. As a maintainer, I want false-reject performance tracked across lighting, glasses, skin tones, and camera classes, so that quality is evaluated beyond a single favorable benchmark.
60. As a contributor, I want clear module and protocol boundaries, so that camera, vision, cryptography, policy, PAM, GUI, and package integration can be changed or tested independently.

## Implementation Decisions

### Product and support boundary

- The public product name is **Authgate**. The GTK application ID is
  `org.authgate.Authgate`; the privileged daemon's distinct system D-Bus name
  is `org.authgate.Authgate1`.
- v1 targets Debian/Ubuntu, Fedora/RHEL, and Arch-based systems through native packaging. It does not promise one universal PAM file layout.
- Certified v1 integration targets are `sudo`, GNOME/GDM login and lock screen, and KDE/SDDM login and lock screen. LightDM is supported only where a tested distro-specific profile exists; other display managers/lockers may use documented PAM profiles but are not a certification promise.
- v1 runs on x86_64 laptops/desktops with CPU-only inference and V4L2/UVC camera support. IR/depth is a supported optional path when exposed through a supported Linux camera interface. GPU, ARM, proprietary driver, and vendor-specific acceleration support are extension tracks, not v1 requirements.
- Authentication is local-active-seat only. Requests from SSH, remote desktops, inactive seats, background sessions, or nonlocal contexts are refused without touching the camera.

### Packages and supply chain

- The required **Core Package** contains the GTK/libadwaita app, Rust daemon, PAM module, Polkit helper, CLI, systemd unit, configuration, logging, and repair tooling.
- The required **Vision Runtime Package** contains ONNX Runtime, camera backend, preprocessing, and shared runtime libraries.
- A **Model Pack** is independently versioned and optional at initial core installation but required before enrollment/authentication. It contains a detector, recognizer/embedding model, liveness model, and signed manifest.
- **Hardware Extensions** are optional packages for IR support, vendor optimizations, and later plugins.
- Only signed distro packages or explicitly approved signed offline bundles may install runtime dependencies, models, or extensions. The GTK app never downloads arbitrary models and never implements a generic updater. It may notify users that native package-manager updates are available.
- Models are selected by benchmark and acceptance criteria, not by an irrevocable brand name. Candidate lightweight ONNX models may include SCRFD-small, YuNet, or UltraFace for detection and EdgeFace, MobileFaceNet, SFace, or small ArcFace variants for embeddings. A selected pack must meet the benchmark, compatibility, licensing, size, and liveness-validation gates below.

### Privilege separation and public interfaces

- `authgated` is a system daemon and the only camera owner. It activates the selected camera only for an active transaction, enrollment, test, or diagnostic preview; it closes it afterward.
- The GTK app never directly opens a V4L2 node. It requests a tightly scoped preview/session from `authgated` and never receives template keys or decrypted templates.
- The daemon’s logical public operations are `Verify`, `Enroll`, `Delete`, and `Status`, delivered through a local authenticated IPC contract. Verification requests carry only the necessary local-user/service/request context and are bound to the caller, active seat, and timeout. Long-running operations use cancellable transaction state rather than a global blocking call.
- `pam_authgate.so` is intentionally small. It requests one verification transaction and reports its definitive result to PAM. It contains no model, template, camera, or encryption implementation.
- The Polkit setup helper is a separate privileged boundary. It exposes only allowlisted actions: native package/model-pack installation, systemd enable/disable/restart, generated PAM integration transaction, backup/restore/repair, and constrained diagnostics. It cannot execute arbitrary shell commands, download unsigned artifacts, or perform biometric verification.
- `authgatectl` is a thin, safe administrative/client surface for `status`, `doctor`, `disable`, `restore-backup`, and `repair`.

### Daemon module boundaries

- **Camera manager:** resolves the enrolled persistent camera identity; enforces active-seat-only access; serializes camera ownership; performs camera health checks; starts/stops hardware capture; and exposes no permanent background stream.
- **Vision pipeline:** performs face detection, exactly-one-face enforcement, quality evaluation, alignment, passive liveness, embedding extraction, and model-version compatibility checks. It does not decide authorization or decrypt templates directly.
- **Crypto vault:** creates and opens versioned encrypted per-user template records; obtains the TPM-wrapped/sealed or root-only installation master key; performs authenticated encryption/decryption; and deletes records/metadata/caches. It is the only component that handles plaintext embeddings.
- **Verification engine:** coordinates the transaction state machine, matching threshold, multi-frame confirmation, risk evaluation, mode policy, randomized active challenge, timeout/cancellation, audit-safe result, and return to PAM.
- **Health monitor:** reports model load status, ONNX Runtime health, selected camera availability, template presence, self-test results, and last successful verification. It powers both GTK diagnostics and `authgatectl doctor` without disclosing secrets.

### Authentication transaction

- Every PAM attempt is bounded by a strict configurable v1 timeout in the 2–5 second range; the initial implementation default and service-specific caps must be documented and benchmarked. The timer starts before camera acquisition.
- Transaction order is: PAM request → active-seat authorization → timeout creation → selected-camera acquisition → face detection → quality gate → passive liveness → embedding/face verification → risk evaluation → randomized active challenge when required → PAM result or password fallback.
- Camera loss, timeout, no/multiple faces, poor quality, model/runtime fault, passive-liveness fail, match fail, challenge fail, tracking loss, or cancellation return non-success promptly. The PAM stack then continues to its ordinary password path. The daemon never retries indefinitely and never lowers thresholds after failures.
- Face verification uses several high-quality normalized enrolled embeddings rather than a single sample. Thresholds and multi-frame confirmation are mode-specific and published with the model pack.
- **Fast:** passive liveness on every attempt; no active challenge; intended for explicit convenience use.
- **Balanced (default):** passive liveness on every attempt; randomized active challenge only for uncertain passive-liveness/risk results.
- **Strict:** passive liveness plus a randomized active challenge on every attempt; intended for high-security use and preferentially paired with IR/depth hardware.
- Active challenges are randomized from blink, left/right head turn, up/down head movement, and optional subtle smile. They must be short (target under two seconds), trackable, and fail closed.
- IR/depth devices are the recommended passwordless route and may satisfy PAM after liveness under the selected policy. RGB can satisfy PAM only after the user explicitly enables and acknowledges RGB Convenience Mode. That mode requires passive liveness, multiple-frame verification, high confidence thresholds, short timeout, clear replay-risk warning, and permanent password fallback.
- Strict strengthens each face attempt with an active challenge. A password is an alternative after face failure, not a prerequisite for starting the face attempt.

### Enrollment, template format, and privacy

- Enrollment requires the user’s current Linux password or another already-approved PAM credential. Root may enroll another user only through a distinct explicit administrative flow.
- Before candidate capture, enrollment runs a camera/model preflight and reports only redacted readiness checks and safe corrective guidance. A failed, canceled, timed-out, or refused preflight does not create or replace an enrollment.
- A guided 5–15 second session gathers one person’s high-quality samples from natural straight, left/right, up/down, and neutral-expression poses into a multi-angle candidate. It continuously evaluates exactly-one-face, face size/distance, blur, illumination, occlusion, pose, and liveness and provides real-time corrective feedback.
- The candidate must pass a bounded live candidate test before it may be committed. Only then may the daemon atomically replace the prior record. Failure discards the candidate and leaves the prior record intact.
- After commit, a separate live test must pass before any PAM service can be enabled. A failed post-commit test keeps service integration disabled and password authentication available.
- A successful enrollment produces one encrypted template record per Linux user, containing multiple normalized embeddings and metadata: schema/template version, model version, enrollment timestamp, aggregate quality score, and camera/model compatibility data as necessary. It stores no raw imagery by default.
- Re-enrollment creates, validates, and live-tests a new candidate before atomically replacing the prior record. Failure before commit leaves the prior record intact.
- Template records use authenticated encryption with a vetted implementation of AES-256-GCM or XChaCha20-Poly1305; final cryptographic primitive selection must use the Rust ecosystem’s maintained audited library and be recorded in an ADR before implementation. Format versioning is mandatory.
- Preferred key hierarchy: a random device-specific master encryption key is stored on disk only in TPM-protected wrapped/sealed form when TPM 2.0 is available. The TPM protects the key, not the templates themselves. Fallback: a strong random master key in a root-only `0600` system location; setup recommends LUKS/full-disk encryption but does not require it and displays the missing hardware-protection warning.
- The daemon alone decrypts templates. The GUI, PAM module, diagnostics, logs, and IPC clients never receive keys or plaintext templates. Debug imagery is unavailable by default and, if built, requires a deliberate opt-in with encrypted retention and documented deletion.
- Deletion removes the encrypted template record, metadata, and cached descriptors. Secure overwrite is not represented as a guarantee because modern filesystems and SSDs cannot reliably provide it.

### Camera binding and diagnostics

- Enrollment explicitly selects a camera and saves a persistent hardware identity such as `/dev/v4l/by-id` plus verified hardware metadata, never only `/dev/videoN`.
- Authentication uses that camera only. It never auto-selects an alternative on disappearance, identity mismatch, or failed health check; it fails promptly to password.
- After a successful password login, hardware-change recovery can notify the user and offer reconnect, deliberate reselection, or re-enrollment. A replacement camera alone does not require re-enrollment if the template/model remains valid.
- GTK diagnostics reports selected camera, hardware serial/model where available, connection class (USB/integrated/IR), current health, model/runtime readiness, template status, and last successful verification without exposing images or embeddings.

### PAM and recovery integration

- Every PAM service is separately opt-in: `sudo`, login, GDM, SDDM, LightDM where tested, screen lock, and optional Polkit. No service is modified on core-package installation.
- Before a privileged integration action, the helper detects distribution and available PAM-management mechanism, then confirms daemon responsiveness, model-pack installation, selected-camera health, enrollment/template state, and end-to-end self-test.
- The helper presents modified file/profile, generated diff/snippet, affected services, and timestamped backup location; it requires administrator authentication for each change.
- It uses a distribution-supported profile/configuration mechanism when available, otherwise a clearly delimited generated PAM drop-in. It must never blindly overwrite unknown configuration, remove `pam_unix`, remove password fallback, alter unrelated entries, or leave partial state.
- Integration is transactional: create backup → prepare generated change → validate syntax and safe non-destructive behavior where possible → verify daemon transaction readiness → activate. Any failure restores the prior configuration, disables the attempted Face Unlock integration, and preserves password authentication.
- `authgatectl repair` removes all Face Unlock PAM entries, restores selected or latest backups, performs required service restart actions, and returns the system to password-only authentication. `disable`, `restore-backup`, and `doctor` provide narrower recovery actions.

### Performance and quality contract

- v1 publishes a hardware-tier benchmark matrix rather than claiming universal accuracy. The baseline target is a supported mid-range x86_64 laptop CPU with CPU-only inference, p95 verification below 1.5 seconds after camera warm-up, and resident memory below 350 MB.
- Benchmarking measures end-to-end timing, model initialization, camera warm-up separately, memory, false accepts, false rejects, liveness attack outcomes, and abort/fallback behavior.
- Acceptance thresholds are documented per model pack and Fast/Balanced/Strict policy. Matching/liveness thresholds may not be quietly relaxed to improve convenience.
- Evaluation includes lighting variation, glasses, facial-hair and appearance variation where consented datasets permit, skin-tone diversity, camera class, and IR/depth versus RGB behavior. Claims must report limitations and confidence intervals where meaningful.

## Testing Decisions

### Primary testing seam

The primary seam is the daemon’s authenticated **verification transaction contract**. Tests drive requests at this boundary and observe only externally meaningful outcomes: success, rejected, unavailable, timed out, canceled, challenge-required, and health/diagnostic status. Camera, vision, crypto vault, clock, seat state, and package/PAM adapters are replaceable collaborators behind this seam. This tests policy and safety behavior without coupling tests to ML or implementation internals.

### Behavioral test layers

- **Daemon contract tests:** verify active-seat refusal, exact timeout behavior, cancellation, camera serialization, no auto-switch, correct policy-mode behavior, one-face/quality/liveness gates, challenge selection, failure-to-password result, encrypted-template lifecycle, and redacted diagnostics.
- **Vision/model-pack tests:** verify model manifest/signature policy, tensor/preprocessing compatibility, deterministic fixture behavior, quality and liveness threshold calibration, multiple-frame rules, and model/template version incompatibility handling. Real model accuracy/liveness testing uses consented/licensed data and attack fixtures; it must not be reduced to unit mocks.
- **Crypto-vault tests:** verify authenticated-encryption tamper detection, TPM/fallback key selection, root-only permission expectations, no plaintext persistence, version migration/rollback, atomic template replacement, and complete logical deletion.
- **Camera-manager tests:** use fake V4L2/device identity adapters plus hardware-in-the-loop checks to verify persistent binding, disappearance, health failure, no background capture, scoped preview cleanup, and concurrent request serialization.
- **PAM adapter tests:** test only observable PAM control behavior: daemon success/failure/unavailable/timeout maps to the intended continuation path and never removes password fallback. The PAM module must be small enough that a compact integration matrix covers it.
- **Polkit helper and PAM transaction tests:** use disposable distribution containers/VMs for Debian/Ubuntu, Fedora/RHEL, and Arch. Assert preview-before-write, authorization requirement, supported management-tool selection, backup creation, syntax validation, rollback on each injected failure, `disable`, `restore-backup`, and `repair` restoration to password-only state.
- **GTK end-to-end tests:** cover first-run dependency guidance, explicit security warnings/consent, camera select/test behavior, enrollment feedback, user-visible failure messages, service enablement preview, diagnostic status, and recovery flows. Tests assert the app never directly accesses a camera or template secret.
- **System end-to-end tests:** on supported GNOME/GDM and KDE/SDDM test images/hardware, verify opt-in `sudo`, login, and lock-screen behavior with success, password fallback, timeout, camera failure, challenge failure, and repaired state.
- **Performance/regression tests:** continuously measure baseline p95 latency and memory on representative CPU tiers. Regressions beyond agreed tolerance block release of a model/runtime pack.
- **Security and privacy tests:** confirm no raw frames, embeddings, encryption keys, or sensitive IPC fields appear in logs; fuzz IPC parsing and template metadata; test malformed signed packs; test replay-style liveness fixtures; and perform permission/privilege-boundary review.

### Test-quality rules

- Tests assert user-observable and security-relevant behavior, not private function call counts or internal data structures.
- Success is never the only tested case: every gate has timeout, cancellation, malformed input, unavailable hardware, and rollback behavior where applicable.
- Hardware and biometric datasets must be consented, licensed, access-controlled, and documented. Test reports must not expose biometric records.
- There is no existing Face Unlock codebase test prior art. The initial test harness therefore establishes the transaction contract as the highest stable seam and uses Linux VM/container PAM integration as the next highest seam.

## Out of Scope

- Removing or replacing password authentication, `pam_unix`, or any user’s ability to recover with a password.
- A guarantee that RGB camera liveness is equivalent to dedicated IR/depth hardware or specialized secure biometric sensors.
- Remote, SSH, remote-desktop, background, inactive-seat, mobile, web, cloud, or cross-device face authentication.
- Continuous surveillance, ambient face detection, background camera streaming, or raw-image retention by default.
- GPU, NPU, ARM, proprietary driver, and vendor-specific acceleration support beyond separately scoped extension packages.
- Universal support for every display manager, screen locker, PAM-management layer, camera, or biometric sensor in v1.
- Arbitrary in-app downloads, unsigned model packs, an application-owned generic updater, arbitrary root shell execution, or automatic PAM enablement.
- Nonconsensual data collection, cloud template synchronization, biometric analytics, demographic inference, emotion analysis, or identity verification beyond the current local Linux account.
- Guaranteed secure overwrite on SSDs/filesystems.
- Claiming a particular detector, recognizer, or liveness model as permanently selected before reproducible benchmark, license, maintenance, and attack-resistance review.

## Further Notes

- The project is deliberately a biometric authentication service, not a face-recognition demo. The fprintd-style daemon/PAM split is the governing architecture; Howdy is relevant prior art for Linux PAM integration but is not the implementation model.
- All user-facing documentation must accurately explain RGB Convenience Mode’s weaker replay resistance, the meaning of Fast/Balanced/Strict, the continued availability of passwords, local-only processing, and repair steps.
- System D-Bus is the accepted v1 daemon transport (ADR-001). Exact long-operation wire signatures, precise PAM control flags/profile syntax per distro/display manager, exact model-pack contents, final cryptographic crate, default numeric thresholds and time budgets, and device-specific liveness calibration remain implementation-stage decisions constrained by the mandatory contracts above. They require an ADR and benchmark/security evidence; they must not be invented ad hoc in code.
- The implementation plan should be decomposed into independently deliverable vertical slices: project/package foundation; daemon transaction and health contract; encrypted template vault; camera manager; vision/model-pack runtime; enrollment/GTK; Polkit setup and recovery; PAM integrations; distro packages; benchmark/security-release gates. A slice may not enable a PAM service until its rollback/recovery test suite passes.

## Comments

- Synthesized from the initial architecture, security, enrollment, liveness, camera, template-protection, packaging, performance, diagnostics, and recovery decisions. This PRD is the canonical v1 decision record; future changes should amend it or record a linked ADR rather than reopening the original brainstorm.
