# 7. Statistics, Complex Numbers & Calculus

Beyond everyday arithmetic and units, `fullstack` includes built-in descriptive statistics, full complex-number support, and 256-bit numerical root-finding and integration.

## Descriptive Statistics

Statistical operators operate on a `List` (`list -> value`), leaving the rest of the stack untouched. If you already have values on the stack and want to summarize all of them, run `pack` first (e.g., `pack mean`).

| Command | Aliases | Description |
| :--- | :--- | :--- |
| `sum` | | Sum of values |
| `prod` | | Product of values |
| `mean` | `avg` | Arithmetic mean |
| `median` | `med` | Median |
| `smin` | `minimum` | Minimum value |
| `smax` | `maximum`, `max` | Maximum value |
| `stdev` | `sdev` | Sample standard deviation (\\(N - 1\\)) |
| `pstdev` | `pdev` | Population standard deviation (\\(N\\)) |
| `var` | | Sample variance (\\(N - 1\\)) |
| `pvar` | | Population variance (\\(N\\)) |

List-scoped statistics are usually the cleanest way to keep multiple datasets on the stack at once:

```fscalc
[10, 20, 30, 40, 50] mean
# => 30

[2, 4, 4, 4, 5, 5, 7, 9] pstdev
# => 2

[10m, 15m, 20m] sum
# => 45 m
```

## Complex Numbers

The imaginary unit `i` (and glued literals like `3i`, `-2.5i`) creates `Complex` values. Standard arithmetic, powers, roots, exponentials, logarithms, and trig/hyperbolic functions all work seamlessly on complex numbers.

Real operations that leave the real line **promote automatically** to `Complex`, and results with zero imaginary part **demote automatically** back to `Scalar`:

```fscalc
-1 sqrt
# => i

3 4i + abs
# => 5

# Euler's identity: e^(i * pi) + 1 = 0
i pi * exp 1 +
# => 0
```

Complex inspection and polar/rectangular helpers:

| Command | Signature | Description |
| :--- | :--- | :--- |
| `re` | `z -> a` | Real part |
| `im` | `z -> b` | Imaginary part |
| `conj` | `z -> a - bi` | Complex conjugate |
| `arg` | `z -> theta` | Principal argument (respects `rad`/`deg`/`grad` mode) |
| `abs` | `z -> r` | Magnitude \\(\lvert z \rvert\\) |
| `rect` | `x y -> x + yi` | Construct complex number from rectangular parts |
| `polar` | `r theta -> z` | Construct complex number from polar magnitude and angle |

```fscalc
degmode
1 1i + arg
# => 45

2 90 polar
# => 2i

3 4 rect
# => 3 + 4i
```

## Numerical Root-Finding (`solve`)

`solve` uses a bracketed Brent–Dekker solver at 256-bit precision (`a b {f} -> root`). Pass a bracket `[a, b]` where \\(f(a)\\) and \\(f(b)\\) have opposite signs, and a `{ ... }` block computing \\(f(x)\\) from \\(x\\) on top of the stack:

```fscalc
# Solve x^2 - 2 = 0 on [1, 2]:
1 2 {dup * 2 -} solve 6 fix
# => 1.414214

# Solve cos(x) = x on [0, 1] (Dottie number):
0 1 {dup cos swap -} solve 6 fix
# => 0.739085
```

If \\(f(a)\\) and \\(f(b)\\) have the same sign, `solve` reports an error and rolls back cleanly:

```fscalc
1 2 {dup * 1 +} solve
# !> opposite signs
```

## Numerical Integration (`integrate`)

`integrate` uses global adaptive Gauss–Kronrod quadrature (`a b {f} -> area`) to compute \\(\int_a^b f(x)\\,dx\\):

```fscalc
# Integral of x^2 from 0 to 1 is 1/3:
0 1 {dup *} integrate 6 fix
# => 0.333333

# Integral of sin(x) from 0 to pi is 2:
0 pi {sin} integrate 6 fix
# => 2.000000
```
