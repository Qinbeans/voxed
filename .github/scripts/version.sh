#!/bin/sh
# Prints VoxEd's version. It is set in one place, [workspace.package] in Cargo.toml, which the
# crates and the window take it from. Fails when another file has started to say its own.
set -eu
cd "$(dirname "$0")/../.."

fail() {
	echo "version.sh: $1" >&2
	exit 1
}

version=$(sed -n '/^\[workspace\.package\]/,/^\[[a-z]/s/^version *= *"\(.*\)"$/\1/p' Cargo.toml)
[ -n "$version" ] || fail "no version in [workspace.package] of Cargo.toml"
for file in crates/*/Cargo.toml src-tauri/Cargo.toml; do
	grep -qx 'version\.workspace = true' "$file" || fail "$file must say version.workspace = true"
done
# Tauri would put this one before Cargo.toml's.
for file in src-tauri/tauri.conf.json package.json; do
	jq -e 'has("version") | not' "$file" >/dev/null ||
		fail "take version out of $file: Cargo.toml is where it is set"
done
echo "$version"
