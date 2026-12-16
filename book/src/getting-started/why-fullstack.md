# Why `fullstack`?

Most desktop calculators fall into one of two camps: button-grid skeuomorphs that slow down keyboard users, or full programming environments (Python, Julia, MATLAB) that take seconds to launch and require verbose syntax for quick everyday math.

`fullstack` aims for the sweet spot in between: **instant-start, keyboard-first, and dimensionally aware**.

## Design Principles

- **No button pad, no mouse required.** The GTK4 window shows only a mode bar, a bottom-aligned stack, and a command entry. Resize vertically to see as much stack history as you want.
- **Fast for both single-key RPN and multi-word lines.** Before you press <kbd>Space</kbd>, `+`, `*`, `/`, `^`, `%`, and `-` execute immediately without <kbd>Enter</kbd> (just like a classic HP calculator). Once you press <kbd>Space</kbd>, you can type full multi-word expressions (`5 3 + 2 *`) and evaluate the whole line atomically.
- **Atomic rollback on error.** A typo or dimension mismatch midway through a multi-word line never leaves your stack half-mutated. Every line is snapshotted before evaluation and restored on error.
- **First-class units without implicit magic.** Bare unit names (`km`, `hr`, `degC`) push `Unit` values onto the stack. Attaching a unit uses `*` or `/` (`3 km hr / *`), or explicit glued literals (`3km/hr`). Conversions use postfix `to`, and dimensional mismatches are caught immediately.
- **Exact when possible, high-precision when needed.** Finite decimals, fractions, and rational unit conversions stay exact (`1 3 / 3 *` equals `1`, never `0.9999999999999999`). Transcendentals, roots, and numerical methods run at 256-bit precision across full scientific range.
- **Strictly offline and pure core.** All math, lexing, unit algebra, and undo/redo history live in 100% pure Rust (`fullstack-core`), shared identically by the GTK4 GUI (`fullstack`) and the zero-GTK CLI (`fscalc`). There are no network requests, no currency feeds, and no telemetry.

## The 7-Type Stack Model

Every item on the stack is one of seven first-class types:

| Type | Example | Purpose |
| :--- | :--- | :--- |
| **`Scalar`** | `42`, `3/4`, `0xff` | Dimensionless real number (exact rational or 256-bit float) |
| **`Complex`** | `3 + 4i`, `-i` | Complex number with automatic real↔complex promotion/demotion |
| **`Quantity`** | `3 km/hr`, `68 degF` | Number with an attached dimensional unit |
| **`Unit`** | `km/hr`, `m^2`, `N` | Pure unit value for attachment or `to` conversion |
| **`Ident`** | `'rate`, `'g` | Quoted variable name for `store`, `load`, and `del` |
| **`Block`** | `{dup *}` | Quoted expression / macro for `eval`, stored functions, `map`, `solve`, `integrate` |
| **`List`** | `[1, 2, 3]`, `[1m, 2m]` | 1D list / vector supporting broadcasting, vector math, and list-scoped stats |

You do not need to learn all seven types on day one. Start with `Scalar` and `Quantity`—the rest compose naturally using the same stack rules when you need them.
