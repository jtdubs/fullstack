# Command Reference

Complete reference of all built-in `fullstack` commands, grouped by category. In the app or `fscalc` REPL, press <kbd>F1</kbd> or type `help <query>` to search this catalog live.

## Arithmetic

| Command | Aliases | Stack Effect | Description |
| :--- | :--- | :--- | :--- |
| `+` |  | `x y -> x+y` | Add scalars or compatible quantities |
| `-` |  | `x y -> x-y` | Subtract scalars or compatible quantities |
| `*` |  | `x y -> x*y` | Multiply scalars, attach/combine units |
| `/` |  | `x y -> x/y` | Divide scalars, attach/combine units |
| `^` | `**` | `x y -> x^y` | Exponentiation (supports unit integer powers) |
| `%` | `mod` | `x y -> x%y` | Remainder / modulo |
| `pct` |  | `x p -> x (x*p/100)` | Percentage of base (keeps base for + / -) |
| `pctchg` | `%chg` | `old new -> %` | Percentage change from old to new |
| `pcttot` | `%tot` | `tot part -> %` | Percentage that part is of total |
| `neg` |  | `x -> -x` | Negate top of stack |
| `inv` |  | `x -> 1/x` | Reciprocal (inverts units too) |
| `sqrt` |  | `x -> sqrt(x)` | Square root (even unit dimensions supported) |
| `cbrt` |  | `x -> cbrt(x)` | Cube root (cubic unit dimensions supported) |
| `abs` |  | `x -> \|x\|` | Absolute value |
| `sign` | `sgn` | `x -> -1\|0\|1` | Sign of number (-1, 0, or 1) |
| `floor` |  | `x -> floor(x)` | Round toward negative infinity |
| `ceil` |  | `x -> ceil(x)` | Round toward positive infinity |
| `round` |  | `x -> round(x)` | Round to nearest integer |
| `trunc` |  | `x -> trunc(x)` | Truncate fractional part toward zero |
| `fract` |  | `x -> x-trunc(x)` | Fractional part of number |
| `min2` |  | `a b -> min(a,b)` | Smaller of top two scalars or compatible quantities |
| `max2` |  | `a b -> max(a,b)` | Larger of top two scalars or compatible quantities |
| `clamp` |  | `x lo hi -> clamped` | Clamp x to [lo, hi] (supports compatible units) |

## Math

| Command | Aliases | Stack Effect | Description |
| :--- | :--- | :--- | :--- |
| `sin` |  | `x -> sin(x)` | Sine (uses angle mode or explicit angle unit) |
| `cos` |  | `x -> cos(x)` | Cosine (uses angle mode or explicit angle unit) |
| `tan` |  | `x -> tan(x)` | Tangent (uses angle mode or explicit angle unit) |
| `asin` |  | `x -> asin(x)` | Inverse sine (returns angle in active mode) |
| `acos` |  | `x -> acos(x)` | Inverse cosine (returns angle in active mode) |
| `atan` |  | `x -> atan(x)` | Inverse tangent (returns angle in active mode) |
| `atan2` |  | `y x -> atan2(y,x)` | Two-argument arctangent (active angle mode) |
| `hypot` |  | `x y -> sqrt(x^2+y^2)` | Euclidean hypotenuse (supports compatible units) |
| `sinh` |  | `x -> sinh(x)` | Hyperbolic sine |
| `cosh` |  | `x -> cosh(x)` | Hyperbolic cosine |
| `tanh` |  | `x -> tanh(x)` | Hyperbolic tangent |
| `asinh` |  | `x -> asinh(x)` | Inverse hyperbolic sine |
| `acosh` |  | `x -> acosh(x)` | Inverse hyperbolic cosine (x >= 1) |
| `atanh` |  | `x -> atanh(x)` | Inverse hyperbolic tangent (\|x\| < 1) |
| `ln` |  | `x -> ln(x)` | Natural logarithm (base e) |
| `log10` | `log` | `x -> log10(x)` | Base-10 logarithm |
| `log2` |  | `x -> log2(x)` | Base-2 logarithm |
| `logn` | `logb` | `x b -> log_b(x)` | Logarithm with arbitrary base b |
| `exp` |  | `x -> e^x` | Natural exponential |
| `!` | `fact` | `n -> n!` | Factorial of non-negative integer |
| `comb` | `ncr` | `n k -> C(n,k)` | Binomial coefficient (n choose k) |
| `perm` | `npr` | `n k -> P(n,k)` | Permutations P(n, k) |
| `gcd` |  | `a b -> gcd(a,b)` | Greatest common divisor of integers |
| `lcm` |  | `a b -> lcm(a,b)` | Least common multiple of integers |
| `isprime` |  | `n -> 0\|1` | Primality test (1 if prime, 0 otherwise) |
| `factor` |  | `n -> p1 p2 ...` | Push prime factors of integer n >= 2 |
| `rand` |  | `-> [0,1)` | Push uniform random number in [0, 1) |
| `->hms` | `tohms, ->dms, todms` | `x -> H.MMSS` | Convert decimal hours/degrees to packed H.MMSS |
| `hms->` | `fromhms, dms->, fromdms` | `H.MMSS -> x` | Convert packed H.MMSS to decimal hours/degrees |

