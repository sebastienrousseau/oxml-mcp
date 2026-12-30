<!-- SPDX-License-Identifier: Apache-2.0 OR MIT -->

# 0005. Meet the L3 tier with what the repository already has

- **Status:** Proposed; accepted when the maintainer merges it
- **Date:** 2026-12-30
- **Deciders:** maintainer

## Context

The maintainer asked for every member of the oxml family to meet L3 of
the portfolio standard. That adds packaging, reproducible builds, an API
breakage check, a dependency baseline and a development container that
CI builds. The same standard allows no new dependency without approval
by name.

## Decision

- **`docs/` is the documentation root.** It was `doc/`; the family plan's
  decision D16 moves every member in the same release.
- **The command line is data.** `src/spec.rs` lists every option once.
  The help text, the manpage and the bash, zsh and fish completions are
  written from it by `src/command_line.rs`, the same file in oxml-cli,
  oxml-lsp and oxml-mcp. `clap_mangen` and `clap_complete` were not
  used: they come with `clap`, and this command line does not need it.
- **Binaries are static on Linux.** They are built for musl, so one file
  runs on any distribution. `scripts/package-binary.sh` builds them the
  same way in CI and in a release.
- **Package recipes are generated** by `pkg/generate.py` from
  `Cargo.toml`, and never committed.
- **An API break must be announced.** `cargo-semver-checks`, which oxml
  already runs, compares the library with the published version.
  `scripts/check-api.sh` fails when it finds a break and the newest
  CHANGELOG section does not say **Breaking**.
- **Reproducibility is measured.** `scripts/reproducible.sh` builds in
  two directories and compares the bytes.
- **The dependency set only shrinks.** `scripts/dependency-gate.py` is
  oxml's, unchanged; [DEPENDENCIES.md](../DEPENDENCIES.md) gives the
  reasons.
- **The development container has no features or extra actions.** It is
  one Dockerfile on a base image pinned by digest, built in CI with
  `docker build`.

## Consequences

Each of these is a job in `ci.yml` and a step of `scripts/gate.sh`,
except the container and the Debian package, which need Linux and run in
CI only. A feature powerset has nothing to combine here: the crate has
no Cargo features.

Two L3 requirements are not met by this change. An OpenSSF Scorecard of 9
needs a second person to review changes. Audited dependency provenance
(`cargo-vet`) needs audits the maintainer signs.
