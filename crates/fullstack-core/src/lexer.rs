use dashu_int::{IBig, UBig};

use crate::complex::Complex;
use crate::error::CalcError;
use crate::number::Number;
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
    Pct,
    PctChg,
    PctTot,
    Neg,
    Inv,
    Sqrt,
    Cbrt,
    Abs,
    Sign,
    Sin,
    Cos,
    Tan,
    Asin,
    Acos,
    Atan,
    Atan2,
    Hypot,
    Fact,
    Comb,
    Perm,
    Gcd,
    Lcm,
    IsPrime,
    Factor,
    Sinh,
    Cosh,
    Tanh,
    Asinh,
    Acosh,
    Atanh,
    Ln,
    Log10,
    Log2,
    LogN,
    Exp,
    Floor,
    Ceil,
    Round,
    Trunc,
    Fract,
    Min2,
    Max2,
    Clamp,
    Rand,
    ToHms,
    FromHms,
    // Bitwise & programmer
    BitAnd,
    BitOr,
    BitXor,
    BitNot,
    Shl,
    Shr,
    U8,
    U16,
    U32,
    U64,
    I8,
    I16,
    I32,
    I64,
    PopCnt,
    Ctz,
    BitLen,
    Bswap16,
    Bswap32,
    Bswap64,
    Mask,
    Pow2,
    // Stack & stats
    Dup,
    Drop,
    Swap,
    Over,
    Rot,
    Roll,
    RollD,
    Nip,
    Tuck,
    Dup2,
    Drop2,
    DropN,
    Reverse,
    Depth,
    Pick,
    LastX,
    Eval,
    Sum,
    Mean,
    Min,
    Max,
    Median,
    Prod,
    Stdev,
    Pstdev,
    Var,
    Pvar,
    Clear,
    Undo,
    Redo,
    // Formatting & modes
    Norm,
    Fix,
    Sci,
    Eng,
    Frac,
    Mixed,
    Rat,
    Mrat,
    Sep,
    Hex,
    Bin,
    Oct,
    Dec,
    DegMode,
    RadMode,
    GradMode,
    // Variables
    Store,
    Load,
    Vars,
    Del,
    // Units
    To,
    Scalar,
    Simplify,
    Si,
    // Numerical blocks
    Solve,
    Integrate,
    // Financial / TVM
    Pv,
    Fv,
    Pmt,
    Nper,
    Npv,
    Irr,
    // Complex
    ImagUnit,
    NegImagUnit,
    Re,
    Im,
    Conj,
    Arg,
    Rect,
    Polar,
    // Lists & vectors
    Pack,
    ToList,
    Unpack,
    Dot,
    Cross,
    Mag,
    Normalize,
    Len,
    Nth,
    Slice,
    Concat,
    Append,
    RevList,
    Sort,
    CumSum,
    Diff,
    Range,
    LinSpace,
    Repeat,
    Map,
    Filter,
    Fold,
    Reduce,
    // Constants
    Pi,
    Tau,
    Phi,
    EulerE,
    SpeedOfLight,
    StdGravity,
    Avogadro,
    Boltzmann,
    Planck,
    ReducedPlanck,
    ElemCharge,
    GravConst,
    GasConst,
    VacuumPermittivity,
    VacuumPermeability,
    VacuumImpedance,
    CoulombConst,
    Faraday,
    StefanBoltzmann,
    FineStructure,
    ElectronMass,
    ProtonMass,
    NeutronMass,
    AtomicMassUnit,
    BohrRadius,
    StdAtm,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Token {
    Number(Number),
    Complex(Complex),
    Quantity(Number, UnitExpr),
    Unit(UnitExpr),
    Ident(String),
    Block(String),
    List(Vec<Token>),
    VarRecall(String),
    Command(Command),
}

pub fn tokenize(input: &str) -> Result<Vec<Token>, CalcError> {
    Scanner::new(input, false).tokenize()
}

fn tokenize_list_body(input: &str) -> Result<Vec<Token>, CalcError> {
    Scanner::new(input, true).tokenize()
}

/// Validate a block body (lexing all tokens and nested blocks) and return its
/// canonical whitespace-normalized source.
pub fn validate_block(body: &str) -> Result<String, CalcError> {
    let trimmed = body.trim();
    if trimmed.is_empty() {
        return Ok(String::new());
    }
    let _ = tokenize(trimmed)?;
    Ok(normalize_block_source(trimmed))
}

