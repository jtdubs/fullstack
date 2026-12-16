# Grammar & Unit System

## 7-Type Stack Model

Every stack entry is one of seven types:
- **`Scalar(Number)`** — a dimensionless real number (`3`, `42.5`, `0xff`), stored as an exact rational when possible and promoted to a 256-bit float for irrationals/transcendentals.
- **`Complex(Complex)`** — a dimensionless complex number (`i`, `3i`, `3 + 4i`), automatically promoted from real operations where analytic continuations exist (`-1 sqrt`, `-1 ln`, `0.5 acosh`, `2 asin`) and automatically demoted back to `Scalar` when the imaginary part is zero.
- **`Quantity(Number, UnitExpr)`** — a number with an attached unit (`3 km/hr`, `5.5 ft`).
- **`Unit(UnitExpr)`** — a pure unit value (`km`, `km/hr`, `m^2`).
- **`Ident(String)`** — a quoted variable identifier (`'x`, `'rate`).
- **`Block(String)`** — a quoted expression / macro (`{inv swap inv + inv}`), validated at creation
  time, executed via `eval`, automatically when recalled by bare name after storing in a variable,
  or passed to `solve`, `integrate`, `map`, `filter`, `fold`, and `reduce`.
- **`List(Vec<Value>)`** — a 1D list / vector (`[1, 2, 3]`, `[1m, 2m, 3m]`), evaluated on an
  isolated read-only mini-stack (with optional `,` separators), supporting element-wise/scalar
  broadcasting, vector operations, and list-scoped statistics.

## Core Rules

1. **Bare unit tokens always push a `Unit`.**
2. **Unit attachment uses `*` or `/`:**
   - `3 km *` → `3 km`
   - `3 km hr / *` → `3 km/hr`
   - `3 s /` → `3 1/s`
   - `100 ft 2 ^ *` → `100 ft^2`
3. **Glued & compound unit literals**: within a single whitespace-delimited token, you can write
   glued quantities (`3ft`, `5mi/hr`, `9.81m/s^2`, `10kW*hr`, `60/s`, `-20degC`) or bare compound
   units (`km/hr`, `m/s^2`, `ft^2`, `J/(mol*K)`, `s^-1`) using `*`, `/`, `^`, and optional `(...)`.
   Whitespace remains the RPN token boundary (`5mi/hr km/hr to`).
4. **Postfix conversion (`to`)**: pops a target `Unit` and a `Quantity`, verifying dimensional
   compatibility and converting the value.
5. **Stripping (`scalar`)**: converts a `Quantity` to a bare `Scalar` with the same numeric value.
6. **Canonicalization (`simplify` / `si`)**:
   - `simplify` collapses compound units into a canonical named SI unit (e.g. `kg*m/s^2` → `N`,
     `V*A` → `W`, `1/s` → `Hz`) with an appropriate SI prefix.
   - `si` converts a `Quantity` to raw SI base units (`m`, `kg`, `s`, `A`, `K`, `mol`, `cd`, `B`,
     `rad`).

## Dimension Vector

Dimensions are represented as a fixed 9-element array of `i8` exponents:
`[Length, Mass, Time, Current, Temperature, Amount, Luminosity, Data, Angle]`.

- Multiplication adds dimension vectors; division subtracts them; integer exponentiation scales
  them.
- Addition and subtraction require equal dimension vectors, converting the right-hand operand to the
  left-hand operand's unit.
- Pure affine temperatures (`degC`, `degF`, `K`) apply offset conversions during `to`, while derived
  temperature units behave linearly.

## Commands

- **Arithmetic & Math**: `+`, `-`, `*`, `/`, `^`, `%` (modulo), `pct`, `pctchg`/`%chg`,
  `pcttot`/`%tot`, `neg`, `inv`, `sqrt`, `cbrt`, `abs`, `sign`/`sgn`, `sin`, `cos`, `tan`, `asin`,
  `acos`, `atan`, `atan2`, `hypot`, `sinh`, `cosh`, `tanh`, `asinh`, `acosh`, `atanh`, `!`/`fact`,
  `comb`/`ncr`, `perm`/`npr`, `gcd`, `lcm`, `isprime`, `factor`, `ln`, `log10`, `log2`,
  `logn`/`logb`, `exp`, `floor`, `ceil`, `round`, `trunc`, `fract`, `min2`, `max2`, `clamp`,
  `rand`, `->hms`/`->dms`, `hms->`/`dms->`
- **Bitwise & Programmer**: `&`/`and`, `|`/`or`, `xor`, `~`/`not`, `<<`/`shl`, `>>`/`shr`,
  `u8`/`u16`/`u32`/`u64`, `i8`/`i16`/`i32`/`i64`, `popcnt`, `ctz`, `bitlen`,
  `bswap16`/`bswap32`/`bswap64`, `mask`, `pow2`
- **Stack & Stats**: `dup`, `drop`, `swap`, `over`, `rot`, `roll`, `rolld`, `nip`, `tuck`, `2dup`,
  `2drop`, `dropn`, `reverse`, `depth`, `pick`, `lastx`/`lx`, `eval`/`exec`, `sum`, `mean`/`avg`,
  `smin`/`minimum`, `smax`/`maximum`/`max`, `median`/`med`, `prod`, `stdev`/`sdev`,
  `pstdev`/`pdev`, `var`, `pvar`, `clear`, `undo`, `redo` (plus empty Enter = `dup`)
- **Formatting & Modes**: `norm`, `N fix`, `sci`, `eng`, `rat`, `mrat`, `D frac`, `D mixed`, `sep`
  (thousands separators toggle), `hex`, `bin`, `oct`, `dec`, `degmode`, `radmode`, `gradmode`
- **Variables & Macros**: `'name` (push `Ident`), `{...}` (push `Block`), `store`/`sto`,
  `load`/`ld`, `vars`, `del` (bare name pushes values or auto-executes stored/config blocks)
- **Lists & Vectors**: `[...]` (evaluate mini-stack to `List`), `pack`, `->list`, `unpack`, `len`,
  `nth`, `slice`, `concat`, `append`, `lrev`/`revlist`, `sort`, `cumsum`, `diff`, `range`,
  `linspace`, `repeat`, `map`, `filter`, `fold`, `reduce`, `dot`, `cross`, `mag`/`vnorm`,
  `normalize`
- **Units**: `to`, `scalar`, `simplify`, `si`
- **Numerical Blocks**: `solve` (`a b {f} -> root`), `integrate` (`a b {f} -> area`)
- **Financial / TVM**: `pv`, `fv`, `pmt`, `nper`, `npv` (`cfs r -> npv`), `irr` (`cfs -> rate`)
- **Complex**: `i` / `-i` (and glued `3i`, `-2.5i`), `re`, `im`, `conj`, `arg`, `rect`, `polar`
- **Constants**: `pi`, `tau`, `phi`, `e`, `i`, `c`, `g0`, `Na`, `k_B`, `h_P`/`hplanck`, `hbar`, `q_e`,
  `G`, `R`, `eps0`, `mu0`, `Z0`, `k_e`, `faraday`/`F_A`, `sigma_sb`, `alpha`, `m_e`, `m_p`, `m_n`,
  `amu`, `a0`, `atm0`
