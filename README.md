<div align="center">
  <img src="assets/fullstack.svg" alt="fullstack logo" width="128" height="128" />
  <h1>fullstack</h1>
  <p><strong>A minimal, command-driven RPN calculator with dimensional units — GUI and CLI.</strong></p>

  <p>
    <a href="https://github.com/jtdubs/fullstack/actions/workflows/ci.yml"><img src="https://github.com/jtdubs/fullstack/actions/workflows/ci.yml/badge.svg" alt="CI" /></a>
    <a href="LICENSE"><img src="https://img.shields.io/badge/license-MIT--0-blue.svg" alt="License: MIT-0" /></a>
    <a href="https://github.com/jtdubs/fullstack/releases"><img src="https://img.shields.io/github/v/release/jtdubs/fullstack" alt="Release" /></a>
    <a href="Cargo.toml"><img src="https://img.shields.io/badge/rust-1.100%2B-orange.svg" alt="Rust 1.100+" /></a>
  </p>

  <p>
    <img src="assets/screenshot.png" alt="fullstack RPN calculator showing unit conversions and multi-word postfix input" width="420" />
  </p>
</div>

---

## Highlights

- **Stack-focused GTK4 UI** — No button pad: just a compact mode bar, a bottom-aligned value stack, and a single-line command entry. Resize vertically to reveal as much stack history as you want.
- **Multi-word RPN lines with atomic rollback** — Type `5 3 + 2 *` and press `Enter` to evaluate the whole sequence atomically (errors never leave the stack half-mutated). Press `Enter` on an empty line to duplicate top-of-stack.
- **First-class units & variables** (`Scalar`, `Quantity`, `Unit`, `Ident`):
  - `3 km hr / *` or `3km hr /` → `3 km/hr`
  - `3 km hr / * mi hr / to` → `1.8641135767 mi/hr`
  - `5ft 6in +` → `5.5 ft`
  - `10kg 9.8m s 2 ^ / * simplify` → `98 N`
  - `20degC degF to` → `68 degF`
  - `scalar` strips units back to a bare number
  - `9.81 'g store` binds variables for bare recall (`g`) or explicit `load`
- **Exact rationals & 256-bit scientific math** — Finite decimals, fractions, and rational unit conversions stay exact (`1 3 / 3 *` → `1`), while transcendentals and irrationals compute at 256-bit precision across full scientific range (`6.626e-34`, `100 !`, `exp(70)`).
- **Programmer & scientific modes** — `radmode`/`degmode`/`gradmode` angle modes, `dec`/`hex`/`bin`/`oct` bases with radix literals (`0xff`, `0b1010_0101`, `0o755`) and bitwise ops, plus `norm`/`fix`/`sci`/`eng`/`rat`/`mrat`/`frac`/`mixed` formatting.
- **Pure core + zero-GTK CLI (`fscalc`)** — All math, lexing, unit algebra, and undo/redo history live in 100% pure Rust (`fullstack-core`), with a headless `fscalc` binary for scripts, pipes, and REPL use. Strictly offline and instant-start.

---

## Keybindings

- **Space-gated instant operators**: Before typing a space, `+`, `*`, `/`, `^`, `%` (and `-` after a token, or Numpad `-` anytime) execute immediately without pressing Enter (`1 ↵ 1 +` → `2`). Once you press Space, operators type normally as part of a multi-word line until `Enter`.
- `F1` / `Ctrl+?` / `help [query]`: Toggle searchable command palette & quick-reference overlay (`Esc` to close)
- `Enter`: Evaluate command line (or duplicate top-of-stack if empty)
- `Tab` / `Shift+Tab`: Cycle completions for commands, constants, and units while typing; press `Tab` on an empty input to swap the top two stack items
- `Delete` / `Ctrl+BackSpace` (on empty input): Drop top-of-stack
- `Up` / `Down`: Command history
- `Ctrl+Z` / `Ctrl+Shift+Z` / `Ctrl+Y`: Undo / redo stack and variable state
- `Ctrl+C` (or click a stack row): Copy top-of-stack (when no text is selected), or click any stack row to copy its value (right-click for copy / pick / drop)
- `Ctrl+L`: Clear stack

---

## Quick Start

### Install

- **Debian / Ubuntu**: Download the latest `.deb` from [GitHub Releases](https://github.com/jtdubs/fullstack/releases) and run:
  ```bash
  sudo apt install ./fullstack_<version>-1_amd64.deb
  ```
  (A standalone headless `fscalc` `.deb` is also published for servers and terminal-only machines.)
- **Arch Linux / Nix / Fedora**: See [`packaging/aur/PKGBUILD`](packaging/aur/PKGBUILD), [`flake.nix`](flake.nix), and [`packaging/fedora/fullstack.spec`](packaging/fedora/fullstack.spec).
- **From Source**: Requires Rust 1.100+ and GTK4 development headers (`libgtk-4-dev` on Debian/Ubuntu, `gtk4-devel` on Fedora, `gtk4` on Arch; not needed if building `fullstack-cli` alone):
  ```bash
  just presubmit
  just install
  # Or stage into a custom root:
  PREFIX=/usr DESTDIR=/tmp/stage just install
  ```

### Headless CLI (`fscalc`)

`fscalc` is a lightweight, zero-GTK binary depending only on `fullstack-core`:

```bash
fscalc "3 mi hr / * km hr / to"       # 4.828032 km/hr
fscalc --deg "90 sin"                  # 1
fscalc --grad "100 sin"                # 1
printf '5ft 6in +\nm to\n' | fscalc    # 1.6764 m
fscalc                                 # interactive REPL
```

---

## Configuration & Session State

- **KDL config**: `$XDG_CONFIG_HOME/fullstack/config.kdl` (or `~/.config/fullstack/config.kdl`). See [`contrib/config.kdl`](contrib/config.kdl) for a complete starter file:
  ```kdl
  theme "system" // system, dark, light, catppuccin-mocha, gruvbox-dark, nord, solarized-dark, solarized-light

  font {
      family "monospace"
      size 13
  }

  window {
      decorations true
      width 420
      height 380
      min-width 280
      min-height 200
  }

  defaults {
      angle "rad"          // rad, deg, grad
      format "norm"        // norm, fix, sci, eng, rat, mrat, frac, mixed (e.g. `format "fix" precision=2`)
      base "dec"           // dec, hex, bin, oct
      thousands-sep false
  }

  session {
      persist true
      max-history 500
  }
  ```
- **Custom CSS**: Optional `$XDG_CONFIG_HOME/fullstack/style.css` layered on top of built-in styles.
- **Persistent state**: Stack, variables, command history, active modes, and window geometry are automatically saved to `$XDG_STATE_HOME/fullstack/state.json` (disable via `session { persist false }`).

---

## Documentation & Contributing

- [docs/architecture.md](docs/architecture.md) — Crate boundaries, pure core engine, atomic execution, and GTK4 Wayland shell
- [docs/grammar-and-units.md](docs/grammar-and-units.md) — Stack types, lexer rules, unit algebra, temperature handling, and command reference
- [docs/roadmap.md](docs/roadmap.md) — Completed phases and explicit non-goals
- [docs/releasing.md](docs/releasing.md) — Tag-driven release process and packaging verification
- [CONTRIBUTING.md](CONTRIBUTING.md) — Contributor guidelines and development workflow

---

## License

[MIT-0 (MIT No Attribution)](LICENSE)