/// Returns `true` if `name` is already claimed by a built-in command, constant, or unit.
pub fn is_reserved_name(name: &str) -> bool {
    match_command(name).is_some() || registry::lookup(name).is_some()
}

struct Scanner<'a> {
    src: &'a str,
    pos: usize,
    allow_commas: bool,
}

impl<'a> Scanner<'a> {
    fn new(src: &'a str, allow_commas: bool) -> Self {
        Self {
            src,
            pos: 0,
            allow_commas,
        }
    }

    fn rest(&self) -> &'a str {
        &self.src[self.pos..]
    }

    fn peek(&self) -> Option<char> {
        self.rest().chars().next()
    }

    fn bump(&mut self) -> Option<char> {
        let ch = self.peek()?;
        self.pos += ch.len_utf8();
        Some(ch)
    }

    fn skip_whitespace(&mut self) {
        while let Some(ch) = self.peek() {
            if ch.is_whitespace() || (self.allow_commas && ch == ',') {
                self.bump();
            } else {
                break;
            }
        }
    }

    fn tokenize(&mut self) -> Result<Vec<Token>, CalcError> {
        let mut tokens = Vec::new();
        loop {
            self.skip_whitespace();
            let Some(ch) = self.peek() else {
                break;
            };
            match ch {
                '{' => {
                    let body = self.scan_delimited('{', '}', "block")?;
                    let canonical = validate_block(body)?;
                    tokens.push(Token::Block(canonical));
                }
                '}' => {
                    return Err(CalcError::InvalidOperation(
                        "unexpected `}` without matching `{`".into(),
                    ));
                }
                '[' => {
                    let body = self.scan_delimited('[', ']', "list")?;
                    let inner = tokenize_list_body(body)?;
                    tokens.push(Token::List(inner));
                }
                ']' => {
                    return Err(CalcError::InvalidOperation(
                        "unexpected `]` without matching `[`".into(),
                    ));
                }
                _ => {
                    let word = self.scan_word();
                    tokens.push(classify_word(word)?);
                }
            }
        }
        Ok(tokens)
    }

    fn scan_delimited(
        &mut self,
        open: char,
        close: char,
        kind: &str,
    ) -> Result<&'a str, CalcError> {
        // Consume opening delimiter.
        self.bump();
        let start = self.pos;
        let mut depth = 1usize;
        while let Some(ch) = self.peek() {
            if ch == open {
                depth += 1;
                self.bump();
            } else if ch == close {
                depth -= 1;
                if depth == 0 {
                    let body = &self.src[start..self.pos];
                    self.bump();
                    return Ok(body);
                }
                self.bump();
            } else {
                self.bump();
            }
        }
        Err(CalcError::InvalidOperation(format!(
            "unclosed `{open}` {kind}"
        )))
    }

    fn scan_word(&mut self) -> &'a str {
        let start = self.pos;
        while let Some(ch) = self.peek() {
            if ch.is_whitespace()
                || matches!(ch, '[' | ']' | '{' | '}')
                || (self.allow_commas && ch == ',')
            {
                break;
            }
            self.bump();
        }
        &self.src[start..self.pos]
    }
}

/// Collapse runs of whitespace inside a block while preserving bracket grouping cleanly.
fn normalize_block_source(src: &str) -> String {
    let mut out = String::with_capacity(src.len());
    let mut chars = src.chars().peekable();
    let mut pending_space = false;

    while let Some(ch) = chars.next() {
        if ch.is_whitespace() {
            if !out.is_empty() {
                pending_space = true;
            }
            continue;
        }
        if matches!(ch, '{' | '[') {
            if pending_space && !out.ends_with('{') && !out.ends_with('[') {
                out.push(' ');
            }
            pending_space = false;
            out.push(ch);
            // Skip whitespace immediately after opening delimiter.
            while chars.peek().is_some_and(|c| c.is_whitespace()) {
                chars.next();
            }
        } else if matches!(ch, '}' | ']') {
            pending_space = false;
            out.push(ch);
        } else {
            if pending_space && !out.ends_with('{') && !out.ends_with('[') {
                out.push(' ');
            }
            pending_space = false;
            out.push(ch);
        }
    }
    out
}

