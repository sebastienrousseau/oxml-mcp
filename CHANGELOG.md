# Changelog

All notable changes to this project are documented in this file.

The format is based on [Keep a Changelog](https://keepachangelog.com/en/1.1.0/),
and this project adheres to [Semantic Versioning](https://semver.org/spec/v2.0.0.html).

## [Unreleased]

### Added

- **The command line documents itself.** `oxml-mcp --completions bash|zsh|fish`
  writes a completion script and `oxml-mcp --manpage` a manual page. Both
  come from the one definition the help text is written from.
- **Releases carry programs.** Static Linux binaries (x86-64 and ARM64),
  macOS and Windows binaries, Debian packages, and recipes for Homebrew,
  Arch, Nix and RPM, all under the release's checksums and provenance.
- `make install` and `make uninstall`, honouring `PREFIX` and `DESTDIR`.
- The container image carries an SBOM and signed provenance.
- CI checks that two builds give the same bytes, that no API break goes
  unannounced, that the README's install and Quick Start run, that links
  resolve, and that the development container builds and opens in under a
  minute. `scripts/gate.sh` runs all but the container.
- `scripts/dependency-gate.py`: the set of third-party crates, actions,
  images and tools can only shrink.

### Changed

- **The documentation moved from `doc/` to `docs/`.** A link to a file
  under `doc/` on GitHub needs the new path.
- Updated `rmcp` 3.17.0, `tokio` 1.55.0 and `uuid` 1.30.0, which leave
  the lockfile six packages smaller; `taiki-e/install-action` 2.91.10
  and `github/codeql-action` 4.39.7.
- The README's images are served from cloudcdn.pro.
- `docs/BENCHMARKS.md` and the README give what the benchmark measures
  today. The old figures described a JSON-RPC layer `rmcp` has replaced.
- `mcp-publisher` is pinned to v1.8.59 and checked against its SHA-256
  before it runs.

## [0.0.22] - 2026-12-09

### Changed

- Depends on the published oxml and xmlschema 0.0.22 (`=0.0.22`), the family's
  release this crate ships with. oxml 0.0.22 fixes GHSA-jxm2-mmgm-ggm5:
  the streaming reader held memory in proportion to the number of
  distinct names in a document.

## [0.0.21] - 2026-12-08

### Added

- **Repository files for contributors and verifiers:** `AGENTS.md`,
  `SUPPORT.md`, `DEVELOPMENT.md`, `.editorconfig`, a local-only
  pre-commit config, a dev container, `KEYS.asc` with the signing keys'
  fingerprints, and `doc/VERIFYING.md`, whose tag, checksum and
  provenance steps were run against v0.0.20. `SECURITY.md` states the
  support period.
- **REUSE-style licensing checked:** every Rust, Python and shell file
  carries an SPDX header, and `scripts/check-spdx.py` enforces that and
  the texts in `LICENSES/` in the gate and CI.

### Changed

- Depends on the published oxml and xmlschema 0.0.21 (`=0.0.21`), the family's
  release this crate ships with. oxml 0.0.21 fixes GHSA-ccjf-58vf-f66c
  (CVE pending): denial of service through `<!ATTLIST>` defaults,
  quadratic entity expansion and deep serialisation.
- **Lockfiles moved off the yanked serde 1.0.229** (and its `serde_core`
  and `serde_derive`) to 1.0.230, which `cargo deny` required.
- The ClusterFuzzLite base image moves to its current digest.
- `rmcp` moves from 3.12.0 to 3.12.1 in both lockfiles.
- `.github/allowed_signers` trusts the CachyOS workstation's ED25519
  key (`SHA256:6ikFVl77+EMgfPWWJIlHX5RFh3JMONgPABu/dT6nir8`), and every
  entry names the GitHub noreply address. Earlier tags still verify.
- `serde_json` moves from 1.0.154 to 1.0.157 in both lockfiles, and
  `Cargo.toml` requires 1.0.157, so no version affected by
  RUSTSEC-2026-0649, RUSTSEC-2026-0650 or RUSTSEC-2026-0659 resolves.

## [0.0.20] - 2026-12-05

### Added

- **Fuzzing on every pull request.** ClusterFuzzLite builds the fuzz
  targets from `.clusterfuzzlite/` and fuzzes the code a pull request
  changes for five minutes, starting from the tracked seeds.
- **The gate replays the fuzz seeds.** `make fuzz-replay`, also a step
  of `scripts/gate.sh`, runs every tracked seed through its target on
  the stable toolchain, without cargo-fuzz, so an input that once
  found a bug stays checked.

### Changed

- Depends on the published oxml and xmlschema 0.0.20 (`=0.0.20`),
  the family's release this crate ships with.
- The ClusterFuzzLite base image moves to its current digest.

### Fixed

- `glama.json` names all five tools; its description listed four and
  left out `xml_format`.

## [0.0.19] - 2026-12-03

### Changed

- **No personal email address.** Security and conduct reports go
  through GitHub's private vulnerability reporting, and the Cargo
  `authors` field and SPDX headers name the GitHub noreply address.
  `.github/allowed_signers` keeps the original key's principal, so the
  0.0.17 tags still verify.
- **Provenance on the release page.** Each GitHub release attaches the
  build's SLSA attestation as `oxml-mcp-<version>.sigstore.json` (check it
  with `gh attestation verify <file> --bundle`) and its in-toto envelope
  as `oxml-mcp-<version>.intoto.jsonl`. The Checksums block lists every
  attached asset; it used to leave out the `.sha256` file.
- **Scorecard can read branch protection.** The Scorecard analysis uses
  a read-only `SCORECARD_TOKEN` when the secret is set, so the
  Branch-Protection check no longer ends in an internal error.
- **CI on the latest actions and tools.** Every pinned action and
  CI-installed tool moves to its latest release (codeql-action 4.39.5,
  install-action 2.90.12, cargo-deny-action 2.1.5, cargo-audit 0.23.0,
  cargo-llvm-cov 0.9.2 and others), the same in every family repository.
- **Built on the family's 0.0.19.** The `oxml` and `xmlschema` pins move
  from `=0.0.18` to `=0.0.19`, published on crates.io, so every
  member of the suite ships the same version.

## [0.0.18] - 2026-12-03

### Added

- **Markdown lint.** markdownlint-cli2 runs in CI (`markdown` job), in
  `scripts/gate.sh` and as `make markdown`, with the rule exceptions
  and their reasons in `.markdownlint-cli2.jsonc` (ADR 0003).
- **Decision records** for the Markdown lint dependency (ADR 0003)
  and Scorecard publication (ADR 0004).

### Changed

- **Release tags may be signed with the maintainer's Secretive key.**
  `.github/allowed_signers` lists it beside the original ED25519 key,
  and the trust test proves an ECDSA signer verifies.
- **The OpenSSF Scorecard score is published.** The workflow uses
  `ossf/scorecard-action` pinned by commit SHA in a job that passes the
  publishing service's checks; the README shows the template's score
  badge (ADR 0004).
- **The README links the family manual** at
  <https://oxmllib.com/mcp/>.
- The publish dry-run fixture, the bug report template's version
  placeholder, `server.json`, `glama.json` and the README install lines
  move to 0.0.18.
- **Built on the family's 0.0.18.** The `oxml` and `xmlschema` pins
  move from `=0.0.17` to `=0.0.18`, published on crates.io, so every
  member of the suite ships the same version.

### Fixed

- **A Finder `.DS_Store` could be published.** The `include` list in
  `Cargo.toml` packaged one from any included directory; it is now
  excluded, and `scripts/check-package.py` fails if one would ship.
- Three unlabelled code fences and a heading ending in a full stop in
  the README, a list without a blank line before it in `AGENTS.md`, and
  two `### Changed` sections under 0.0.9 in this file.

## [0.0.17] - 2026-12-02

### Security

- **Raise the `rmcp` floor to 3.12.0 and drop `chrono`.** `rmcp`
  before the patched release buffered Streamable HTTP response bodies
  without bound (RUSTSEC-2026-0462). Its default `chrono` feature
  pulled an unmaintained crate (RUSTSEC-2026-0543) for annotation
  timestamps this server never sets, so default features are now off
  in `[dependencies]` and `[dev-dependencies]`, and `chrono` is gone
  from both lockfiles. `cargo audit` and `cargo deny` are clean again.
- **Find the SSE session before parsing the body.** `POST /messages/`
  deserialized the body before looking up `sessionId`, so a caller
  with no session could still make the server parse input (CodeQL
  `rust/unsafe-deserialization`). The session is now found first; an
  unknown one is `404` with nothing parsed. The 2 MiB cap is an
  explicit `DefaultBodyLimit`, rechecked before parsing, and a body
  must be a JSON object.

- **Yanked `pin-project-lite` replaced.** Both lockfiles resolved
  0.2.17, yanked from crates.io and shipped through axum and tokio;
  they now resolve 0.2.19.

### Added

- **MCP `2026-07-28` conformance gate.** `scripts/mcp-conformance.sh`
  runs passmcp `v0.0.10` over stdio and streamable HTTP, judges each
  run by `.passmcp/policy-stdio.json` and `.passmcp/policy.json`, and
  requires `server.protocol_version` to be `2026-07-28`. It runs in
  CI (`mcp-conformance`, passmcp pinned by SHA-256), in
  `scripts/gate.sh` and as `make mcp-conformance`. ADR 0002 records
  the decision and the dependency approval.
- **Complexity ratchet.** `scripts/check-complexity.py` (the same
  script as `oxml`, using `rust-code-analysis-cli` 0.0.25) holds every
  function to cyclomatic 10, cognitive 15, Halstead difficulty 30 and
  60 lines; `complexity-baseline.tsv` records the one existing
  offender and may only shrink. CI job `complexity`, `make complexity`.
- **README template check.** `scripts/check-readme.py` and CI job
  `readme` hold `README.md` to the portfolio template's headings.
- Issue and pull request templates.

### Changed

- **Malformed JSON over streamable HTTP is `400` with `-32700`.**
  `rmcp` 3.12 answers a JSON-RPC parse error instead of a bare `415`.
- **README follows the portfolio template.** Same content, regrouped
  under the template's headings, with Requirements, MCP conformance
  and Stability guarantees sections added.
- **The HTTP+SSE transport is documented as deprecated**, per the MCP
  specification (SEP-2596). It is kept for hosts that need it.
- **cargo-deny runs on the pinned toolchain.** `rust-version: 1.98.0`
  on both `cargo-deny-action` steps ends the "override toolchain ...
  is not installed" errors inside the action's container.
- **Dependencies.** `uuid` 1.29.3, `docker/login-action` 4.8.0,
  `EmbarkStudios/cargo-deny-action` 2.1.4, `taiki-e/install-action`
  2.90.10, and the CodeQL actions group.
- **Ecosystem release cycle v0.0.17.** The oxml suite re-syncs at one
  version. Package, fuzz harness, and MCP registry descriptors
  (`server.json`, `glama.json`) align at `0.0.17`; the `oxml` and
  `xmlschema` pins move from `=0.0.13` and `=0.0.14` to the published
  `=0.0.17`, with both lockfiles regenerated from the registry.

## [0.0.16] - 2026-11-06

### Security

- **Check `Host`, `Origin` and `Content-Type` on the HTTP transports.**
  The HTTP+SSE transport served any request that reached the socket,
  so a page that rebound its own name to `127.0.0.1` could open `/sse`
  and post JSON-RPC to `/messages/`. Both SSE routes now refuse a
  foreign `Host` or a non-local `Origin` (`403`), and the message
  route refuses anything but `application/json` (`415`). Streamable
  HTTP now refuses a non-local `Origin` too.
- **Cap live sessions.** Both HTTP transports hold at most
  `--max-sessions` sessions at once (64 by default). SSE answers a
  stream past the limit with `503`; streamable HTTP refuses to create
  the session.

## [0.0.15] - 2026-11-01

### Changed

- **Upgrade to `oxml` 0.0.13 and `xmlschema` 0.0.14.** Advance exact core
  parser and XSD validator pins to `oxml = "=0.0.13"` and
  `xmlschema = "=0.0.14"`, and align package, fuzz harness, and MCP registry
  descriptors (`server.json`, `glama.json`) at `0.0.15`.

## [0.0.14] - 2026-11-01

### Changed

- **Container registry publishing workflow.** Advance `docker/login-action`
  from `4.6.0` to `4.7.0` (`81c6f93d4bc991e510b342a00b419b3bb4efc5c6`) in
  `.github/workflows/publish-mcp.yml`.
- **Ecosystem release cycle v0.0.14.** Align package, fuzz harness, and MCP
  registry descriptors (`server.json`, `glama.json`) at `0.0.14`.

## [0.0.13] - 2026-10-31

### Security

- **Resolve `RUSTSEC-2026-0386` in `fuzz/Cargo.lock`.** Upgrade `tokio` from
  `1.53.2` to `1.54.1` in the fuzz workspace lockfile and enforce
  `cargo audit --deny warnings` across both `Cargo.lock` and
  `fuzz/Cargo.lock` in `.github/workflows/security.yml`.

## [0.0.12] - 2026-10-31

### Changed

- **Upgrade to `oxml` 0.0.12, `xmlschema` 0.0.13, and `rmcp` 3.6.0.**
  Align package, MCP registry, and fuzz harness metadata at `0.0.12` and
  refresh root and fuzz lockfiles (`schemars` 1.2.3, `uuid` 1.28.0,
  `serde_json` 1.0.154).
- **Automated GitHub release pipeline.** Add the `release-page` workflow
  job to verify the published crates.io archive, generate CycloneDX SBOMs
  and SHA-256 checksums, and attach SLSA build provenance attestations.
- **Scorecard pull-request SARIF parity.** Normalize `pull_request`
  Scorecard SARIF output so `supply-chain/branch-protection` and
  `supply-chain/online-scm` configurations are always reported.
- **CI and release action updates.** Advance `Swatinem/rust-cache` to
  v2.9.3, `taiki-e/install-action` to v2.88.0, `github/codeql-action` to
  v4.39.1, and `rust-lang/crates-io-auth-action` to v1.0.6.

## [0.0.11] - 2026-10-17

### Changed

- Pin Scorecard execution by verified container digest and disable public
  results publication. Retain SARIF artifacts, categorize posture findings
  in GitHub code scanning, and display workflow status instead of a score.

- Permit NCSA only for libfuzzer-sys 0.4.13 in the fuzz workspace;
  retain the root license policy and check both graphs in CI.
- Require an annotated tag signed by the approved public key, with the
  exact project/version subject, and use crates.io Trusted Publishing
  instead of a stored publishing token. Registry configuration still
  requires independent confirmation before tagging.

- Align unpublished harnesses at 0.0.11 and match example coverage to
  exact source paths, with negative regression contracts in local/CI gates.
- Wait for all actual release prerequisites before compiling, propagate
  publication failures and keep the laptop helper dry-run-only.

- Bound stdio lines at 16 MiB before SDK buffering and collected query
  text at the default string-byte budget before each append.
- Require rmcp 3.5.1 or newer and assert the handshake-capable protocol
  revision separately from the stateless revision.
- Integrate the closed Docker buildx/build-push action updates.
- Make `make check` run the full gate and keep laptop packaging dry-run-only.
- Apply explicit untrusted-document resource limits at the application
  boundary; query frontends also use per-call XPath evaluation budgets.

- Align the publishable package and family dependencies at 0.0.11,
  refresh root/fuzz lockfiles, and retain Rust 1.89.0 as the minimum.
- Validate closed issue/dependency changes against current sources and
  use pinned compiler, coverage, fuzz and audit tools in CI.

- **Breaking: the MSRV is now Rust 1.89.0** (was 1.88.0), one floor
  shared with the maintainer's other Rust crates.
- **The MSRV job checks its toolchain first.** It already set
  `RUSTUP_TOOLCHAIN`; it now also asserts `rustc --version` before
  building.

## [0.0.10] - 2026-10-05

### Changed

- **Upgrade to `oxml` 0.0.10 and `xmlschema` 0.0.10.** XPath predicates now
  apply per context node (`//row/cell[1]` returns one cell per row), filter
  expressions such as `(//a)[1]` parse, and relational comparisons on
  node-sets are existential, as XPath 1.0 specifies.
- **XPath expressions from the client are budgeted.** `xml_query` compiles
  with `Limits::strict()`: at most 1,000 operators and 32 nesting levels.
  A deeper expression is a tool error instead of a server crash.
- **Ecosystem release cycle v0.0.10.** Begin next iteration cycle across the
  entire lockstep suite.
- **Documentation migration.** Migrated website and rendered manual to
  `oxmllib.com/mcp` (`oxmllib.github.io`) using the Lucid SSG theme.

## [0.0.9] - 2026-10-04

### Added

- **Terminal demo animation.** `.github/demo.gif` generated via VHS (`.github/demo.tape`) with `make demo` target.
- **Developer Makefile.** Standardized developer targets for `all`, `check`, `clippy`, `test`, `fmt`, `doc`, `gate`, `demo`, and `clean`.
- **Dual licensing.** Complete Apache-2.0 and MIT license texts under `LICENSES/` and aligned manifest declarations.
- **Agent guidelines.** Standardized `AGENTS.md` documenting invariants and verification gates.
- **Three transports from one command line.** `oxml-mcp` speaks stdio
  as before; `oxml-mcp --transport streamable-http --host 127.0.0.1
  --port 8000` serves `/mcp`; `oxml-mcp --transport sse --port 8001`
  serves the older HTTP+SSE transport at `/sse` and `/messages/`.
  `--version` and `--help` exist. The transport layer is
  `src/transport.rs`, one file shared verbatim with the other Rust
  servers of the suite. See
  [ADR 0001](docs/adr/0001-three-transports-one-command-line.md).

- **Both current MCP revisions.** `2025-11-25` (`initialize`,
  `Mcp-Session-Id`) and `2026-07-28` (stateless, `server/discover`,
  per-request `_meta`, mirrored routing headers) on the one streamable
  HTTP endpoint, and over stdio. Older revisions back to `2024-11-05`
  are accepted from a client that asks for them.

- **Structured results and annotations.** Every tool declares an
  `outputSchema` and returns its answer as `structuredContent` beside
  the text; every tool is annotated read-only, idempotent and
  closed-world. A schema violation keeps its violations in the
  structured half. The library exposes the outputs as `QueryOutput`,
  `ValidateOutput`, `CheckOutput` and `InspectOutput`.

- **Directory listings.** `server.json` for the MCP registry and
  `glama.json` for Glama, an OCI image built and pushed to
  `ghcr.io/sebastienrousseau/oxml-mcp` on every release tag, and a
  workflow that publishes the registry entry from the tag. Until now the
  server could only be found on crates.io, which no MCP directory reads.
  `scripts/check-mcp-manifests.sh` keeps both manifests on the crate's
  version.

### Changed

- **Upgrade to `oxml` 0.0.9 and `xmlschema` 0.0.9.** Accelerated XML
  parsing with chunked SWAR scanning and generational arena slot
  recycling.

- **The protocol is the official SDK's.** `rmcp` 3.4 replaces the
  hand-written JSON-RPC loop. The four tools are unchanged in name,
  arguments, descriptions and wording; what changed is around them.
  A stdio client must now open with the handshake (or, in the
  stateless revision, name its protocol version in `_meta`) before
  its first request. A missing or mistyped argument is an `isError`
  result naming the field, rather than a tool that ran on an empty
  string. An unknown tool is an `isError` result naming the four that
  exist, rather than `-32602`: the stateless HTTP revision carries
  that code as an HTTP 400, which a model never reads. A line that is
  not JSON draws no reply over stdio and `415` over HTTP; the session
  survives either way.

- The crate depends on `rmcp`, `tokio`, `axum` and `serde`. The
  minimum supported Rust version is 1.88.

- The example scripts open every session with the handshake; the
  benchmark measures the four tools against the parse they wrap; the
  fuzz target feeds arbitrary documents, expressions and schemas to
  the tools.

### Removed

- `oxml_mcp::handle_line` and `oxml_mcp::serve`. The library is the
  four functions and `XmlServer`.

## [0.0.8] - 2026-08-29

### Fixed

- **Malformed replies on large numbers.** A numeric literal too large
  for an `f64` became infinity and was serialised as a bare `inf`
  token, which is not JSON: a client parsing the reply failed on it.
  Out-of-range numbers are now rejected with an error. The fix came
  with the move to `oxml-json`, whose fuzz target asserts the round
  trip that would have caught it.

- **`examples/run-all.sh` named the examples it ran**, so an example
  added later was never run. These examples assert rather than print,
  which made an unrun one a check that had silently stopped checking.
  It now finds them, and an empty result is an error rather than a
  quiet pass.

### Changed

- JSON moved out to `oxml-json`, so the MCP server and the language
  server share one implementation rather than two that could disagree.

### Security

- A fuzz target over the JSON-RPC handler, every action pinned by
  commit SHA, `cargo audit` and `cargo deny` actually running (the
  badge claimed they did; they did not), branch coverage gated, CodeQL
  added, and the DCO enforced.

## [0.0.7] - 2026-08-28

### Changed

- Built on oxml 0.0.7 and xmlschema 0.0.7. The suite ships one version
  number across all six crates.

### Added

- **A library target.** The protocol handling that filled
  `src/main.rs` now lives in `src/lib.rs`; the binary supplies stdin
  and stdout and nothing else. `serve` is generic over its two ends,
  so a test or a benchmark can drive the real loop through an
  in-memory pipe.

- `benches/protocol.rs`, measuring latency per request. It exists to
  answer one question -- how much of a tool call is this crate rather
  than `oxml` -- and the answer is roughly 10-25% on a 200 KB payload,
  a few microseconds on a small one.

  The first version of that comparison timed the two in separate loops
  and reported `xml_validate` as *faster than the parse it contains*.
  Consecutive runs on a busy machine disagree by more than the effect,
  so the measurement is now paired: both alternate inside one loop.

- `tests/serve.rs`, covering what a real pipe will not produce on
  demand -- a writer that starts failing mid-session, input that stops
  mid-line, a malformed line followed by a good one.

- An **Examples** job in CI. README.md and doc/TESTING.md both said the
  examples ran there; nothing ran them.

### Fixed

- doc/TESTING.md quoted 48 tests and oxml's conformance as 2,394 of
  2,557. It is 57 and 2,557 of 2,557.

## [0.0.6] - 2026-08-26

### Changed

- Built on oxml 0.0.6 and xmlschema 0.0.6. The suite ships one version
  number across all six crates.

  xmlschema 0.0.6 is the substantial half of this release: its W3C
  conformance pass rate moved from 71.7% to 95.6%, and its coverage of
  the suite -- the share of tests that produce an answer meaning
  anything -- from 27.0% to 87.6%. Schemas this crate previously read
  as valid, and did not enforce, are now either enforced or reported
  as unenforceable.

## [0.0.5] - 2026-08-24

### Changed

- Built on oxml 0.0.5, which completes `XPath` 1.0: all thirteen axes
  and all 27 functions.

  **One behaviour change reaches expressions passed through this
  crate.** A function name outside the specification's library, or a
  call with the wrong number of arguments, used to compile and evaluate
  to an empty node-set. Both are now compile errors, reported with an
  offset. `starts-with("abc")` answered `true` before, because the
  absent argument read as the empty string.

  Six functions that previously answered `""` now work:
  `substring-before`, `substring-after`, `translate`, `name`, `id` and
  `lang`. So do the `following`, `preceding` and `namespace` axes.

## [0.0.4] - 2026-08-24

### Added

- `namespaces` on `xml_query`, and namespaces reported by
  `xml_inspect`. oxml 0.0.4 resolves prefixes in `XPath` name tests
  instead of matching on the local part alone, so a prefixed expression
  needs a binding.

## [0.0.3] - 2026-08-22

### Added

- Initial release. Model Context Protocol server exposing oxml's XML parsing, XPath and XSD validation
- Tracks the version line of the [`oxml`](https://github.com/sebastienrousseau/oxml)
  core, so a given version of any suite member is built and tested against
  the matching core.

[0.0.3]: https://github.com/sebastienrousseau/oxml-mcp/releases/tag/v0.0.3
