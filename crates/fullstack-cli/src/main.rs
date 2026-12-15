use std::env;
use std::io::{self, BufRead, IsTerminal, Write};
use std::process::ExitCode;

use fullstack_core::{AngleMode, Calculator, FormatOptions, Value, search_entries};

const VERSION: &str = env!("CARGO_PKG_VERSION");

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum OutputMode {
    Top,
    All,
    Stack,
}

#[derive(Debug, Clone, PartialEq, Eq)]
enum CliAction {
    Help,
    Version,
    Run(CliConfig),
}

#[derive(Debug, Clone, PartialEq, Eq)]
struct CliConfig {
    expressions: Vec<String>,
    output_mode: OutputMode,
    angle_mode: AngleMode,
}

fn parse_args<I, S>(args: I) -> Result<CliAction, String>
where
    I: IntoIterator<Item = S>,
    S: AsRef<str>,
{
    let mut expressions = Vec::new();
    let mut positional = Vec::new();
    let mut output_mode = OutputMode::Top;
    let mut angle_mode = AngleMode::Radians;
    let mut after_double_dash = false;

    let mut iter = args.into_iter();
    while let Some(raw) = iter.next() {
        let arg = raw.as_ref();
        if after_double_dash {
            positional.push(arg.to_string());
            continue;
        }
        match arg {
            "--" => after_double_dash = true,
            "-h" | "--help" => return Ok(CliAction::Help),
            "-V" | "--version" => return Ok(CliAction::Version),
            "-a" | "--all" => output_mode = OutputMode::All,
            "-s" | "--stack" => output_mode = OutputMode::Stack,
            "--deg" => angle_mode = AngleMode::Degrees,
            "--rad" => angle_mode = AngleMode::Radians,
            "--grad" => angle_mode = AngleMode::Gradians,
            "-e" | "--eval" => {
                let expr = iter
                    .next()
                    .ok_or_else(|| format!("missing expression after '{arg}'"))?;
                expressions.push(expr.as_ref().to_string());
            }
            _ if arg.starts_with("--eval=") => {
                expressions.push(arg.trim_start_matches("--eval=").to_string());
            }
            _ if arg.starts_with('-') && arg.len() > 1 && !looks_like_number(arg) => {
                return Err(format!("unknown option '{arg}' (try --help)"));
            }
            _ => positional.push(arg.to_string()),
        }
    }

    if !positional.is_empty() {
        expressions.push(positional.join(" "));
    }

    Ok(CliAction::Run(CliConfig {
        expressions,
        output_mode,
        angle_mode,
    }))
}

fn looks_like_number(arg: &str) -> bool {
    let rest = arg.strip_prefix('-').unwrap_or(arg);
    rest.starts_with(|c: char| c.is_ascii_digit() || c == '.')
}

fn usage_text() -> &'static str {
    "\
fscalc — headless RPN calculator with first-class units

USAGE:
    fscalc [OPTIONS] [EXPRESSION...]
    fscalc                           Start an interactive REPL (or read piped stdin)

OPTIONS:
    -e, --eval <EXPR>    Evaluate expression (repeatable; runs in sequence)
    -a, --all            Print entire stack (bottom to top) instead of top only
    -s, --stack          Print stack with level numbers (N: ... down to 1:)
        --deg            Start in degrees angle mode
        --rad            Start in radians angle mode (default)
        --grad           Start in gradians angle mode
    -V, --version        Print version and exit
    -h, --help           Print this help message and exit

EXAMPLES:
    fscalc \"3 mi hr / * km hr / to\"
    fscalc 5 3 + 2 '*'
    fscalc --deg \"90 sin\"
    fscalc -e \"10kg\" -e \"9.8m s 2 ^ / * simplify\"
    printf '5ft 6in +\\n' | fscalc"
}

fn format_value(calc: &Calculator, val: &Value) -> String {
    match calc.format_value(val) {
        (num, Some(unit)) if num.is_empty() => unit,
        (num, Some(unit)) => format!("{num} {unit}"),
        (num, None) => num,
    }
}

fn write_output<W: Write>(calc: &Calculator, mode: OutputMode, out: &mut W) -> io::Result<()> {
    let stack = calc.stack();
    match mode {
        OutputMode::Top => {
            if let Some(top) = calc.top() {
                writeln!(out, "{}", format_value(calc, top))?;
            }
        }
        OutputMode::All => {
            for val in stack {
                writeln!(out, "{}", format_value(calc, val))?;
            }
        }
        OutputMode::Stack => {
            write_numbered_stack(calc, out)?;
        }
    }
    Ok(())
}

fn write_numbered_stack<W: Write>(calc: &Calculator, out: &mut W) -> io::Result<()> {
    let stack = calc.stack();
    if stack.is_empty() {
        writeln!(out, "(empty)")?;
        return Ok(());
    }
    let len = stack.len();
    for (idx, val) in stack.iter().enumerate() {
        let level = len - idx;
        writeln!(out, "{level}: {}", format_value(calc, val))?;
    }
    Ok(())
}

