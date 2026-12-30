# SPDX-FileCopyrightText: 2026 Sebastien Rousseau <sebastienrousseau@users.noreply.github.com>
# SPDX-License-Identifier: Apache-2.0 OR MIT
#
# The Unix install contract for oxml-mcp.
#
#   make                    build the release binary
#   make install            install it, its manpage and its completions
#   make uninstall          remove what install put there
#   make dist               the crate archive crates.io receives
#   make distcheck          two builds of it, and of the binary, are identical
#
# PREFIX defaults to /usr/local and DESTDIR to nothing, so
# `make DESTDIR=/tmp/stage PREFIX=/usr install` stages a package tree.
# The manpage and the completions are written by the binary from its own
# command-line definition (src/spec.rs); no generated copy is committed.
#
# GNU make reads this file before Makefile; the include keeps every
# development target (test, gate, demo, ...) available.

.DEFAULT_GOAL := release

include Makefile

BIN     := oxml-mcp
PREFIX  ?= /usr/local
BINDIR  ?= $(PREFIX)/bin
MANDIR  ?= $(PREFIX)/share/man/man1
BASHDIR ?= $(PREFIX)/share/bash-completion/completions
ZSHDIR  ?= $(PREFIX)/share/zsh/site-functions
FISHDIR ?= $(PREFIX)/share/fish/vendor_completions.d
# Where cargo puts the binary; scripts/package-binary.sh points it at a
# target triple's directory.
RELEASE ?= target/release

.PHONY: release install uninstall dist distcheck

release: ## Build the release binary
	$(CARGO) build --release --locked

install: release ## Install the binary, manpage and completions under PREFIX
	mkdir -p "$(DESTDIR)$(BINDIR)" "$(DESTDIR)$(MANDIR)" \
	  "$(DESTDIR)$(BASHDIR)" "$(DESTDIR)$(ZSHDIR)" "$(DESTDIR)$(FISHDIR)"
	install -m 0755 "$(RELEASE)/$(BIN)" "$(DESTDIR)$(BINDIR)/$(BIN)"
	"$(RELEASE)/$(BIN)" --manpage > "$(DESTDIR)$(MANDIR)/$(BIN).1"
	"$(RELEASE)/$(BIN)" --completions bash > "$(DESTDIR)$(BASHDIR)/$(BIN)"
	"$(RELEASE)/$(BIN)" --completions zsh > "$(DESTDIR)$(ZSHDIR)/_$(BIN)"
	"$(RELEASE)/$(BIN)" --completions fish > "$(DESTDIR)$(FISHDIR)/$(BIN).fish"

uninstall: ## Remove what install put under PREFIX
	rm -f "$(DESTDIR)$(BINDIR)/$(BIN)" "$(DESTDIR)$(MANDIR)/$(BIN).1" \
	  "$(DESTDIR)$(BASHDIR)/$(BIN)" "$(DESTDIR)$(ZSHDIR)/_$(BIN)" \
	  "$(DESTDIR)$(FISHDIR)/$(BIN).fish"

dist: ## Write the crate archive to target/package
	$(CARGO) package --locked --no-verify

distcheck: ## Check that two builds are byte for byte the same
	bash scripts/reproducible.sh
