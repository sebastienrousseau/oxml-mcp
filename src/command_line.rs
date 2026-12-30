// SPDX-FileCopyrightText: 2026 Sebastien Rousseau <sebastienrousseau@users.noreply.github.com>
// SPDX-License-Identifier: Apache-2.0 OR MIT

//! One definition of a command line, and everything derived from it.
//!
//! A [`Spec`] names the commands and options once. The help text, the
//! manpage and the shell completions are all written from it, so none
//! of them can describe an option the others do not have.
//!
//! This file knows nothing about XML and is the same in every program
//! of the oxml family.

use std::fmt::Write as _;

#[cfg(test)]
mod tests;

/// A command line: what the program is called and what it accepts.
#[derive(Debug, Clone, Copy)]
pub struct Spec {
    /// The program's name.
    pub name: &'static str,
    /// One line saying what it does, without a final full stop.
    pub about: &'static str,
    /// The version it reports.
    pub version: &'static str,
    /// The forms it is called in, each starting with the name.
    pub usage: &'static [&'static str],
    /// The commands, for a program that has them.
    pub commands: &'static [Cmd],
    /// The options.
    pub options: &'static [Opt],
    /// Further sections: a heading and its text.
    pub sections: &'static [(&'static str, &'static str)],
}

/// One command.
#[derive(Debug, Clone, Copy)]
pub struct Cmd {
    /// The word that selects it.
    pub name: &'static str,
    /// The argument it needs, or nothing.
    pub argument: &'static str,
    /// What it does.
    pub help: &'static str,
}

/// One option.
#[derive(Debug, Clone, Copy)]
pub struct Opt {
    /// The one-letter spelling, if there is one.
    pub short: Option<char>,
    /// The long spelling, without its dashes.
    pub long: &'static str,
    /// The name of the value it takes, or nothing.
    pub value: &'static str,
    /// The only values it accepts, when they are a fixed set.
    pub choices: &'static [&'static str],
    /// What it does.
    pub help: &'static str,
}

/// `--help`, the same in every program.
pub const HELP: Opt = Opt {
    short: Some('h'),
    long: "help",
    value: "",
    choices: &[],
    help: "Show this message",
};

/// `--version`, the same in every program.
pub const VERSION: Opt = Opt {
    short: Some('V'),
    long: "version",
    value: "",
    choices: &[],
    help: "Show the version",
};

/// `--completions`, the same in every program.
pub const COMPLETIONS: Opt = Opt {
    short: None,
    long: "completions",
    value: "SHELL",
    choices: &["bash", "zsh", "fish"],
    help: "Print the completion script for a shell",
};

/// `--manpage`, the same in every program.
pub const MANPAGE: Opt = Opt {
    short: None,
    long: "manpage",
    value: "",
    choices: &[],
    help: "Print the manpage",
};

impl Opt {
    /// Whether `arg` is this option, in either spelling.
    #[must_use]
    pub fn is(&self, arg: &str) -> bool {
        if let Some(long) = arg.strip_prefix("--") {
            return long == self.long;
        }
        let mut letters = arg.strip_prefix('-').unwrap_or("").chars();
        self.short.is_some()
            && letters.next() == self.short
            && letters.next().is_none()
    }

    /// The option as the help text shows it: `-n, --ns P=URI`.
    fn label(&self) -> String {
        let mut label = String::new();
        if let Some(short) = self.short {
            let _ = write!(label, "-{short}, ");
        }
        let _ = write!(label, "--{}", self.long);
        if !self.value.is_empty() {
            let _ = write!(label, " {}", self.value);
        }
        label
    }
}

impl Cmd {
    /// The command as the help text shows it: `query <XPATH>`.
    fn label(&self) -> String {
        if self.argument.is_empty() {
            self.name.to_owned()
        } else {
            format!("{} {}", self.name, self.argument)
        }
    }
}

