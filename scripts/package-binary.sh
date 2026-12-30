#!/usr/bin/env bash
# SPDX-FileCopyrightText: 2026 Sebastien Rousseau <sebastienrousseau@users.noreply.github.com>
# SPDX-License-Identifier: Apache-2.0 OR MIT
#
# Build oxml-mcp for one target and pack it as a release ships it: the
# binary, its manpage and completions, the licences and the README. On a
# Linux musl target it also proves the binary is static and writes a
# Debian package.
#
# Usage: scripts/package-binary.sh <target-triple> <output-directory>
set -euo pipefail
cd "$(dirname "${BASH_SOURCE[0]}")/.."

target="$1"
out="$2"
version="$(sed -n 's/^version = "\([^"]*\)"/\1/p' Cargo.toml | head -1)"
name="oxml-mcp-$version-$target"
exe=""
case "$target" in *windows*) exe=".exe" ;; esac

mkdir -p "$out"
work="$(mktemp -d "${TMPDIR:-/tmp}/package.XXXXXX")"
trap 'rm -rf "$work"' EXIT
stage="$work/$name"
mkdir -p "$stage/man" "$stage/completions"

cargo build --release --locked --target "$target"
binary="target/$target/release/oxml-mcp$exe"
cp "$binary" LICENSE-APACHE LICENSE-MIT README.md "$stage/"

# The documents are the same for every target, so a host build writes
# them: the target's own binary may not run here.
document() { cargo run --quiet --release --locked --bin oxml-mcp -- "$@"; }
document --manpage > "$stage/man/oxml-mcp.1"
for shell in bash zsh fish; do
  document --completions "$shell" > "$stage/completions/oxml-mcp.$shell"
done

if [ -n "$exe" ]; then
  (cd "$work" && 7z a -tzip archive.zip "$name" > /dev/null)
  mv "$work/archive.zip" "$out/$name.zip"
else
  tar -czf "$out/$name.tar.gz" -C "$work" "$name"
fi

case "$target" in
  *-linux-musl)
    file "$binary"
    file "$binary" | grep -Eq 'static(ally|-pie) linked' \
      || { echo "::error::$binary is not static"; exit 1; }
    python3 pkg/generate.py deb --stage "$stage" --target "$target" --out "$out"
    ;;
esac
ls -l "$out"
