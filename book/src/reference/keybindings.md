# Keybindings & UI Cheat Sheet

## Command Entry & Stack Shortcuts

| Shortcut | Context | Action |
| :--- | :--- | :--- |
| <kbd>Enter</kbd> | Input non-empty | Evaluate the entire command line atomically |
| <kbd>Enter</kbd> | Input empty | Duplicate top-of-stack (`dup`) |
| <kbd>Tab</kbd> / <kbd>Shift</kbd>+<kbd>Tab</kbd> | While typing | Cycle completions for commands, constants, units, and variables |
| <kbd>Tab</kbd> | Input empty | Swap top two stack items (`swap`) |
| <kbd>Delete</kbd> / <kbd>Ctrl</kbd>+<kbd>Backspace</kbd> | Input empty | Drop top-of-stack (`drop`) |
| <kbd>↑</kbd> / <kbd>↓</kbd> | Anytime | Navigate command history |
| <kbd>Ctrl</kbd>+<kbd>Z</kbd> | Anytime | Undo stack and variable state (`undo`) |
| <kbd>Ctrl</kbd>+<kbd>Shift</kbd>+<kbd>Z</kbd> / <kbd>Ctrl</kbd>+<kbd>Y</kbd> | Anytime | Redo (`redo`) |
| <kbd>Ctrl</kbd>+<kbd>C</kbd> | No text selected | Copy top-of-stack value to clipboard |
| <kbd>Ctrl</kbd>+<kbd>L</kbd> | Anytime | Clear stack (`clear`) |
| <kbd>F1</kbd> / <kbd>Ctrl</kbd>+<kbd>?</kbd> | Anytime | Toggle searchable quick-reference overlay |
| <kbd>Esc</kbd> | Anytime | Clear input/error message, or close open overlay |

## Space-Gated Instant Operators

Before you type a <kbd>Space</kbd> in the command entry:

- `+`, `*`, `/`, `^`, and `%` execute immediately without pressing <kbd>Enter</kbd>.
- `-` executes immediately when typed after a token (or anytime on Numpad `-`); typing `-` at the start of an empty line starts a negative number literal.
- Once you press <kbd>Space</kbd>, instant operators are disabled for the rest of the line so multi-word expressions (`5 3 + 2 *`) evaluate atomically on <kbd>Enter</kbd>.

## Mouse Actions

- **Left-click a stack row** — copy that value to the clipboard.
- **Right-click a stack row** — open context menu to **Copy**, **Pick** (copy to top of stack), or **Drop**.
- **Top mode bar pills** — click mode pills (`RAD`/`DEG`/`GRAD`, `DEC`/`HEX`/`BIN`/`OCT`, format mode, `Vars`, `Units`, `Help`) to inspect or switch modes quickly.
