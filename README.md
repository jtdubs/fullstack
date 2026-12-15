# fullstack

A lightweight, keyboard-first RPN calculator for Wayland with multi-word command entry and
first-class units.

## Highlights

- **Stack-focused UI**: No button pad — just a bottom-aligned value stack and a command input bar.
  Resize vertically to see as much of the stack as you want.
- **Multi-word RPN lines**: Type `5 3 + 2 *` and press Enter to evaluate the whole sequence
  atomically. Press Enter on an empty line to duplicate top-of-stack.
- **Pure 3-type unit model** (`Scalar`, `Quantity`, `Unit`):
  - `3 km hr / *` or `3km hr /` → `3 km/hr`
  - `3 km hr / * mi hr / to` → `1.8641135767 mi/hr`
  - `5ft 6in +` → `5.5 ft`
  - `10kg 9.8m s 2 ^ / * simplify` → `98 N`
  - `20degC degF to` → `68 degF`
  - `scalar` strips units back to a bare number

## Keybindings

- **Space-gated instant operators**: Before typing a space, `+`, `*`, `/`, `^`, `%` (and `-` after
  a token, or Numpad `-` anytime) execute immediately without pressing Enter (`1 ↵ 1 +` → `2`).
  Once you press Space, operators type normally as part of a multi-word line until `Enter`.
- `Enter`: Evaluate command line (or duplicate top-of-stack if empty)
- `Delete` / `Ctrl+BackSpace` (on empty input): Drop top-of-stack
- `Tab` (on empty input): Swap top two stack items
- `Up` / `Down`: Command history
- `Ctrl+Z` / `Ctrl+Shift+Z`: Undo / redo stack state
- `Ctrl+C`: Copy top-of-stack (when no text is selected in the input box)
- `Ctrl+L`: Clear stack

## Building & Running

Requires Rust and GTK4 development headers (`libgtk-4-dev` on Debian/Ubuntu):

```bash
just presubmit
just run
```