fn classify_word(word: &str) -> Result<Token, CalcError> {
    // 1. Quoted identifier literal (`'x`, `'rate`, `'v_0`).
    if let Some(name) = word.strip_prefix('\'') {
        if is_valid_ident(name) {
            return Ok(Token::Ident(name.to_string()));
        }
        return Err(CalcError::UnknownToken(word.to_string()));
    }

    // 2. Exact operators, commands, and constants.
    if let Some(cmd) = match_command(word) {
        return Ok(Token::Command(cmd));
    }

    // 3. Base-prefixed integer literal (`0xff`, `0b1010_0101`, `0o755`).
    if let Some(tok) = try_parse_radix_literal(word)? {
        return Ok(tok);
    }

    // 4. Plain numeric literal or glued quantity literal (`3ft`, `5mi/hr`, `9.81m/s^2`, `60/s`).
    if let Some(tok) = try_parse_number_or_quantity(word)? {
        return Ok(tok);
    }

    // 5. Bare unit token or compound unit expression (`km`, `km/hr`, `m/s^2`, `J/(mol*K)`).
    if let Some(unit) = registry::lookup(word) {
        return Ok(Token::Unit(unit));
    }
    if has_unit_op(word)
        && let Some((num, den, unit)) = try_parse_compound_unit(word)?
    {
        if unit.dim.is_zero() {
            let ratio = num.checked_div(&den)?;
            return Ok(Token::Number(ratio));
        }
        if num != den {
            return Err(CalcError::InvalidOperation(
                "compound bare unit has non-unitary scale factor; attach a numeric value first"
                    .into(),
            ));
        }
        return Ok(Token::Unit(unit));
    }

    // 6. Bare variable recall (resolved against variable bindings in the engine).
    if is_valid_ident(word) {
        return Ok(Token::VarRecall(word.to_string()));
    }

    Err(CalcError::UnknownToken(word.to_string()))
}

