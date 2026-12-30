<!-- SPDX-License-Identifier: Apache-2.0 OR MIT -->

<p align="center">
  <img src="https://cloudcdn.pro/oxml/v1/logos/oxml.svg" alt="oxml-mcp logo" width="128" />
</p>

<h1 align="center">oxml-mcp</h1>

<p align="center">
  A Model Context Protocol server that lets a model query XML instead of
  reading it, built on <a href="https://github.com/sebastienrousseau/oxml">oxml</a>
  with zero <code>unsafe</code> code.
</p>

<p align="center">
  <a href="https://github.com/sebastienrousseau/oxml-mcp/actions"><img src="https://img.shields.io/github/actions/workflow/status/sebastienrousseau/oxml-mcp/ci.yml?style=for-the-badge&logo=github" alt="Build" height="28" /></a>
  <a href="https://crates.io/crates/oxml-mcp"><img src="https://img.shields.io/crates/v/oxml-mcp.svg?style=for-the-badge&color=fc8d62&logo=rust" alt="Registry" height="28" /></a>
  <a href="https://docs.rs/oxml-mcp"><img src="https://img.shields.io/badge/docs.rs-oxml--mcp-66c2a5?style=for-the-badge&labelColor=555555&logo=docs.rs" alt="Docs" height="28" /></a>
  <a href="https://scorecard.dev/viewer/?uri=github.com/sebastienrousseau/oxml-mcp"><img src="https://img.shields.io/ossf-scorecard/github.com/sebastienrousseau/oxml-mcp?style=for-the-badge&label=OpenSSF%20Scorecard&logo=openssf" alt="OpenSSF Scorecard" height="28" /></a>
  <a href="LICENSE"><img src="https://img.shields.io/badge/license-Apache--2.0%20OR%20MIT-blue.svg?style=for-the-badge" alt="License: Apache-2.0 OR MIT" height="28" /></a>
  <a href="#requirements"><img src="https://img.shields.io/badge/rust-1.89.0%2B-93450a.svg?style=for-the-badge&logo=rust" alt="Rust 1.89.0 or later" height="28" /></a>
  <a href="https://www.bestpractices.dev/projects/14312"><img src="https://img.shields.io/cii/level/14312?style=for-the-badge&label=OpenSSF%20Best%20Practices&logo=openssf" alt="OpenSSF Best Practices" height="28" /></a>
  <a href="https://glama.ai/mcp/servers/sebastienrousseau/oxml-mcp"><img src="https://glama.ai/mcp/servers/sebastienrousseau/oxml-mcp/badges/score.svg" alt="Glama MCP server score" height="28" /></a>
</p>

<p align="center">
  <img src="https://cloudcdn.pro/oxml-mcp/v1/images/demo-0.0.22.gif" alt="oxml-mcp answering MCP requests in a terminal" width="100%" />
</p>

---

## Contents

**Getting started**

