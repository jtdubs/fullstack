# Configuration & Theming

`fullstack` is configured declaratively in [KDL](https://kdl.dev/) at `$XDG_CONFIG_HOME/fullstack/config.kdl` (typically `~/.config/fullstack/config.kdl`). No config file is required—every option has sensible defaults.

## Starter `config.kdl`

Copy `contrib/config.kdl` from the repository or start with:

```kdl
theme "system"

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
    angle "rad"          // rad, deg, grad
    format "norm"        // norm, fix, sci, eng, rat, mrat, frac, mixed
    base "dec"           // dec, hex, bin, oct
    thousands-sep false
}

session {
    persist true
    max-history 500
}

macros {
    par "inv swap inv + inv"
    c2f "degC * degF to"
}
```

## Built-in Theme Presets

Set `theme "<name>"` to any of the eight built-in presets:

- `system` (follows your desktop dark/light preference)
- `dark`
- `light`
- `catppuccin-mocha`
- `gruvbox-dark`
- `nord`
- `solarized-dark`
- `solarized-light`

## Custom CSS Overrides

For fine-grained styling, create `$XDG_CONFIG_HOME/fullstack/style.css`. It is loaded automatically on top of the active theme preset using standard GTK4 CSS.

## Default Formatting Parameters

For formats that accept a parameter (`fix`, `frac`, `mixed`), pass it as a KDL property:

```kdl
defaults {
    format "fix" precision=2
    // or: format "mixed" denom=16
}
```

## Session Persistence

By default (`session { persist true }`), `fullstack` saves your stack, variables, command history, active modes, and window geometry to:

```text
$XDG_STATE_HOME/fullstack/state.json
```

(typically `~/.local/state/fullstack/state.json`). Set `persist false` if you prefer a clean slate on every launch.
