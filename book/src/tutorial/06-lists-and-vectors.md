# 6. Lists, Vectors & Broadcasting

A **`List`** is a 1D sequence of values written in square brackets: `[1, 2, 3]`. Lists double as data series, mathematical vectors, and cash-flow schedules.

## Creating Lists

### Literal Syntax (`[ ... ]`)

Everything inside `[ ... ]` is evaluated on an **isolated, read-only mini-stack** (with commas `,` treated as optional separators). Every item left on the mini-stack becomes an element of the resulting `List`:

```fscalc
[1, 2, 3]
# => [1, 2, 3]

# Expressions work inside list literals too:
[1 2 +, 4 5 *, 2 8 ^]
# => [3, 20, 256]

# Lists can hold quantities with units:
[1m, 2m, 3m]
# => [1m, 2m, 3m]
```

### Generators & Packing

| Command | Signature | Description |
| :--- | :--- | :--- |
| `range` | `start stop step -> list` | Arithmetic sequence from `start` toward `stop` by `step` |
| `linspace` | `start stop n -> list` | `n` evenly spaced values from `start` to `stop` (inclusive) |
| `repeat` | `val n -> list` | List of `n` copies of `val` |
| `pack` | `x1 ... xn -> list` | Collect the entire stack into a single list |
| `->list` | `x1 ... xn n -> list` | Collect top `n` stack items into a list |
| `unpack` | `list -> x1 ... xn` | Push all list elements onto the stack |

```fscalc
0 10 2 range
# => [0, 2, 4, 6, 8]

0 1 5 linspace
# => [0, 0.25, 0.5, 0.75, 1]

7 4 repeat
# => [7, 7, 7, 7]
```

## Element-Wise Broadcasting

Standard unary and binary math operators **broadcast automatically** across lists:

- **List + Scalar** (or **Scalar + List**): applies the operation to every element.
- **List + List**: applies element-wise (lists must have equal length).
- **Units**: attaching or converting units broadcasts across lists too!

```fscalc
[1, 2, 3] 10 *
# => [10, 20, 30]

[1, 2, 3] [10, 20, 30] +
# => [11, 22, 33]

[1, 4, 9, 16] sqrt
# => [1, 2, 3, 4]

[0degC, 20degC, 100degC] degF to
# => [32degF, 68degF, 212degF]
```

## List Manipulation

| Command | Signature | Description |
| :--- | :--- | :--- |
| `len` | `list -> n` | Number of elements |
| `nth` | `list i -> elem` | Element at 0-based index `i` (negative indexes from end) |
| `slice` | `list start end -> sublist` | Sublist `[start..end)` |
| `concat` | `list1 list2 -> list` | Concatenate two lists |
| `append` | `list val -> list` | Append a single value to the end |
| `lrev` / `revlist` | `list -> list` | Reverse a list |
| `sort` | `list -> list` | Sort elements ascending |
| `cumsum` | `list -> list` | Cumulative running sum |
| `diff` | `list -> list` | First differences (`a[i+1] - a[i]`) |

```fscalc
[30, 10, 20] sort
# => [10, 20, 30]

[1, 2, 3, 4] cumsum
# => [1, 3, 6, 10]

[10, 15, 22, 30] diff
# => [5, 7, 8]
```

## Higher-Order Operations (`map`, `filter`, `fold`, `reduce`)

Combine `[ ... ]` lists with `{ ... }` blocks for expressive data pipelines:

- **`map`** (`list {fn} -> list`): apply `{fn}` to each element.
- **`filter`** (`list {pred} -> list`): keep elements where `{pred}` returns non-zero.
- **`fold`** (`list init {fn} -> acc`): fold left starting from `init` (`acc elem -> acc'`).
- **`reduce`** (`list {fn} -> acc`): fold left using the first element as the initial accumulator.

```fscalc
# Square every element:
[1, 2, 3, 4] {dup *} map
# => [1, 4, 9, 16]

# Keep elements greater than 2 (x 2 - > 0 -> keep non-zero via comparison/math):
[1, 2, 3, 4, 5] {2 %} filter
# => [1, 3, 5]

# Sum via fold starting at 0:
[1, 2, 3, 4] 0 {+} fold
# => 10

# Product via reduce:
[2, 3, 4] {*} reduce
# => 24
```

## Vector Algebra

Lists of numbers (or compatible quantities) support vector operations directly:

- **`dot`** (`u v -> scalar`): dot product \\(\mathbf{u} \cdot \mathbf{v}\\)
- **`cross`** (`u v -> vec`): 3D cross product \\(\mathbf{u} \times \mathbf{v}\\)
- **`mag`** / **`vnorm`** (`v -> scalar`): Euclidean norm \\(\lVert\mathbf{v}\rVert_2\\)
- **`normalize`** (`v -> unit_vec`): unit vector \\(\mathbf{v} / \lVert\mathbf{v}\rVert_2\\)

```fscalc
[1, 2, 3] [4, 5, 6] dot
# => 32

[1, 0, 0] [0, 1, 0] cross
# => [0, 0, 1]

[3, 4] mag
# => 5

[3, 4] normalize
# => [0.6, 0.8]
```
