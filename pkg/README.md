<!-- SPDX-License-Identifier: Apache-2.0 OR MIT -->

# Packages

Nothing in this directory is a finished package: `generate.py` writes
them from `Cargo.toml`, so the version, summary and licence are stated
once.

| Package | How it is made | What checks it |
| :--- | :--- | :--- |
| Static binaries (Linux x86-64 and ARM64) | `scripts/package-binary.sh`, on release | CI builds the x86-64 one on every change and fails if it is not static |
| Binaries for macOS and Windows | the same script, on release | the release job builds each on its own system |
| Debian `.deb` | `generate.py deb`, from a static binary | CI installs it with `dpkg`, runs it and removes it |
| Homebrew formula | `generate.py recipes` | CI checks the syntax with `ruby -c` |
| Arch `PKGBUILD` | `generate.py recipes` | CI checks the syntax with `bash -n` |
| Nix expression | `generate.py recipes` | not built in CI |
| RPM spec | `generate.py recipes` | not built in CI |

The four recipes build from the crate archive on crates.io and are
attached to each release as `oxml-mcp-<version>-recipes.tar.gz`.
Submitting one to a distribution is the maintainer's decision; none has
been submitted from here.

```bash
cargo package --locked --no-verify
python3 pkg/generate.py recipes --crate target/package/oxml-mcp-<version>.crate --out recipes
```

[VERIFYING.md](../docs/VERIFYING.md) says how to check a download.
