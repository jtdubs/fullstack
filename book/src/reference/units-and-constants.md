# Units & Physical Constants

`fullstack` tracks 9 physical dimensions (`Length`, `Mass`, `Time`, `Current`, `Temperature`, `Amount`, `Luminosity`, `Data`, `Angle`) and supports standard SI prefixes (`p` through `P`, plus `c`, `d`) and IEC binary prefixes (`Ki`, `Mi`, `Gi`, `Ti`, `Pi`) where applicable.

Units can be combined inline using `*`, `/`, `^`, and `(...)` (e.g., `km/hr`, `m/s^2`, `J/(mol*K)`).

## Physical & Mathematical Constants

| Constant | Aliases | Value | Description |
| :--- | :--- | :--- | :--- |
| `i` |  | `0 + i` | Imaginary unit (also supports glued literals like 3i, -2.5i) |
| `pi` | `π` | `3.14159265...` | Circle circumference to diameter ratio |
| `e` |  | `2.71828182...` | Euler's number |
| `c` |  | `299792458 m/s` | Speed of light in vacuum |
| `g0` |  | `9.80665 m/s^2` | Standard gravity |
| `Na` |  | `6.02214076e23 1/mol` | Avogadro constant |
| `k_B` |  | `1.380649e-23 J/K` | Boltzmann constant |
| `tau` | `τ` | `6.283185307179586...` | Circle constant (2*pi) |
| `phi` | `φ` | `1.618033988749894...` | Golden ratio ((1+sqrt(5))/2) |
| `h_P` | `hplanck` | `6.62607015e-34 J*s` | Planck constant |
| `hbar` | `ℏ` | `1.054571817...e-34 J*s` | Reduced Planck constant (h_P / 2*pi) |
| `q_e` |  | `1.602176634e-19 C` | Elementary charge |
| `G` |  | `6.67430e-11 m^3/(kg*s^2)` | Newtonian constant of gravitation |
| `R` |  | `8.31446261815324 J/(mol*K)` | Molar gas constant (Na * k_B) |
| `eps0` | `ε0` | `8.8541878188e-12 F/m` | Vacuum electric permittivity |
| `mu0` | `μ0` | `1.25663706127e-6 H/m` | Vacuum magnetic permeability |
| `Z0` |  | `376.730313412 ohm` | Characteristic impedance of vacuum |
| `k_e` |  | `8.9875517923e9 N*m^2/C^2` | Coulomb constant |
| `faraday` | `F_A` | `96485.3321233100184 C/mol` | Faraday constant (Na * q_e) |
| `sigma_sb` | `σ_sb` | `5.670374419e-8 W/(m^2*K^4)` | Stefan-Boltzmann constant |
| `alpha` | `α` | `7.2973525643e-3` | Fine-structure constant |
| `m_e` |  | `9.1093837139e-31 kg` | Electron mass |
| `m_p` |  | `1.67262192595e-27 kg` | Proton mass |
| `m_n` |  | `1.67492750056e-27 kg` | Neutron mass |
| `amu` |  | `1.66053906892e-27 kg` | Atomic mass unit (Dalton) |
| `a0` |  | `5.29177210544e-11 m` | Bohr radius |
| `atm0` |  | `101325 Pa` | Standard atmosphere pressure |

## Length Units

| Unit | Aliases | Definition / Notes | Description |
| :--- | :--- | :--- | :--- |
| `m` | `meter, meters, metre, metres` | SI prefixed (p..P, c, d) | Meter (SI base length) |
| `in` | `inch, inches` | 0.0254 m | International inch |
| `ft` | `foot, feet` | 0.3048 m | International foot |
| `yd` | `yard, yards` | 0.9144 m | International yard |
| `mi` | `mile, miles` | 1609.344 m | Statute mile |
| `nmi` |  | 1852 m | Nautical mile |
| `au` | `AU` | 149597870700 m | Astronomical unit |
| `ly` |  | 9.4607e15 m | Light-year |
| `pc` | `parsec, parsecs` | 3.0857e16 m | Parsec |
| `angstrom` | `angstroms, Å` | 1e-10 m | Angstrom |

## Mass Units

| Unit | Aliases | Definition / Notes | Description |
| :--- | :--- | :--- | :--- |
| `g` | `gram, grams, kg, kilogram` | SI prefixed (p..P) | Gram / kilogram (SI base mass) |
| `t` | `tonne, tonnes` | 1000 kg | Metric tonne |
| `oz` | `ounce, ounces` | 28.3495 g | Avoirdupois ounce |
| `lb` | `lbs, pound, pounds` | 0.45359237 kg | Avoirdupois pound |
| `st` | `stone` | 6.35029 kg | British stone |
| `ton` | `tons, ton_us` | 907.185 kg | US short ton |
| `ton_uk` | `longton` | 1016.047 kg | Imperial long ton |

## Time Units

| Unit | Aliases | Definition / Notes | Description |
| :--- | :--- | :--- | :--- |
| `s` | `sec, secs, second, seconds` | SI prefixed (p..P) | Second (SI base time) |
| `min` | `mins, minute, minutes` | 60 s | Minute |
| `hr` | `hrs, h, hour, hours` | 3600 s | Hour |
| `day` | `d, days` | 86400 s | Day |
| `wk` | `week, weeks` | 7 days | Week |
| `yr` | `year, years` | 365.25 days | Julian year |

## Area Units

