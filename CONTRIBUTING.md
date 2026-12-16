# Contributing to `fullstack`

Thank you for your interest in contributing to `fullstack`!

## Prerequisites

- **Rust** 1.100+ (edition 2024)
- **GTK4 development headers** (for `fullstack-gtk`):
  - Debian / Ubuntu: `sudo apt install libgtk-4-dev pkg-config`
  - Fedora: `sudo dnf install gtk4-devel pkgconf-pkg-config`
  - Arch Linux: `sudo pacman -S gtk4 pkgconf`
- **[just](https://github.com/casey/just)** command runner (recommended)

> Note: `fullstack-core` and `fullstack-cli` (`fscalc`) have zero GTK4 dependencies and can be
> built and tested on headless machines with `cargo test -p fullstack-core -p fullstack-cli`.

## Workspace Layout

- `crates/fullstack-core` — 100% pure Rust RPN engine, lexer, unit algebra, formatting, and
  reference catalog.
- `crates/fullstack-cli` — Headless CLI and REPL (`fscalc`) depending only on `fullstack-core`.
- `crates/fullstack-gtk` — Thin GTK4 Wayland UI shell (`fullstack`), KDL config, theming, and
  session persistence.

## Architectural Guidelines

1. **Keep `fullstack-core` pure:** No GTK, Wayland, network, filesystem, or async runtime
   dependencies. Everything in `fullstack-core` must remain a deterministic, synchronous state
   machine.
2. **Preserve atomic line evaluation:** Evaluating a multi-token line must never leave the stack or
   variables half-mutated on error.
3. **No implicit unit attachment:** Bare unit tokens always push a `Unit` onto the stack. Attaching
   a unit to a scalar uses `*` or `/` (or an explicit glued literal like `3ft`).
4. **Stay offline and instant-start:** No network calls or currency conversion dependencies.

## Development Workflow

Run the full presubmit suite before opening a pull request:

```bash
just presubmit
```

This runs:
- `cargo fmt --all -- --check`
- `cargo clippy --workspace --all-targets -- -D warnings`
- `just license-check` (permissive SPDX allowlist via `deny.toml`)
- `cargo test --workspace` (including automated `book_examples` verification)

To run the GUI or CLI locally:

```bash
just run
just run-cli "3 mi hr / * km hr / to"
```

## Commit Messages

This project uses [Conventional Commits](https://www.conventionalcommits.org/):

- `feat: <summary>` — New user-facing capability
- `fix: <summary>` — Bug fix
- `docs: <summary>` — Documentation updates
- `refactor: <summary>` — Internal code restructuring without behavior changes
- `test: <summary>` — Adding or updating tests
- `chore: <summary>` — Build, CI, packaging, or maintenance tasks

## License

By contributing, you agree that your contributions will be licensed under the MIT-0 license in
[LICENSE](LICENSE).