## Bitwise

| Command | Aliases | Stack Effect | Description |
| :--- | :--- | :--- | :--- |
| `&` | `and` | `a b -> a&b` | Bitwise AND on integers |
| `\|` | `or` | `a b -> a\|b` | Bitwise OR on integers |
| `xor` |  | `a b -> a^b` | Bitwise XOR on integers |
| `~` | `not` | `a -> !a` | Bitwise NOT (64-bit two's complement) |
| `<<` | `shl` | `a n -> a<<n` | Bitwise left shift |
| `>>` | `shr` | `a n -> a>>n` | Bitwise arithmetic right shift |
| `u8` |  | `a -> a&0xff` | Mask integer to unsigned 8-bit (0..=255) |
| `u16` |  | `a -> a&0xffff` | Mask integer to unsigned 16-bit |
| `u32` |  | `a -> a&0xffffffff` | Mask integer to unsigned 32-bit |
| `u64` |  | `a -> u64(a)` | Mask integer to unsigned 64-bit |
| `i8` |  | `a -> i8(a)` | Sign-extend low 8 bits to signed integer (-128..=127) |
| `i16` |  | `a -> i16(a)` | Sign-extend low 16 bits to signed integer |
| `i32` |  | `a -> i32(a)` | Sign-extend low 32 bits to signed integer |
| `i64` |  | `a -> i64(a)` | Sign-extend low 64 bits to signed integer |
| `popcnt` |  | `a -> bits` | Count set bits (1s) in non-negative integer |
| `ctz` |  | `a -> n` | Count trailing zero bits in non-zero integer |
| `bitlen` |  | `a -> n` | Minimum bit width to represent non-negative integer |
| `bswap16` |  | `a -> swap16(a)` | Byte-swap low 16 bits (endianness flip) |
| `bswap32` |  | `a -> swap32(a)` | Byte-swap low 32 bits (endianness flip) |
| `bswap64` |  | `a -> swap64(a)` | Byte-swap low 64 bits (endianness flip) |
| `mask` |  | `n -> (1<<n)-1` | Generate n-bit mask (e.g. `8 mask` -> `0xff`) |
| `pow2` |  | `n -> 1<<n` | Power of two / single-bit mask (e.g. `5 pow2` -> `32`) |

## Stack

| Command | Aliases | Stack Effect | Description |
| :--- | :--- | :--- | :--- |
| `dup` |  | `x -> x x` | Duplicate top of stack (also empty Enter) |
| `drop` | `pop` | `x ->` | Discard top of stack |
| `swap` |  | `x y -> y x` | Swap top two items |
| `over` |  | `x y -> x y x` | Copy second item to top |
| `rot` |  | `x y z -> y z x` | Rotate top three items |
| `roll` |  | `... n -> ...` | Move stack level n to top of stack |
| `rolld` |  | `... n -> ...` | Move top of stack down to level n |
| `nip` |  | `a b -> b` | Drop second item on stack |
| `tuck` |  | `a b -> b a b` | Copy top item beneath second item |
| `2dup` |  | `a b -> a b a b` | Duplicate top two items |
| `2drop` |  | `a b ->` | Drop top two items |
| `dropn` |  | `... n -> ...` | Drop top n items from stack |
| `reverse` |  | `a..z -> z..a` | Reverse entire stack |
| `depth` |  | `-> n` | Push current stack depth |
| `pick` |  | `n -> x_n` | Copy 1-indexed stack item to top |
| `lastx` | `lx` | `-> last_x` | Recall top-of-stack operand consumed by last operation |
| `eval` | `exec` | `{...} -> ...` | Execute a quoted block `{ ... }` from top of stack |
| `clear` |  | `... ->` | Clear the entire stack |
| `undo` |  |  | Undo last stack/variable change |
| `redo` |  |  | Redo undone stack/variable change |

## Stats

| Command | Aliases | Stack Effect | Description |
| :--- | :--- | :--- | :--- |
| `sum` |  | `list -> sum` | Sum all compatible elements in a list |
| `mean` | `avg` | `list -> mean` | Arithmetic mean of elements in a list |
| `smin` | `minimum` | `list -> min` | Minimum of compatible elements in a list |
| `smax` | `maximum max` | `list -> max` | Maximum of compatible elements in a list |
| `median` | `med` | `list -> med` | Median of compatible elements in a list |
| `prod` |  | `list -> prod` | Product of elements in a list (combines units) |
| `stdev` | `sdev` | `list -> s` | Sample standard deviation (n-1) of elements in a list |
| `pstdev` | `pdev` | `list -> sigma` | Population standard deviation (n) of elements in a list |
| `var` |  | `list -> s^2` | Sample variance (n-1) of elements in a list |
| `pvar` |  | `list -> sigma^2` | Population variance (n) of elements in a list |

## Modes

| Command | Aliases | Stack Effect | Description |
| :--- | :--- | :--- | :--- |
| `norm` |  |  | Normal decimal display (auto-sci at extremes) |
| `fix` |  | `n ->` | Fixed decimal places (e.g. `2 fix`, 0..=15) |
| `sci` |  |  | Always scientific notation (1.23e4) |
| `eng` |  |  | Engineering notation (exponent multiple of 3) |
| `frac` |  | `d ->` | Improper fraction snapped to 1/d grid (e.g. `16 frac`, `24 frac`) |
| `mixed` |  | `d ->` | Mixed fraction snapped to 1/d grid (e.g. `16 mixed`, `24 mixed`) |
| `rat` |  |  | Exact improper rational fraction display (e.g. `1/3`, `340/9`) |
| `mrat` |  |  | Exact mixed rational fraction display (e.g. `1/3`, `37 7/9`) |
| `sep` |  |  | Toggle thousands separators (1,000,000) |
| `dec` |  |  | Decimal integer display (base 10) |
| `hex` |  |  | Hexadecimal integer display (0x...) |
| `bin` |  |  | Binary integer display (0b...) |
| `oct` |  |  | Octal integer display (0o...) |
| `radmode` |  |  | Radians mode for bare trig scalars |
| `degmode` |  |  | Degrees mode for bare trig scalars |
| `gradmode` |  |  | Gradians mode for bare trig scalars |

## Variables

| Command | Aliases | Stack Effect | Description |
| :--- | :--- | :--- | :--- |
| `'name` |  | `-> 'name` | Push quoted variable identifier |
| `store` | `sto` | `val 'name ->` | Bind value to variable name |
| `load` | `ld` | `'name -> val` | Push bound variable value (or bare name) |
| `vars` |  | `-> 'k1 'k2...` | Push all defined variable identifiers |
| `del` |  | `'name ->` | Delete variable binding |

## Units

| Command | Aliases | Stack Effect | Description |
| :--- | :--- | :--- | :--- |
| `to` |  | `qty unit -> qty'` | Convert quantity to compatible target unit |
| `scalar` |  | `qty -> num` | Strip unit from quantity, leaving scalar |
| `simplify` |  | `qty -> qty'` | Canonicalize to named SI derived unit + prefix |
| `si` |  | `qty -> qty'` | Convert quantity to raw SI base units |

## Numerical

| Command | Aliases | Stack Effect | Description |
| :--- | :--- | :--- | :--- |
| `solve` |  | `a b {f} -> root` | Find a root of {f} bracketed in [a, b] via Brent's method |
| `integrate` |  | `a b {f} -> area` | Adaptive Gauss-Kronrod quadrature of {f} over [a, b] |

## Financial

| Command | Aliases | Stack Effect | Description |
| :--- | :--- | :--- | :--- |
| `pv` |  | `r n pmt fv -> pv` | Present value of an ordinary annuity (rate as decimal) |
| `fv` |  | `r n pmt pv -> fv` | Future value of an ordinary annuity (rate as decimal) |
| `pmt` |  | `r n pv fv -> pmt` | Periodic payment of an ordinary annuity (rate as decimal) |
| `nper` |  | `r pmt pv fv -> n` | Number of periods of an ordinary annuity (rate as decimal) |
| `npv` |  | `cfs r -> npv` | Net present value of a cash-flow list (t = 0..n) at rate r |
| `irr` |  | `cfs -> rate` | Internal rate of return of a cash-flow list (t = 0..n) |

## Lists

| Command | Aliases | Stack Effect | Description |
| :--- | :--- | :--- | :--- |
| `pack` |  | `x1..xn -> list` | Pack the entire stack into a single list |
| `->list` |  | `x1..xn n -> list` | Pack the top n stack items into a list |
| `unpack` |  | `list -> x1..xn` | Push all elements of a list onto the stack |
| `len` |  | `list -> n` | Number of elements in a list |
| `nth` |  | `list i -> x` | 0-indexed element access (supports negative indices) |
| `slice` |  | `list start end -> sub` | Half-open [start, end) sublist (0-indexed, supports negative indices) |
| `concat` |  | `a b -> ab` | Concatenate two lists |
| `append` |  | `list x -> list'` | Append a single value to a list |
| `lrev` | `revlist` | `list -> list'` | Reverse the elements of a list |
| `sort` |  | `list -> list'` | Sort a list of real scalars or compatible quantities ascending |
| `cumsum` |  | `list -> list'` | Cumulative (running) sums of a list |
| `diff` |  | `list -> list'` | First differences between adjacent list elements |
| `range` |  | `start end step -> list` | Generate half-open [start, end) sequence with given step |
| `linspace` |  | `start end n -> list` | Generate n evenly spaced values across [start, end] |
| `repeat` |  | `val n -> list` | Create a list repeating val n times |
| `map` |  | `list {f} -> list'` | Apply block {f} to each element of a list |
| `filter` |  | `list {pred} -> list'` | Keep list elements where block {pred} yields non-zero |
| `fold` |  | `list init {f} -> acc` | Left fold a list with initial accumulator and block {f} |
| `reduce` |  | `list {f} -> acc` | Left fold a non-empty list using its first element as initial value |

## Vectors

| Command | Aliases | Stack Effect | Description |
| :--- | :--- | :--- | :--- |
| `dot` |  | `a b -> s` | Inner product of two vectors (Hermitian for complex, unit-aware) |
| `cross` |  | `a b -> c` | 3D cross product of two 3-element vectors (unit-aware) |
| `mag` | `vnorm` | `v -> s` | Euclidean magnitude of a vector (preserves units) |
| `normalize` |  | `v -> u` | Unit vector v / mag(v) (dimensionless) |

## Complex

| Command | Aliases | Stack Effect | Description |
| :--- | :--- | :--- | :--- |
| `re` |  | `z -> Re(z)` | Real part of a complex or real number |
| `im` |  | `z -> Im(z)` | Imaginary part of a complex or real number |
| `conj` |  | `z -> z*` | Complex conjugate |
| `arg` |  | `z -> angle` | Principal argument of z in the active angle mode |
| `rect` |  | `x y -> x+yi` | Construct complex number from rectangular parts |
| `polar` |  | `r theta -> z` | Construct complex number from polar magnitude and angle |
