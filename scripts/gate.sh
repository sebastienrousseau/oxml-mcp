#!/usr/bin/env bash
# SPDX-FileCopyrightText: 2026 Sebastien Rousseau <sebastienrousseau@users.noreply.github.com>
# SPDX-License-Identifier: Apache-2.0 OR MIT
#
# Everything CI runs, locally, in the order that fails fastest.
#
# This exists because a local check that is a *subset* of CI reports
# success over the difference. In `oxml` that gap was one flag:
# `scripts/gate.sh` did not set `RUSTFLAGS`, CI did, and a build that
# only warned locally turned three jobs red on the pull request.
#
# Run it before pushing. It is slower than `cargo "+$TOOLCHAIN" test`; it is much
# faster than a round-trip through CI.
set -uo pipefail
# Resolve the repository from this script's own location, not from
# the caller's. `git rev-parse` reads the *current* directory, so
# running this by absolute path from anywhere else failed with
# "fatal: not a git repository".
cd "$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)" || exit 1

# The toolchain is named explicitly rather than left to
# `rust-toolchain.toml`. A `RUSTUP_TOOLCHAIN` in the environment
# silently overrides that file, and then the pinned version this repo
# went to the trouble of choosing is not the one running -- which is
# how a clippy lint that exists in 1.98 and not in 1.97 made a green
# local run and a red CI one.
export TOOLCHAIN="${OXML_MCP_TOOLCHAIN:-1.98.0}"
MSRV="${OXML_MCP_MSRV:-1.89.0}"
# CI sets this for every job, so a warning there is a failure. Setting
# it here is what makes this script predict CI rather than approximate
# it.
export RUSTFLAGS="${RUSTFLAGS:--D warnings}"
FAILED=()
LOG="$(mktemp "${TMPDIR:-/tmp}/oxml-mcp-gate.XXXXXX")"
trap 'rm -f "$LOG"' EXIT

step() {
  local name="$1"; shift
  printf '%-34s' "$name"
  if "$@" > "$LOG" 2>&1; then
    echo "ok"
  else
    echo "FAIL"
    FAILED+=("$name")
    tail -25 "$LOG" | sed 's/^/    /'
  fi
}

# A local per-project target-dir scheme puts a symlink at `target`, and
# a `git add -A` will commit it. `.gitignore` does not help once a path
# is tracked, and CI then cannot create its build directory on top of
# it -- every build job fails until it is removed.
step "publish helper contract" python3 scripts/test-publish-dry-run.py
step "release workflow contract" python3 scripts/test-release-workflow.py
step "fuzz license policy" python3 scripts/test-fuzz-license-policy.py
step "release trust contract" python3 scripts/test-release-trust.py
step "example coverage contract" python3 scripts/test-example-coverage.py
step "Scorecard policy" python3 scripts/test-scorecard-policy.py
step "no tracked build dir" bash -c '! git ls-files | grep -qx target'
step "fmt"            cargo "+$TOOLCHAIN" fmt --all --check
step "MCP manifests"  bash scripts/check-mcp-manifests.sh
step "clippy"         cargo "+$TOOLCHAIN" clippy --all-targets --all-features -- -D warnings
step "tests"          cargo "+$TOOLCHAIN" test --all-features
step "fuzz seed replay" bash scripts/fuzz-replay.sh
step "rustdoc"        env RUSTDOCFLAGS="-D warnings" cargo "+$TOOLCHAIN" doc --no-deps --all-features
# CI greps for this rather than trusting that it is still there. A
# crate that quietly loses the attribute keeps compiling.
step "forbid unsafe" bash -c '
  grep -rq "#!\[forbid(unsafe_code)\]" src/ || {
    echo "#![forbid(unsafe_code)] is missing"; exit 1; }'
# The examples drive the real binary over stdio and assert its
# replies. Nothing ran them until 0.0.7.
step "examples" bash -s <<'EXAMPLES'
  cargo "+$TOOLCHAIN" build --release >/dev/null &&
  OXML_MCP="$PWD/target/release/oxml-mcp" ./examples/run-all.sh
EXAMPLES
step "examples cover the API" python3 scripts/check-example-coverage.py
step "coverage 95%" cargo "+$TOOLCHAIN" llvm-cov --remap-path-prefix --all-features --fail-under-lines 95 \
  --ignore-filename-regex 'builds/cargo/package'
# What `cargo publish` would upload, and whether the assurance case in
# it describes this crate. oxml-json 0.0.8 shipped one inherited from
# oxml-lsp, claiming tests over an `analyse()` it does not have; the
# correction landed twelve minutes after the upload, and crates.io
# versions cannot be edited afterwards.
# Documented test counts against the suite that produces them. These
# decayed everywhere at once: oxml stated three different totals in
# three places, and oxml-mcp claimed 57 tests while having 40 because
# the JSON tests left with the code. A count higher than reality is a
# claim of coverage that does not exist.
step "published figures" python3 scripts/check-figures.py

step "package claims" python3 scripts/check-package.py

# The version the CI action bundles (see the `markdown` job in ci.yml).
step "Markdown lint" npx --yes markdownlint-cli2@0.24.2

# Relative links and anchors in every tracked Markdown file.
step "doc links"      python3 scripts/check-doc-links.py
# Third-party crates, actions, images and tools: the set only shrinks.
step "dependency baseline" python3 scripts/dependency-gate.py
# A break before 0.1.0 has to be announced in the CHANGELOG.
step "API breakage"   env RUSTUP_TOOLCHAIN="$TOOLCHAIN" bash scripts/check-api.sh
step "reproducible build" env RUSTUP_TOOLCHAIN="$TOOLCHAIN" bash scripts/reproducible.sh
# The GNUmakefile contract on a staged tree.
step "install and uninstall" env RUSTUP_TOOLCHAIN="$TOOLCHAIN" bash scripts/test-install.sh
step "README snippets" env RUSTUP_TOOLCHAIN="$TOOLCHAIN" python3 scripts/test-readme-snippets.py

step "MSRV $MSRV" cargo "+$MSRV" check --all-features

# The same ratchet as CI's `complexity` job: no new function over the
# ceilings, no baselined one worse.
step "complexity ratchet" python3 scripts/check-complexity.py
# SPDX header in every source file, licence texts in LICENSES/.
step "SPDX headers"   python3 scripts/check-spdx.py
# The README template check, as CI's `readme` job.
step "README template" python3 scripts/check-readme.py
# passmcp over stdio and streamable HTTP, judged by .passmcp/ and
# required to have served MCP 2026-07-28, as CI's `mcp-conformance`.
step "MCP conformance" env OXML_MCP="$PWD/target/release/oxml-mcp" \
  REPORT_DIR="$PWD/target/passmcp" scripts/mcp-conformance.sh

echo
if [ "${#FAILED[@]}" -eq 0 ]; then
  echo "all green"
  exit 0
fi
printf 'FAILED: %s\n' "${FAILED[@]}"
exit 1
