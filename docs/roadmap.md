# Roadmap

Phased plan tracking `fullstack` from initial proof of concept to a polished, daily-driver Wayland
RPN calculator while preserving its lightweight, offline, keyboard-first design.

---

## Completed Phases

### Phase 1: Everyday Ergonomics & Visual Polish (Done)

- **Pinned-to-bottom vertical resize:** Re-pin the scroll adjustment to the bottom when resizing
  the window (while already scrolled to bottom) so vertical resize cleanly reveals or hides older
  stack entries while keeping `1:` (TOS) anchored right above the input bar.
- **Stack visual separation:** Subtle horizontal rules / row styling, crisp level gutter, and a
  stronger visual anchor on `1:` (TOS).
- **Smart number formatting:** Auto-scientific notation for very large/small values (e.g.
  `6.02214076e23`), optional thousands separators, and display precision modes (`norm`, `fix N`,
  `sci`, `eng`).
- **Top mode bar:** Compact interactive controls for angle (`RAD`/`DEG`/`GRAD`), base
  (`DEC`/`HEX`/`BIN`/`OCT`), format (`NORM`/`FIX`/`SCI`/`ENG`), and separators.
- **Extra stack operations & shortcuts:** `Delete`/`Ctrl+BackSpace` (on empty input) to `drop`,
  `Tab` (on empty input) to `swap`, `Tab`/`Shift+Tab` completion while typing, click-to-copy and
  right-click row context menu, plus `depth`, `pick`, `sum`, `mean`.

### Phase 2: Modes, Bases & Variables (Done)

- **Number bases (`hex`, `bin`, `oct`, `dec`) & bitwise ops:**
  - Accept `0xff`, `0b1010_0101`, `0o755` literals in any display mode.
  - Display mode toggles (`hex`, `bin`, `oct`, `dec`) with readable grouping for integer scalars.
  - Bitwise ops: `&`/`and`, `|`/`or`, `xor`, `~`/`not`, `<<`/`shl`, `>>`/`shr`.
- **Angle modes (`rad` / `deg` / `grad`):**
  - Default angle mode for bare scalars in trig (`90 sin` → `1` in `DEG` mode, `100 sin` → `1` in
    `GRAD` mode).
  - Explicit angle units (`90deg`, `1rad`) always override the active angle mode.
- **First-class variables (`Ident` stack type + `store`/`load`):**
  - Quoted identifier literals (`'x`) push `Value::Ident(String)` onto the stack,
    keeping variable operations 100% pure postfix RPN.
  - `store` / `sto`: `(value, ident) -> ()` binds `value` to `ident`.
  - `load` / `ld`: `(ident) -> value` pushes the bound value (and bare `x` recalls when not
    shadowed by a unit/command).
  - `vars` / `del` for inspecting or removing bindings.
- **Additional math functions:** `atan2`, `hypot`, `!`/`fact`, `gcd`, `lcm`, `sinh`/`cosh`/`tanh`.

### Phase 3: Discoverability, Config & Persistence (Done)

- **Searchable quick-reference & command palette (`F1`, `Ctrl+?`, or `help [query]`):**
  - Lightweight in-window overlay listing commands, constants, and units with live filtering and
    direct insertion/execution; `Esc` returns focus straight to the entry bar.
- **KDL configuration & theming (`$XDG_CONFIG_HOME/fullstack/config.kdl`):**
  - Declarative KDL config for font family/size, default modes (`rad`/`deg`/`grad`, number format,
    thousands separators), window geometry/decorations, and theme presets (`system`, `dark`,
    `light`, `catppuccin-mocha`, `gruvbox-dark`, `nord`, `solarized-dark`, `solarized-light`).
  - Optional user `$XDG_CONFIG_HOME/fullstack/style.css` override layered on top of built-in CSS.
- **Persistent session state (`$XDG_STATE_HOME/fullstack/`):**
  - Save and restore stack, variables, command history, active modes, and window geometry across
    restarts by default.

### Phase 4: CLI, Packaging & Distribution (Done)

- **Lightweight headless CLI (`fullstack-cli` / `fscalc`):**
  - Zero-GTK binary depending only on `fullstack-core` supporting one-shot expression evaluation
    (`fscalc "3 mi hr / * km hr / to"`), piped stdin scripts, and a line-oriented REPL.
- **Repo & legal hygiene:** `LICENSE` (MIT-0), `CHANGELOG.md`, `CONTRIBUTING.md`, `SECURITY.md`,
  `CODE_OF_CONDUCT.md`, GitHub issue/PR templates, Dependabot, and hardened CI.
- **Desktop integration & packaging:** `contrib/fullstack.desktop`, `contrib/config.kdl`, scalable
  SVG icon (`assets/fullstack.svg`), man pages (`fullstack(1)` and `fscalc(1)`), `just install`
  (`PREFIX`/`DESTDIR`), `.deb` packaging via `cargo-deb`, AUR `PKGBUILD`, Fedora RPM spec, Nix
  flake, and tag-driven GitHub Releases.

### Phase 5: Everyday, Scientific & Programmer Completeness (Done)

