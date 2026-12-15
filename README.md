# fullstack

A lightweight, keyboard-first RPN calculator for Wayland with multi-word command entry and
first-class units.

## Highlights

- **Stack-focused UI**: No button pad — just a bottom-aligned value stack and a command input bar.
  Resize vertically to see as much of the stack as you want.
- **Multi-word RPN lines**: Type `5 3 + 2 *` and press Enter to evaluate the whole sequence
  atomically. Press Enter on an empty line to duplicate top-of-stack.
- **Pure 3-type unit model** (`Scalar`, `Quantity`, `Unit`):
  - `3 km hr / *` or `3km hr /` → `3 km/hr`
  - `3 km hr / * mi hr / to` → `1.8641135767 mi/hr`
  - `5ft 6in +` → `5.5 ft`
  - `10kg 9.8m s 2 ^ / * simplify` → `98 N`
  - `20degC degF to` → `68 degF`
  - `scalar` strips units back to a bare number

## Keybindings

- **Space-gated instant operators**: Before typing a space, `+`, `*`, `/`, `^`, `%` (and `-` after
  a token, or Numpad `-` anytime) execute immediately without pressing Enter (`1 ↵ 1 +` → `2`).
  Once you press Space, operators type normally as part of a multi-word line until `Enter`.
- `F1` / `Ctrl+?` / `help [query]`: Toggle searchable quick-reference overlay (`Esc` to close)
- `Enter`: Evaluate command line (or duplicate top-of-stack if empty)
- `Delete` / `Ctrl+BackSpace` (on empty input): Drop top-of-stack
- `Tab` (on empty input): Swap top two stack items
- `Up` / `Down`: Command history
- `Ctrl+Z` / `Ctrl+Shift+Z`: Undo / redo stack state
- `Ctrl+C`: Copy top-of-stack (when no text is selected in the input box)
- `Ctrl+L`: Clear stack

## Configuration & Session State

- **KDL config**: `$XDG_CONFIG_HOME/fullstack/config.kdl` (or `~/.config/fullstack/config.kdl`)
  ```kdl
  theme "system" // system, dark, light, catppuccin-mocha, gruvbox-dark, nord, solarized-dark, solarized-light

  font {
      family "monospace"
      size 13
  }

  window {
      decorations true
      width 420
      height 380
      min-width 280
      min-height 200
  }

  defaults {
      angle "rad"          // rad, deg
      format "norm"        // norm, fix, sci, eng (use `format "fix" precision=2`)
      base "dec"           // dec, hex, bin, oct
      thousands-sep false
  }

  session {
      persist true
      max-history 500
  }
  ```
- **Custom CSS**: Optional `$XDG_CONFIG_HOME/fullstack/style.css` layered on top of built-in styles.
- **Persistent state**: Stack, variables, command history, active modes, and window geometry are
  automatically saved to `$XDG_STATE_HOME/fullstack/state.json` (disable via `session { persist false }`).

## Headless CLI (`fscalc`)

`fscalc` is a lightweight, zero-GTK binary depending only on `fullstack-core`:

```bash
fscalc "3 mi hr / * km hr / to"       # 4.828032 km/hr
fscalc --deg "90 sin"                  # 1
printf '5ft 6in +\nm to\n' | fscalc    # 1.6764 m
fscalc                                 # interactive REPL
```

## Building, Installing & Packaging

Requires Rust 1.85+ and GTK4 development headers (`libgtk-4-dev` on Debian/Ubuntu; not needed if
building `fullstack-cli` alone):

```bash
just presubmit
just run
just run-cli "3 mi hr / * km hr / to"
```

Install binaries, desktop entry, icon, and man pages (supports `PREFIX` and `DESTDIR`):

```bash
just install
PREFIX=/usr DESTDIR=/tmp/stage just install
```

Build Debian packages with `cargo-deb`:

```bash
just deb
```
