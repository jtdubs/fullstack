# Changelog

All notable changes to `fullstack` will be documented in this file.

The format is based on [Keep a Changelog](https://keepachangelog.com/en/1.1.0/),
and this project adheres to [Semantic Versioning](https://semver.org/spec/v2.0.0.html).

## [Unreleased]

## [0.2.2] - 2026-12-27

### Changed

- Added Forgejo Actions workflows for Arch Linux package publishing and documentation deployment,
  and updated the release workflow documentation for Forgejo-to-GitHub push mirroring.

## [0.2.1] - 2026-12-19

### Fixed

- Load user `style.css` via `load_from_path` in `fullstack-gtk` so relative `@import` rules resolve
  against the stylesheet's directory.

### Changed

- Lowered Rust MSRV to `1.99` and added `nix-direnv` / `mise` developer environment configuration.

## [0.2.0] - 2026-12-16

### Breaking Changes

- **Brace syntax for quoted blocks**: Quoted expression blocks moved from `[ ... ]` to `{ ... }`
  to reserve `[ ... ]` for 1D list/vector literals.
- **List-scoped statistics**: Statistical functions (`sum`, `mean`/`avg`, `median`/`med`, `prod`,
  `smin`, `smax`, `stdev`, `pstdev`, `var`, `pvar`) now operate on a `List` (`list -> value`); run
  `pack` first to aggregate the entire stack.
- **Toolchain & GTK4**: Bumped Rust MSRV to `1.100` (edition 2024) and upgraded `gtk4` to `0.10.3`.

### Added

- **Hybrid exact rational & 256-bit float engine**: Replaced `rust_decimal` with arbitrary-precision
  exact rationals (`1 3 / 3 *` → `1`) and automatic promotion to 256-bit floating-point for
  transcendentals and full scientific range.
- **Rational & fraction display modes**: Added exact `rat` / `mrat` modes and divisor-grid
  `D frac` / `D mixed` modes (plus Fractions submenu in the GTK4 mode bar).
- **Compound & glued unit literals**: Inline glued quantities (`3ft`, `5mi/hr`, `9.81m/s^2`,
  `-20degC`) and compound units (`km/hr`, `J/(mol*K)`, `s^-1`), plus expanded engineering units and
  25+ built-in physical constants (`c`, `g0`, `G`, `h_P`, `hbar`, `k_B`, `Na`, `R`, `q_e`, `eps0`,
  `mu0`, `m_e`, `m_p`, `atm0`, etc.).
- **Quoted `{ ... }` blocks & macros**: First-class `Block` values with `eval`/`exec`,
  auto-executing stored variable macros (`{inv swap inv + inv} 'par sto`), and persistent startup
  macros in `config.kdl`.
- **1D `[ ... ]` lists, vectors & broadcasting**: Isolated mini-stack list literals, generators
  (`range`, `linspace`, `repeat`), packing (`pack`, `->list`, `unpack`), list manipulation (`len`,
  `nth`, `slice`, `concat`, `append`, `lrev`, `sort`, `cumsum`, `diff`), element-wise & unit
  broadcasting, higher-order operations (`map`, `filter`, `fold`, `reduce`), and unit-aware vector
  math (`dot`, `cross`, `mag`/`vnorm`, `normalize`).
- **Complex numbers**: First-class `Complex` type (`i`, `3i`, `re`, `im`, `conj`, `arg`, `rect`,
  `polar`) with automatic real↔complex promotion and demotion across arithmetic, roots, logs, and
  trig/hyperbolic functions.
- **Numerical calculus**: Bracketed Brent–Dekker root-finding (`solve`) and adaptive Gauss–Kronrod
  quadrature (`integrate`) at 256-bit precision.
- **Financial / TVM**: Ordinary-annuity solvers (`pv`, `fv`, `pmt`, `nper`) and cash-flow list
  analysis (`npv`, `irr`).
- **Scientific, stack & programmer ergonomics**: `lastx`/`lx`, extended stack ops (`over`, `rot`,
  `roll`, `rolld`, `nip`, `tuck`, `2dup`, `2drop`, `dropn`, `reverse`), percentages (`pct`,
  `pctchg`, `pcttot`), combinatorics & number theory (`comb`, `perm`, `isprime`, `factor`, `cbrt`,
  `log2`, `logn`, `clamp`, `rand`, `->hms`/`hms->`), and integer bit ops (`u8`..`i64`, `popcnt`,
  `ctz`, `bitlen`, `bswap16`/`32`/`64`, `mask`, `pow2`).
- **mdBook documentation & testable examples**: Added a full tutorial, cookbook, and searchable
  reference in `book/` with GitHub Pages deployment and automated `book_examples` verification in
  `cargo test`.
- **Dependency license enforcement**: Enforced permissive Rust license allowlist via `deny.toml` /
  `just license-check` and bundled `THIRD_PARTY_LICENSES.txt` in release artifacts.

### Fixed

- Hardened Wayland GTK4 `Popover` grab lifecycle to prevent orphaned seat grabs when closing menus.
- Resolved code review findings across `fullstack-core`, `fullstack-cli`, and `fullstack-gtk`.

## [0.1.0] - 2026-12-14

### Added

- **Interactive UX & gradians mode**:
  - Top mode bar with clickable controls for angle mode (`RAD`/`DEG`/`GRAD`), number base
    (`DEC`/`HEX`/`BIN`/`OCT`), number format (`NORM`/`FIX`/`SCI`/`ENG`), and thousands separators.
  - Interactive command palette in the `F1` / `Ctrl+?` quick-reference overlay (responsive down to
    the app's `280px` minimum width).
  - `Tab` / `Shift+Tab` completion for commands, constants, and units in the entry bar (while
    preserving `Tab` on empty input to swap top two stack items).
  - Click-to-copy stack rows and right-click context menu (copy value, copy formatted, pick, drop).
  - Gradians angle mode (`grad` command, `--grad` CLI flag, and `angle "grad"` config option).
- **Headless CLI (`fscalc`)**: Zero-GTK binary in `crates/fullstack-cli` supporting one-shot
  expression evaluation (`fscalc "3 mi hr / * km hr / to"`), piped stdin, and a line-oriented
  interactive REPL with `help`, `stack`, and active mode prompts.
- **Desktop integration & packaging**: Freedesktop `.desktop` entry (`contrib/fullstack.desktop`),
  starter config (`contrib/config.kdl`), scalable SVG application icon (`assets/fullstack.svg`),
  man pages (`fullstack(1)` and `fscalc(1)`), `just install` / `just uninstall` with `PREFIX` and
  `DESTDIR`, `.deb` packaging via `cargo-deb`, AUR `PKGBUILD`, Fedora RPM spec, Nix flake, and
  automated tag-driven GitHub Releases.
- **Repository hygiene & CI**: `LICENSE` (MIT-0), `CHANGELOG.md`, `CONTRIBUTING.md`, `SECURITY.md`,
  `CODE_OF_CONDUCT.md`, GitHub issue/PR templates, Dependabot, and GitHub Actions CI running
  `just presubmit`, headless CLI verification, and `.deb` packaging checks.
- **Discoverability, config & persistence**:
  - Searchable quick-reference overlay (`F1`, `Ctrl+?`, `help [query]`).
  - Declarative KDL configuration (`$XDG_CONFIG_HOME/fullstack/config.kdl`), built-in theme presets,
    and optional `$XDG_CONFIG_HOME/fullstack/style.css` overrides.
  - Persistent session state (`$XDG_STATE_HOME/fullstack/state.json`) saving stack, variables,
    command history, active modes, and window geometry.
- **Modes, bases & variables**:
  - Radix literals (`0xff`, `0b1010_0101`, `0o755`), base display modes (`hex`, `bin`, `oct`,
    `dec`), and bitwise operations (`&`, `|`, `xor`, `~`, `<<`, `>>`).
  - Angle modes (`deg`, `rad`) with explicit angle unit overrides.
  - First-class quoted variable identifiers (`'x`), `store`/`sto`, `load`/`ld`, `vars`, `del`, and
    bare variable recall.
  - Additional math functions: `atan2`, `hypot`, `!`/`fact`, `gcd`, `lcm`, `sinh`, `cosh`, `tanh`.
- **Everyday ergonomics & GTK4 Wayland UI**:
  - Bottom-aligned stack view with pinned-to-bottom vertical resize, level gutter, TOS styling, and
    compact mode status pills.
  - Space-gated instant arithmetic operators, multi-word atomic line evaluation with undo/redo,
    smart number formatting (`norm`, `fix`, `sci`, `eng`, `sep`), and extra stack operations
    (`depth`, `pick`, `sum`, `mean`, `Delete`/`Tab` shortcuts).
  - Pure Rust `fullstack-core` engine with 9-element dimensional analysis, SI/IEC prefixes, affine
    temperature conversions, `to`, `scalar`, `simplify`, and `si`.