impl Spec {
    /// The document a leading `--completions` or `--manpage` asks for,
    /// or nothing when `args` starts with neither.
    ///
    /// Only the first argument counts, so neither word can be taken
    /// out of a query or a file name further along.
    ///
    /// # Errors
    ///
    /// Names the shells there are when the one asked for is missing or
    /// is not one of them.
    #[must_use]
    pub fn document(&self, args: &[String]) -> Option<Result<String, String>> {
        let first = args.first()?;
        if MANPAGE.is(first) {
            return Some(Ok(self.manpage()));
        }
        let shell = match first.strip_prefix("--completions=") {
            Some(inline) => Some(inline),
            None if COMPLETIONS.is(first) => args.get(1).map(String::as_str),
            None => return None,
        };
        Some(self.completions(shell.unwrap_or("")))
    }

    /// The completion script for `shell`.
    fn completions(&self, shell: &str) -> Result<String, String> {
        match shell {
            "bash" => Ok(self.bash()),
            "zsh" => Ok(self.zsh()),
            "fish" => Ok(self.fish()),
            _ => Err(format!(
                "`--completions` needs one of {}",
                COMPLETIONS.choices.join(", ")
            )),
        }
    }

    /// The text `--help` prints.
    #[must_use]
    pub fn help(&self) -> String {
        let mut out = format!("{}: {}\n\nUSAGE:\n", self.name, self.about);
        for line in self.usage {
            let _ = writeln!(out, "    {line}");
        }
        let commands: Vec<_> =
            self.commands.iter().map(|c| (c.label(), c.help)).collect();
        table(&mut out, "COMMANDS", &commands);
        let options: Vec<_> =
            self.options.iter().map(|o| (o.label(), o.help)).collect();
        table(&mut out, "OPTIONS", &options);
        for (heading, text) in self.sections {
            let _ = writeln!(out, "\n{heading}:");
            for line in text.lines() {
                let _ = writeln!(out, "{}", format!("    {line}").trim_end());
            }
        }
        out
    }

    /// The manpage, section 1, in `man` macros.
    fn manpage(&self) -> String {
        let mut out = format!(
            ".TH {} 1 \"\" \"{} {}\" \"User Commands\"\n\
             .SH NAME\n{} \\- {}\n.SH SYNOPSIS\n.nf\n",
            self.name.to_uppercase(),
            self.name,
            self.version,
            roff(self.name),
            roff(self.about),
        );
        for line in self.usage {
            let _ = writeln!(out, "{}", roff(line));
        }
        out.push_str(".fi\n");
        if !self.commands.is_empty() {
            out.push_str(".SH COMMANDS\n");
        }
        for command in self.commands {
            entry(&mut out, &command.label(), command.help, &[]);
        }
        out.push_str(".SH OPTIONS\n");
        for option in self.options {
            entry(&mut out, &option.label(), option.help, option.choices);
        }
        for (heading, text) in self.sections {
            let _ = writeln!(out, ".SH {heading}\n.nf");
            for line in text.lines() {
                let _ = writeln!(out, "{}", roff(line));
            }
            out.push_str(".fi\n");
        }
        out
    }

    /// Every spelling of every option, separated by spaces.
    fn spellings(&self) -> String {
        let mut words = Vec::new();
        for option in self.options {
            words.extend(option.short.map(|s| format!("-{s}")));
            words.push(format!("--{}", option.long));
        }
        words.join(" ")
    }

    /// The commands' names, separated by spaces.
    fn command_names(&self) -> String {
        let names: Vec<_> = self.commands.iter().map(|c| c.name).collect();
        names.join(" ")
    }

