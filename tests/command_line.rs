// SPDX-License-Identifier: MIT OR Apache-2.0
// Copyright (c) 2026 oxml. All rights reserved.

//! The documents the program writes about itself, from the binary.

use std::process::{Command, Output};

fn run(args: &[&str]) -> Output {
    Command::new(env!("CARGO_BIN_EXE_oxml-mcp"))
        .args(args)
        .output()
        .expect("the binary runs")
}

fn stdout(args: &[&str]) -> String {
    let out = run(args);
    assert_eq!(out.status.code(), Some(0), "{args:?}");
    String::from_utf8(out.stdout).expect("UTF-8")
}

#[test]
fn the_version_is_the_crate_version() {
    let want = concat!("oxml-mcp ", env!("CARGO_PKG_VERSION"), "\n");
    assert_eq!(stdout(&["--version"]), want);
    assert_eq!(stdout(&["-V"]), want);
}

#[test]
fn every_option_in_the_help_is_in_the_manpage_and_the_completions() {
    let help = stdout(&["--help"]);
    let manpage = stdout(&["--manpage"]).replace("\\-", "-");
    let scripts =
        ["bash", "zsh", "fish"].map(|shell| stdout(&["--completions", shell]));
    let options: Vec<&str> = help
        .split(|c: char| c.is_whitespace() || "[]|,".contains(c))
        .filter_map(|word| word.strip_prefix("--"))
        .filter(|name| !name.is_empty())
        .collect();
    assert!(options.len() >= 4, "{help}");
    for option in options {
        assert!(manpage.contains(option), "{option} is not in the manpage");
        for script in &scripts {
            assert!(script.contains(option), "{option} is not in {script}");
        }
    }
}

#[test]
fn an_unknown_shell_is_a_usage_error() {
    let out = run(&["--completions", "tcsh"]);
    assert_eq!(out.status.code(), Some(2));
    assert!(out.stdout.is_empty());
    assert!(String::from_utf8_lossy(&out.stderr).contains("bash, zsh, fish"));
}
