#!/usr/bin/env python3
# SPDX-FileCopyrightText: 2026 Sebastien Rousseau <sebastienrousseau@users.noreply.github.com>
# SPDX-License-Identifier: Apache-2.0 OR MIT
"""Fail if README.md drifts from the portfolio README template.

The template (README-TEMPLATE.md in sebastienrousseau/standards) fixes
the level-2 headings and their order, and every {{UPPER_SNAKE_CASE}}
variable must be replaced. This checks both, so a README edit that
drops "Stability guarantees" or leaves a placeholder fails CI rather
than the next audit.
"""

from __future__ import annotations

import pathlib
import re
import sys

README = pathlib.Path(__file__).resolve().parent.parent / "README.md"
HEADINGS = [
    "Contents",
    "Install",
    "Requirements",
    "Quick Start",
    "The {project} ecosystem",
    "Capabilities at a glance",
    "Ecosystem comparison",
    "Benchmarks",
    "Features",
    "Configuration",
    "Examples",
    "When not to use {project}",
    "Development",
    "Security",
    "Documentation",
    "Stability guarantees",
    "License",
]
# The template's badge row carries the public OpenSSF Scorecard badge.
# From 0.0.18 the Scorecard workflow publishes its results, so the badge
# shows a real score; scripts/test-scorecard-policy.py holds the
# workflow to the rules that publishing depends on.
STRUCTURE = [
    "<!-- SPDX-License-Identifier:",
    '<p align="center">',
    '<h1 align="center">',
    "img.shields.io/ossf-scorecard/github.com/sebastienrousseau/oxml-mcp?style=for-the-badge",
]
# Braces inside code (JSON, a ${{ expression }}) are content, not a
# template variable, so code is stripped before looking for one.
FENCED = re.compile(r"(?ms)^[ \t]*(```|~~~).*?^[ \t]*\1[ \t]*$")
INLINE = re.compile(r"`[^`\n]*`")
TOKEN = re.compile(r"\{\{\s*[A-Z][A-Z0-9_]*\s*\}\}")
H1 = re.compile(r'<h1 align="center">([^<]+)</h1>')


def problems(text: str) -> list[str]:
    found = [f"missing structure: {s}" for s in STRUCTURE if s not in text]
    title = H1.search(text)
    if not title:
        return found + ["no centred <h1> naming the project"]
    if TOKEN.search(INLINE.sub("", FENCED.sub("", text))):
        found.append("an unresolved {{TEMPLATE_VARIABLE}} remains")
    project = title.group(1).strip()
    want = [h.format(project=project) for h in HEADINGS]
    have = re.findall(r"(?m)^## ([^\n]+)$", FENCED.sub("", text))
    if have != want:
        found += [f"missing heading: {h}" for h in want if h not in have]
        found += [f"unexpected heading: {h}" for h in have if h not in want]
        if not found:
            found.append("headings are out of the template's order")
    return found


def main() -> int:
    found = problems(README.read_text(encoding="utf-8"))
    for line in found:
        print(f"::error file=README.md::{line}")
    if found:
        return 1
    print("README.md follows the template")
    return 0


if __name__ == "__main__":
    sys.exit(main())
