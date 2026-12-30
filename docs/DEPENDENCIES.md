<!-- SPDX-License-Identifier: Apache-2.0 OR MIT -->

# Dependencies

oxml-mcp keeps third-party dependencies to the minimum, and the set may only
shrink. `scripts/dependency-gate.py` fails when a crate, GitHub Action,
container image or CI tool appears that is not in
`scripts/dependency-baseline.json`. Removing one always passes; run the
script with `--update` to record the smaller set. A new one needs the
maintainer's approval by name, recorded here.

## Compiled into your program

The protocol is not ours to write by hand, so this is the one member of
the family with a dependency tree of any size. `oxml` and `xmlschema`
are pinned to the exact release this one ships with.

| Crate | Why |
| :--- | :--- |
| `rmcp` | The official MCP SDK: every protocol revision, stdio and streamable HTTP ([ADR 0001](adr/0001-three-transports-one-command-line.md)) |
| `tokio`, `tokio-util` | The asynchronous runtime `rmcp` runs on, and its cancellation token |
| `axum` | The HTTP listener for the two HTTP transports |
| `futures` | The event stream of the SSE transport |
| `serde`, `serde_json`, `schemars` | Tool arguments, structured results and their JSON Schemas |
| `uuid` | Unpredictable session identifiers |

## Used only to test and release

CI's actions, images and tools are listed by name in the baseline. None
of them reaches the published crate.