pub fn is_valid_ident(s: &str) -> bool {
    let mut bytes = s.bytes();
    let Some(first) = bytes.next() else {
        return false;
    };
    if !(first.is_ascii_alphabetic() || first == b'_') {
        return false;
    }
    bytes.all(|b| b.is_ascii_alphanumeric() || b == b'_')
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
        "!" => return Some(Command::Fact),
        "&" => return Some(Command::BitAnd),
        "|" => return Some(Command::BitOr),
        "~" => return Some(Command::BitNot),
        "<<" => return Some(Command::Shl),
        ">>" => return Some(Command::Shr),
        "pi" | "π" => return Some(Command::Pi),
        "tau" | "τ" => return Some(Command::Tau),
        "phi" | "φ" => return Some(Command::Phi),
        "e" => return Some(Command::EulerE),
        "i" => return Some(Command::ImagUnit),
        "-i" => return Some(Command::NegImagUnit),
        "c" => return Some(Command::SpeedOfLight),
        "g0" => return Some(Command::StdGravity),
        "Na" => return Some(Command::Avogadro),
        "k_B" => return Some(Command::Boltzmann),
        "h_P" | "hplanck" => return Some(Command::Planck),
        "hbar" | "ℏ" => return Some(Command::ReducedPlanck),
        "q_e" => return Some(Command::ElemCharge),
        "G" => return Some(Command::GravConst),
        "R" => return Some(Command::GasConst),
        "eps0" | "ε0" => return Some(Command::VacuumPermittivity),
        "mu0" | "μ0" => return Some(Command::VacuumPermeability),
        "Z0" => return Some(Command::VacuumImpedance),
        "k_e" => return Some(Command::CoulombConst),
        "faraday" | "F_A" => return Some(Command::Faraday),
        "sigma_sb" | "σ_sb" => return Some(Command::StefanBoltzmann),
        "alpha" | "α" => return Some(Command::FineStructure),
        "m_e" => return Some(Command::ElectronMass),
        "m_p" => return Some(Command::ProtonMass),
        "m_n" => return Some(Command::NeutronMass),
        "amu" => return Some(Command::AtomicMassUnit),
        "a0" => return Some(Command::BohrRadius),
        "atm0" => return Some(Command::StdAtm),
        _ => {}
    }

    // Named commands (case-insensitive, only if not a case-sensitive unit like `S` or `C`).
    match word.to_ascii_lowercase().as_str() {
        "mod" => Some(Command::Mod),
        "pct" => Some(Command::Pct),
        "pctchg" | "%chg" => Some(Command::PctChg),
        "pcttot" | "%tot" => Some(Command::PctTot),
        "neg" => Some(Command::Neg),
        "inv" => Some(Command::Inv),
        "sqrt" => Some(Command::Sqrt),
        "cbrt" => Some(Command::Cbrt),
        "abs" => Some(Command::Abs),
        "sign" | "sgn" => Some(Command::Sign),
        "sin" => Some(Command::Sin),
        "cos" => Some(Command::Cos),
        "tan" => Some(Command::Tan),
        "asin" => Some(Command::Asin),
        "acos" => Some(Command::Acos),
        "atan" => Some(Command::Atan),
        "atan2" => Some(Command::Atan2),
        "hypot" => Some(Command::Hypot),
        "fact" => Some(Command::Fact),
        "comb" | "ncr" => Some(Command::Comb),
        "perm" | "npr" => Some(Command::Perm),
        "gcd" => Some(Command::Gcd),
        "lcm" => Some(Command::Lcm),
        "isprime" => Some(Command::IsPrime),
        "factor" => Some(Command::Factor),
        "sinh" => Some(Command::Sinh),
        "cosh" => Some(Command::Cosh),
        "tanh" => Some(Command::Tanh),
        "asinh" => Some(Command::Asinh),
        "acosh" => Some(Command::Acosh),
        "atanh" => Some(Command::Atanh),
        "ln" => Some(Command::Ln),
        "log10" | "log" => Some(Command::Log10),
        "log2" => Some(Command::Log2),
        "logn" | "logb" => Some(Command::LogN),
        "exp" => Some(Command::Exp),
        "floor" => Some(Command::Floor),
        "ceil" => Some(Command::Ceil),
        "round" => Some(Command::Round),
        "trunc" => Some(Command::Trunc),
        "fract" => Some(Command::Fract),
        "min2" => Some(Command::Min2),
        "max2" => Some(Command::Max2),
        "clamp" => Some(Command::Clamp),
        "rand" => Some(Command::Rand),
        "->hms" | "tohms" | "->dms" | "todms" => Some(Command::ToHms),
        "hms->" | "fromhms" | "dms->" | "fromdms" => Some(Command::FromHms),
        "and" => Some(Command::BitAnd),
        "or" => Some(Command::BitOr),
        "xor" => Some(Command::BitXor),
        "not" => Some(Command::BitNot),
        "shl" => Some(Command::Shl),
        "shr" => Some(Command::Shr),
        "u8" => Some(Command::U8),
        "u16" => Some(Command::U16),
        "u32" => Some(Command::U32),
        "u64" => Some(Command::U64),
        "i8" => Some(Command::I8),
        "i16" => Some(Command::I16),
        "i32" => Some(Command::I32),
        "i64" => Some(Command::I64),
        "popcnt" => Some(Command::PopCnt),
        "ctz" => Some(Command::Ctz),
        "bitlen" => Some(Command::BitLen),
        "bswap16" => Some(Command::Bswap16),
        "bswap32" => Some(Command::Bswap32),
        "bswap64" => Some(Command::Bswap64),
        "mask" => Some(Command::Mask),
        "pow2" => Some(Command::Pow2),
        "dup" => Some(Command::Dup),
        "drop" | "pop" => Some(Command::Drop),
        "swap" => Some(Command::Swap),
        "over" => Some(Command::Over),
        "rot" => Some(Command::Rot),
        "roll" => Some(Command::Roll),
        "rolld" => Some(Command::RollD),
        "nip" => Some(Command::Nip),
        "tuck" => Some(Command::Tuck),
        "2dup" => Some(Command::Dup2),
        "2drop" => Some(Command::Drop2),
        "dropn" => Some(Command::DropN),
        "reverse" => Some(Command::Reverse),
        "depth" => Some(Command::Depth),
        "pick" => Some(Command::Pick),
        "lastx" | "lx" => Some(Command::LastX),
        "eval" | "exec" => Some(Command::Eval),
        "sum" => Some(Command::Sum),
        "mean" | "avg" => Some(Command::Mean),
        "smin" | "minimum" => Some(Command::Min),
        "smax" | "maximum" | "max" => Some(Command::Max),
        "median" | "med" => Some(Command::Median),
        "prod" => Some(Command::Prod),
        "stdev" | "sdev" => Some(Command::Stdev),
        "pstdev" | "pdev" => Some(Command::Pstdev),
        "var" => Some(Command::Var),
        "pvar" => Some(Command::Pvar),
        "clear" => Some(Command::Clear),
        "undo" => Some(Command::Undo),
        "redo" => Some(Command::Redo),
        "norm" => Some(Command::Norm),
        "fix" => Some(Command::Fix),
        "sci" => Some(Command::Sci),
        "eng" => Some(Command::Eng),
        "frac" => Some(Command::Frac),
        "mixed" => Some(Command::Mixed),
        "rat" => Some(Command::Rat),
        "mrat" => Some(Command::Mrat),
        "sep" => Some(Command::Sep),
        "hex" => Some(Command::Hex),
        "bin" => Some(Command::Bin),
        "oct" => Some(Command::Oct),
        "dec" => Some(Command::Dec),
        "degmode" => Some(Command::DegMode),
        "radmode" => Some(Command::RadMode),
        "gradmode" => Some(Command::GradMode),
        "store" | "sto" => Some(Command::Store),
        "load" | "ld" => Some(Command::Load),
        "vars" => Some(Command::Vars),
        "del" => Some(Command::Del),
        "to" => Some(Command::To),
        "scalar" => Some(Command::Scalar),
        "simplify" => Some(Command::Simplify),
        "si" => Some(Command::Si),
        "solve" => Some(Command::Solve),
        "integrate" => Some(Command::Integrate),
        "pv" => Some(Command::Pv),
        "fv" => Some(Command::Fv),
        "pmt" => Some(Command::Pmt),
        "nper" => Some(Command::Nper),
        "npv" => Some(Command::Npv),
        "irr" => Some(Command::Irr),
        "re" => Some(Command::Re),
        "im" => Some(Command::Im),
        "conj" => Some(Command::Conj),
        "arg" => Some(Command::Arg),
        "rect" => Some(Command::Rect),
        "polar" => Some(Command::Polar),
        "pack" => Some(Command::Pack),
        "->list" => Some(Command::ToList),
        "unpack" => Some(Command::Unpack),
        "dot" => Some(Command::Dot),
        "cross" => Some(Command::Cross),
        "mag" | "vnorm" => Some(Command::Mag),
        "normalize" => Some(Command::Normalize),
        "len" => Some(Command::Len),
        "nth" => Some(Command::Nth),
        "slice" => Some(Command::Slice),
        "concat" => Some(Command::Concat),
        "append" => Some(Command::Append),
        "lrev" | "revlist" => Some(Command::RevList),
        "sort" => Some(Command::Sort),
        "cumsum" => Some(Command::CumSum),
        "diff" => Some(Command::Diff),
        "range" => Some(Command::Range),
        "linspace" => Some(Command::LinSpace),
        "repeat" => Some(Command::Repeat),
        "map" => Some(Command::Map),
        "filter" => Some(Command::Filter),
        "fold" => Some(Command::Fold),
        "reduce" => Some(Command::Reduce),
        _ => None,
    }
}

