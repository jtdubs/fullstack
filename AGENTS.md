# AGENTS.md

Guidance for coding agents and contributors working on `fullstack`.

## Project Vision

`fullstack` is a lightweight, keyboard-first Wayland RPN calculator written in Rust and GTK4.
The UI is intentionally minimal: a bottom-aligned value stack and a single-line command entry box
with no touchscreen button pad.

Core capabilities:
- **Multi-word line evaluation** (`5 3 + 2 *` + Enter → `16`), with atomic rollback on error.
- **First-class units** using a pure 4-type stack model (`Scalar`, `Quantity`, `Unit`, `Ident`), `*`/`/`
  unit attachment, optional glued literals (`3ft`), postfix `to` conversion, `scalar` stripping,
  and `simplify` / `si` canonicalization.

## Essential References

- **Documentation Map**: [docs/README.md](docs/README.md)
- **Architecture**: [docs/architecture.md](docs/architecture.md)
- **Grammar & Units**: [docs/grammar-and-units.md](docs/grammar-and-units.md)
- **Roadmap**: [docs/roadmap.md](docs/roadmap.md)

## Architectural Rules (Non-Negotiable)

1. **Keep `fullstack-core` 100% pure.**
   - `fullstack-core` MUST NOT depend on `gtk4`, Wayland libraries, or any IO/async runtime.
   - All lexing, unit algebra, dimensional analysis, stack operations, and undo/redo history live in
     `fullstack-core` as a deterministic, synchronous state machine.
2. **Atomic line evaluation.**
   - Evaluating a multi-token line must never leave the stack half-mutated on error. Snapshot before
     evaluating, commit + push undo entry on success, restore on error.
3. **No implicit unit-attachment magic.**
   - Bare unit tokens always push a `Unit` onto the stack. Attaching a unit to a scalar uses `*` or
     `/` (or an explicit glued literal like `3ft`).
4. **No currency or network dependencies.**
   - `fullstack` is strictly offline and instant-start.

## Engineering Style

- Import types and traits directly into scope with `use`; avoid inline 3+ segment paths.
- Keep modules cohesive around conceptual boundaries (`lexer`, `units`, `engine`).
- Avoid backwards-compatibility shims for internal APIs — update all call sites in lockstep.

## Jujutsu Operations

This repo uses Jujutsu (`.jj`) colocated with Git (`.git`).
- Never run direct `git` commands (`git commit`, `git checkout`, `git push`).
- Always pass `--no-pager` to every `jj` command.
- Use Conventional Commits: `<type>: <summary>` (`feat`, `fix`, `docs`, `chore`, `test`, `refactor`).
- Never push or publish to remotes autonomously.

## Verification

Every change must pass `just presubmit` (`cargo fmt --all -- --check`, `cargo clippy --workspace --all-targets -- -D warnings`, `cargo test --workspace`).
