#!/usr/bin/env python3
# SPDX-FileCopyrightText: 2026 Sebastien Rousseau <sebastienrousseau@users.noreply.github.com>
# SPDX-License-Identifier: Apache-2.0 OR MIT
"""Write the distribution packages from Cargo.toml.

Nothing here is written by hand twice: the name, version, summary,
licence and home page come from the manifest, and the checksum from the
crate archive a recipe downloads.

    generate.py recipes --crate FILE.crate --out DIR
        Homebrew formula, Arch PKGBUILD, Nix expression and RPM spec,
        each building the archive published on crates.io.
    generate.py deb --stage DIR --target TRIPLE --out DIR
        A Debian package of a static binary that
        scripts/package-binary.sh staged. Needs dpkg-deb.
"""

import argparse
import base64
import hashlib
import shutil
import subprocess
import tempfile
import tomllib
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
MAINTAINER = "Sebastien Rousseau <sebastienrousseau@users.noreply.github.com>"
DEB_ARCH = {"x86_64": "amd64", "aarch64": "arm64"}
# Where each file of a staged archive goes in a package tree.
SHARE = "usr/share"

HOMEBREW = """\
# SPDX-License-Identifier: Apache-2.0 OR MIT
class {ruby_class} < Formula
  desc "{summary}"
  homepage "{homepage}"
  url "{url}"
  sha256 "{sha256}"
  license any_of: ["Apache-2.0", "MIT"]

  depends_on "rust" => :build

  def install
    system "tar", "--strip-components=1", "-xzf", cached_download
    system "cargo", "install", *std_cargo_args
    (man1/"{bin}.1").write Utils.safe_popen_read(bin/"{bin}", "--manpage")
    generate_completions_from_executable(bin/"{bin}", "--completions")
  end

  test do
    assert_match "{version}", shell_output("#{{bin}}/{bin} --version")
  end
end
"""

PKGBUILD = """\
# SPDX-License-Identifier: Apache-2.0 OR MIT
# Maintainer: {maintainer}
pkgname={crate}
pkgver={version}
pkgrel=1
pkgdesc="{summary}"
arch=('x86_64' 'aarch64')
url="{homepage}"
license=('Apache-2.0 OR MIT')
depends=('gcc-libs')
makedepends=('cargo')
source=("$pkgname-$pkgver.tar.gz::{url}")
sha256sums=('{sha256}')

prepare() {{
  cd "$pkgname-$pkgver"
  cargo fetch --locked
}}

build() {{
  cd "$pkgname-$pkgver"
  cargo build --frozen --release
}}

check() {{
  cd "$pkgname-$pkgver"
  cargo test --frozen
}}

package() {{
  cd "$pkgname-$pkgver"
  install -Dm755 target/release/{bin} "$pkgdir/usr/bin/{bin}"
  target/release/{bin} --manpage | install -Dm644 /dev/stdin "$pkgdir/usr/share/man/man1/{bin}.1"
  target/release/{bin} --completions bash | install -Dm644 /dev/stdin "$pkgdir/usr/share/bash-completion/completions/{bin}"
  target/release/{bin} --completions zsh | install -Dm644 /dev/stdin "$pkgdir/usr/share/zsh/site-functions/_{bin}"
  target/release/{bin} --completions fish | install -Dm644 /dev/stdin "$pkgdir/usr/share/fish/vendor_completions.d/{bin}.fish"
  install -Dm644 -t "$pkgdir/usr/share/licenses/$pkgname" LICENSE-APACHE LICENSE-MIT
}}
"""

NIX = """\
# SPDX-License-Identifier: Apache-2.0 OR MIT
# Cargo.lock beside this file is the one in the crate archive.
{{ lib, rustPlatform, fetchurl, installShellFiles }}:

rustPlatform.buildRustPackage {{
  pname = "{crate}";
  version = "{version}";

  src = fetchurl {{
    name = "{crate}-{version}.tar.gz";
    url = "{url}";
    hash = "{sri}";
  }};

  cargoLock.lockFile = ./Cargo.lock;

  nativeBuildInputs = [ installShellFiles ];

  postInstall = ''
    $out/bin/{bin} --manpage > {bin}.1
    installManPage {bin}.1
    installShellCompletion --cmd {bin} \\
      --bash <($out/bin/{bin} --completions bash) \\
      --zsh <($out/bin/{bin} --completions zsh) \\
      --fish <($out/bin/{bin} --completions fish)
  '';

  meta = {{
    description = "{summary}";
    homepage = "{homepage}";
    license = with lib.licenses; [ asl20 mit ];
    mainProgram = "{bin}";
  }};
}}
"""

