#!/usr/bin/env bash
# SPDX-FileCopyrightText: 2026 Sebastien Rousseau <sebastienrousseau@users.noreply.github.com>
# SPDX-License-Identifier: Apache-2.0 OR MIT
#
# The install contract of GNUmakefile, on a staged tree: the five files
# land where a Unix system looks for them, each shell accepts its
# completion script, and uninstall leaves nothing behind.
set -euo pipefail
cd "$(dirname "${BASH_SOURCE[0]}")/.."

stage="$(mktemp -d "${TMPDIR:-/tmp}/install.XXXXXX")"
trap 'rm -rf "$stage"' EXIT
root="$stage/usr"

make -s install DESTDIR="$stage" PREFIX=/usr
"$root/bin/oxml-mcp" --version
grep -q '^\.TH ' "$root/share/man/man1/oxml-mcp.1"
bash -n "$root/share/bash-completion/completions/oxml-mcp"
grep -q '^#compdef oxml-mcp' "$root/share/zsh/site-functions/_oxml-mcp"
grep -q '^complete -c oxml-mcp' "$root/share/fish/vendor_completions.d/oxml-mcp.fish"
# zsh and fish check their own script where they are installed.
if command -v zsh > /dev/null; then zsh -n "$root/share/zsh/site-functions/_oxml-mcp"; fi
if command -v fish > /dev/null; then fish --no-execute "$root/share/fish/vendor_completions.d/oxml-mcp.fish"; fi

make -s uninstall DESTDIR="$stage" PREFIX=/usr
left="$(find "$stage" -type f)"
if [ -n "$left" ]; then
  echo "::error::uninstall left: $left"
  exit 1
fi
echo "install and uninstall agree"
