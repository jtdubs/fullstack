# Installation

`fullstack` ships two binaries:

- **`fullstack`** — the minimal GTK4 Wayland/Linux desktop application.
- **`fscalc`** — a zero-GTK headless CLI and REPL depending only on `fullstack-core`, ideal for terminals, scripts, and servers.

## Debian / Ubuntu

Download the latest `.deb` from [GitHub Releases](https://github.com/jtdubs/fullstack/releases) and install it with `apt`:

```bash
sudo apt install ./fullstack_<version>-1_amd64.deb
```

For headless machines or terminal-only use, a standalone `fscalc_<version>-1_amd64.deb` package is also published on every release.

## Arch Linux, Nix & Fedora

Packaging manifests live directly in the repository:

- **Arch Linux**: `packaging/aur/PKGBUILD`
- **Nix**: `flake.nix` (`nix build` or `nix run`)
- **Fedora**: `packaging/fedora/fullstack.spec`

## From Source

Building from source requires **Rust 1.100+** (edition 2024). If you want the GTK4 GUI, also install the GTK4 development headers:

- **Debian / Ubuntu**: `sudo apt install libgtk-4-dev`
- **Fedora**: `sudo dnf install gtk4-devel`
- **Arch Linux**: `sudo pacman -S gtk4`

Then clone and install:

```bash
git clone https://github.com/jtdubs/fullstack.git
cd fullstack
just presubmit
just install
```

You can stage into a custom prefix or root:

```bash
PREFIX=/usr DESTDIR=/tmp/stage just install
```

### Headless CLI Only (No GTK4 Required)

If you only want `fscalc` without installing GTK4 headers:

```bash
cargo install --path crates/fullstack-cli
```

Verify your installation:

```bash
fscalc --version
fscalc "5ft 6in + m to"
# 1.6764 m
```
