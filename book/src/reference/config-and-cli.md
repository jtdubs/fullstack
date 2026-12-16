# `config.kdl` & `fscalc` CLI Reference

## `config.kdl` Schema

Location: `$XDG_CONFIG_HOME/fullstack/config.kdl` (default: `~/.config/fullstack/config.kdl`).

| Node / Property | Values / Type | Default | Description |
| :--- | :--- | :--- | :--- |
| `theme "<name>"` | `system`, `dark`, `light`, `catppuccin-mocha`, `gruvbox-dark`, `nord`, `solarized-dark`, `solarized-light` | `"system"` | Built-in color theme preset |
| `font { family "..." }` | String | `"monospace"` | Font family for stack and command entry |
| `font { size N }` | Integer (pt) | `13` | Font size in points |
| `window { decorations bool }` | `true` / `false` | `true` | Show window titlebar decorations |
| `window { width N }` | Integer (px) | `420` | Initial window width |
| `window { height N }` | Integer (px) | `380` | Initial window height |
| `window { min-width N }` | Integer (px) | `280` | Minimum window width |
| `window { min-height N }` | Integer (px) | `200` | Minimum window height |
| `defaults { angle "..." }` | `rad`, `deg`, `grad` | `"rad"` | Default angle mode |
| `defaults { format "..." }` | `norm`, `fix`, `sci`, `eng`, `rat`, `mrat`, `frac`, `mixed` | `"norm"` | Default number display format (`precision=N` for `fix`, `denom=D` for `frac`/`mixed`) |
| `defaults { base "..." }` | `dec`, `hex`, `bin`, `oct` | `"dec"` | Default numeric base |
| `defaults { thousands-sep bool }` | `true` / `false` | `false` | Display thousands separators |
| `session { persist bool }` | `true` / `false` | `true` | Save/restore stack, vars, history, and geometry |
| `session { max-history N }` | Integer | `500` | Maximum saved command history entries |
| `macros { <name> "<body>" }` | Map of `name` → RPN body | *(empty)* | Persistent user-defined macros loaded at startup |

### Other File Paths

- **Custom CSS**: `$XDG_CONFIG_HOME/fullstack/style.css`
- **Session state**: `$XDG_STATE_HOME/fullstack/state.json`

---

## `fscalc` CLI Reference

```text
USAGE:
    fscalc [OPTIONS] [EXPRESSION...]
    fscalc                           Start an interactive REPL (or read piped stdin)
```

### Flags

| Flag | Description |
| :--- | :--- |
| `-e, --eval <EXPR>` | Evaluate expression (repeatable; runs in sequence on the same stack) |
| `-a, --all` | Print entire stack (bottom to top) instead of top only |
| `-s, --stack` | Print stack with 1-based level numbers (`N: ...` down to `1:`) |
| `--deg` | Start in degrees angle mode |
| `--rad` | Start in radians angle mode (default) |
| `--grad` | Start in gradians angle mode |
| `-V, --version` | Print version and exit |
| `-h, --help` | Print help message and exit |

### Exit Codes

- `0` — All expressions evaluated successfully
- `1` — Evaluation or I/O error
- `2` — Invalid CLI flags / arguments
