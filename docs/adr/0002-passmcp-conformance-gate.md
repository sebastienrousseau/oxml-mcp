<!-- SPDX-License-Identifier: Apache-2.0 OR MIT -->

# 0002. Gate every change on passmcp at MCP 2026-07-28

- **Status:** Accepted
- **Date:** 2026-12-02
- **Deciders:** maintainer

## Context

MCP revision `2026-07-28` removes the `initialize` handshake and
protocol sessions: every request carries its revision and the client's
capabilities in `_meta`, `server/discover` is mandatory, list results
carry `ttlMs` and `cacheScope`, and streamable HTTP requires
`MCP-Protocol-Version`, `Mcp-Method` and `Mcp-Name` headers, answers
`405` to `GET`, refuses a foreign `Origin` with `403` and mints no
`Mcp-Session-Id`. This server serves that revision through `rmcp`
(ADR 0001), and its own tests pin some of the behaviour. Nothing
checked the whole of it from the outside on every change, so an `rmcp`
update could change the wire behaviour and still pass the suite (3.12
did: an unparseable body went from `415` to `400` with `-32700`).

passmcp is the maintainer's own MCP conformance tool. It drives a
server over stdio or HTTP, runs nine phases of checks, and judges the
run against a policy file. On 2026-12-02 the maintainer asked for it to
validate this server against the `2026-07-28` standard.

## Options considered

1. Keep relying on the integration tests in `tests/http.rs` and
   `tests/serve.rs`.
2. Write a conformance harness in this repository.
3. Run passmcp in CI against the release binary, over both transports,
   with a committed policy.

## Decision

Option 3. `scripts/mcp-conformance.sh` runs passmcp over stdio and over
streamable HTTP, judges each run against `.passmcp/policy-stdio.json`
and `.passmcp/policy.json` (no failure, no warning, total score at
least 95, protocol and catalog 100, and the named header, era and
statelessness checks passing), and then requires
`server.protocol_version` in each report to be `2026-07-28`. A policy
cannot pin the revision by itself: `handshake.protocol_era` also passes
for a correct `2025-11-25` server.

CI's `mcp-conformance` job and `make mcp-conformance` run that script;
`scripts/gate.sh` runs it too.

## Dependency record (AGENTS.md §11.2)

- **Dependency:** passmcp `v0.0.10`, a CI and development tool only.
  Nothing in the crate links it and nothing ships with it.
- **Approved by:** the maintainer, by name, on 2026-12-02.
- **Why not in-house:** a second implementation of the MCP conformance
  checks would duplicate the maintainer's own tool and drift from it.
- **Publisher:** Sebastien Rousseau
  (`github.com/sebastienrousseau/passmcp`), GPL-3.0-only. It runs as a
  separate process and is not distributed with this crate.
- **Pinning:** CI downloads `passmcp_Linux_x86_64.tar.gz` from the
  `v0.0.10` release and checks its SHA-256
  (`fd9d1126...43d1977cf`) before running it. The lockfile gains
  nothing.
- **Advisory history:** none published for passmcp at the time of
  writing.

## Consequences

- A change that breaks the `2026-07-28` wire contract on either
  transport fails CI, with the passmcp report kept as an artifact.
- Moving to a newer passmcp is a deliberate change of `PASSMCP_VERSION`
  and `PASSMCP_SHA256` together, since a new release can add checks.
- The job takes about a minute per transport: passmcp's performance
  phase runs for real.
- The legacy HTTP+SSE transport (`2024-11-05`) is not checked by
  passmcp; it is deprecated by SEP-2596 and covered by `tests/http.rs`.
