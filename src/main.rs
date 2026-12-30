// SPDX-License-Identifier: MIT OR Apache-2.0
// Copyright (c) 2026 oxml. All rights reserved.

//! The `oxml-mcp` executable.
//!
//! Everything the server does lives in the library. This binary picks
//! the transport from the command line -- stdio by default, streamable
//! HTTP or the older HTTP+SSE on request -- and hands the library's
//! handler to it. The `transport` module (`transport.rs` and
//! `transport/`) is the same in every Rust server of the suite.

#![forbid(unsafe_code)]

mod command_line;
mod spec;
mod transport;

use std::process::ExitCode;

use spec::SPEC;

fn main() -> ExitCode {
    let args: Vec<String> = std::env::args().skip(1).collect();
    match SPEC.document(&args) {
        Some(Ok(text)) => {
            print!("{text}");
            ExitCode::SUCCESS
        }
        Some(Err(error)) => {
            eprintln!("oxml-mcp: {error}");
            ExitCode::from(2)
        }
        None => transport::run(
            SPEC.name,
            SPEC.version,
            &SPEC.help(),
            args,
            oxml_mcp::XmlServer::new,
        ),
    }
}
