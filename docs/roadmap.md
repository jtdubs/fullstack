# Roadmap

Phased plan to evolve `fullstack` from a working PoC into a production-ready Wayland RPN
calculator while preserving its lightweight, offline, keyboard-first design.

---

## Phase 1: Everyday Ergonomics & Visual Polish

- **Pinned-to-bottom vertical resize:** Re-pin the scroll adjustment to the bottom when resizing
  the window (while already scrolled to bottom) so vertical resize cleanly reveals or hides older
  stack entries while keeping `1:` (TOS) anchored right above the input bar.
- **Stack visual separation:** Subtle horizontal rules / row styling, crisp level gutter, and a
  stronger visual anchor on `1:` (TOS).
- **Smart number formatting:** Auto-scientific notation for very large/small values (e.g.
  `6.02214076e23`), optional thousands separators, and display precision modes (`norm`, `fix N`,
  `sci`, `eng`).
- **Compact status pills:** Inline mode badges (`DEG`/`RAD`, `HEX`/`BIN`/`OCT`, `FIX 2`) inside
  the right edge of the input bar, shown only when non-default.
- **Extra stack operations & shortcuts:** `Delete`/`Ctrl+BackSpace` (on empty input) to `drop`,
  `Tab` (on empty input) to `swap`, plus `depth`, `pick`, `sum`, `mean`.

## Phase 2: Modes, Bases & Variables

- **Number bases (`hex`, `bin`, `oct`, `dec`) & bitwise ops:**
  - Accept `0xff`, `0b1010_0101`, `0o755` literals in any display mode.
  - Display mode toggles (`hex`, `bin`, `oct`, `dec`) with readable grouping for integer scalars.
  - Bitwise ops: `&`/`and`, `|`/`or`, `xor`, `~`/`not`, `<<`/`shl`, `>>`/`shr`.
- **Angle mode (`deg` / `rad`):**
  - Default angle mode for bare scalars in trig (`90 sin` → `1` in `DEG` mode, `1 asin` → `90`).
  - Explicit angle units (`90deg`, `1rad`) always override the active angle mode.
- **First-class variables (`Ident` stack type + `store`/`load`):**
  - Quoted identifier literals (`'x`) push `Value::Ident(String)` onto the stack,
    keeping variable operations 100% pure postfix RPN.
  - `store` / `sto`: `(value, ident) -> ()` binds `value` to `ident`.
  - `load` / `ld`: `(ident) -> value` pushes the bound value (and bare `x` can optionally recall
    when not shadowed by a unit/command).
  - `vars` / `del` for inspecting or removing bindings.
- **Additional math functions:** `atan2`, `hypot`, `!`/`fact`, `gcd`, `lcm`, `sinh`/`cosh`/`tanh`.

## Phase 3: Discoverability, Config & Persistence

- **Searchable quick-reference overlay (`F1`, `Ctrl+?`, or `help [query]`):**
  - Lightweight in-window overlay listing commands, constants, and units with live filtering;
    `Esc` returns focus straight to the entry bar.
- **KDL configuration & theming (`$XDG_CONFIG_HOME/fullstack/config.kdl`):**
  - Declarative KDL config (matching `leaf` conventions) for font family/size, default modes
    (`deg`/`rad`, number format, thousands separators), window decorations, and theme presets
    (`system`, `dark`, `light`, etc.).
  - Optional user `$XDG_CONFIG_HOME/fullstack/style.css` override layered on top of built-in CSS.
- **Persistent session state (`$XDG_STATE_HOME/fullstack/`):**
  - Save and restore stack, variables, command history, active modes, and window geometry across
    restarts by default.

## Phase 4: CLI, Packaging & Distribution

- **Lightweight headless CLI (`fullstack-cli` / `fscalc`):**
  - Zero-GTK binary depending only on `fullstack-core` supporting one-shot expression evaluation
    (`fscalc "3 mi hr / * km hr / to"`) and a simple line-oriented REPL (no heavy TUI).
- **Repo & legal hygiene:** `LICENSE` (MIT-0), `CHANGELOG.md`, `CONTRIBUTING.md`, and GitHub
  Actions CI running `just presubmit`.
- **Desktop integration & packaging:** `contrib/fullstack.desktop`, scalable SVG icon
  (`assets/fullstack.svg`), man page, `just install` (`PREFIX`/`DESTDIR`), and `cargo-deb` `.deb`
  packaging.
