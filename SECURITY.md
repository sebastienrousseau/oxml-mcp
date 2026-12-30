<!-- SPDX-License-Identifier: Apache-2.0 OR MIT -->

# Security Policy

## Supported versions

oxml-mcp is pre-1.0. Only the most recent `0.0.x` release receives security
fixes.

| Version | Security fixes |
| ------- | -------------- |
| latest `0.0.x` | yes |
| any earlier `0.0.x` | no: upgrade; `0.0.x` releases are additive unless the changelog marks a change as breaking |

A release stops receiving fixes the day the next one ships. A fix ships
as a new `0.0.x` release, and its advisory names the first fixed
version. The whole oxml suite ships at one version, so a fix in oxml
reaches this crate in the same release.

How to check that a release is the one this repository built:
[docs/VERIFYING.md](docs/VERIFYING.md).

## Reporting a vulnerability

Please report privately, not as a public issue, through
GitHub's [private vulnerability reporting](https://github.com/sebastienrousseau/oxml-mcp/security/advisories/new).

You should get an acknowledgement within 72 hours.

## Threat model

Tool XML parsing uses `Limits::strict()`, schema input is capped at
8 MiB, and XPath compilation/evaluation use explicit per-call limits.
Internal entities may expand within core budgets. No tool automatically
fetches XML documents, schemas or external entities over the network.

Stdio lines are capped at 16 MiB before the SDK can grow its line buffer
beyond that limit. Streamable HTTP uses the SDK's streaming 4 MiB request
body limit. Legacy SSE caps a posted message at 2 MiB (`413` above it),
finds the session before it parses anything (an unknown session is `404`
with nothing deserialized), and accepts only a JSON object. The HTTP+SSE
transport (`2024-11-05`) is deprecated by the MCP specification
(SEP-2596); it is kept for clients that still need it, and new
deployments should use streamable HTTP.
Stdio inherits the launching process's trust boundary. HTTP and SSE have
no application authentication and bind to loopback by default. A deployment
exposing them beyond loopback must supply authentication, TLS, request-size,
concurrency and session limits. Per-message limits do not bound the
number of simultaneous requests or total process memory.

**Memory safety.** This crate forbids unsafe Rust in its own source.
Dependencies and runtimes have separate safety obligations. This
does not rule out resource exhaustion, logic defects or protocol errors.

## What is not a vulnerability

- Rejecting a document other parsers accept, when the document is not
  well-formed. Please still report it — it is a bug, just not a
  security one.
