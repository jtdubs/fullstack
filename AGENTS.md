# AGENTS.md

Guidance for coding agents and contributors working on `fullstack`.

## Project Vision

`fullstack` is a lightweight, keyboard-first Wayland RPN calculator written in Rust and GTK4.
The UI is intentionally minimal: a bottom-aligned value stack and a single-line command entry box
with no touchscreen button pad.

Core capabilities:
- **Multi-word line evaluation** (`5 3 + 2 *` + Enter → `16`), with atomic rollback on error.
- **First-class units & macros** using a pure 5-type stack model (`Scalar`, `Quantity`, `Unit`,
  `Ident`, `Block`), `*`/`/` unit attachment, optional glued literals (`3ft`), postfix `to`
  conversion, `scalar` stripping, `simplify` / `si` canonicalization, and `[ ... ]` quoted blocks.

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

## GTK4 / Wayland UI Rules

GTK4 `Popover`s own Wayland `xdg_popup` modal seat grabs; violating their lifecycle can orphan the
grab and freeze all keyboard/mouse input in the window. Follow these rules in `fullstack-gtk`:

- **Dispatch popover actions from `connect_closed`, not click handlers.** Store the pending action
  on click, call `popover.popdown()`, and dispatch via `glib::idle_add_local_once` inside
  `Popover::connect_closed` so the grab is fully released before widgets are rebuilt or hidden.
- **Never mutate a `Popover`'s child tree (or destroy its parent) while `popover.is_visible()`.**
  Guard dynamic popover rebuilds (e.g. `vars_list`) behind `!popover.is_visible()` and defer to
  `connect_closed`. For transient popovers, call `popover.unparent()` in `connect_closed` before
  rebuilding the parent container.
- **Never set `tooltip_text` on widgets inside a `Popover`.** Tooltips create nested child
  `xdg_popup` surfaces that can deadlock or orphan grabs when the parent popover closes.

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