RPM = """\
# SPDX-License-Identifier: Apache-2.0 OR MIT
# The build downloads its crates (Cargo.lock pins and checks each one);
# an offline builder vendors them first.
Name:           {crate}
Version:        {version}
Release:        1%{{?dist}}
Summary:        {summary}
License:        Apache-2.0 OR MIT
URL:            {homepage}
Source0:        {url}#/%{{name}}-%{{version}}.tar.gz
BuildRequires:  cargo >= {msrv}

%description
{summary}.

%prep
%autosetup

%build
cargo build --release --locked

%check
cargo test --locked

%install
install -Dm755 target/release/{bin} %{{buildroot}}%{{_bindir}}/{bin}
mkdir -p %{{buildroot}}%{{_mandir}}/man1 %{{buildroot}}%{{bash_completions_dir}} \\
  %{{buildroot}}%{{zsh_completions_dir}} %{{buildroot}}%{{fish_completions_dir}}
target/release/{bin} --manpage > %{{buildroot}}%{{_mandir}}/man1/{bin}.1
target/release/{bin} --completions bash > %{{buildroot}}%{{bash_completions_dir}}/{bin}
target/release/{bin} --completions zsh > %{{buildroot}}%{{zsh_completions_dir}}/_{bin}
target/release/{bin} --completions fish > %{{buildroot}}%{{fish_completions_dir}}/{bin}.fish

%files
%license LICENSE-APACHE LICENSE-MIT
%doc README.md CHANGELOG.md
%{{_bindir}}/{bin}
%{{_mandir}}/man1/{bin}.1*
%{{bash_completions_dir}}/{bin}
%{{zsh_completions_dir}}/_{bin}
%{{fish_completions_dir}}/{bin}.fish
"""

CONTROL = """\
Package: {crate}
Version: {version}-1
Section: utils
Priority: optional
Architecture: {arch}
Maintainer: {maintainer}
Homepage: {homepage}
Description: {summary}
 A static binary: it needs no library from the system.
"""


def manifest():
    """The facts every package states, from Cargo.toml."""
    data = tomllib.loads((ROOT / "Cargo.toml").read_text(encoding="utf-8"))
    package = data["package"]
    crate, version = package["name"], package["version"]
    return {
        "crate": crate,
        "version": version,
        "bin": data["bin"][0]["name"],
        "summary": package["description"],
        "homepage": package["repository"],
        "msrv": package["rust-version"],
        "maintainer": MAINTAINER,
        "ruby_class": "".join(part.capitalize() for part in crate.split("-")),
        "url": f"https://static.crates.io/crates/{crate}/{crate}-{version}.crate",
    }


def recipes(args):
    """Write the four recipes that build the published crate archive."""
    facts = manifest()
    digest = hashlib.sha256(args.crate.read_bytes())
    facts["sha256"] = digest.hexdigest()
    facts["sri"] = "sha256-" + base64.b64encode(digest.digest()).decode("ascii")
    files = {
        f"homebrew/{facts['crate']}.rb": HOMEBREW,
        "arch/PKGBUILD": PKGBUILD,
        "nix/package.nix": NIX,
        f"rpm/{facts['crate']}.spec": RPM,
    }
    for name, template in files.items():
        path = args.out / name
        path.parent.mkdir(parents=True, exist_ok=True)
        path.write_text(template.format(**facts), encoding="utf-8")
        print(path)
    shutil.copy(ROOT / "Cargo.lock", args.out / "nix" / "Cargo.lock")


def layout(facts):
    """Staged file: where a Debian package installs it."""
    name, doc = facts["bin"], f"{SHARE}/doc/{facts['crate']}"
    return {
        name: f"usr/bin/{name}",
        f"man/{name}.1": f"{SHARE}/man/man1/{name}.1",
        f"completions/{name}.bash": f"{SHARE}/bash-completion/completions/{name}",
        f"completions/{name}.zsh": f"{SHARE}/zsh/vendor-completions/_{name}",
        f"completions/{name}.fish": f"{SHARE}/fish/vendor_completions.d/{name}.fish",
        "README.md": f"{doc}/README.md",
        "LICENSE-APACHE": f"{doc}/LICENSE-APACHE",
        "LICENSE-MIT": f"{doc}/LICENSE-MIT",
    }


def deb(args):
    """Build a Debian package from a staged release archive."""
    facts = manifest()
    facts["arch"] = DEB_ARCH[args.target.split("-")[0]]
    with tempfile.TemporaryDirectory() as folder:
        tree = Path(folder)
        tree.chmod(0o755)
        for source, place in layout(facts).items():
            path = tree / place
            path.parent.mkdir(parents=True, exist_ok=True)
            shutil.copy(args.stage / source, path)
            path.chmod(0o755 if place.startswith("usr/bin/") else 0o644)
        (tree / "DEBIAN").mkdir()
        control = CONTROL.format(**facts)
        (tree / "DEBIAN" / "control").write_text(control, encoding="utf-8")
        out = args.out / "{crate}_{version}-1_{arch}.deb".format(**facts)
        subprocess.run(
            ["dpkg-deb", "--root-owner-group", "--build", str(tree), str(out)],
            check=True,
        )


def main():
    """Entry point."""
    parser = argparse.ArgumentParser(description="Write the distribution packages.")
    commands = parser.add_subparsers(required=True)
    one = commands.add_parser("recipes")
    one.add_argument("--crate", type=Path, required=True)
    one.add_argument("--out", type=Path, required=True)
    one.set_defaults(run=recipes)
    two = commands.add_parser("deb")
    two.add_argument("--stage", type=Path, required=True)
    two.add_argument("--target", required=True)
    two.add_argument("--out", type=Path, required=True)
    two.set_defaults(run=deb)
    args = parser.parse_args()
    args.run(args)


if __name__ == "__main__":
    main()
