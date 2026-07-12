#!/bin/sh
set -eu

repo_root=$(CDPATH= cd -- "$(dirname -- "$0")/../.." && pwd)
unit="$repo_root/packaging/core/authgated.service"
dbus_service="$repo_root/packaging/core/org.authgate.Authgate1.service"
dbus_policy="$repo_root/packaging/core/org.authgate.Authgate1.conf"
manifest="$repo_root/packaging/core/install-manifest.txt"

for file in "$unit" "$dbus_service" "$dbus_policy" "$manifest"; do
    test -f "$file" || {
        echo "missing core service artifact: $file" >&2
        exit 1
    }
done

xmllint --noout "$dbus_policy"
staged_root=$(mktemp -d)
trap 'rm -rf "$staged_root"' EXIT HUP INT TERM
sed 's|^ExecStart=/usr/libexec/authgated$|ExecStart=/bin/true|' \
    "$unit" > "$staged_root/authgated.service"
systemd-analyze verify "$staged_root/authgated.service"

grep -Fq 'Type=dbus' "$unit"
grep -Fq 'BusName=org.authgate.Authgate1' "$unit"
grep -Fq 'ExecStart=/usr/libexec/authgated' "$unit"
grep -Fq 'NoNewPrivileges=yes' "$unit"
grep -Fq 'ProtectSystem=strict' "$unit"
grep -Fq 'ProtectHome=yes' "$unit"
grep -Fq 'UMask=0077' "$unit"

grep -Fq 'Name=org.authgate.Authgate1' "$dbus_service"
grep -Fq 'SystemdService=authgated.service' "$dbus_service"
grep -Fq 'Exec=/bin/false' "$dbus_service"

grep -Fq '<allow own="org.authgate.Authgate1"/>' "$dbus_policy"
grep -Fq 'send_member="GetProtocolVersion"' "$dbus_policy"
grep -Fq 'send_member="GetStatus"' "$dbus_policy"
if grep -Fq '<allow send_destination="org.authgate.Authgate1"/>' "$dbus_policy"; then
    echo 'D-Bus policy grants unrestricted method access' >&2
    exit 1
fi

grep -Fq '/usr/libexec/authgated' "$manifest"
grep -Fq '/usr/share/dbus-1/system.d/org.authgate.Authgate1.conf' "$manifest"
grep -Fq '/usr/share/dbus-1/system-services/org.authgate.Authgate1.service' "$manifest"
grep -Fq '/usr/lib/systemd/system/authgated.service' "$manifest"
if grep -Eq '/etc/pam\.d|pam-auth-update|authselect' "$manifest"; then
    echo 'core service install manifest must not enable or edit PAM' >&2
    exit 1
fi

echo 'Authgate core system-service metadata is valid and PAM-inert.'