| Unit | Aliases | Definition / Notes | Description |
| :--- | :--- | :--- | :--- |
| `m2` | `sqm, cm2, km2, ft2, sqft, in2, sqin, mi2, sqmi` | L^2 | Square length units |
| `acre` | `acres` | 4046.86 m^2 | International acre |
| `ha` | `hectare, hectares` | 10000 m^2 | Hectare |

## Volume Units

| Unit | Aliases | Definition / Notes | Description |
| :--- | :--- | :--- | :--- |
| `L` | `l, liter, liters, litre, litres, mL, ml, cc` | SI prefixed (p..P, c, d) | Liter (0.001 m^3) |
| `m3` | `cm3, ft3, in3` | L^3 | Cubic length units |
| `gal` | `gallon, gallons, gal_us` | 3.78541 L | US liquid gallon |
| `gal_uk` | `impgal` | 4.54609 L | Imperial gallon |
| `qt` | `quart, quarts` | 0.94635 L | US liquid quart |
| `pt` | `pint, pints` | 0.47318 L | US liquid pint |
| `pt_uk` | `imppt` | 0.56826 L | Imperial pint |
| `cup` | `cups` | 236.588 mL | US customary cup |
| `floz` |  | 29.5735 mL | US fluid ounce |
| `floz_uk` | `impfloz` | 28.4131 mL | Imperial fluid ounce |
| `tbsp` |  | 14.7868 mL | US tablespoon |
| `tsp` |  | 4.9289 mL | US teaspoon |

## Speed Units

| Unit | Aliases | Definition / Notes | Description |
| :--- | :--- | :--- | :--- |
| `mph` |  | mi/hr | Miles per hour |
| `kph` |  | km/hr | Kilometers per hour |
| `kt` | `knot, knots` | nmi/hr | Nautical miles per hour |

## Temperature Units

| Unit | Aliases | Definition / Notes | Description |
| :--- | :--- | :--- | :--- |
| `K` | `kelvin` | SI base | Kelvin (absolute temperature) |
| `degC` | `celsius` | affine | Degrees Celsius |
| `degF` | `fahrenheit` | affine | Degrees Fahrenheit |

## Data Units

| Unit | Aliases | Definition / Notes | Description |
| :--- | :--- | :--- | :--- |
| `B` | `byte, bytes, KiB, MiB, GiB, TiB, PiB` | SI & IEC prefixed | Byte (SI base data) |
| `b` | `bit, bits, Kib, Mib, Gib, Tib, Pib` | SI & IEC prefixed | Bit (0.125 B) |
| `bps` | `kbps, Mbps, Gbps` | b/s | Bits per second |

## Angle Units

| Unit | Aliases | Definition / Notes | Description |
| :--- | :--- | :--- | :--- |
| `rad` | `radian, radians` | SI base | Radian |
| `deg` | `degree, degrees` | pi/180 rad | Degree |
| `turn` | `turns, rev` | 2*pi rad | Full revolution |
| `grad` |  | pi/200 rad | Gradian |

## Physics Units

| Unit | Aliases | Definition / Notes | Description |
| :--- | :--- | :--- | :--- |
| `Hz` |  | SI prefixed (1/s) | Hertz (frequency) |
| `rpm` |  | 1/60 Hz | Revolutions per minute |
| `N` |  | SI prefixed (kg*m/s^2) | Newton (force) |
| `lbf` |  | 4.44822 N | Pound-force |
| `Pa` |  | SI prefixed (N/m^2) | Pascal (pressure) |
| `bar` | `mbar` | 1e5 Pa | Bar (pressure) |
| `atm` |  | 101325 Pa | Standard atmosphere |
| `psi` |  | 6894.76 Pa | Pounds per square inch |
| `mmHg` |  | 133.322 Pa | Millimeters of mercury |
| `Torr` | `torr` | 101325/760 Pa | Torr (pressure) |
| `J` |  | SI prefixed (N*m) | Joule (energy) |
| `Nm` |  | 1 N*m | Newton-meter (torque / energy) |
| `cal` | `kcal` | 4.184 J | Thermochemical calorie |
| `Wh` | `kWh, MWh, GWh` | 3600 J | Watt-hour |
| `BTU` | `btu` | 1055.06 J | British thermal unit |
| `eV` | `keV, MeV, GeV` | SI prefixed (1.602e-19 J) | Electronvolt |
| `W` |  | SI prefixed (J/s) | Watt (power) |
| `hp` |  | 745.7 W | Mechanical horsepower |

## Electricity Units

| Unit | Aliases | Definition / Notes | Description |
| :--- | :--- | :--- | :--- |
| `A` |  | SI prefixed | Ampere (electric current) |
| `C` |  | SI prefixed (A*s) | Coulomb (electric charge) |
| `V` |  | SI prefixed (W/A) | Volt (electric potential) |
| `ohm` | `Ω` | SI prefixed (V/A) | Ohm (electrical resistance) |
| `S` |  | SI prefixed (A/V) | Siemens (electrical conductance) |
| `F` |  | SI prefixed (C/V) | Farad (capacitance) |
| `H` |  | SI prefixed (Wb/A) | Henry (inductance) |
| `Wb` |  | SI prefixed (V*s) | Weber (magnetic flux) |
| `T` |  | SI prefixed (Wb/m^2) | Tesla (magnetic flux density) |

## SI Base Units

| Unit | Aliases | Definition / Notes | Description |
| :--- | :--- | :--- | :--- |
| `mol` |  | SI prefixed | Mole (amount of substance) |
| `cd` |  | SI prefixed | Candela (luminous intensity) |
| `lm` |  | SI prefixed | Lumen (luminous flux) |
| `lux` |  | SI prefixed (lm/m^2) | Lux (illuminance) |
