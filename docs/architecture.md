# Architecture

## Crate Boundaries

`fullstack` is split into three crates:

1. **`fullstack-core`** — 100% pure Rust library with zero GUI or IO dependencies.
   - `number`: hybrid numeric engine combining exact arbitrary-precision rationals (`dashu-ratio`)
     with a 256-bit floating-point fallback (`astro-float`) for irrationals, transcendentals, and
     oversized rationals, with lossless bit-exact `serde` serialization.
   - `lexer`: tokenizes whitespace-separated commands, numbers, scientific notation, and glued
     quantity literals (`3ft`, `5.5m`).
   - `units`: dimensional analysis engine with a fixed 9-element dimension vector, programmatic SI
     and IEC binary prefixes, compound unit arithmetic, affine temperature conversions, and
     canonicalization (`simplify`, `si`).
   - `format`: display formatting across `Normal`, `Fixed`, `Scientific`, `Engineering`,
     divisor-grid fractions (`frac`/`mixed`), exact rationals (`rat`/`mrat`), and integer radices.
   - `engine`: `Calculator` state machine owning the `Vec<Value>` stack, variable bindings,
     undo/redo stacks, serializable `CalculatorState`, and atomic multi-token line evaluation.
   - `reference`: static searchable quick-reference catalog of commands, constants, units, and
     shortcuts.
2. **`fullstack-cli`** (`fscalc`) — Lightweight, zero-GTK headless CLI and line-oriented REPL
   depending only on `fullstack-core`.
   - Supports one-shot expression evaluation, piped stdin scripts, and an interactive REPL with
     `help` search and mode-aware prompts.
3. **`fullstack-gtk`** (`fullstack`) — Thin GTK4 native Wayland application.
   - Owns the window, bottom-aligned scrollable stack view, always-focused single-line `Entry`,
     inline error banner, searchable quick-reference overlay (`help_overlay`), KDL configuration and
     theming (`config`), XDG session state persistence (`session`), command history navigation, and
     clipboard integration.
   - Never implements math or unit logic directly.

## Atomic Line Evaluation & Undo

Evaluating a line of tokens snapshots the current stack before execution:
- If all tokens succeed, the previous stack is pushed onto the undo history (and redo history is
  cleared).
- If any token fails (stack underflow, unknown token, dimension mismatch, division by zero), the
  stack is restored untouched and a structured `CalcError` is returned so the UI can display it
  inline while keeping the user's input editable.
