<!-- SPDX-License-Identifier: Apache-2.0 OR MIT -->

# Benchmarks

```bash
cargo bench --bench protocol
```

## What is being measured, and why

An MCP client sends one request and waits for one reply, so the figure
that matters is **latency per call**, not throughput. The benchmark
calls the function behind each tool, on a small and a large document,
and prints the fastest of 20 rounds.

It answers one question: how much of a call is this crate rather than
the parse inside it. JSON-RPC framing and transport belong to the
[`rmcp`](https://crates.io/crates/rmcp) SDK and are not measured.

## The comparison has to be paired

The first version of this benchmark timed the tool and `oxml::parse` in
separate loops and divided. It reported `xml_validate` as faster than
the parse it contains, which is impossible: runs on a busy machine
disagree by more than the effect, so whichever loop met a quieter moment
won. The two now alternate inside one loop, and both meet the same
conditions.

## Results

Three runs on 2026-12-30: Apple A18 Pro, macOS, Rust 1.98.0, on a
184,717-byte document of 2,000 entries. The machine was busy (load
average 16 to 29), so only ratios are given; run the benchmark for
times on your own machine.

| Comparison | Ratio |
| :--- | ---: |
| `xml_check` to the bare `oxml::parse`, paired | 0.98 to 1.03 |
| `xml_inspect` to `xml_check` (two runs) | 1.18 to 1.26 |
| `xml_query` with `//book/title` to `xml_check` (two runs) | 1.46 to 1.52 |

`xml_check` costs the parse and nothing this benchmark can see: the
difference changes sign between runs. `xml_inspect` adds a walk over the
tree, and `xml_query` adds the evaluation and the text of 2,000 matches.
`xml_validate` is left out, because in one of the runs it was again
faster than the parse, and it is not measured in pairs.

Figures published here before 0.0.23 (10% to 25% over the parse, and
times for `initialize` and `tools/list`) described the crate's own
JSON-RPC layer, which `rmcp` has replaced.
