// SPDX-FileCopyrightText: 2026 Sebastien Rousseau <sebastienrousseau@users.noreply.github.com>
// SPDX-License-Identifier: Apache-2.0 OR MIT

//! The help text, the manpage and the completions name everything the
//! program's own `SPEC` does.

use super::{Cmd, Opt, Spec};
use crate::spec::SPEC;

fn asked(args: &[&str]) -> Option<Result<String, String>> {
    let args: Vec<String> = args.iter().map(|a| (*a).to_owned()).collect();
    SPEC.document(&args)
}

fn document(args: &[&str]) -> String {
    asked(args).expect("a document").expect("written")
}

/// Every command and long option is in `text`, spelled as `spell` does.
fn names_everything(text: &str, spell: fn(&str) -> String) {
    for option in SPEC.options {
        let long = spell(option.long);
        assert!(text.contains(&long), "{long} is missing from:\n{text}");
    }
    for command in SPEC.commands {
        assert!(text.contains(command.name), "{} is missing", command.name);
    }
}

#[test]
fn every_document_names_every_command_and_option() {
    names_everything(&SPEC.help(), |long| format!("--{long}"));
    names_everything(&document(&["--manpage"]), |long| {
        format!("\\-\\-{}", long.replace('-', "\\-"))
    });
    names_everything(&document(&["--completions", "bash"]), |long| {
        format!("--{long}")
    });
    names_everything(&document(&["--completions=zsh"]), |long| {
        format!("--{long}")
    });
    names_everything(&document(&["--completions", "fish"]), |long| {
        format!("-l {long}")
    });
}

#[test]
fn a_shell_there_is_no_script_for_is_an_error_naming_the_others() {
    for args in [&["--completions"][..], &["--completions", "tcsh"]] {
        let error = asked(args).expect("asked").expect_err("no such shell");
        assert!(error.contains("bash, zsh, fish"), "{error}");
    }
}

#[test]
fn only_the_first_argument_asks_for_a_document() {
    assert!(asked(&[]).is_none());
    assert!(asked(&["file.xml", "--manpage"]).is_none());
    assert!(asked(&["file.xml", "--completions", "bash"]).is_none());
}

#[test]
fn an_option_is_matched_whole_in_either_spelling() {
    let option = Opt {
        short: Some('t'),
        long: "text",
        value: "",
        choices: &[],
        help: "",
    };
    assert!(option.is("-t") && option.is("--text"));
    for other in ["t", "text", "-tt", "--t", "-text", "--texts", "-", "--"] {
        assert!(!option.is(other), "{other}");
    }
}

#[test]
fn text_is_escaped_for_where_it_goes() {
    const ODD: Spec = Spec {
        name: "odd",
        about: "a back\\slash",
        version: "1",
        usage: &["odd"],
        commands: &[],
        options: &[Opt {
            short: None,
            long: "it",
            value: "",
            choices: &[],
            help: ".starts, isn't [plain]",
        }],
        sections: &[("NOTE", "'quoted")],
    };
    let page = ODD.manpage();
    assert!(page.contains("a back\\eslash"), "{page}");
    assert!(page.contains("\n\\&.starts"), "{page}");
    assert!(page.contains("\n\\&'quoted"), "{page}");
    let zsh = ODD.zsh();
    assert!(zsh.contains("isn'\\''t \\[plain\\]"), "{zsh}");
    assert!(!zsh.contains("1:command"), "{zsh}");
}

#[test]
fn commands_are_offered_first_and_only_once() {
    const TOOL: Spec = Spec {
        name: "a-tool",
        about: "a tool",
        version: "1",
        usage: &["a-tool <COMMAND>"],
        commands: &[
            Cmd {
                name: "look",
                argument: "<PATH>",
                help: "Look",
            },
            Cmd {
                name: "list",
                argument: "",
                help: "List",
            },
        ],
        options: &[Opt {
            short: Some('k'),
            long: "kind",
            value: "<KIND>",
            choices: &["one", "two"],
            help: "Which kind",
        }],
        sections: &[],
    };
    let help = TOOL.help();
    assert!(help.contains("look <PATH>  Look\n"), "{help}");
    assert!(help.contains("list         List\n"), "{help}");
    let page = TOOL.manpage();
    assert!(page.contains(".B look <PATH>\nLook."), "{page}");
    assert!(page.contains("One of: one, two."), "{page}");
    let bash = TOOL.bash();
    assert!(bash.contains("_a_tool()"), "{bash}");
    assert!(bash.contains("compgen -W \"look list\""), "{bash}");
    assert!(bash.contains("--kind) COMPREPLY"), "{bash}");
    let zsh = TOOL.zsh();
    assert!(zsh.contains("'1:command:(look list)'"), "{zsh}");
    assert!(zsh.contains(":(one two)"), "{zsh}");
    let fish = TOOL.fish();
    assert!(fish.contains("-a list -d 'List'"), "{fish}");
    assert!(fish.contains("-l kind -x -a 'one two'"), "{fish}");
}
