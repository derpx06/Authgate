# GTK Application Identity and Install Metadata

Status: verified
PRD: FACEUNLOCK-001 sections: Product and support boundary; Packages and supply chain; Privilege separation and public interfaces
Plan: Installable GNOME application foundation

## Delivered behavior

The unprivileged GTK starter app now uses `org.authgate.Authgate` consistently
as its GTK application ID, desktop launcher ID, session-bus activation name,
AppStream component ID, settings schema ID, icon name, and Flatpak manifest ID.
Its compiled resource base is `/org/authgate/Authgate`. The privileged daemon
keeps the separate system-bus name `org.authgate.Authgate1`.

The desktop entry, AppStream component, GSettings schema, scalable and symbolic
icons, compiled resources, D-Bus activation service, and binary are installed
through Meson. AppStream placeholder claims and screenshots were removed; the
metadata now describes only the local setup shell that exists.

## Interfaces and persistent data

`Authgate/src/config.rs` is the single Rust source for the application and
resource IDs. Meson supplies installation-dependent locale and data directories
as compile-time environment values without generating or copying a tracked Rust
source file. A small build helper invokes Cargo and copies only the completed
binary into Meson's declared output.

The GSettings schema is currently empty, so this slice creates no user setting
or persistent product data. It does not create an enrollment, template, camera
selection, service setting, or privileged configuration.

## Security and recovery behavior

The development Flatpak manifest no longer grants network access and grants
only the named `org.authgate.Authgate1` system-bus conversation needed by the
future daemon client. It does not grant direct camera-device access. The native
starter shell still performs no authentication, camera access, enrollment,
package action, PAM change, or privileged mutation.

Installation remains inert and does not enable a PAM service. Password behavior
is unchanged, and removing the starter app removes no enrollment or PAM state
because neither exists in this slice.

## Verification evidence

- Command: `sh Authgate/tests/validate-install-metadata.sh`
- Result: passed; desktop, AppStream, schema, Flatpak JSON, identity, resource, and stale-placeholder checks succeeded.
- Command: `meson setup /tmp/authgate-meson-build Authgate --wipe`
- Result: passed; Meson configured seven build targets and found all metadata validators.
- Command: `meson compile -C /tmp/authgate-meson-build`
- Result: passed; resources, translations, metadata, and the Rust GTK binary built successfully.
- Command: `meson test -C /tmp/authgate-meson-build --print-errorlogs`
- Result: passed; desktop, schema, and AppStream validation passed, 3 tests passed and 0 failed.
- Command: `DESTDIR=/tmp/authgate-install-root meson install -C /tmp/authgate-meson-build`
- Result: passed; the binary, desktop file, AppStream metadata, schema, session-bus service, resource bundle, and both icons were staged below `/usr/local`.
- Command: `cargo fmt --all --check`
- Result: passed with no formatting differences.
- Command: `cargo check -p authgate`
- Result: passed; the GTK crate completed the dev-profile check.
- Command: `cargo test -p authgate-protocol -p authgate-camera -p authgate-vision -p authgate-vault -p authgate-test-support -p authgated -p authgate-helper -p authgatectl -p pam-authgate`
- Result: passed; 55 unit tests and 0 doc tests passed, 0 failed.

## Documentation updates made

The PRD and architecture guide now own the stable distinction between the GTK
application identity and daemon bus identity. The threat model records the
development Flatpak manifest's narrow daemon bus permission and absence of
network/direct-camera permission. `AGENTS.md` includes the reusable metadata
validation command. The roadmap and ADR remain unchanged because no phase is
complete and the system-D-Bus decision was already accepted in ADR-001.

## Known limitations / next gate

This is still a starter shell. It has no first-run readiness view, daemon client,
camera/model preflight, enrollment wizard, candidate test, saved-enrollment
test, diagnostics, translations, accessibility evidence, or integration UI.
The AppStream record intentionally has no screenshots until real, representative
screens exist. Native Debian, RPM, and Arch packages and a tested Flatpak bundle
are not delivered by this slice; only the Meson install tree has been verified.