fn write_help_reference<W: Write>(query: &str, out: &mut W) -> io::Result<()> {
    let entries = search_entries(query);
    if entries.is_empty() {
        writeln!(out, "No matches for '{query}'.")?;
        return Ok(());
    }
    for entry in entries {
        let alias_part = if entry.aliases.is_empty() {
            String::new()
        } else {
            format!(" ({})", entry.aliases)
        };
        let sig_part = if entry.signature.is_empty() {
            String::new()
        } else {
            format!("  [{}]", entry.signature)
        };
        writeln!(
            out,
            "{:<14} {:<16}{} — {}{}",
            entry.category, entry.name, alias_part, entry.description, sig_part
        )?;
    }
    Ok(())
}

fn format_prompt(calc: &Calculator) -> String {
    let pills = calc.status_pills();
    if pills.is_empty() {
        "fscalc> ".to_string()
    } else {
        format!("fscalc [{}]> ", pills.join(" "))
    }
}

fn run_expressions<W: Write, E: Write>(
    calc: &mut Calculator,
    expressions: &[String],
    output_mode: OutputMode,
    out: &mut W,
    err: &mut E,
) -> bool {
    for expr in expressions {
        if let Err(e) = calc.eval_line(expr) {
            let _ = writeln!(err, "error: {e}");
            return false;
        }
    }
    if let Err(e) = write_output(calc, output_mode, out) {
        let _ = writeln!(err, "error: {e}");
        return false;
    }
    true
}

fn run_pipe<R: BufRead, W: Write, E: Write>(
    calc: &mut Calculator,
    reader: R,
    output_mode: OutputMode,
    out: &mut W,
    err: &mut E,
) -> bool {
    for (idx, line_res) in reader.lines().enumerate() {
        let line = match line_res {
            Ok(l) => l,
            Err(e) => {
                let _ = writeln!(err, "error: {e}");
                return false;
            }
        };
        let trimmed = line.trim();
        if trimmed.is_empty() || trimmed.starts_with('#') {
            continue;
        }
        if let Err(e) = calc.eval_line(trimmed) {
            let _ = writeln!(err, "error (line {}): {e}", idx + 1);
            return false;
        }
    }
    if let Err(e) = write_output(calc, output_mode, out) {
        let _ = writeln!(err, "error: {e}");
        return false;
    }
    true
}

fn run_repl<R: BufRead, W: Write, E: Write>(
    calc: &mut Calculator,
    mut reader: R,
    out: &mut W,
    err: &mut E,
) -> bool {
    let _ = writeln!(
        out,
        "fscalc {VERSION} — RPN calculator with units (type 'help' or 'quit')"
    );
    let mut line = String::new();
    loop {
        if write!(out, "{}", format_prompt(calc)).is_err() || out.flush().is_err() {
            return true;
        }
        line.clear();
        match reader.read_line(&mut line) {
            Ok(0) => {
                let _ = writeln!(out);
                return true;
            }
            Ok(_) => {}
            Err(e) => {
                let _ = writeln!(err, "error: {e}");
                return false;
            }
        }

        let trimmed = line.trim();
        if matches!(trimmed, "quit" | "exit" | ":q") {
            return true;
        }
        if matches!(trimmed, "stack" | ".s") {
            if let Err(e) = write_numbered_stack(calc, out) {
                let _ = writeln!(err, "error: {e}");
                return false;
            }
            continue;
        }
        if let Some(query) = parse_help_command(trimmed) {
            if let Err(e) = write_help_reference(query, out) {
                let _ = writeln!(err, "error: {e}");
                return false;
            }
            continue;
        }

        match calc.eval_line(trimmed) {
            Ok(()) => {
                if let Err(e) = write_numbered_stack(calc, out) {
                    let _ = writeln!(err, "error: {e}");
                    return false;
                }
            }
            Err(e) => {
                let _ = writeln!(err, "error: {e}");
            }
        }
    }
}

fn parse_help_command(input: &str) -> Option<&str> {
    if input == "help" || input == "?" {
        return Some("");
    }
    if let Some(rest) = input.strip_prefix("help ") {
        return Some(rest.trim());
    }
    None
}

