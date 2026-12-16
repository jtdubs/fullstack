# Cookbook: Worked Examples

A collection of real-world recipes combining units, macros, lists, calculus, and finance. Every example below is verified against `fullstack-core`.

## Electrical Engineering: RC Low-Pass Cutoff Frequency

Find the cutoff frequency \\(f_c = \frac{1}{2\pi R C}\\) for \\(R = 10\\,\text{k}\Omega\\) and \\(C = 100\\,\text{nF}\\):

```fscalc
10kohm 100nF * tau * inv simplify 2 fix
# => 159.15 Hz
```

## Physics: Orbital Velocity at ISS Altitude

Using \\(v = \sqrt{\frac{G M_\oplus}{R_\oplus + h}}\\) with \\(M_\oplus = 5.9722 \times 10^{24}\\,\text{kg}\\), \\(R_\oplus = 6371\\,\text{km}\\), and \\(h = 408\\,\text{km}\\):

```fscalc
G 5.9722e24kg * 6371km 408km + / sqrt km/s to 2 fix
# => 7.67 km/s
```

## Woodworking: Dividing a Board into Equal Shelving Bays

You have a `72in` board, 4 vertical dividers each `0.75in` thick, and want 3 equal bays formatted to the nearest `1/16"` fraction:

```fscalc
72in 4 0.75in * - 3 / 16 mixed
# => 23 in
```

Or with 5 bays on a `72in` board using 6 dividers of `0.75in`:

```fscalc
72in 6 0.75in * - 5 / 16 mixed
# => 13 1/2 in
```

## Data Transfer: Backup Time Estimate

How long does it take to transfer `2.5 TiB` over a `1 Gb/s` network link?

```fscalc
2.5TiB 1Gb/s / hr to 2 fix
# => 6.11 hr
```

## Data Analysis: Sensor Readings Summary

Convert a batch of Celsius sensor readings to Fahrenheit, strip the affine unit with `scalar` for statistical aggregation, and compute the mean and sample standard deviation:

```fscalc
[19.5degC, 21.0degC, 22.4degC, 20.8degC, 21.3degC] degF to scalar
'temps sto

temps mean 2 fix
# => 69.80

temps stdev 2 fix
# => 1.87
```

## Calculus: Area Under the Standard Normal Bell Curve (\\(\pm 1\sigma\\))

Verify the famous 68.27% rule by integrating \\(\frac{1}{\sqrt{2\pi}} e^{-x^2/2}\\) from \\(-1\\) to \\(1\\):

```fscalc
-1 1 {dup * -2 / exp tau sqrt /} integrate 4 fix
# => 0.6827
```

## Finance: Comparing Mortgage Rates

Define a 30-year monthly payment macro (`principal apr -> monthly_pmt`), then compare 5.5%, 6.0%, and 6.5% on a $400,000 loan:

```fscalc
{12 / 360 rot 0 pmt neg} 'mort30 sto

400000 0.055 mort30 2 fix
# => 2271.16

400000 0.065 mort30 2 fix
# => 2528.27
```

## Systems Programming: Bitfield Extraction

Extract bits `[11:4]` (8 bits shifted right by 4) from a 32-bit hardware register `0x1234_5678`:

```fscalc
hex
0x1234_5678 4 >> 8 mask &
# => 0x67
```
