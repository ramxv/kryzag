#!/usr/bin/env bash
# Prints the changelog entries for a release tag, such as v0.2.0.
# Fails if the tag doesn't match Cargo.toml or the changelog isn't ready.
# A pre-release, such as v0.2.0-beta.1, uses the Unreleased entries.
set -euo pipefail
cd "$(dirname "$0")/.."

tag=${1:?usage: scripts/release-notes.sh vX.Y.Z}
version=${tag#v}
cargo_version=$(sed -n 's/^version = "\(.*\)"$/\1/p' src-tauri/Cargo.toml | head -n 1)

fail() {
  echo "error: $1" >&2
  exit 1
}

[[ $tag == v* ]] || fail "the tag '$tag' must start with v"
[[ $version == "$cargo_version" ]] ||
  fail "the tag is $tag, but src-tauri/Cargo.toml has version $cargo_version"

section=$version
if [[ $version == *-* ]]; then
  section=Unreleased
else
  grep -qE "^## \[${version//./\\.}\] - [0-9]{4}-[0-9]{2}-[0-9]{2}$" CHANGELOG.md ||
    fail "CHANGELOG.md needs a dated heading: ## [$version] - YYYY-MM-DD"
fi

notes=$(awk -v heading="## [$section]" '
  /^## / { inside = (index($0, heading) == 1); next }
  inside
' CHANGELOG.md)
[[ -n ${notes//[[:space:]]/} ]] || fail "CHANGELOG.md has no entries under [$section]"
printf '%s\n' "$notes" | sed '/./,$!d'
