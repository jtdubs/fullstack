# 2. Numbers, Exact Rationals & Programmer Mode

`fullstack` uses a hybrid numeric core: **exact arbitrary-precision rationals** for integers, finite decimals, and rational arithmetic, automatically promoting to **256-bit floating-point** for transcendentals and irrationals.

## Exact Rational Arithmetic

Classic floating-point calculators lose precision on simple fractions:

```fscalc
1 3 / 3 *
# => 1

0.1 0.2 +
# => 0.3
```

Because `1 3 /` is stored as the exact fraction \\(\frac{1}{3}\\), multiplying by `3` recovers `1` with zero rounding error.

## Number Formatting Modes

Display modes only affect how values are rendered—the underlying exact or 256-bit value is never truncated:

| Command | Effect |
| :--- | :--- |
| `norm` | Standard decimal display (default) |
| `N fix` | Fixed `N` decimal places (e.g., `2 fix`) |
| `sci` | Scientific notation (`1.23e4`) |
| `eng` | Engineering notation (exponents are multiples of 3) |
| `rat` | Exact improper fraction (`7/2`) |
| `mrat` | Exact mixed fraction (`3 1/2`) |
| `D frac` | Best rational approximation up to denominator `D` (e.g., `16 frac`) |
| `D mixed` | Mixed fraction rounded to nearest `1/D` (great for woodworking/imperial!) |
| `sep` | Toggle thousands separators (`1,000,000`) |

```fscalc
7 2 /
rat
# => 7/2
mrat
# => 3 1/2
2 fix
# => 3.50
norm
# => 3.5
```

Woodworking and ruler measurements with `mixed`:

```fscalc
3.375 16 mixed
# => 3 3/8
```

## Scientific Math & Angle Modes

All standard scientific functions are available (`sqrt`, `cbrt`, `ln`, `log10`, `log2`, `logn`, `exp`, `sin`, `cos`, `tan`, `asin`, `acos`, `atan`, `atan2`, `hypot`, `sinh`, `cosh`, `tanh`, `!`, `comb`/`ncr`, `perm`/`npr`, `gcd`, `lcm`, `isprime`, `factor`, `floor`, `ceil`, `round`, `trunc`, `fract`, `clamp`):

```fscalc
10 !
# => 3628800

52 5 comb
# => 2598960

48 18 gcd
# => 6
```

Switch angle modes anytime with `radmode` (default), `degmode`, or `gradmode`:

```fscalc
degmode
30 sin
# => 0.5
90 cos
# => 0
```

You can also convert between decimal hours/degrees and `HH.MMSS` (`->hms` / `hms->`, `->dms` / `dms->`):

```fscalc
1.5 ->hms
# => 1.3
```

## Programmer Mode: Bases & Bitwise Ops

Enter integers in hex (`0x`), binary (`0b`), or octal (`0o`), with optional `_` digit separators for readability:

```fscalc
0xff 1 +
# => 256

0b1010_0101
hex
# => 0xa5
```

Switch the display base with `dec`, `hex`, `bin`, or `oct`:

```fscalc
255 hex
# => 0xff
bin
# => 0b1111_1111
oct
# => 0o377
dec
# => 255
```

Bitwise and integer-width operators work seamlessly:

- Logic & shifts: `&` (`and`), `|` (`or`), `xor`, `~` (`not`), `<<` (`shl`), `>>` (`shr`)
- Width masking / sign extension: `u8`, `u16`, `u32`, `u64`, `i8`, `i16`, `i32`, `i64`
- Bit utilities: `popcnt`, `ctz`, `bitlen`, `mask`, `pow2`, `bswap16`, `bswap32`, `bswap64`

```fscalc
hex
0xdeadbeef u16
# => 0xbeef

0x1234 bswap16
# => 0x3412

dec
0b1101_0110 popcnt
# => 5

8 mask hex
# => 0xff
```
