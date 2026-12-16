# 1. Stack & Multi-Word RPN

`fullstack` evaluates expressions in **Reverse Polish Notation (RPN)**: operands come first, operators come last. There are no parentheses to balance and no operator-precedence surprises.

## Basic Evaluation

To compute \\((5 + 3) \times 2\\), push `5`, push `3`, add them, push `2`, and multiply:

```fscalc
5 3 + 2 *
# => 16
```

You can also evaluate step by step across multiple lines. The stack persists between lines:

```fscalc
5
3
+
# => 8
2 *
# => 16
```

## Atomic Rollback

Every line is evaluated **atomically**. `fullstack` snapshots the stack and variable table before running a line; if any token fails (a typo, stack underflow, divide by zero, or unit mismatch), the entire line rolls back cleanly:

```fscalc
10 20
5 0 /
# !> division by zero
+
# => 30
```

Even though `5` and `0` were pushed before `/` failed, `10` and `20` remained untouched on the stack.

## Stack Manipulation

RPN shines when you reuse intermediate values without naming them. `fullstack` provides a classic Forth/HP set of stack operators (level `1` is the top of the stack):

| Command | Stack effect | Description |
| :--- | :--- | :--- |
| `dup` | `x -> x x` | Duplicate top of stack (also <kbd>Enter</kbd> on empty line) |
| `drop` | `x ->` | Discard top of stack (also <kbd>Delete</kbd> on empty line) |
| `swap` | `x y -> y x` | Swap top two items (also <kbd>Tab</kbd> on empty line) |
| `over` | `x y -> x y x` | Copy second item to top |
| `rot` | `x y z -> y z x` | Rotate third item to top |
| `nip` | `x y -> y` | Drop second item |
| `tuck` | `x y -> y x y` | Copy top item below second |
| `2dup` | `x y -> x y x y` | Duplicate top pair |
| `2drop` | `x y ->` | Drop top pair |
| `pick` | `... n -> ... x_n` | Copy item at 1-based depth `n` to top |
| `roll` / `rolld` | `... n -> ...` | Rotate top `n` items up / down |
| `dropn` | `... n -> ...` | Drop top `n` items |
| `reverse` | `... -> ...` | Reverse the entire stack |
| `depth` | `-> n` | Push current stack depth |
| `clear` | `... ->` | Empty the stack |

Computing \\(x^2 + x\\) for \\(x = 7\\) without a variable:

```fscalc
7 dup * 7 +
# => 56
```

Or without repeating `7`:

```fscalc
7 dup dup * +
# => 56
```

And using `over` to compute \\(x (x + y)\\) for \\(x = 3, y = 4\\):

```fscalc
3 4 over + *
# => 21
```

## `lastx` (`lx`)

Whenever a command consumes values from the stack, `fullstack` remembers the top argument in `lastx` (alias `lx`). This is handy for quick follow-up checks or recovering an operand:

```fscalc
144 sqrt
# => 12
lastx
# => 144
```

## Percentages

`fullstack` includes HP-style percentage helpers:

- `pct` (`x p -> x (x*p/100)`): computes `p%` of `x` **while keeping `x` on the stack**, ready for `+` (add tax/tip) or `-` (apply discount).
- `pctchg` / `%chg` (`old new -> %`): percentage change from `old` to `new`.
- `pcttot` / `%tot` (`tot part -> %`): what percent `part` is of `tot`.

```fscalc
# $80 meal with 18% tip:
80 18 pct +
# => 94.4

# Price rose from 200 to 250:
200 250 pctchg
# => 25
```

## Undo & Redo

Every successful line pushes an undo snapshot (covering both stack and variables). Type `undo` / `redo` or press <kbd>Ctrl</kbd>+<kbd>Z</kbd> / <kbd>Ctrl</kbd>+<kbd>Shift</kbd>+<kbd>Z</kbd>:

```fscalc
10 20 +
# => 30
5 *
# => 150
undo
# => 30
redo
# => 150
```
