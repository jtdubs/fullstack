# 3. Units & Dimensional Analysis

Units in `fullstack` are **first-class values**, not string tags or magic suffixes. Every `Quantity` carries a 9-dimensional vector (`Length`, `Mass`, `Time`, `Current`, `Temperature`, `Amount`, `Luminosity`, `Data`, `Angle`) and verifies dimensional compatibility on every operation.

## Attaching Units & Glued Literals

A bare unit token always pushes a `Unit` onto the stack. Attach it to a scalar with `*` or `/`:

```fscalc
3 km *
# => 3 km

3 km hr / *
# => 3 km/hr
```

For speed, you can also write **glued quantities** and **compound units** within a single whitespace-delimited token using `*`, `/`, `^`, and `(...)`:

```fscalc
5mi/hr
# => 5 mi/hr

9.81m/s^2
# => 9.81 m/s^2
```

Whitespace is always the RPN token boundary, so `5mi/hr km/hr to` is three tokens: `5mi/hr`, `km/hr`, and `to`.

## Converting with `to`

Push a target `Unit` and run `to`:

```fscalc
5mi/hr km/hr to
# => 8.04672 km/hr

100ft^2 m^2 to
# => 9.290304 m^2
```

Dimensional mismatches are caught immediately and roll back the line:

```fscalc
5m kg to
# !> dimension mismatch
```

## Dimensional Arithmetic

Adding or subtracting compatible quantities automatically converts the right-hand operand into the left-hand operand's unit:

```fscalc
5ft 6in +
# => 5.5 ft

1km 250m +
# => 1.25 km
```

Multiplying, dividing, and taking powers combine dimensions algebraically:

```fscalc
10kg 9.8m/s^2 *
# => 98 kg*m/s^2
```

## Canonicalizing with `simplify` and `si`

- **`simplify`** collapses compound units into a canonical named SI unit (like `N`, `J`, `W`, `Pa`, `Hz`, `V`, `ohm`, `F`) with an appropriate SI prefix.
- **`si`** expands any quantity all the way down to raw SI base units (`m`, `kg`, `s`, `A`, `K`, `mol`, `cd`, `B`, `rad`).

```fscalc
10kg 9.8m/s^2 * simplify
# => 98 N

12V 2A * simplify
# => 24 W

100W 5s * simplify
# => 500 J

500J si
# => 500 m^2*kg/s^2
```

## Stripping Units with `scalar`

When you want the raw dimensionless number back, run `scalar`:

```fscalc
5ft 6in + scalar
# => 5.5
```

## Affine Temperatures

Pure temperatures (`degC`, `degF`, `K`) apply affine offset conversions during `to`:

```fscalc
20degC degF to
# => 68 degF

100degC K to
# => 373.15 K

-40degF degC to
# => -40 degC
```

Derived temperature units (like `J/(mol*K)` or thermal gradients) behave linearly as expected in physics.

## Digital Data & Bandwidth

`fullstack` tracks digital data as a first-class dimension, supporting both SI decimal prefixes (`kB`, `MB`, `GB`, `TB`) and IEC binary prefixes (`KiB`, `MiB`, `GiB`, `TiB`), as well as bits (`b`, `Kb`, `Mb`, `Gb`) and throughput rates:

```fscalc
1GiB MiB to
# => 1024 MiB

100MB 8s / Mb/s to
# => 100 Mb/s
```

## Angle Units

Angles (`rad`, `deg`, `grad`, `turn`) can be converted like any other unit and passed directly into trigonometric functions regardless of the active angle mode:

```fscalc
180deg rad to
# => 3.14159265358979323846264 rad

# Works even in the default radians mode:
90deg sin
# => 1
```

## Built-in Physical Constants

Physical constants carry their real SI units automatically (`c`, `g0`, `G`, `h_P`, `hbar`, `k_B`, `Na`, `R`, `q_e`, `eps0`, `mu0`, `m_e`, `m_p`, `atm0`, and more):

```fscalc
# Force of gravity on a 75 kg person:
75kg g0 * simplify
# => 735.49875 N

# Speed of light in km/s:
c km/s to
# => 299792.458 km/s
```

See [Units & Physical Constants](../reference/units-and-constants.md) for the complete catalog.
