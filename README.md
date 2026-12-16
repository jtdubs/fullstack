<div align="center">
  <img src="assets/fullstack.svg" alt="fullstack logo" width="128" height="128" />
  <h1>fullstack</h1>
  <p><strong>A minimal, command-driven RPN calculator with first-class dimensional units — GUI and CLI.</strong></p>

  <p>
    <a href="https://github.com/jtdubs/fullstack/actions/workflows/ci.yml"><img src="https://github.com/jtdubs/fullstack/actions/workflows/ci.yml/badge.svg" alt="CI" /></a>
    <a href="https://jtdubs.github.io/fullstack/"><img src="https://img.shields.io/badge/docs-GitHub%20Pages-81A1C1.svg" alt="Docs" /></a>
    <a href="LICENSE"><img src="https://img.shields.io/badge/license-MIT--0-blue.svg" alt="License: MIT-0" /></a>
    <a href="https://github.com/jtdubs/fullstack/releases"><img src="https://img.shields.io/github/v/release/jtdubs/fullstack" alt="Release" /></a>
    <a href="Cargo.toml"><img src="https://img.shields.io/badge/rust-1.100%2B-orange.svg" alt="Rust 1.100+" /></a>
  </p>

  <p>
    <img src="assets/screenshot.png" alt="fullstack RPN calculator showing unit conversions and multi-word postfix input" width="420" />
  </p>
</div>

**[Read the Documentation & Step-by-Step Tutorial →](https://jtdubs.github.io/fullstack/)**

---

## Highlights

- **Minimal GTK4 UI** — No button pad: just a compact mode bar, a bottom-aligned value stack, and a single-line command entry with space-gated instant operators (`1 ↵ 1 +` → `2`) and <kbd>F1</kbd> searchable help.
- **Multi-word RPN with atomic rollback** — Type `5 3 + 2 *` and press `Enter` to evaluate atomically; errors never leave the stack half-mutated.
- **First-class dimensional units** — Attach units explicitly (`3 km hr / *`) or via glued/compound literals (`5mi/hr km/hr to`), add compatible quantities (`5ft 6in +` → `5.5 ft`), canonicalize (`simplify`, `si`), convert affine temperatures (`20degC degF to`), and use 25+ physical constants.
- **Variables, `{ ... }` blocks & `[ ... ]` lists** — Store values or auto-executing macros (`{inv swap inv + inv} 'par sto`), work with 1D lists and vectors (`[1, 2, 3] 10 *`, `map`, `filter`, `fold`, `dot`, `cross`), and run list-scoped statistics (`mean`, `median`, `stdev`).
- **Exact rationals, 256-bit math, complex, calculus & TVM** — Exact fractions (`1 3 / 3 *` → `1`), programmer bases & bitwise ops (`hex`/`bin`/`oct`), automatic real↔complex promotion (`-1 sqrt` → `i`), bracketed `solve` / adaptive `integrate`, and financial functions (`pmt`, `pv`, `fv`, `nper`, `npv`, `irr`).
- **Pure core + zero-GTK CLI (`fscalc`)** — All math, lexing, unit algebra, and undo/redo history live in 100% pure Rust (`fullstack-core`), with a headless `fscalc` binary for scripts, pipes, and REPL use. Strictly offline and instant-start.

---

## Quick Start

### Install

- **Debian / Ubuntu:** Download the latest `.deb` from [GitHub Releases](https://github.com/jtdubs/fullstack/releases) and run `sudo apt install ./fullstack_<version>-1_amd64.deb` (a standalone headless `fscalc` `.deb` is also published).
- **Arch Linux / Nix / Fedora:** See [`packaging/aur/PKGBUILD`](packaging/aur/PKGBUILD), [`flake.nix`](flake.nix), and [`packaging/fedora/fullstack.spec`](packaging/fedora/fullstack.spec).
- **From Source:** Requires Rust 1.100+ and GTK4 headers (`libgtk-4-dev` / `gtk4-devel` / `gtk4`, not needed for `fscalc` alone); install with `just install`.

### Try `fscalc`

```bash
fscalc "3 mi hr / * km hr / to"            # 4.828032 km/hr
fscalc --deg "90 sin"                       # 1
fscalc "[0degC, 20degC, 100degC] degF to"   # [32degF, 68degF, 212degF]
fscalc                                      # interactive REPL
```

Follow along with the **[First Session Guide](https://jtdubs.github.io/fullstack/getting-started/first-session.html)** and **[Step-by-Step Tutorial](https://jtdubs.github.io/fullstack/tutorial/01-rpn-and-stack.html)**.

---

## Documentation

### User Guide (GitHub Pages)
- **[Step-by-Step Tutorial](https://jtdubs.github.io/fullstack/tutorial/01-rpn-and-stack.html)** — RPN & stack basics, exact rationals & programmer mode, units, variables, `{ ... }` blocks & macros, `[ ... ]` lists & vectors, stats/complex/calculus, and financial TVM
- **[`fscalc` CLI & Scripting](https://jtdubs.github.io/fullstack/guides/fscalc-cli.html)** · **[Configuration & Theming (`config.kdl`)](https://jtdubs.github.io/fullstack/guides/configuration.html)** · **[Cookbook](https://jtdubs.github.io/fullstack/guides/cookbook.html)**
- **[Keybindings Cheat Sheet](https://jtdubs.github.io/fullstack/reference/keybindings.html)** · **[Command Reference](https://jtdubs.github.io/fullstack/reference/commands.html)** · **[Units & Constants](https://jtdubs.github.io/fullstack/reference/units-and-constants.html)**

### Architecture & Contributing (`docs/`)
`fullstack` is a three-crate Cargo workspace separating pure domain logic (`fullstack-core`) from the headless CLI (`fullstack-cli`) and GTK4 Wayland UI (`fullstack-gtk`).

```bash
just presubmit   # fmt, clippy, license-check, unit tests & mdBook example verification
```

- [CONTRIBUTING.md](CONTRIBUTING.md) — Contributor guidelines and development workflow
- [docs/architecture.md](docs/architecture.md) — Crate boundaries, pure core engine, atomic execution, and GTK4 Wayland shell
- [docs/grammar-and-units.md](docs/grammar-and-units.md) — 7-type stack model, lexer rules, unit algebra, and command overview
- [docs/roadmap.md](docs/roadmap.md) — Completed phases and explicit non-goals
- [docs/releasing.md](docs/releasing.md) — Tag-driven release process and packaging verification

---

## License

[MIT-0 (MIT No Attribution)](LICENSE)
