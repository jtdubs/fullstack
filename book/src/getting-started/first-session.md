# First Session

Launch the GUI with `fullstack` (from your application launcher or terminal), or open the interactive terminal REPL with `fscalc`.

## The Layout

In the GUI window, everything is arranged bottom-up:

1. **Top mode bar** — shows active modes (`DEG`/`RAD`/`GRAD`, `HEX`/`BIN`/`OCT`, `FIX`/`SCI`/`ENG`/`RAT`, `SEP`) plus clickable buttons for **Variables**, **Units**, and **Help** (<kbd>F1</kbd>).
2. **Value stack** — bottom-aligned, with level `1:` at the bottom (top of stack). Resize the window vertically to reveal more stack history.
3. **Command entry** — a single-line input box at the very bottom.

## Two Ways to Enter Expressions

### 1. Classic Single-Keystroke RPN (Space-Gated Instant Operators)

Before you type a <kbd>Space</kbd>, arithmetic operators (`+`, `*`, `/`, `^`, `%`, and `-` after a token or Numpad `-` anytime) execute **immediately** without pressing <kbd>Enter</kbd>:

- Type `12` <kbd>Enter</kbd> → pushes `12`
- Type `8` `+` → immediately computes `20` (no <kbd>Enter</kbd> needed)
- Type `3` `*` → immediately computes `60`

This gives you classic HP-style speed for quick mental-math chains.

### 2. Multi-Word RPN Lines

As soon as you press <kbd>Space</kbd>, instant operators turn off for the rest of the line so you can write complete postfix expressions and evaluate them atomically with <kbd>Enter</kbd>:

```fscalc
12 8 + 3 *
# => 60
```

You can mix both styles freely in the same session.

## Essential Day-One Shortcuts

| Shortcut | Action |
| :--- | :--- |
| <kbd>Enter</kbd> | Evaluate the command line (or **duplicate** top-of-stack if the input is empty) |
| <kbd>Tab</kbd> | Cycle completions while typing; **swap** the top two stack items when input is empty |
| <kbd>Delete</kbd> / <kbd>Ctrl</kbd>+<kbd>Backspace</kbd> | **Drop** top-of-stack (when input is empty) |
| <kbd>↑</kbd> / <kbd>↓</kbd> | Browse command history |
| <kbd>Ctrl</kbd>+<kbd>Z</kbd> / <kbd>Ctrl</kbd>+<kbd>Shift</kbd>+<kbd>Z</kbd> | Undo / redo stack and variable state |
| <kbd>Ctrl</kbd>+<kbd>C</kbd> | Copy top-of-stack (when no text is selected), or click any stack row to copy it |
| <kbd>Ctrl</kbd>+<kbd>L</kbd> | Clear the stack |
| <kbd>F1</kbd> / <kbd>Ctrl</kbd>+<kbd>?</kbd> | Toggle the searchable quick-reference palette |

<div class="callout callout-tip">
<strong>In-app help:</strong> You can also type <code>help</code> or <code>help unit</code> (or any command/constant name) directly in the command entry or in the <code>fscalc</code> REPL to filter the built-in reference.
</div>

Ready to dive in? Head to [Chapter 1: Stack & Multi-Word RPN](../tutorial/01-rpn-and-stack.md).
