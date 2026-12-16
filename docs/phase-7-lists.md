# Phase 7 Design: 1D Lists & Vectors

Design specification for adding first-class 1D lists/vectors to `fullstack`, flipping block/list
delimiters to modern conventions, migrating aggregate operations off whole-stack consumption, and
adding ergonomic list display in GTK4.

---

## 1. Scope & Type Model

- **1D only:** Lists and vectors are unified into a single `Value::List(Vec<Value>)` stack type.
  2D matrices and linear algebra (`det`, `inv`, `matmul`, `solve`) are explicitly out of scope.
- **7-type stack model:** `Scalar`, `Complex`, `Quantity`, `Unit`, `Ident`, `Block`, `List`.
- **Heterogeneous by construction:** A `List` may hold any `Value` elements (including quantities
  with mixed units, complex numbers, blocks, or nested lists). Operations that require numeric or
  homogeneous-dimension elements (e.g., `sum`, `norm`, `sort`) validate at call time and return
  structured `CalcError`s on mismatch.

---

## 2. Syntax & Lexer Changes

### Bracket Flip (Breaking Change)

- **`[ ... ]` → `List` literal** (evaluated mini-stack).
- **`{ ... }` → `Block` literal** (quoted expression / macro, validated at creation time).

This aligns with modern programming conventions (`[1 2 3] {2 ^} map`) and keeps persisted session
state compatible (`Value::Block(String)` serializes by variant name, and `config.kdl` macro bodies
do not require outer brackets). All docs, help reference entries, tests, and Phase 6
`solve`/`integrate` examples update to `{ ... }`.

### Mini-Stack Evaluation for `[ ... ]`

Evaluating `[ ... ]` runs its body on a fresh, empty temporary stack and collects the resulting
stack into `Value::List`:

- `[1 2 3]` → `[1, 2, 3]`
- `[1 2 + 3ft 2 pi *]` → `[3, 3ft, 6.283185…]`
- `[]` → empty list `[]`
- Nesting is supported: `[[1 2] [3 4]]` and blocks inside lists / lists inside blocks
  (`{[1 2] +}`).
- **Optional commas:** `,` is treated as a token separator inside `[ ... ]`, so `[1, 2, 3]` and
  `[1 2 3]` parse identically and copied list output round-trips cleanly.
- **Purity & isolation:** Mini-stack evaluation has read-only access to `vars`, `config_macros`,
  `angle_mode`, and `format_options`. State-mutating and meta commands (`store`, `del`, `undo`,
  `redo`, `clear`, mode toggles) error inside a list literal. Atomic line rollback still applies if
  anything fails.

---

## 3. Formatting & Round-Tripping

- **Comma-separated display:** `[a, b, c]`.
- **Glued quantities inside lists:** Quantities inside a list format without an internal space
  (`[1m, 2m, 3km/hr]`) so lists stay compact and copy-paste round-trips cleanly without violating
  the "no implicit unit attachment" rule (`1 m` inside a mini-stack would push two tokens).
- **Complex numbers inside lists:** Format compactly (`[3+4i, 1-2i]`). *(Note: `fullstack`
  currently constructs complex values via `3 4i +`; adding glued `a+bi` literal parsing is an
  optional follow-up if direct paste of complex lists is desired.)*
- **CLI (`fscalc`):** Always prints the full list without truncation so piped scripts receive exact
  values.

---

## 4. Breaking Changes: List-Only Aggregates

Aggregate operations that previously consumed the entire stack now pop a single `List` from TOS,
leaving the rest of the stack untouched:

- **Statistics:** `sum`, `mean`/`avg`, `median`/`med`, `prod`, `stdev`/`sdev`, `pstdev`/`pdev`,
  `var`, `pvar`, `smin`/`minimum`, `smax`/`maximum`/`max` (`min` remains the minute unit;
  `min2`/`max2` remain binary scalar comparisons).
- **Financial cash flows (from Phase 6):**
  - `npv`: `cfs r -> npv` (e.g., `[-1000 300 400 500] 0.1 npv`)
  - `irr`: `cfs -> rate` (e.g., `[-1000 300 400 500] irr`)
- **`reverse` vs. `lrev`:** `reverse` remains a whole-stack operation; `lrev` (alias `revlist`)
  reverses a `List` (`rev` remains the revolution angle unit).

### Stack ↔ List Bridges

| Command | Stack effect | Description |
| :--- | :--- | :--- |
| `pack` | `x1..xn -> [x1, …, xn]` | Pack the entire stack into a single list (`pack sum` replaces old whole-stack `sum`) |
| `->list` | `x1..xn n -> [x1, …, xn]` | Pack the top `n` stack items into a list |
| `unpack` | `[x1, …, xn] -> x1..xn` | Push all elements of a list onto the stack in order |

---

## 5. Operations & Semantics

### Auto-Broadcasting

- **Unary ops** broadcast recursively over lists: `neg`, `inv`, `sqrt`, `cbrt`, `abs`, `sign`,
  `sin`/`cos`/`tan`, `asin`/`acos`/`atan`, `sinh`/`cosh`/`tanh`, `asinh`/`acosh`/`atanh`, `ln`,
  `log10`, `log2`, `exp`, `floor`, `ceil`, `round`, `trunc`, `fract`, `re`, `im`, `conj`, `arg`,
  `scalar`, `simplify`, `si`, `~`/`not`.
- **Binary ops** (`+`, `-`, `*`, `/`, `^`, `%`, `min2`, `max2`, `atan2`, `hypot`, `logn`, `pct`,
  `pctchg`, `pcttot`, `to`, `&`/`|`/`xor`/`<<`/`>>`):
  - `List op List`: element-wise (requires equal length; errors on length mismatch).
  - `List op X` / `X op List`: broadcasts `X` across every element:
    - `[1 2 3] m *` → `[1m, 2m, 3m]`
    - `[1m 2m 3m] ft to` → `[3.2808…ft, 6.5616…ft, 9.8425…ft]`
    - `[1 2 3] 10 *` → `[10, 20, 30]`
