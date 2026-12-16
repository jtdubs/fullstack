# 5. Blocks & Macros

A **`Block`** is a quoted sequence of RPN tokens wrapped in curly braces: `{ ... }`. Unlike normal tokens, a block is **not** evaluated when you push it onto the stack—it is validated at creation time and saved as a first-class value you can execute, store as a macro, or pass to higher-order commands.

## Creating and Executing Blocks (`eval`)

Wrap any sequence of tokens in `{ ... }`, then execute it with `eval` (alias `exec`):

```fscalc
5 {dup *} eval
# => 25
```

Because blocks are syntax-checked when pushed, malformed tokens inside `{ ... }` are rejected immediately.

## Defining Macros (`{...} 'name sto`)

When you store a `Block` in a variable, **recalling it by bare name automatically executes it**! That turns any stored block into a custom RPN command:

```fscalc
# Parallel resistance: R1 || R2 = 1 / (1/R1 + 1/R2)
{inv swap inv + inv} 'par sto

100ohm 100ohm par
# => 50 ohm
```

Notice how cleanly dimensional units flow through user-defined macros—`par` works on both bare scalars and `ohm` quantities without any extra annotation:

```fscalc
{inv swap inv + inv} 'par sto
1kohm 2kohm par 2 fix
# => 0.67 kohm
```

### Temperature Conversion Macro

```fscalc
{degC * degF to} 'c2f sto
25 c2f
# => 77 degF
```

### Recalling a Block Without Executing It

If you want to push the stored `Block` itself (for example, to pass it to `map`, `solve`, or `integrate`), use `'name load` (or `'name ld`):

```fscalc
{dup *} 'sq sto
[1, 2, 3, 4] 'sq ld map
# => [1, 4, 9, 16]
```

## Persistent Macros in `config.kdl`

Any macro you use regularly can be defined permanently in `$XDG_CONFIG_HOME/fullstack/config.kdl` inside a `macros { ... }` block:

```kdl
macros {
    par "inv swap inv + inv"
    c2f "degC * degF to"
    f2c "degF * degC to"
    hyp "dup * swap dup * + sqrt"
}
```

Config macros are loaded automatically at startup and behave identically to blocks stored in-session.

## Where Else Blocks Are Used

Blocks are the universal "function" type across `fullstack`:

- **Lists**: `map`, `filter`, `fold`, and `reduce` take a `{ ... }` block (see [Chapter 6: Lists, Vectors & Broadcasting](06-lists-and-vectors.md)).
- **Numerical calculus**: `solve` (root-finding) and `integrate` (definite integrals) take a `{ ... }` block representing \\(f(x)\\) (see [Chapter 7: Statistics, Complex Numbers & Calculus](07-stats-complex-calculus.md)).