fn try_parse_radix_literal(word: &str) -> Result<Option<Token>, CalcError> {
    let (neg, rest) = if let Some(r) = word.strip_prefix('-') {
        (true, r)
    } else if let Some(r) = word.strip_prefix('+') {
        (false, r)
    } else {
        (false, word)
    };

    let (radix, body) = if let Some(r) = rest.strip_prefix("0x").or_else(|| rest.strip_prefix("0X"))
    {
        (16, r)
    } else if let Some(r) = rest.strip_prefix("0b").or_else(|| rest.strip_prefix("0B")) {
        (2, r)
    } else if let Some(r) = rest.strip_prefix("0o").or_else(|| rest.strip_prefix("0O")) {
        (8, r)
    } else {
        return Ok(None);
    };

    if body.is_empty() {
        return Ok(None);
    }

    let cleaned: String = body.chars().filter(|&c| c != '_').collect();
    if cleaned.is_empty() || !cleaned.chars().all(|c| c.is_digit(radix)) {
        return Ok(None);
    }

    let mag = UBig::from_str_radix(&cleaned, radix).map_err(|_| CalcError::Overflow)?;
    let mut ib = IBig::from(mag);
    if neg {
        ib = -ib;
    }
    let val = Number::from_ibig(ib)?;
    Ok(Some(Token::Number(val)))
}

