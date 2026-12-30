<!-- SPDX-License-Identifier: Apache-2.0 OR MIT -->

# Architecture

oxml-mcp is five plain functions, a handler that exposes them as MCP
tools, and a command line that chooses how the handler talks to its
client.

```mermaid
flowchart LR
  client["MCP client"] -->|"stdio, streamable HTTP or SSE"| transport["src/transport.rs"]
  transport --> server["XmlServer, src/lib.rs"]
  server --> tools["query, validate, check, inspect, format_xml"]
  tools --> oxml["oxml: parser and XPath"]
  tools --> xsd["xmlschema: XSD validation"]
```

*Figure 1. One request, from the client to the parser and back.*

Terms: MCP is the Model Context Protocol; XSD is XML Schema; SSE is
server-sent events, the older HTTP transport.

## Data

- **A document** arrives as a string argument and lives for one call.
  Nothing is cached, and no path or URL is ever opened
  ([TOOL-DESIGN.md](TOOL-DESIGN.md)).
- **Limits.** `oxml::Limits::strict()` bounds the parse and the XPath
  expression, both of which come from the client.
- **An answer** is one struct per tool. It is returned twice: as text,
  through `Display`, for the model, and as structured content, through
  `Serialize`, for a client that reads fields.
- **A session** exists only over HTTP: an identifier and its channels.
  `src/transport/sessions.rs` holds at most `--max-sessions` of them.

## The modules

| File | What it does |
| :--- | :--- |
| `src/lib.rs` | The five functions, their argument and result types, and `XmlServer` |
| `src/output.rs` | Turns a result into text and structured content |
| `src/main.rs` | Answers `--completions` and `--manpage`, then hands over to the transport |
| `src/spec.rs` | The command line as data: every option, its help and its choices |
| `src/command_line.rs` | Writes the help text, the manpage and the shell completions from that data |
| `src/transport.rs` | Parses the flags and serves stdio or streamable HTTP through the SDK |
| `src/transport/sse.rs` | The HTTP+SSE bridge, the one transport the SDK has no server for |
| `src/transport/guard.rs` | Checks each HTTP request before it reaches a session |
| `src/transport/bounded_lines.rs` | Stops an endless line on stdin from growing without bound |

## Failures

A request the protocol rejects is a JSON-RPC error. A tool that ran and
failed is a result marked `isError`, because that is the one the model
sees and can correct ([PROTOCOL.md](PROTOCOL.md)).

## What is deliberately absent

Authentication, file access, network fetching and tools that edit a
document. [SECURITY-MODEL.md](SECURITY-MODEL.md) says why.
