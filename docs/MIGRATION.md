<!-- SPDX-License-Identifier: Apache-2.0 OR MIT -->

# Migration

## From pasting XML into a prompt, or a file-reading MCP server

| Before | With oxml-mcp |
| :--- | :--- |
| The model reads the document and counts or extracts by eye | It calls `xml_query` with an XPath expression and gets the computed answer |
| A server that opens paths or URLs on the model's behalf | The client passes the XML as a string; the server opens nothing |
| A validator run by hand | `xml_validate`, with the schema passed as a string |

A document over 8 MiB is refused: split it, or query it from a shell with
[oxml-cli](https://github.com/sebastienrousseau/oxml-cli).

## Between versions of oxml-mcp

| Upgrading from | What changes for you |
| :--- | :--- |
| 0.0.22 or older | `--completions` and `--manpage` are new, and the help text is laid out differently. Every flag keeps its name and default |
| 0.0.10 or older | Rust 1.89.0 is the minimum (it was 1.88.0) |
| 0.0.9 or older | XPath 1.0 semantics were corrected: `//row/cell[1]` returns one cell per row. An expression over 1,000 operators or 32 levels is a tool error |
| 0.0.8 or older | A client opens with the MCP handshake before its first request. An unknown tool is an `isError` result, not `-32602`. `oxml_mcp::handle_line` and `oxml_mcp::serve` are gone: use `XmlServer` with `rmcp` |

Each row is described in full in the [CHANGELOG](../CHANGELOG.md).
