// SPDX-FileCopyrightText: 2026 Sebastien Rousseau <sebastienrousseau@users.noreply.github.com>
// SPDX-License-Identifier: Apache-2.0 OR MIT

//! What the `oxml-mcp` command line accepts, defined once.

use crate::command_line::{COMPLETIONS, HELP, MANPAGE, Opt, Spec, VERSION};

const TRANSPORT: Opt = Opt {
    short: None,
    long: "transport",
    value: "NAME",
    choices: &["stdio", "streamable-http", "sse"],
    help: "How to talk to the client (default stdio)",
};
const HOST: Opt = Opt {
    short: None,
    long: "host",
    value: "ADDRESS",
    choices: &[],
    help: "Interface for the HTTP transports (default 127.0.0.1)",
};
const PORT: Opt = Opt {
    short: None,
    long: "port",
    value: "NUMBER",
    choices: &[],
    help: "Port for the HTTP transports (default 8000)",
};
const MAX_SESSIONS: Opt = Opt {
    short: None,
    long: "max-sessions",
    value: "N",
    choices: &[],
    help: "Sessions an HTTP transport holds at once (default 64)",
};

/// The command line. The help text, the manpage and the completions
/// are written from this; the tests below hold the parser in
/// `transport` to it.
pub const SPEC: Spec = Spec {
    name: "oxml-mcp",
    about: "Model Context Protocol server for XML",
    version: env!("CARGO_PKG_VERSION"),
    usage: &["oxml-mcp [OPTIONS]"],
    commands: &[],
    options: &[
        TRANSPORT,
        HOST,
        PORT,
        MAX_SESSIONS,
        HELP,
        VERSION,
        COMPLETIONS,
        MANPAGE,
    ],
    sections: &[
        (
            "TRANSPORTS",
            "stdio            for a client that starts the server itself\n\
             streamable-http  serves /mcp (MCP 2025-11-25 and 2026-07-28)\n\
             sse              serves /sse and /messages/ (MCP 2024-11-05)\n\
             \n\
             Neither HTTP transport authenticates: keep them on the\n\
             loopback interface or behind a gateway you trust.",
        ),
        (
            "EXIT STATUS",
            "0   the session ended normally\n\
             1   the transport failed\n\
             2   a usage error",
        ),
    ],
};

#[cfg(test)]
mod tests {
    use super::SPEC;
    use crate::transport::{
        Command, MESSAGE_PATH, Options, SSE_PATH, STREAMABLE_HTTP_PATH, parse,
    };

    #[test]
    fn the_parser_takes_every_option_and_choice() {
        for option in SPEC.options {
            let flag = format!("--{}", option.long);
            if ["completions", "manpage"].contains(&option.long) {
                continue; // answered by `Spec::document`, before parsing
            }
            let values = match (option.value, option.choices) {
                ("", _) => &[""][..],
                (_, []) => &["1"],
                (_, choices) => choices,
            };
            for value in values {
                let args = [flag.clone(), (*value).to_owned()];
                assert!(parse(args).is_ok(), "{flag} {value}");
            }
        }
    }

    #[test]
    fn the_help_text_states_the_defaults_and_paths_in_use() {
        let help = SPEC.help();
        let Options {
            host,
            port,
            max_sessions,
            ..
        } = Options::default();
        for needle in [
            format!("(default {host})"),
            format!("(default {port})"),
            format!("(default {max_sessions})"),
            format!("serves {STREAMABLE_HTTP_PATH} "),
            format!("serves {SSE_PATH} and {MESSAGE_PATH} "),
        ] {
            assert!(help.contains(&needle), "{needle} missing:\n{help}");
        }
        assert!(matches!(
            parse([] as [&str; 0]),
            Ok(Command::Serve(options)) if options == Options::default()
        ));
    }
}