fn try_parse_number_or_quantity(word: &str) -> Result<Option<Token>, CalcError> {
    let Some(split) = scan_number_prefix(word) else {
        return Ok(None);
    };
    let num_str = &word[..split];
    let rest = &word[split..];

    let val = match Number::parse_decimal(num_str) {
        Ok(v) => v,
        Err(CalcError::Overflow) => return Err(CalcError::Overflow),
        Err(_) => return Ok(None),
    };
    if rest.is_empty() {
        return Ok(Some(Token::Number(val)));
    }

    // Glued imaginary literal: `3i`, `-2.5i`, `1.5e-3i` (exact lowercase `i`).
    if rest == "i" {
        if val.is_zero() {
            return Ok(Some(Token::Number(Number::zero())));
        }
        return Ok(Some(Token::Complex(Complex::from_imag(val))));
    }

    // Fast path: single registered unit (also permits affine temperatures like `20degC`).
    if let Some(unit) = registry::lookup(rest) {
        return Ok(Some(Token::Quantity(val, unit)));
    }

    // Compound unit suffix: e.g. `5mi/hr`, `9.81m/s^2`, `10kW*hr`, `60/s`, `60/(m*s)`.
    if !has_unit_op(rest) {
        return Ok(None);
    }
    let parsed = if rest.starts_with('/') {
        try_parse_leading_div_unit(rest)?
    } else {
        try_parse_compound_unit(rest)?
    };
    let Some((num, den, unit)) = parsed else {
        return Ok(None);
    };

    let scaled = if num == den {
        val
    } else {
        val.checked_mul(&num)?.checked_div(&den)?
    };

    if unit.dim.is_zero() {
        Ok(Some(Token::Number(scaled)))
    } else {
        Ok(Some(Token::Quantity(scaled, unit)))
    }
}

fn has_unit_op(s: &str) -> bool {
    s.bytes()
        .any(|b| matches!(b, b'*' | b'/' | b'^' | b'(' | b')'))
}

/// Parse a compound unit expression: `expr := factor (('*' | '/') factor)*`.
/// Returns `Ok(None)` if the string is not a valid unit expression (e.g. contains unknown identifiers),
/// or `Err` if a valid unit expression violates unit rules (e.g. affine temp or exponent overflow).
fn try_parse_compound_unit(src: &str) -> Result<Option<(Number, Number, UnitExpr)>, CalcError> {
    let mut parser = UnitParser::new(src);
    let Some(res) = parser.parse_expr()? else {
        return Ok(None);
    };
    if !parser.is_eof() {
        return Ok(None);
    }
    Ok(Some(res))
}

/// Parse a leading-division unit suffix like `/s`, `/min`, `/hr*m`, `/(m*s)`.
fn try_parse_leading_div_unit(src: &str) -> Result<Option<(Number, Number, UnitExpr)>, CalcError> {
    let mut parser = UnitParser::new(src);
    if !parser.eat('/') {
        return Ok(None);
    }
    let Some((r_num, r_den, r_unit)) = parser.parse_factor()? else {
        return Ok(None);
    };
    if r_unit.is_affine_temp() {
        return Err(CalcError::InvalidOperation(format!(
            "cannot divide affine temperature `{r_unit}`; convert to K or strip units"
        )));
    }
    let inv_unit = r_unit.powi(-1)?;
    let Some(res) = parser.parse_expr_tail(r_den, r_num, inv_unit)? else {
        return Ok(None);
    };
    if !parser.is_eof() {
        return Ok(None);
    }
    Ok(Some(res))
}

struct UnitParser<'a> {
    src: &'a str,
    pos: usize,
}

impl<'a> UnitParser<'a> {
    fn new(src: &'a str) -> Self {
        Self { src, pos: 0 }
    }

