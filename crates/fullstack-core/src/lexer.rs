use std::str::FromStr;

use rust_decimal::Decimal;

use crate::error::CalcError;
use crate::units::{UnitExpr, registry};

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Command {
    // Arithmetic
    Add,
    Sub,
    Mul,
    Div,
    Pow,
    Mod,
    Neg,
    Inv,
    Sqrt,
    Abs,
    Sin,
    Cos,
    Tan,
    Asin,
    Acos,
    Atan,
    Ln,
    Log10,
    Log2,
    Exp,
    Floor,
    Ceil,
    Round,
    // Stack
    Dup,
    Drop,
    Swap,
    Over,
    Rot,
    Depth,
    Pick,
    Sum,
    Mean,
    Clear,
    Undo,
    Redo,
    // Formatting
    Norm,
    Fix,
    Sci,
    Eng,
    Sep,
    // Units
    To,
    Scalar,
    Simplify,
    Si,
    // Constants
    Pi,
    EulerE,
    SpeedOfLight,
    StdGravity,
    Avogadro,
    Boltzmann,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Token {
    Number(Decimal),
    Quantity(Decimal, UnitExpr),
    Unit(UnitExpr),
    Command(Command),
}

pub fn tokenize(input: &str) -> Result<Vec<Token>, CalcError> {
    let mut tokens = Vec::new();
    for raw in input.split_whitespace() {
        tokens.push(classify_word(raw)?);
    }
    Ok(tokens)
}

fn classify_word(word: &str) -> Result<Token, CalcError> {
    // 1. Exact operators, commands, and constants.
    if let Some(cmd) = match_command(word) {
        return Ok(Token::Command(cmd));
    }

    // 2. Plain numeric literal or glued quantity literal (`3ft`, `-20degC`, `1e3Hz`).
    if let Some(tok) = try_parse_number_or_quantity(word) {
        return Ok(tok);
    }

    // 3. Bare unit token (always pushes a `Unit`).
    if let Some(unit) = registry::lookup(word) {
        return Ok(Token::Unit(unit));
    }

    Err(CalcError::UnknownToken(word.to_string()))
}

fn match_command(word: &str) -> Option<Command> {
    // Case-sensitive symbolic/constant matches first.
    match word {
        "+" => return Some(Command::Add),
        "-" => return Some(Command::Sub),
        "*" => return Some(Command::Mul),
        "/" => return Some(Command::Div),
        "^" | "**" => return Some(Command::Pow),
        "%" => return Some(Command::Mod),
        "pi" | "π" => return Some(Command::Pi),
        "e" => return Some(Command::EulerE),
        "c" => return Some(Command::SpeedOfLight),
        "g0" => return Some(Command::StdGravity),
        "Na" => return Some(Command::Avogadro),
        "k_B" => return Some(Command::Boltzmann),
        _ => {}
    }

    // Named commands (case-insensitive, only if not a case-sensitive unit like `S` or `C`).
    match word.to_ascii_lowercase().as_str() {
        "mod" => Some(Command::Mod),
        "neg" => Some(Command::Neg),
        "inv" => Some(Command::Inv),
        "sqrt" => Some(Command::Sqrt),
        "abs" => Some(Command::Abs),
        "sin" => Some(Command::Sin),
        "cos" => Some(Command::Cos),
        "tan" => Some(Command::Tan),
        "asin" => Some(Command::Asin),
        "acos" => Some(Command::Acos),
        "atan" => Some(Command::Atan),
        "ln" => Some(Command::Ln),
        "log10" | "log" => Some(Command::Log10),
        "log2" => Some(Command::Log2),
        "exp" => Some(Command::Exp),
        "floor" => Some(Command::Floor),
        "ceil" => Some(Command::Ceil),
        "round" => Some(Command::Round),
        "dup" => Some(Command::Dup),
        "drop" | "pop" => Some(Command::Drop),
        "swap" => Some(Command::Swap),
        "over" => Some(Command::Over),
        "rot" => Some(Command::Rot),
        "depth" => Some(Command::Depth),
        "pick" => Some(Command::Pick),
        "sum" => Some(Command::Sum),
        "mean" | "avg" => Some(Command::Mean),
        "clear" => Some(Command::Clear),
        "undo" => Some(Command::Undo),
        "redo" => Some(Command::Redo),
        "norm" => Some(Command::Norm),
        "fix" => Some(Command::Fix),
        "sci" => Some(Command::Sci),
        "eng" => Some(Command::Eng),
        "sep" => Some(Command::Sep),
        "to" => Some(Command::To),
        "scalar" => Some(Command::Scalar),
        "simplify" => Some(Command::Simplify),
        "si" => Some(Command::Si),
        _ => None,
    }
}

fn try_parse_number_or_quantity(word: &str) -> Option<Token> {
    let split = scan_number_prefix(word)?;
    let num_str = &word[..split];
    let rest = &word[split..];

    let val = parse_decimal(num_str)?;
    if rest.is_empty() {
        return Some(Token::Number(val));
    }

    // Glued quantity literal: numeric prefix immediately followed by a valid unit name.
    let unit = registry::lookup(rest)?;
    Some(Token::Quantity(val, unit))
}

/// Returns the byte index of the end of the longest valid decimal (optionally scientific) prefix,
/// or `None` if `s` does not begin with a number.
fn scan_number_prefix(s: &str) -> Option<usize> {
    let bytes = s.as_bytes();
    if bytes.is_empty() {
        return None;
    }

    let mut i = 0;
    if bytes[i] == b'+' || bytes[i] == b'-' {
        i += 1;
        if i >= bytes.len() {
            return None;
        }
    }

    let mut has_digits = false;
    while i < bytes.len() && (bytes[i].is_ascii_digit() || bytes[i] == b'_') {
        if bytes[i].is_ascii_digit() {
            has_digits = true;
        }
        i += 1;
    }

    if i < bytes.len() && bytes[i] == b'.' {
        let dot_pos = i;
        i += 1;
        let mut frac_digits = false;
        while i < bytes.len() && (bytes[i].is_ascii_digit() || bytes[i] == b'_') {
            if bytes[i].is_ascii_digit() {
                frac_digits = true;
                has_digits = true;
            }
            i += 1;
        }
        if !frac_digits && !has_digits {
            return None;
        }
        if !frac_digits {
            // Allow trailing dot like `3.` only at end of token; otherwise don't swallow dot.
            if i < bytes.len() {
                i = dot_pos;
            }
        }
    }

    if !has_digits {
        return None;
    }

    // Optional scientific exponent (`e` / `E`) ONLY if followed by optional sign and >= 1 digit.
    if i < bytes.len() && (bytes[i] == b'e' || bytes[i] == b'E') {
        let mut j = i + 1;
        if j < bytes.len() && (bytes[j] == b'+' || bytes[j] == b'-') {
            j += 1;
        }
        let mut exp_digits = false;
        while j < bytes.len() && (bytes[j].is_ascii_digit() || bytes[j] == b'_') {
            if bytes[j].is_ascii_digit() {
                exp_digits = true;
            }
            j += 1;
        }
        if exp_digits {
            i = j;
        }
    }

    Some(i)
}

fn parse_decimal(s: &str) -> Option<Decimal> {
    let cleaned: String = s.chars().filter(|&c| c != '_').collect();
    if cleaned.contains('e') || cleaned.contains('E') {
        Decimal::from_scientific(&cleaned).ok()
    } else {
        Decimal::from_str(&cleaned).ok()
    }
}
