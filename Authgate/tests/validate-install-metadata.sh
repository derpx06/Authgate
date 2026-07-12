#!/bin/sh
set -eu

cd "$(dirname "$0")/.."

app_id='org.authgate.Authgate'
resource_path='/org/authgate/Authgate'

fail() {
  printf '%s\n' "metadata validation failed: $*" >&2
  exit 1
}

require_file() {
  test -f "$1" || fail "missing $1"
}

require_text() {
  file=$1
  text=$2
  grep -F -- "$text" "$file" >/dev/null || fail "$file does not contain $text"
}

require_file "data/$app_id.desktop.in"
require_file "data/$app_id.metainfo.xml.in"
require_file "data/$app_id.gschema.xml"
require_file "data/$app_id.service.in"
require_file "data/icons/hicolor/scalable/apps/$app_id.svg"
require_file "data/icons/hicolor/symbolic/apps/$app_id-symbolic.svg"
require_file "$app_id.json"

require_text src/config.rs "pub const APP_ID: &str = \"$app_id\";"
require_text src/config.rs "pub const RESOURCE_BASE_PATH: &str = \"$resource_path\";"
require_text "data/$app_id.desktop.in" "Icon=$app_id"
require_text "data/$app_id.metainfo.xml.in" "<id>$app_id</id>"
require_text "data/$app_id.metainfo.xml.in" "<launchable type=\"desktop-id\">$app_id.desktop</launchable>"
require_text "data/$app_id.gschema.xml" "schema id=\"$app_id\" path=\"$resource_path/\""
require_text "data/$app_id.service.in" "Name=$app_id"
require_text "$app_id.json" "\"id\" : \"$app_id\""
require_text "$app_id.json" "--system-talk-name=org.authgate.Authgate1"
require_text src/authgate.gresource.xml "prefix=\"$resource_path\""

if rg -n 'authgate\.derpx06\.com|/authgate/derpx06/com|example\.org|Keep the summary|No description|Developer name' \
  --glob '!tests/**' --glob '!target/**' .; then
  fail 'legacy identity or placeholder metadata remains'
fi

if rg -n "run_command\(|'cp'|\"cp\"|'&&'|\"&&\"" src/meson.build; then
  fail 'Meson mutates source files or embeds shell operators in a command array'
fi

validation_dir=$(mktemp -d)
trap 'rm -rf "$validation_dir"' EXIT HUP INT TERM
cp "data/$app_id.desktop.in" "$validation_dir/$app_id.desktop"
cp "data/$app_id.metainfo.xml.in" "$validation_dir/$app_id.metainfo.xml"
cp "data/$app_id.gschema.xml" "$validation_dir/"

desktop-file-validate "$validation_dir/$app_id.desktop"
appstreamcli validate --no-net "$validation_dir/$app_id.metainfo.xml"
glib-compile-schemas --strict --dry-run "$validation_dir"
json-glib-validate "$app_id.json"

printf '%s\n' 'Authgate install metadata is internally consistent.'
