# Changelog

All notable changes to `fullstack` will be documented in this file.

The format is based on [Keep a Changelog](https://keepachangelog.com/en/1.1.0/),
and this project adheres to [Semantic Versioning](https://semver.org/spec/v2.0.0.html).

## [Unreleased]

### Added

- **Headless CLI (`fscalc`)**: Zero-GTK binary in `crates/fullstack-cli` supporting one-shot
  expression evaluation (`fscalc "3 mi hr / * km hr / to"`), piped stdin, and a line-oriented
  interactive REPL with `help`, `stack`, and active mode prompts.
- **Desktop integration & packaging**: Freedesktop `.desktop` entry (`contrib/fullstack.desktop`),
  scalable SVG application icon (`assets/fullstack.svg`), man pages (`fullstack(1)` and
  `fscalc(1)`), `just install` / `just uninstall` with `PREFIX` and `DESTDIR`, and `cargo-deb`
  metadata for `.deb` packaging.
- **Repository hygiene & CI**: `LICENSE` (MIT-0), `CHANGELOG.md`, `CONTRIBUTING.md`, and GitHub
  Actions CI running `just presubmit`.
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