- [Install](#install): Cargo, or the GHCR image
- [Requirements](#requirements): toolchain floor, platforms
- [Quick Start](#quick-start): three lines over stdio, no client required

**The oxml-mcp ecosystem**

- [The oxml-mcp ecosystem](#the-oxml-mcp-ecosystem): the seven crates of the oxml suite, one version

**Library reference**

- [Capabilities at a glance](#capabilities-at-a-glance): the current surface by theme
- [Ecosystem comparison](#ecosystem-comparison): other ways of putting XML in front of a model
- [Benchmarks](#benchmarks): latency per call, measured in pairs
- [Features](#features): the five tools, the protocol, errors, design, questions
- [Configuration](#configuration): clients, transports, MCP conformance
- [Examples](#examples): a full session, and every error path

**Operational**

- [When not to use oxml-mcp](#when-not-to-use-oxml-mcp): limitations
- [Development](#development): the gate, make targets, CI
- [Security](#security): guarantees and the threat model
- [Documentation](#documentation): all reference docs
- [Stability guarantees](#stability-guarantees): versioning, protocol revisions, minimum toolchain
- [License](#license)

---

## Install

### As a Rust binary

```bash
cargo install oxml-mcp --version 0.0.22 --locked
```

### As a container image

Without a Rust toolchain, the same binary ships as an image on GHCR
(the [MCP registry](https://registry.modelcontextprotocol.io/) entry
points at it):

```bash
docker run --rm -i ghcr.io/sebastienrousseau/oxml-mcp:0.0.22
```

Each release also carries static Linux binaries, macOS and Windows
binaries and Debian packages, from 0.0.23 on; see
[`pkg/`](https://github.com/sebastienrousseau/oxml-mcp/tree/main/pkg). From a checkout,
`make install PREFIX=/usr/local` installs the program with its manual
page and shell completions.

[Repology](https://repology.org/project/rust:oxml-mcp/versions) tracks which
distributions ship oxml-mcp.

---

## Requirements

- **Rust 1.89.0 or later** to build from source: the `rust-version` in
  `Cargo.toml`, which CI's `MSRV` job builds on. The repository itself
  builds with the 1.98.0 pinned in `rust-toolchain.toml`.
- **Linux, macOS or Windows.** CI runs the test suite on all three.
- **No network.** The tools never open a file or a socket; the only
  listener is the HTTP transport you start with `--transport`.

Which Rust version does what:

| Toolchain | Version | Used for |
| :--- | :--- | :--- |
| Minimum | 1.89.0 (`rust-version` in `Cargo.toml`) | The oldest that builds this crate; the MSRV job in CI builds on exactly it |
| Development | 1.98.0 (`rust-toolchain.toml`) | Every other check, in CI and in `scripts/gate.sh` |
| Nightly | 2026-10-13 | Fuzzing and branch coverage only; never needed to build |

Raising the minimum is a breaking change and is listed in the CHANGELOG.

---

## Quick Start

The server speaks JSON-RPC 2.0 over stdio, so three lines are enough to
see it work (the handshake, then a call) and no client is required:

```bash
printf '%s\n' \
  '{"jsonrpc":"2.0","id":1,"method":"initialize","params":{"protocolVersion":"2025-11-25","capabilities":{},"clientInfo":{"name":"me","version":"0"}}}' \
  '{"jsonrpc":"2.0","method":"notifications/initialized"}' \
  '{"jsonrpc":"2.0","id":2,"method":"tools/call","params":{"name":"xml_query","arguments":{"xml":"<library><book><title>Dune</title></book></library>","xpath":"//title"}}}' \
  | oxml-mcp | tail -n 1
```

```json
{"jsonrpc":"2.0","id":2,"result":{"content":[{"type":"text","text":"Dune"}],"structuredContent":{"count":1,"values":["Dune"]},"isError":false}}
```

A client supplies XML directly as a tool argument and puts only the
selected results into a model prompt. `count(//record)` returns a count
computed by the parser rather than an estimate from a pasted fragment.
The server accepts XML strings up to its strict 8 MiB source limit; it
does not open paths or fetch URLs. For day-to-day use, let a client do
the JSON-RPC: see [Configuration](#configuration).

---

## The oxml-mcp ecosystem

oxml-mcp is the MCP member of the oxml suite. Every member ships the
same version number, in steps of 0.0.1.

| Component | Purpose | Use case |
| :--- | :--- | :--- |
| [`oxml`](https://github.com/sebastienrousseau/oxml) | Parser, tree, XPath 1.0 | XML in a Rust program |
| [`xmlschema`](https://github.com/sebastienrousseau/xmlschema) | XSD validation | Checking a document against a schema |
| [`oxml-cli`](https://github.com/sebastienrousseau/oxml-cli) | The command line | Querying and formatting from a shell |
| [`oxml-wasm`](https://github.com/sebastienrousseau/oxml-wasm) | WebAssembly bindings | XML in a browser or JavaScript runtime |
| **`oxml-mcp`** | **This crate: MCP server** | **Giving a model XML tools** |
| [`oxml-lsp`](https://github.com/sebastienrousseau/oxml-lsp) | Language Server Protocol server | XML analysis in an editor |
| [`oxml-json`](https://github.com/sebastienrousseau/oxml-json) | JSON support for the language server | JSON-RPC for oxml-lsp |

---

## Capabilities at a glance

| Area | Capability | Status |
| :--- | :--- | :--- |
| Tools | `xml_query`, `xml_inspect`, `xml_check`, `xml_validate`, `xml_format` | Available |
| XPath | XPath 1.0: ten axes, 25 functions, all four value types | Available |
| Schemas | XSD validation through `xmlschema` | Available |
| Formatting | Indentation, empty-element style, minification | Available |
| Protocol | MCP `2026-07-28` (stateless, `server/discover`) and `2025-11-25`; older revisions back to `2024-11-05` on request | Available |
| Transports | stdio, streamable HTTP, HTTP+SSE (deprecated by the specification) | Available |
| HTTP hardening | `Host` and `Origin` checks, a `--max-sessions` cap, bounded request bodies | Available |
| Conformance | passmcp at `2026-07-28` on every change, over stdio and streamable HTTP | Enforced in CI |
| Input | Escaped surrogate pairs, so an emoji works from a Python client | Available |
| Isolation | No filesystem access, no network access | By design |
| Resources, prompts | Documents by path or URI | Not implemented |

---

## Ecosystem comparison

The alternatives are ways of getting XML in front of a model rather
than competing servers:

| Approach | Document size | Precision | Reaches the network |
| :--- | :---: | :---: | :---: |
| **`oxml-mcp`** | bounded by the tool call, not the context window | an XPath expression with an exact answer | **never** |
| Paste into the context | must fit, and costs tokens every turn | the model pattern-matches by eye | no |
| A filesystem or shell server | unbounded | whatever `grep` gives you | depends on the server |
| A generic HTTP fetch server | unbounded | none | **yes**, by design |

The last row is the one worth pausing on. A server that fetches is a
server that can be pointed at your internal network by a document it
was asked to read. The tools here have no code that opens a socket;
the only listener is the one you start with `--transport`, and it
only ever answers.

---

## Benchmarks

```bash
cargo bench --bench protocol
```

Latency per call, since an MCP client sends one request and waits. A
call to `xml_check` costs what the parse inside it costs: on a 185 KB
document the difference was between -2% and +3%, which is noise. See
[`docs/BENCHMARKS.md`](docs/BENCHMARKS.md), which also explains why that
comparison has to be measured in pairs.

---

## Features

### Tools

#### `xml_query`

Evaluate an XPath 1.0 expression and return the matching values.

| Argument | Type | |
|---|---|---|
| `xml` | string | The document |
| `xpath` | string | An XPath 1.0 expression |
| `namespaces` | object | Optional. Prefix-to-URI bindings for the expression |

```json
{"name":"xml_query","arguments":{"xml":"<r><t>Dune</t><t>Germinal</t></r>","xpath":"//t"}}
```

```text
Dune
Germinal
```

One value per line. Expressions returning a number, string or boolean
return that value directly, so `count(//t)` gives `2`. Every tool also
returns its answer as `structuredContent`, against the `outputSchema`
it advertises — here `{"count": 2, "values": ["Dune", "Germinal"]}`.

#### `xml_inspect`

Summarise a document's shape: root element, maximum depth, every
element name with its count, and the namespaces it uses.

```json
{"name":"xml_inspect","arguments":{"xml":"<r><t>x</t></r>"}}
```

```text
Root element: r
Maximum depth: 3
Elements:
  r: 1
  t: 1
```

**Call this first.** A model that knows the element names can write a
query that works; one that guesses writes `//item` against a document
whose elements are called `record`.

#### `xml_check`

Report whether a document is well-formed, with a line and column if it
is not.

```json
{"name":"xml_check","arguments":{"xml":"<a/>"}}
```

```text
The document is well-formed (2 nodes).
```

#### `xml_validate`

Validate against an XML Schema, returning every violation with the path
to the element it concerns.

| Argument | Type | |
|---|---|---|
| `xml` | string | The document |
| `xsd` | string | The schema |

#### `xml_format`

Format an XML document with configurable indentation (spaces) and empty
element style, or minify it.

```json
{"name":"xml_format","arguments":{"xml":"<root><item/></root>","indent":2}}
```

| Argument | Type | Default | |
|---|---|---|---|
| `xml` | string | *(required)* | The document |
| `indent` | integer | `0` | Spaces per indentation level (`0` for minified) |
| `empty_elements` | string | `"self-closing"` | `"self-closing"` (`<a/>`), `"spaced"` (`<a />`), or `"expanded"` (`<a></a>`) |

### Protocol

MCP over JSON-RPC 2.0, implemented by [`rmcp`](https://crates.io/crates/rmcp),
the official Rust SDK. Two revisions are current and both are served:
`2025-11-25`, with an `initialize` handshake, and `2026-07-28`, which
has no handshake: each request names its revision in `_meta` and
`server/discover` describes the server. Older revisions back to
`2024-11-05` are accepted from a client that asks for them.

| Method | |
| :--- | :--- |
| `initialize` | Capabilities, server info, the negotiated revision (`2025-11-25` and older) |
| `server/discover` | The same, for the stateless revision |
| `tools/list` | The five tools: input schema, output schema, annotations |
| `tools/call` | Invoke one |
| `ping` | Answered (`2025-11-25` and older) |

Every tool is annotated read-only, idempotent and closed-world, so a
client can call it without asking.

The two kinds of failure are kept apart, because MCP distinguishes
them and a model only ever sees one of them.

**A tool that ran and could not do the job** (a malformed document, an
invalid expression) is a *successful* JSON-RPC response carrying
`isError: true`. The model sees the text and can correct itself.

**A request the protocol rejects** (malformed JSON, an unknown method,
a request with an `id` but no `method`) is a JSON-RPC error with the
standard code, or an HTTP status over HTTP. Nothing ran, and the
client handles it rather than the model.

| Situation | Reply |
| :--- | :--- |
| Malformed document | `result`, `isError: true` |
| Invalid XPath expression | `result`, `isError: true` |
| Schema violation | `result`, `isError: true`, with the violations as `structuredContent` |
| Missing or mistyped argument | `result`, `isError: true`, naming the field |
| Unknown tool | `result`, `isError: true`, naming the five that exist |
| Unknown method | `error`, `-32601` |
| `id` with no `method` | `error` |
| Malformed JSON | `-32700` on HTTP `400` over streamable HTTP; skipped over stdio, the session continues |

### Errors

A malformed document is not a crash and not a protocol error:

```json
{"name":"xml_check","arguments":{"xml":"<a>"}}
```

```text
{"content":[{"text":"…not well-formed…","type":"text"}],"isError":true}
```

The model reads that text and can fix the document or tell the user.

### Design

**Five tools, not fourteen.** Every tool description is in the model's
context on every request. A server with twenty narrow tools spends more
context describing itself than a document would.

**Documents are passed as strings, not paths.** The server never opens
a file. The client decides what the model may read, which is where that
decision belongs: a server that took paths would be a way to read any
file on the machine.

**One protocol implementation, not ours.** The JSON-RPC and MCP layers
are the official SDK's. Three protocol revisions and three transports
are a protocol project, and keeping a hand-written one honest against
them is not where the value of an XML server lies. What is this
crate's own is the five functions and the text a model reads.

### Questions

#### Why does the model have to pass the whole document every time?

Because the server holds no state between calls. That keeps it correct
when several clients share one binary, and it means there is no cache
to invalidate or leak between sessions.

For a large document this is genuinely wasteful, and a future release
may add a handle-based flow. Until then, `xml_inspect` once and a
precise `xml_query` beats several exploratory ones.

#### Can it read a file from disk?

No, and it will not be able to. The server takes document *contents*.
A server that took paths would let any model with access to it read any
file the server process can — the client is where that decision
belongs.

#### Is it safe to point at untrusted XML?

Yes. External entities are never dereferenced, so a document
containing `<!ENTITY xxe SYSTEM "file:///etc/passwd">` cannot make the
server read that file. Entity expansion and nesting depth are bounded.

#### Why are there only five tools?

Every tool's description occupies context on every request. Five broad
tools cost less than twenty narrow ones and cover the same ground,
because XPath is already a query language.

#### Does it work with clients other than Claude?

It implements MCP with no client-specific behaviour, over stdio and
both HTTP transports, so any compliant client should work. It is
checked against the Python SDK's client over both HTTP transports, and
every change is checked by [passmcp](https://github.com/sebastienrousseau/passmcp)
at `2026-07-28` over stdio and streamable HTTP (see
[MCP conformance](#mcp-conformance)).

#### My document contains an emoji and the call failed

That was a bug, fixed in 0.0.3. Python's `json.dumps` escapes non-ASCII
by default, so an emoji arrives as a surrogate pair — `😀` —
and the JSON parser rejected escaped surrogate pairs. Any Python client
sending an emoji hit it.

#### How do I query a document with namespaces?

Pass them with the query:

```json
{"name":"xml_query","arguments":{
  "xml":"…","xpath":"//m:item","namespaces":{"m":"urn:example"}}}
```

A prefix resolves against these bindings, **not** against the document,
so the same expression works across documents that spell the prefix
differently — only the URI has to match. An unbound prefix is an error
that names the argument to pass and points at `xml_inspect`.

`xml_inspect` reports the namespaces a document uses, which is what
makes the argument usable: a model cannot bind a URI it cannot see.

```text
Namespaces (pass these to xml_query as `namespaces`):
  urn:example: 12 element(s)
```

An **unprefixed** name test matches only nodes in no namespace, which
is what XPath 1.0 specifies. `namespace-uri()` still works and needs no
binding.

#### What happens if the model sends invalid JSON?

Over streamable HTTP the SDK answers a JSON-RPC parse error, `-32700`,
on HTTP `400` (before `rmcp` 3.12 it answered a bare `415`). Over stdio
it skips the malformed line without replying and continues with the
next one. See [Protocol](#protocol).

#### Why is an unknown tool `isError` rather than a JSON-RPC error?

Until 0.0.8 it was `-32602`. In the stateless HTTP revision the SDK
carries that code as an HTTP 400, which a client reports as a
transport fault and a model never reads. A model that misspelt a tool
name is better served by text naming the five tools that exist. See
[Protocol](#protocol).

---

## Configuration

### MCP clients

Add it to your MCP client's server list. For Claude Desktop, in
`claude_desktop_config.json`:

```json
{
  "mcpServers": {
    "oxml": {
      "command": "oxml-mcp"
    }
  }
}
```

For Claude Code:

```bash
claude mcp add oxml -- oxml-mcp
```

Without arguments the server speaks JSON-RPC 2.0 over stdin and
stdout, one message per line, which is what these clients expect.
There is no configuration file.

### Transports

One binary, three ways to reach it. Every server in the suite takes
the same flags.

| Command | Transport | Endpoint | Protocol revisions |
| :--- | :--- | :--- | :--- |
| `oxml-mcp` | stdio | stdin and stdout | `2024-11-05` to `2026-07-28` |
| `oxml-mcp --transport streamable-http --host 127.0.0.1 --port 8000` | Streamable HTTP | `http://127.0.0.1:8000/mcp` | `2025-11-25` and `2026-07-28` |
| `oxml-mcp --transport sse --port 8001` | HTTP+SSE (deprecated) | `http://127.0.0.1:8001/sse`, `/messages/` | `2024-11-05` |

Streamable HTTP serves both current revisions on the one endpoint. A
client that sends `initialize` gets a session and an `Mcp-Session-Id`,
and `GET /mcp` opens that session's server-to-client stream. A client
that names `2026-07-28` in each request's `_meta` is served
statelessly, with `server/discover` in place of the handshake: no
session is minted, `GET` is `405`, and the `MCP-Protocol-Version`,
`Mcp-Method` and `Mcp-Name` headers must agree with the body.

The HTTP+SSE transport is the `2024-11-05` one, for hosts that still
expect an `endpoint` event and a message URL. The MCP specification
deprecates it (SEP-2596); it stays for those hosts, and new
deployments should use streamable HTTP.

The HTTP transports bind the loopback interface unless `--host` says
otherwise, and they do not authenticate. Put the server behind a
gateway you trust before binding a routable address. They refuse a
foreign `Host` or a non-local `Origin` with `403`, and `--max-sessions`
(64 by default) caps how many sessions they hold at once; see
[docs/PROTOCOL.md](docs/PROTOCOL.md). `--version` and `--help` do what
they say, `--completions bash|zsh|fish` prints a shell completion script
and `--manpage` the manual page.

### MCP conformance

Every change is checked against MCP revision `2026-07-28` by
[passmcp](https://github.com/sebastienrousseau/passmcp) `v0.0.10`, over
stdio and over streamable HTTP:

```bash
make mcp-conformance
```

Each run is judged by a committed policy,
[`.passmcp/policy-stdio.json`](.passmcp/policy-stdio.json) and
[`.passmcp/policy.json`](.passmcp/policy.json): no failed check, no
warning, a total score of at least 95, protocol and catalog at 100,
and the era, header, `Origin`, `GET`-stream and statelessness checks
passing. The script then requires each report's
`server.protocol_version` to be `2026-07-28`, because a policy alone
would also accept a correct `2025-11-25` server. CI's
`mcp-conformance` job runs the same script and keeps the reports as an
artifact. Why passmcp, and how it is pinned:
[ADR 0002](docs/adr/0002-passmcp-conformance-gate.md).

---

## Examples

[`examples/`](examples/) drives the real binary over stdio and asserts
the responses, so the invocations in this README fail CI when they stop
being true.

| Example | What it shows |
| :--- | :--- |
| [`session.sh`](examples/session.sh) | A full session: initialise, list, call each tool |
| [`errors.sh`](examples/errors.sh) | Malformed documents, bad expressions, protocol errors |

---

## When not to use oxml-mcp

- **The document fits in context.** Paste it; a tool round-trip is
  slower and adds nothing.
- **You need structural XML editing.** `xml_format` serializes and
  formats a document; it does not insert, remove or change its data.
- **You need XSLT or XPath 2.0.** Neither is available.
- **The document is larger than memory.** It is parsed in full.
- **You want the server to fetch documents.** It never will; that is
  the point.
- **You need authentication on the HTTP transports.** They have none;
  put a gateway in front.

---

## Development

```bash
./scripts/gate.sh          # everything CI runs, in the order that fails fastest
make mcp-conformance       # passmcp at 2026-07-28, stdio and streamable HTTP
make complexity            # per-function ceilings against complexity-baseline.tsv
```

The gate runs format, clippy, tests, rustdoc, the
`#![forbid(unsafe_code)]` check, the examples, the 95% coverage floor,
an MSRV build, the complexity ratchet and the MCP conformance run. It
pins the toolchain rather than trusting `rust-toolchain.toml`, because
a `RUSTUP_TOOLCHAIN` in the environment silently overrides that file
and a lint that exists in one release and not another then makes a
green local run and a red CI one.

The individual steps, if you want them one at a time:

```bash
cargo test --all-features
cargo clippy --all-targets --all-features -- -D warnings
cargo fmt --all --check
cargo bench --bench protocol
OXML_MCP="$PWD/target/release/oxml-mcp" ./examples/run-all.sh
python3 scripts/check-readme.py
```

CI runs the test suite on Linux, macOS and Windows. The complexity
ceilings are cyclomatic 10, cognitive 15, Halstead difficulty 30 and
60 lines per function; `complexity-baseline.tsv` lists the functions
already over one, and it may only shrink.

---

## Security

OpenSSF Scorecard runs on every push to `main` and weekly, and publishes
its score to the public service: the badge links to the full report.
The same results are kept as CI artifacts and as repository posture
findings in GitHub code scanning.

The tools never open a file or a socket. External entities are never
dereferenced. Tool XML parsing uses `Limits::strict()`, and schemas
have an 8 MiB source limit. XPath compilation and per-call evaluation
use explicit budgets. Stdio lines are capped at 16 MiB, streamable HTTP
request bodies at the SDK's 4 MiB, and an HTTP+SSE message at 2 MiB,
read only after its session is found. Concurrent requests and total
memory are the deployment's to bound. `#![forbid(unsafe_code)]`. The
HTTP listeners exist only when asked for on the command line, bind
loopback by default, and do not authenticate: see
[Transports](#transports).

The threat model is that both the document and the JSON around it are
hostile: the document because a model was asked to look at something
from the internet, and the JSON because it is the program's entire
input. See [`docs/SECURITY-MODEL.md`](docs/SECURITY-MODEL.md).

Report vulnerabilities according to [`SECURITY.md`](SECURITY.md).

---

## Documentation

- [API documentation](https://docs.rs/oxml-mcp)
- [User guide](https://oxmllib.com/mcp/): the MCP server chapter of
  the oxml family manual at oxmllib.com
- [BENCHMARKS.md](https://github.com/sebastienrousseau/oxml-mcp/blob/main/docs/BENCHMARKS.md)
- [PROTOCOL.md](https://github.com/sebastienrousseau/oxml-mcp/blob/main/docs/PROTOCOL.md)
- [Architecture decision records](https://github.com/sebastienrousseau/oxml-mcp/blob/main/docs/adr/index.md)
- [TOOL-DESIGN.md](https://github.com/sebastienrousseau/oxml-mcp/blob/main/docs/TOOL-DESIGN.md)
- [SECURITY-MODEL.md](https://github.com/sebastienrousseau/oxml-mcp/blob/main/docs/SECURITY-MODEL.md)
- [TESTING.md](https://github.com/sebastienrousseau/oxml-mcp/blob/main/docs/TESTING.md)
- [ROADMAP.md](https://github.com/sebastienrousseau/oxml-mcp/blob/main/docs/ROADMAP.md)
- [CHANGELOG.md](https://github.com/sebastienrousseau/oxml-mcp/blob/main/CHANGELOG.md)
- [CONTRIBUTING.md](https://github.com/sebastienrousseau/oxml-mcp/blob/main/CONTRIBUTING.md)
- [SECURITY.md](https://github.com/sebastienrousseau/oxml-mcp/blob/main/SECURITY.md)
- [Dependencies](https://github.com/sebastienrousseau/oxml-mcp/blob/main/docs/DEPENDENCIES.md): what each one is for
- [Migration](https://github.com/sebastienrousseau/oxml-mcp/blob/main/docs/MIGRATION.md)
- [Implementation plan](https://github.com/sebastienrousseau/oxml/blob/main/docs/IMPLEMENTATION-PLAN.md): one plan for the oxml family

---

## Stability guarantees

- **Versioning.** Releases stay on the `0.0.x` line and move by
  exactly `0.0.1`, in lockstep with the rest of the oxml suite. Before
  `0.1.0` a release may change a tool's arguments or output; the
  [CHANGELOG](CHANGELOG.md) names every such change.
- **Protocol.** MCP `2026-07-28` and `2025-11-25` are served, and
  `2026-07-28` conformance is enforced by passmcp in CI
  ([MCP conformance](#mcp-conformance)). The HTTP+SSE transport is
  deprecated by the specification and kept for existing hosts.
- **Minimum toolchain.** Rust 1.89.0, the `rust-version` in
  `Cargo.toml`, checked by CI's `MSRV` job. Raising it is a CHANGELOG
  entry.
- **Manifests.** `Cargo.toml` is the single source of the version;
  `server.json`, `glama.json` and the CHANGELOG are checked against it
  by `scripts/check-mcp-manifests.sh`.

---

## License

Dual-licensed under either the [Apache License, Version 2.0](LICENSE-APACHE) or the [MIT License](LICENSE-MIT), at your option.

### Acknowledgements

`oxml-mcp` exists because of work that came before it:

- **[Anthropic](https://modelcontextprotocol.io/)**, for the Model
  Context Protocol specification this server implements.
- **[lxml](https://lxml.de/)** and
  **[libxml2](https://gitlab.gnome.org/GNOME/libxml2)**, the reference
  for what an XML toolkit should offer, and decades of hard-won
  correctness.
- **[W3C](https://www.w3.org/TR/1999/REC-xpath-19991116/)**, for the
  XPath 1.0 specification that `xml_query` follows.