- **Percentage ergonomics:** Postfix percentage operations (`pct`, `pctchg`, `pcttot`) alongside
  existing `%` modulo.
- **Expanded math & number theory:** Inverse hyperbolic functions (`asinh`, `acosh`, `atanh`),
  combinatorics (`nCr`/`comb`, `nPr`/`perm`), `cbrt`, `logn` (arbitrary base), binary `min2`/`max2`,
  `clamp`, `sign`, `trunc`, `fract`, `rand`, and integer number theory (`isprime`, `factor`).
- **Expanded constants & engineering units:** Grew physical and mathematical constants from 6 to
  26 properly dimensioned values (`tau`, `phi`, `h_P`/`hplanck`, `hbar`, `q_e`, `G`, `R`, `eps0`,
  `mu0`, `Z0`, `k_e`, `faraday`, `sigma_sb`, `alpha`, `m_e`, `m_p`, `m_n`, `amu`, `a0`, `atm0`) and
  added engineering/Imperial units (`rpm`, `Nm`, `Torr`, `lm`/`lux`, `GWh`, SI-prefixed `eV`, `pc`,
  `angstrom`, `gal_uk`, `pt_uk`, `floz_uk`, `ton_uk`).
- **Stack manipulation & input ergonomics:** `roll` / `rolld`, `nip`, `tuck`, `2dup`, `2drop`,
  `dropn`, `reverse`, and smart clipboard paste (strips thousands separators and collapses
  multi-line lists).
- **HMS / DMS conversions:** `->hms` / `hms->` (and `->dms` / `dms->`) for `HH:MM:SS` and
  `DD°M'S"` workflows.
- **Unobtrusive multi-base programmer readout:** Contextual single-line `HEX` / `DEC` / `OCT` /
  `BIN` + bit-width readout of top-of-stack integers, completely hidden in `DEC` mode.

### Phase 6: Financial, Numerical Blocks & Complex Numbers (Done)

- **Financial / TVM toolkit:** Time-value-of-money and cash-flow calculations (`pv`, `fv`, `pmt`,
  `nper`, `npv`, `irr`) using ordinary-annuity sign conventions and stack-consuming cash flows.
- **Numerical `solve` & `integrate` on `[ ... ]` blocks:** Pure-Rust 256-bit Brent–Dekker
  root-finding and global adaptive Gauss–Kronrod (G7–K15) quadrature over isolated, read-only
  quoted blocks with iteration and subdivision caps.
- **First-class Complex numbers:** `Value::Complex` with `i`/`-i` and glued imaginary literals
  (`3i`, `-2.5i`), rectangular/polar construction & inspection (`re`, `im`, `conj`, `arg`, `rect`,
  `polar`), full arithmetic/trig/hyperbolic/log/root support, automatic real-to-complex promotion,
  and automatic zero-imaginary demotion.

### Phase 7: 1D Lists & Vectors (Done — [Design Doc](phase-7-lists.md))

- **Syntax flip & `Value::List`:** Flipped blocks to `{ ... }` and added `[ ... ]` for 1D
  lists/vectors evaluated on an isolated read-only mini-stack (with optional commas and glued
  quantity formatting).
- **List-only aggregates & bridges:** Migrated stats (`sum`, `mean`, `median`, `prod`, `stdev`,
  `pstdev`, `var`, `pvar`, `smin`, `smax`/`max`) and cash flows (`npv`, `irr`) to operate on a
  single list, paired with `pack`, `->list`, and `unpack`.
- **Broadcasting, vector ops & higher-order blocks:** Auto-broadcast unary/binary/unit ops over
  lists; added `dot` (Hermitian for complex), `cross`, `mag`/`vnorm`, `normalize`, 0-indexed and
  negative-index `nth`/`slice`, `len`, `lrev`/`revlist`, `sort`, `concat`, `append`, `cumsum`,
  `diff`, `range`/`linspace`/`repeat`, and `map`/`filter`/`fold`/`reduce`.
- **GTK4 display:** Head+tail ellipsizing (`[1, 2, 3, …, 99, 100] (100)`) with inline row
  expansion toggle and full-list clipboard copy.

---

## Upcoming Phases

### Phase 8: Intervals & Uncertainty Propagation (Design-First)

- Dedicated design pass before implementation covering interval / tolerance representation (e.g.,
  bounds and `±` tolerance syntax), outward-rounded interval arithmetic, interaction with units and
  dimensional analysis (e.g., component tolerances like `10kohm ± 5%`), and display formatting.

---

## Explicit Non-Goals

- **No touchscreen button pad**: `fullstack` is strictly keyboard-first with a minimal stack +
  command entry layout.
- **No currency conversion or network access**: Strictly offline and instant-start.
- **No GUI dependencies in `fullstack-core` or `fscalc`**: Core domain logic and the CLI stay
  100% pure Rust.
- **No symbolic CAS or 2D/3D plotting**: Leave algebraic manipulation and graphing to dedicated
  tools like Qalculate! or SymPy.
- **No date/timezone arithmetic, live ghost previews, or block control flow**: Keep the engine and
  UI focused, predictable, and free of visual or language bloat.