    fn rest(&self) -> &'a str {
        &self.src[self.pos..]
    }

    fn is_eof(&self) -> bool {
        self.pos >= self.src.len()
    }

    fn peek(&self) -> Option<char> {
        self.rest().chars().next()
    }

    fn eat(&mut self, expected: char) -> bool {
        if self.peek() == Some(expected) {
            self.pos += expected.len_utf8();
            true
        } else {
            false
        }
    }

    fn parse_expr(&mut self) -> Result<Option<(Number, Number, UnitExpr)>, CalcError> {
        let Some((num, den, unit)) = self.parse_factor()? else {
            return Ok(None);
        };
        self.parse_expr_tail(num, den, unit)
    }

    fn parse_expr_tail(
        &mut self,
        mut num: Number,
        mut den: Number,
        mut unit: UnitExpr,
    ) -> Result<Option<(Number, Number, UnitExpr)>, CalcError> {
        while let Some(op) = self.peek() {
            let is_div = match op {
                '*' => false,
                '/' => true,
                _ => break,
            };
            self.pos += 1;
            let Some((r_num, r_den, r_unit)) = self.parse_factor()? else {
                return Ok(None);
            };
            let op_name = if is_div { "divide" } else { "multiply" };
            if unit.is_affine_temp() {
                return Err(CalcError::InvalidOperation(format!(
                    "cannot {op_name} affine temperature `{unit}`; convert to K or strip units"
                )));
            }
            if r_unit.is_affine_temp() {
                return Err(CalcError::InvalidOperation(format!(
                    "cannot {op_name} affine temperature `{r_unit}`; convert to K or strip units"
                )));
            }
            let (c_num, c_den, combined) = unit.combine(&r_unit, is_div)?;
            if is_div {
                num = num.checked_mul(&r_den)?.checked_mul(&c_num)?;
                den = den.checked_mul(&r_num)?.checked_mul(&c_den)?;
            } else {
                num = num.checked_mul(&r_num)?.checked_mul(&c_num)?;
                den = den.checked_mul(&r_den)?.checked_mul(&c_den)?;
            }
            unit = combined;
        }
        Ok(Some((num, den, unit)))
    }

    fn parse_factor(&mut self) -> Result<Option<(Number, Number, UnitExpr)>, CalcError> {
        let Some((mut num, mut den, mut unit)) = self.parse_atom()? else {
            return Ok(None);
        };
        if self.eat('^') {
            let Some(exp) = self.scan_signed_i8()? else {
                return Ok(None);
            };
            if unit.is_affine_temp() {
                return Err(CalcError::InvalidOperation(format!(
                    "cannot exponentiate affine temperature `{unit}`; convert to K or strip units"
                )));
            }
            unit = unit.powi(exp)?;
            if num != den {
                let ratio = num.checked_div(&den)?;
                num = ratio.powi(i64::from(exp))?;
                den = Number::one();
            }
        }
        Ok(Some((num, den, unit)))
    }

    fn parse_atom(&mut self) -> Result<Option<(Number, Number, UnitExpr)>, CalcError> {
        if self.eat('(') {
            let Some(inner) = self.parse_expr()? else {
                return Ok(None);
            };
            if !self.eat(')') {
                return Ok(None);
            }
            return Ok(Some(inner));
        }

        let start = self.pos;
        while let Some(ch) = self.peek() {
            if matches!(ch, '*' | '/' | '^' | '(' | ')') || ch.is_whitespace() {
                break;
            }
            self.pos += ch.len_utf8();
        }
        if self.pos == start {
            return Ok(None);
        }
        let name = &self.src[start..self.pos];
        let Some(unit) = registry::lookup(name) else {
            return Ok(None);
        };
        Ok(Some((Number::one(), Number::one(), unit)))
    }

    fn scan_signed_i8(&mut self) -> Result<Option<i8>, CalcError> {
        let start = self.pos;
        if self.peek() == Some('-') || self.peek() == Some('+') {
            self.pos += 1;
        }
        let digit_start = self.pos;
        while let Some(ch) = self.peek() {
            if ch.is_ascii_digit() {
                self.pos += 1;
            } else {
                break;
            }
        }
        if self.pos == digit_start {
            return Ok(None);
        }
        let raw = &self.src[start..self.pos];
        let exp = raw.parse::<i8>().map_err(|_| CalcError::Overflow)?;
        Ok(Some(exp))
    }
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