    fn bash(&self) -> String {
        let function = format!("_{}", self.name.replace('-', "_"));
        let mut out = format!(
            "{function}() {{\n  local cur=\"${{COMP_WORDS[COMP_CWORD]}}\"\n  \
             case \"${{COMP_WORDS[COMP_CWORD-1]}}\" in\n"
        );
        for option in self.options.iter().filter(|o| !o.choices.is_empty()) {
            let _ = writeln!(
                out,
                "    --{}) COMPREPLY=($(compgen -W \"{}\" -- \"$cur\")); \
                 return ;;",
                option.long,
                option.choices.join(" ")
            );
        }
        let _ = write!(
            out,
            "  esac\n  if [[ \"$cur\" == -* ]]; then\n    \
             COMPREPLY=($(compgen -W \"{}\" -- \"$cur\"))\n",
            self.spellings()
        );
        if !self.commands.is_empty() {
            let _ = write!(
                out,
                "  elif [[ \"$COMP_CWORD\" -eq 1 ]]; then\n    \
                 COMPREPLY=($(compgen -W \"{}\" -- \"$cur\"))\n",
                self.command_names()
            );
        }
        let _ = write!(
            out,
            "  fi\n}}\ncomplete -o default -F {function} {}\n",
            self.name
        );
        out
    }

    fn zsh(&self) -> String {
        let mut out = format!("#compdef {}\n\n_arguments \\\n", self.name);
        for option in self.options {
            let _ = writeln!(out, "  {} \\", zsh_option(option));
        }
        if self.commands.is_empty() {
            out.push_str("  '*:file:_files'\n");
        } else {
            let _ = write!(
                out,
                "  '1:command:({})' \\\n  '*:file:_files'\n",
                self.command_names()
            );
        }
        out
    }

    fn fish(&self) -> String {
        let name = self.name;
        let mut out = String::new();
        for command in self.commands {
            let _ = writeln!(
                out,
                "complete -c {name} -n __fish_use_subcommand -a {} -d {}",
                command.name,
                quoted(command.help)
            );
        }
        for option in self.options {
            let _ = write!(out, "complete -c {name}");
            if let Some(short) = option.short {
                let _ = write!(out, " -s {short}");
            }
            let _ = write!(out, " -l {}", option.long);
            if !option.choices.is_empty() {
                let _ = write!(out, " -x -a '{}'", option.choices.join(" "));
            } else if !option.value.is_empty() {
                out.push_str(" -x");
            }
            let _ = writeln!(out, " -d {}", quoted(option.help));
        }
        out
    }
}

/// A two-column block of the help text, or nothing for no rows.
fn table(out: &mut String, heading: &str, rows: &[(String, &str)]) {
    let Some(width) = rows.iter().map(|(label, _)| label.len()).max() else {
        return;
    };
    let _ = writeln!(out, "\n{heading}:");
    for (label, help) in rows {
        let _ = writeln!(out, "    {label:width$}  {help}");
    }
}

/// A tagged paragraph of the manpage.
fn entry(out: &mut String, label: &str, help: &str, choices: &[&str]) {
    let _ = writeln!(out, ".TP\n.B {}\n{}.", roff(label), roff(help));
    if !choices.is_empty() {
        let _ = writeln!(out, "One of: {}.", roff(&choices.join(", ")));
    }
}

/// `text` as roff prints it literally: hyphens and backslashes escaped,
/// and a leading dot or quote kept from starting a request.
fn roff(text: &str) -> String {
    let escaped = text.replace('\\', "\\e").replace('-', "\\-");
    if escaped.starts_with(['.', '\'']) {
        format!("\\&{escaped}")
    } else {
        escaped
    }
}

/// `text` in single quotes, for a shell.
fn quoted(text: &str) -> String {
    format!("'{}'", text.replace('\'', "'\\''"))
}

/// One `_arguments` specification.
fn zsh_option(option: &Opt) -> String {
    let long = option.long;
    let value = match (option.value, option.choices) {
        ("", _) => String::new(),
        (name, []) => format!(":{name}: "),
        (name, choices) => format!(":{name}:({})", choices.join(" ")),
    };
    let text = option.help.replace('[', "\\[").replace(']', "\\]");
    match option.short {
        Some(short) => format!(
            "'(-{short} --{long})'{{-{short},--{long}}}{}",
            quoted(&format!("[{text}]{value}"))
        ),
        None => quoted(&format!("--{long}[{text}]{value}")),
    }
}
