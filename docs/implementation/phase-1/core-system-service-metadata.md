# Core System-Service Metadata

Status: verified
PRD: FACEUNLOCK-001 sections: Product and support boundary; Packages and supply chain; Privilege separation and public interfaces
Plan: Phase 1 installable daemon service inputs before native distro recipes

## Delivered behavior

`packaging/core/` now defines four distro-neutral `authgate-core` inputs:

- `authgated.service` is a systemd `Type=dbus` service for
  `org.authgate.Authgate1`, running `/usr/libexec/authgated` as root;
- `org.authgate.Authgate1.service` delegates D-Bus activation to systemd and
  cannot directly execute the daemon outside the unit;
- `org.authgate.Authgate1.conf` allows root to own the name and allows local
  clients only the current redacted read-only protocol methods plus D-Bus peer
  and introspection interfaces;
- `install-manifest.txt` records fixed destinations and contains no PAM path or
  activation mutation.

The unit creates mode-0700 runtime and state directories with a 0077 umask. It
uses read-only system files, protected home/kernel/control-group settings,
private temporary storage and networking, AF_UNIX-only sockets, restricted
namespaces/realtime/SUID behavior, native syscall architecture, and
no-new-privileges. Camera device restrictions remain evidence-gated until the
camera backend defines the minimum device contract.

## Installation behavior

These files make the read-only daemon eligible for systemd-backed D-Bus
activation when a native package installs them. They do not edit a PAM stack,
enable a face-authentication service, select or open a camera, download a model,
or create an enrollment. Debian, RPM, and Arch package recipes are not claimed
by this slice.

## Verification evidence

- Initial command: `sh packaging/tests/validate-core-service.sh`
- RED result: failed because the service unit, activation descriptor, policy,
  and manifest did not exist.
- Final command: `sh packaging/tests/validate-core-service.sh`
- GREEN result: passed. `xmllint` accepted the policy, `systemd-analyze verify`
  accepted a staged unit with the packaged executable path substituted by a
  known executable, all identity/hardening rules matched, method access was
  member-scoped, and the manifest was PAM-inert.
- Command: `systemd-analyze security --offline=yes <staged-unit>`
- Result: overall exposure 5.0 (MEDIUM) on systemd 260. This is development
  evidence, not a cross-distro certification threshold.

## Documentation updates made

The package README and architecture guide now describe the delivered service
inputs, installed paths, read-only policy, hardening, and inert behavior.

## Known limitations / next gate

Native `.deb`, RPM, and Arch recipes, package signatures, repository metadata,
package upgrade/removal tests, and disposable-VM evidence remain unimplemented.
The D-Bus policy must be extended member-by-member only when authorized
camera/enrollment methods land. Service hardening must be retested with the
selected camera, vision runtime, vault, and TPM paths.