fn main() -> ExitCode {
    let action = match parse_args(env::args().skip(1)) {
        Ok(a) => a,
        Err(msg) => {
            eprintln!("error: {msg}");
            return ExitCode::from(2);
        }
    };

    let mut stdout = io::stdout().lock();
    let mut stderr = io::stderr().lock();

    match action {
        CliAction::Help => {
            let _ = writeln!(stdout, "{}", usage_text());
            ExitCode::SUCCESS
        }
        CliAction::Version => {
            let _ = writeln!(stdout, "fscalc {VERSION}");
            ExitCode::SUCCESS
        }
        CliAction::Run(cfg) => {
            let mut calc = Calculator::with_defaults(FormatOptions::default(), cfg.angle_mode);
            let ok = if !cfg.expressions.is_empty() {
                run_expressions(
                    &mut calc,
                    &cfg.expressions,
                    cfg.output_mode,
                    &mut stdout,
                    &mut stderr,
                )
            } else {
                let stdin = io::stdin();
                if stdin.is_terminal() {
                    run_repl(&mut calc, stdin.lock(), &mut stdout, &mut stderr)
                } else {
                    run_pipe(
                        &mut calc,
                        stdin.lock(),
                        cfg.output_mode,
                        &mut stdout,
                        &mut stderr,
                    )
                }
            };
            if ok {
                ExitCode::SUCCESS
            } else {
                ExitCode::FAILURE
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_one_shot_and_flags() {
        let action = parse_args(["--deg", "-a", "90 sin"]).unwrap();
        assert_eq!(
            action,
            CliAction::Run(CliConfig {
                expressions: vec!["90 sin".to_string()],
                output_mode: OutputMode::All,
                angle_mode: AngleMode::Degrees,
            })
        );
    }

    #[test]
    fn parses_multiple_eval_flags_and_negative_numbers() {
        let action = parse_args(["-e", "-5 3 +", "--eval=2 *"]).unwrap();
        assert_eq!(
            action,
            CliAction::Run(CliConfig {
                expressions: vec!["-5 3 +".to_string(), "2 *".to_string()],
                output_mode: OutputMode::Top,
                angle_mode: AngleMode::Radians,
            })
        );

        let neg_pos = parse_args(["-20degC", "degF", "to"]).unwrap();
        assert_eq!(
            neg_pos,
            CliAction::Run(CliConfig {
                expressions: vec!["-20degC degF to".to_string()],
                output_mode: OutputMode::Top,
                angle_mode: AngleMode::Radians,
            })
        );
    }

    #[test]
    fn rejects_unknown_option() {
        let err = parse_args(["--bogus"]).unwrap_err();
        assert!(err.contains("unknown option"));
    }

    #[test]
    fn evaluates_unit_conversion_one_shot() {
        let mut calc = Calculator::new();
        let mut out = Vec::new();
        let mut err = Vec::new();
        let ok = run_expressions(
            &mut calc,
            &["3 mi hr / * km hr / to".to_string()],
            OutputMode::Top,
            &mut out,
            &mut err,
        );
        assert!(ok);
        assert!(err.is_empty());
        assert_eq!(String::from_utf8(out).unwrap().trim(), "4.828032 km/hr");
    }

    #[test]
    fn evaluates_all_and_stack_output_modes() {
        let mut calc = Calculator::new();
        let mut out = Vec::new();
        let mut err = Vec::new();
        assert!(run_expressions(
            &mut calc,
            &["10 20 30".to_string()],
            OutputMode::All,
            &mut out,
            &mut err,
        ));
        assert_eq!(String::from_utf8(out).unwrap(), "10\n20\n30\n");

        let mut stack_out = Vec::new();
        write_output(&calc, OutputMode::Stack, &mut stack_out).unwrap();
        assert_eq!(
            String::from_utf8(stack_out).unwrap(),
            "3: 10\n2: 20\n1: 30\n"
        );
    }

    #[test]
    fn evaluates_piped_input_ignoring_comments_and_blanks() {
        let input = "# compute speed\n5ft 6in +\n\nm to\n";
        let mut calc = Calculator::new();
        let mut out = Vec::new();
        let mut err = Vec::new();
        assert!(run_pipe(
            &mut calc,
            input.as_bytes(),
            OutputMode::Top,
            &mut out,
            &mut err,
        ));
        assert!(err.is_empty());
        assert_eq!(String::from_utf8(out).unwrap().trim(), "1.6764 m");
    }

    #[test]
    fn pipe_reports_line_number_on_error() {
        let input = "5 3 +\n5 m * s +\n";
        let mut calc = Calculator::new();
        let mut out = Vec::new();
        let mut err = Vec::new();
        assert!(!run_pipe(
            &mut calc,
            input.as_bytes(),
            OutputMode::Top,
            &mut out,
            &mut err,
        ));
        let err_str = String::from_utf8(err).unwrap();
        assert!(err_str.contains("error (line 2):"));
    }

    #[test]
    fn repl_supports_eval_dup_help_stack_error_rollback_and_quit() {
        let input = "5 3 +\n\n*\nhelp sin\nstack\nbad_tok\nquit\n";
        let mut calc = Calculator::new();
        let mut out = Vec::new();
        let mut err = Vec::new();
        assert!(run_repl(&mut calc, input.as_bytes(), &mut out, &mut err));

        let out_str = String::from_utf8(out).unwrap();
        assert!(out_str.contains("1: 8"));
        assert!(out_str.contains("1: 64"));
        assert!(out_str.contains("sin"));

        let err_str = String::from_utf8(err).unwrap();
        assert!(err_str.contains("error:"));
        // Stack was rolled back on bad_tok, so 64 remains on top.
        assert_eq!(calc.stack().len(), 1);
        assert_eq!(format_value(&calc, calc.top().unwrap()), "64");
    }
}
