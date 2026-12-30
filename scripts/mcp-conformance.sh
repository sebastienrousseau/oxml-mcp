#!/usr/bin/env bash
# SPDX-FileCopyrightText: 2026 Sebastien Rousseau <sebastienrousseau@users.noreply.github.com>
# SPDX-License-Identifier: Apache-2.0 OR MIT
#
# MCP conformance: run passmcp against the real binary over stdio and
# streamable HTTP, judge each run against its policy in .passmcp/, and
# require that the server spoke protocol revision 2026-07-28.
#
# A policy alone cannot pin the revision: `handshake.protocol_era`
# passes for a correct 2025-11-25 server too. The report's
# `server.protocol_version` is what says which revision was served, so
# it is asserted separately.
#
# Environment:
#   OXML_MCP     the server binary (default target/release/oxml-mcp,
#                built if missing)
#   PASSMCP      the passmcp binary (default: passmcp on PATH)
#   REPORT_DIR   where the reports go (default target/passmcp)
set -euo pipefail
cd "$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"

PROTOCOL="2026-07-28"
OXML_MCP="${OXML_MCP:-$PWD/target/release/oxml-mcp}"
PASSMCP="${PASSMCP:-passmcp}"
REPORT_DIR="${REPORT_DIR:-$PWD/target/passmcp}"

command -v "$PASSMCP" >/dev/null || {
  echo "passmcp not found; install v0.0.10 (see docs/adr/0002-passmcp-conformance-gate.md)" >&2
  exit 1
}
[[ -x "$OXML_MCP" ]] || cargo build --release --locked
rm -rf "$REPORT_DIR"
mkdir -p "$REPORT_DIR/stdio" "$REPORT_DIR/http"

served_revision() {
  python3 -c 'import json,sys; print(json.load(open(sys.argv[1]))["server"]["protocol_version"])' "$1"
}

require_revision() {
  local label="$1" report="$2" got
  got="$(served_revision "$report")"
  if [[ "$got" != "$PROTOCOL" ]]; then
    echo "$label: served MCP $got, expected $PROTOCOL" >&2
    return 1
  fi
  echo "$label: MCP $got"
}

echo "== stdio"
"$PASSMCP" check --stdio --no-color \
  --policy .passmcp/policy-stdio.json \
  --report-dir "$REPORT_DIR/stdio" \
  -- "$OXML_MCP"
require_revision stdio "$REPORT_DIR/stdio/report.json"

echo "== streamable HTTP"
log="$REPORT_DIR/http/server.log"
"$OXML_MCP" --transport streamable-http --port 0 2>"$log" &
server=$!
trap 'kill "$server" 2>/dev/null || true' EXIT
# The server announces its address on stderr; --port 0 lets the
# kernel pick a free port, so parallel runs cannot collide.
url=""
for _ in $(seq 1 100); do
  url="$(sed -n 's/^listening on \(http:[^ ]*\).*/\1/p' "$log" | head -n 1)"
  [[ -n "$url" ]] && break
  sleep 0.1
done
[[ -n "$url" ]] || { echo "the server announced no address" >&2; cat "$log" >&2; exit 1; }
"$PASSMCP" check "$url" --auth none --no-color \
  --policy .passmcp/policy.json \
  --report-dir "$REPORT_DIR/http"
require_revision "streamable HTTP" "$REPORT_DIR/http/report.json"
