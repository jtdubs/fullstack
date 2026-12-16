# Scripting & Pipes with `fscalc`

`fscalc` is the headless, zero-GTK command-line companion to `fullstack`. It links directly against `fullstack-core`—so every unit, constant, macro, list op, and exact rational rule behaves identically to the GUI.

## One-Shot Evaluation

Pass an expression as a quoted argument (or multiple positional arguments):

```bash
fscalc "3 mi hr / * km hr / to"
# 4.828032 km/hr

fscalc --deg "90 sin"
# 1

fscalc --grad "100 sin"
# 1
```

Chain multiple `-e` / `--eval` steps in sequence on the same stack:

```bash
fscalc -e "10kg" -e "9.8m/s^2 *" -e "simplify"
# 98 N
```

Use `-a` (`--all`) to print the entire stack from bottom to top, or `-s` (`--stack`) for numbered levels (`N: ...` down to `1:`):

```bash
fscalc -s "10 20 30"
# 3: 10
# 2: 20
# 1: 30
```

## Piping Multi-Line Scripts

When `stdin` is not a terminal, `fscalc` reads line by line, ignoring blank lines and `#` comments, and prints the final result (or the full stack with `-a`/`-s`):

```bash
fscalc <<'EOF'
# Kinetic energy of a 1500 kg car at 60 mi/hr
1500kg
60mi/hr m/s to 2 ^ *
0.5 *
simplify
EOF
```

Here is the exact same calculation verified directly:

```fscalc
1500kg
60mi/hr m/s to 2 ^ *
0.5 *
simplify
2 fix
# => 539.58 kJ
```

If an error occurs in piped input, `fscalc` prints `error (line N): ...` to `stderr` and exits with a non-zero status code—making it safe to use inside `set -e` shell scripts and Makefiles.

## Interactive REPL

Run `fscalc` with no arguments in a terminal to start an interactive REPL:

```text
$ fscalc
fscalc 0.x.y — RPN calculator with units (type 'help' or 'quit')
fscalc> 5ft 6in +
1: 5.5 ft
fscalc> m to
1: 1.6764 m
fscalc> degmode
1: 1.6764 m
fscalc [DEG]> quit
```

REPL-only convenience commands:

- `help [query]` — search built-in commands, units, and constants
- `stack` or `.s` — display the numbered stack
- `quit`, `exit`, or `:q` — exit the REPL (or press <kbd>Ctrl</kbd>+<kbd>D</kbd>)
