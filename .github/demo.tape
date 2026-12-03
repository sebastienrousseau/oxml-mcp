# SPDX-FileCopyrightText: 2026 Sebastien Rousseau <sebastienrousseau@users.noreply.github.com>
# SPDX-License-Identifier: Apache-2.0 OR MIT

Output .github/demo.gif

Set Shell "bash"
Set FontSize 15
Set Width 1200
Set Height 600
Set Padding 20
Set Theme "Catppuccin Mocha"
Set TypingSpeed 35ms

Hide
Type "export PS1='$ ' && export OXML_MCP=$PWD/target/release/oxml-mcp && clear"
Enter
Show

Type "./target/release/oxml-mcp --version"
Enter
Sleep 2s

Type "./target/release/oxml-mcp --help"
Enter
Sleep 3s

Type "./examples/session.sh"
Enter
Sleep 4s