- **`clamp`** (`val lo hi -> clamped`): broadcasts over `val` when it is a list (with scalar or
  equal-length list bounds).

### Vector Operations

| Command | Stack effect | Semantics |
| :--- | :--- | :--- |
| `dot` | `a b -> s` | Inner product. Uses **Hermitian** inner product $\sum \overline{a_i} b_i$ for complex vectors (reduces to $\sum a_i b_i$ for reals/quantities, ensuring `v v dot = mag(v)^2 >= 0`). Preserves unit algebra (`[1m 2m] [3N 4N] dot` → `11 N*m`). |
| `cross` | `a b -> c` | 3D cross product (requires two 3-element lists; preserves units, e.g. torque `m × N`). |
| `mag` / `vnorm` | `v -> s` | Euclidean magnitude $\sqrt{\sum |v_i|^2}$ (`norm` remains the normal display-format command). Preserves homogeneous units; real non-negative result for complex vectors. |
| `normalize` | `v -> u` | Unit vector `v / mag(v)` (dimensionless; errors on zero vector). |

### List Manipulation & Generators

| Command | Stack effect | Semantics |
| :--- | :--- | :--- |
| `len` | `list -> n` | Element count (`depth` stays stack depth). |
| `nth` | `list idx -> elem` | 0-indexed element access with Python-style negative indexing (`-1` = last). |
| `slice` | `list start end -> sub` | Half-open `[start, end)` slice, 0-indexed with negative index support. |
| `concat` | `a b -> ab` | Concatenate two lists. |
| `append` | `list val -> list'` | Append a single value to the end of a list. |
| `lrev` / `revlist` | `list -> list'` | Reverse a list (`reverse` stays stack-only; `rev` stays the revolution unit). |
| `sort` | `list -> list'` | Ascending sort (homogeneous reals or dimensionally compatible quantities; converts to first element's unit for comparison). |
| `cumsum` | `list -> list'` | Cumulative (running) sums. |
| `diff` | `list -> list'` | First differences `[x[1]-x[0], …, x[n-1]-x[n-2]]` (requires `len >= 2`). |
| `range` | `start end step -> list` | Half-open `[start, end)` sequence (capped at a safe max length, e.g. `100_000`). |
| `linspace` | `start end n -> list` | `n` evenly spaced values over inclusive `[start, end]` (`n >= 1`, capped). |
| `repeat` | `val n -> list` | Repeat `val` `n` times (`n >= 0`, capped). |

### Higher-Order Operations (with `{ ... }` Blocks)

All higher-order ops execute `{block}` in an isolated mini-stack with read-only access to variables
and macros, and enforce an element/iteration cap.

| Command | Stack effect | Semantics |
| :--- | :--- | :--- |
| `map` | `list {block} -> list'` | Push each element onto an isolated stack, evaluate `{block}`, collect the single resulting value. |
| `filter` | `list {block} -> list'` | Push each element, evaluate `{block}`, keep the element if the single result is a non-zero real scalar (0 = false; non-scalar/complex errors). |
| `fold` | `list init {block} -> acc` | Left fold: push `(acc, elem)`, evaluate `{block}`, update `acc`. Returns `init` on empty list. |
| `reduce` | `list {block} -> acc` | Left fold seeded with element `0` over elements `1..n` (errors on empty list). |

---

## 6. GTK4 Display & Interaction

- **Head + tail ellipsizing (default row view):** Lists exceeding a display threshold (e.g., `> 8`
  elements or `> 60` characters) render compactly as `[1, 2, 3, …, 99, 100] (100)`, showing both
  ends and total length at a glance.
- **Inline row expansion toggle:** Clicking an ellipsized list row (or using right-click
  "Expand" / "Collapse") toggles that row inline between the collapsed summary and a wrapped
  multi-line view directly inside the stack row—avoiding `Popover` / `xdg_popup` grab hazards.
  Very large lists cap the inline preview (e.g., first 200 items + `… (N more)`) so the UI stays
  responsive.
- **Clipboard:** Click-to-copy (and right-click "Copy") always copies the full, un-ellipsized list
  representation (`[1m, 2m, 3m, …]`).

---

## 7. Implementation Plan

1. **Flip block syntax (`[...]` → `{...}`):** Update lexer, `Value::Block` display, `reference.rs`,
   CLI, GTK, docs, and tests.
2. **Core `Value::List` & literal evaluation:** Add `Value::List(Vec<Value>)`, `[...]` mini-stack
   parsing/evaluation with optional commas, glued list formatting, and `pack` / `->list` /
   `unpack`.
3. **Broadcasting & list-only aggregates:** Implement unary/binary/unit auto-broadcasting and
   migrate stats (`sum`, `mean`, `median`, `prod`, `stdev`, `pstdev`, `var`, `pvar`, `smin`, `smax`)
   plus `npv`/`irr` to operate on a single `List`.
4. **Vector, list & higher-order ops:** Add `dot`, `cross`, `mag`/`vnorm`, `normalize`, `len`,
   `nth`, `slice`, `concat`, `append`, `lrev`/`revlist`, `sort`, `cumsum`, `diff`, `range`,
   `linspace`, `repeat`, `map`, `filter`, `fold`, `reduce`.
5. **GTK4 UI & docs:** Implement head+tail ellipsizing and inline row expansion toggle in
   `stack_view.rs`, update help reference / completion, and update `docs/grammar-and-units.md` and
   `docs/roadmap.md`.
