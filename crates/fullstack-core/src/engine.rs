use std::fmt;

use rust_decimal::Decimal;
use rust_decimal::prelude::*;

use crate::error::CalcError;
use crate::format::{FormatOptions, NumberFormat, format_decimal, format_decimal_with};
use crate::lexer::{self, Command, Token};
use crate::units::{Dimension, UnitExpr, decimal_powi, registry};

const MAX_UNDO_HISTORY: usize = 500;

/// One of the three stack value types in `fullstack`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Value {
    Scalar(Decimal),
    Quantity(Decimal, UnitExpr),
    Unit(UnitExpr),
}

impl Value {
    pub fn format_parts(&self) -> (String, Option<String>) {
        self.format_parts_with(FormatOptions::raw())
    }

    pub fn format_parts_with(&self, opts: FormatOptions) -> (String, Option<String>) {
        match self {
            Self::Scalar(n) => (format_decimal_with(*n, opts), None),
            Self::Quantity(n, u) => (format_decimal_with(*n, opts), Some(u.to_string())),
            Self::Unit(u) => (String::new(), Some(u.to_string())),
        }
    }
}

impl fmt::Display for Value {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Scalar(n) => write!(f, "{}", format_decimal(*n)),
            Self::Quantity(n, u) => write!(f, "{} {}", format_decimal(*n), u),
            Self::Unit(u) => write!(f, "{}", u),
        }
    }
}

/// Deterministic RPN calculator state machine with atomic line evaluation and undo/redo history.
#[derive(Debug, Clone, Default)]
pub struct Calculator {
    stack: Vec<Value>,
    undo_stack: Vec<Vec<Value>>,
    redo_stack: Vec<Vec<Value>>,
    format_options: FormatOptions,
}

impl Calculator {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn stack(&self) -> &[Value] {
        &self.stack
    }

    pub fn top(&self) -> Option<&Value> {
        self.stack.last()
    }

    pub fn format_options(&self) -> FormatOptions {
        self.format_options
    }

    pub fn format_value(&self, value: &Value) -> (String, Option<String>) {
        value.format_parts_with(self.format_options)
    }

    pub fn status_pills(&self) -> Vec<String> {
        self.format_options.status_pills()
    }

    pub fn can_undo(&self) -> bool {
        !self.undo_stack.is_empty()
    }

    pub fn can_redo(&self) -> bool {
        !self.redo_stack.is_empty()
    }

    pub fn undo(&mut self) -> Result<(), CalcError> {
        let prev = self.undo_stack.pop().ok_or(CalcError::NothingToUndo)?;
        let current = std::mem::replace(&mut self.stack, prev);
        self.redo_stack.push(current);
        Ok(())
    }

    pub fn redo(&mut self) -> Result<(), CalcError> {
        let next = self.redo_stack.pop().ok_or(CalcError::NothingToRedo)?;
        let current = std::mem::replace(&mut self.stack, next);
        self.undo_stack.push(current);
        Ok(())
    }

    pub fn clear(&mut self) {
        if self.stack.is_empty() {
            return;
        }
        self.push_undo(self.stack.clone());
        self.stack.clear();
        self.redo_stack.clear();
    }

    /// Evaluate a full command line atomically.
    ///
    /// - An empty/whitespace-only line duplicates top-of-stack (no-op if the stack is empty).
    /// - On any error, the stack is left untouched.
    pub fn eval_line(&mut self, line: &str) -> Result<(), CalcError> {
        let trimmed = line.trim();
        if trimmed.is_empty() {
            if let Some(top) = self.stack.last().cloned() {
                self.push_undo(self.stack.clone());
                self.stack.push(top);
                self.redo_stack.clear();
            }
            return Ok(());
        }

        let tokens = lexer::tokenize(trimmed)?;

        // Handle standalone undo/redo without polluting undo history.
        if tokens.len() == 1 {
            match &tokens[0] {
                Token::Command(Command::Undo) => return self.undo(),
                Token::Command(Command::Redo) => return self.redo(),
                _ => {}
            }
        }

        let mut working = self.stack.clone();
        let mut working_opts = self.format_options;
        for tok in tokens {
            apply_token(&mut working, &mut working_opts, tok)?;
        }

        let stack_changed = working != self.stack;
        self.format_options = working_opts;
        if stack_changed {
            let prev = std::mem::replace(&mut self.stack, working);
            self.push_undo(prev);
            self.redo_stack.clear();
        }
        Ok(())
    }

    fn push_undo(&mut self, snapshot: Vec<Value>) {
        if self.undo_stack.len() >= MAX_UNDO_HISTORY {
            self.undo_stack.remove(0);
        }
        self.undo_stack.push(snapshot);
    }
}

fn apply_token(
    stack: &mut Vec<Value>,
    opts: &mut FormatOptions,
    token: Token,
) -> Result<(), CalcError> {
    match token {
        Token::Number(n) => {
            stack.push(Value::Scalar(n));
            Ok(())
        }
        Token::Quantity(n, u) => {
            stack.push(Value::Quantity(n, u));
            Ok(())
        }
        Token::Unit(u) => {
            stack.push(Value::Unit(u));
            Ok(())
        }
        Token::Command(cmd) => apply_command(stack, opts, cmd),
    }
}

fn pop1(stack: &mut Vec<Value>, op: &str) -> Result<Value, CalcError> {
    stack.pop().ok_or_else(|| CalcError::StackUnderflow {
        op: op.to_string(),
        needed: 1,
        available: 0,
    })
}

fn pop2(stack: &mut Vec<Value>, op: &str) -> Result<(Value, Value), CalcError> {
    if stack.len() < 2 {
        return Err(CalcError::StackUnderflow {
            op: op.to_string(),
            needed: 2,
            available: stack.len(),
        });
    }
    let rhs = stack.pop().expect("len >= 2");
    let lhs = stack.pop().expect("len >= 2");
    Ok((lhs, rhs))
}

fn apply_command(
    stack: &mut Vec<Value>,
    opts: &mut FormatOptions,
    cmd: Command,
) -> Result<(), CalcError> {
    match cmd {
        Command::Add => {
            let (lhs, rhs) = pop2(stack, "+")?;
            stack.push(eval_add_sub(lhs, rhs, false)?);
        }
        Command::Sub => {
            let (lhs, rhs) = pop2(stack, "-")?;
            stack.push(eval_add_sub(lhs, rhs, true)?);
        }
        Command::Mul => {
            let (lhs, rhs) = pop2(stack, "*")?;
            stack.push(eval_mul_div(lhs, rhs, false)?);
        }
        Command::Div => {
            let (lhs, rhs) = pop2(stack, "/")?;
            stack.push(eval_mul_div(lhs, rhs, true)?);
        }
        Command::Pow => {
            let (lhs, rhs) = pop2(stack, "^")?;
            stack.push(eval_pow(lhs, rhs)?);
        }
        Command::Mod => {
            let (lhs, rhs) = pop2(stack, "%")?;
            stack.push(eval_mod(lhs, rhs)?);
        }
        Command::Neg => {
            let v = pop1(stack, "neg")?;
            let out = match v {
                Value::Scalar(n) => Value::Scalar(-n),
                Value::Quantity(n, u) => Value::Quantity(-n, u),
                Value::Unit(_) => {
                    return Err(CalcError::InvalidOperation(
                        "cannot negate a bare unit".into(),
                    ));
                }
            };
            stack.push(out);
        }
        Command::Inv => {
            let v = pop1(stack, "inv")?;
            stack.push(eval_mul_div(Value::Scalar(Decimal::ONE), v, true)?);
        }
        Command::Sqrt => {
            let v = pop1(stack, "sqrt")?;
            stack.push(eval_sqrt(v)?);
        }
        Command::Abs => {
            let v = pop1(stack, "abs")?;
            let out = match v {
                Value::Scalar(n) => Value::Scalar(n.abs()),
                Value::Quantity(n, u) => Value::Quantity(n.abs(), u),
                Value::Unit(_) => {
                    return Err(CalcError::InvalidOperation(
                        "cannot take abs of a bare unit".into(),
                    ));
                }
            };
            stack.push(out);
        }
        Command::Sin => apply_trig(stack, "sin", f64::sin)?,
        Command::Cos => apply_trig(stack, "cos", f64::cos)?,
        Command::Tan => apply_trig(stack, "tan", f64::tan)?,
        Command::Asin => apply_scalar_f64(stack, "asin", |x| {
            if !(-1.0..=1.0).contains(&x) {
                Err(CalcError::MathDomainError("asin domain is [-1, 1]".into()))
            } else {
                Ok(x.asin())
            }
        })?,
        Command::Acos => apply_scalar_f64(stack, "acos", |x| {
            if !(-1.0..=1.0).contains(&x) {
                Err(CalcError::MathDomainError("acos domain is [-1, 1]".into()))
            } else {
                Ok(x.acos())
            }
        })?,
        Command::Atan => apply_scalar_f64(stack, "atan", |x| Ok(x.atan()))?,
        Command::Ln => apply_scalar_f64(stack, "ln", |x| {
            if x <= 0.0 {
                Err(CalcError::MathDomainError("ln requires x > 0".into()))
            } else {
                Ok(x.ln())
            }
        })?,
        Command::Log10 => apply_scalar_f64(stack, "log10", |x| {
            if x <= 0.0 {
                Err(CalcError::MathDomainError("log10 requires x > 0".into()))
            } else {
                Ok(x.log10())
            }
        })?,
        Command::Log2 => apply_scalar_f64(stack, "log2", |x| {
            if x <= 0.0 {
                Err(CalcError::MathDomainError("log2 requires x > 0".into()))
            } else {
                Ok(x.log2())
            }
        })?,
        Command::Exp => apply_scalar_f64(stack, "exp", |x| Ok(x.exp()))?,
        Command::Floor => apply_rounding(stack, "floor", Decimal::floor)?,
        Command::Ceil => apply_rounding(stack, "ceil", Decimal::ceil)?,
        Command::Round => apply_rounding(stack, "round", Decimal::round)?,

        // --- Stack operations ---
        Command::Dup => {
            let v = stack
                .last()
                .cloned()
                .ok_or_else(|| CalcError::StackUnderflow {
                    op: "dup".into(),
                    needed: 1,
                    available: 0,
                })?;
            stack.push(v);
        }
        Command::Drop => {
            pop1(stack, "drop")?;
        }
        Command::Swap => {
            let (a, b) = pop2(stack, "swap")?;
            stack.push(b);
            stack.push(a);
        }
        Command::Over => {
            if stack.len() < 2 {
                return Err(CalcError::StackUnderflow {
                    op: "over".into(),
                    needed: 2,
                    available: stack.len(),
                });
            }
            let second = stack[stack.len() - 2].clone();
            stack.push(second);
        }
        Command::Rot => {
            if stack.len() < 3 {
                return Err(CalcError::StackUnderflow {
                    op: "rot".into(),
                    needed: 3,
                    available: stack.len(),
                });
            }
            let len = stack.len();
            let third = stack.remove(len - 3);
            stack.push(third);
        }
        Command::Depth => {
            stack.push(Value::Scalar(Decimal::from(stack.len())));
        }
        Command::Pick => {
            let idx_val = pop1(stack, "pick")?;
            let level = match idx_val {
                Value::Scalar(n) if n.fract().is_zero() && n >= Decimal::ONE => {
                    n.to_usize().ok_or(CalcError::Overflow)?
                }
                _ => {
                    return Err(CalcError::InvalidOperation(
                        "`pick` requires a positive integer stack level (1 = top)".into(),
                    ));
                }
            };
            if level > stack.len() {
                return Err(CalcError::StackUnderflow {
                    op: "pick".into(),
                    needed: level,
                    available: stack.len(),
                });
            }
            let picked = stack[stack.len() - level].clone();
            stack.push(picked);
        }
        Command::Sum => {
            if stack.is_empty() {
                return Err(CalcError::StackUnderflow {
                    op: "sum".into(),
                    needed: 1,
                    available: 0,
                });
            }
            let mut items = stack.drain(..);
            let mut acc = items.next().expect("non-empty");
            for item in items {
                acc = eval_add_sub(acc, item, false)?;
            }
            stack.push(acc);
        }
        Command::Mean => {
            if stack.is_empty() {
                return Err(CalcError::StackUnderflow {
                    op: "mean".into(),
                    needed: 1,
                    available: 0,
                });
            }
            let count = Decimal::from(stack.len());
            let mut items = stack.drain(..);
            let mut acc = items.next().expect("non-empty");
            for item in items {
                acc = eval_add_sub(acc, item, false)?;
            }
            let avg = eval_mul_div(acc, Value::Scalar(count), true)?;
            stack.push(avg);
        }
        Command::Clear => {
            stack.clear();
        }
        Command::Undo | Command::Redo => {
            return Err(CalcError::InvalidOperation(
                "`undo`/`redo` must be invoked as a standalone command".into(),
            ));
        }

        // --- Formatting ---
        Command::Norm => {
            opts.number_format = NumberFormat::Normal;
        }
        Command::Fix => {
            let v = pop1(stack, "fix")?;
            let dp = match v {
                Value::Scalar(n) if n.fract().is_zero() && !n.is_sign_negative() => {
                    let u = n.to_u32().ok_or(CalcError::Overflow)?;
                    if u > 15 {
                        return Err(CalcError::InvalidOperation(
                            "`fix` precision must be between 0 and 15".into(),
                        ));
                    }
                    u
                }
                _ => {
                    return Err(CalcError::InvalidOperation(
                        "`fix` requires an integer precision (0..=15)".into(),
                    ));
                }
            };
            opts.number_format = NumberFormat::Fixed(dp);
        }
        Command::Sci => {
            opts.number_format = NumberFormat::Scientific;
        }
        Command::Eng => {
            opts.number_format = NumberFormat::Engineering;
        }
        Command::Sep => {
            opts.thousands_sep = !opts.thousands_sep;
        }

        // --- Unit operations ---
        Command::To => {
            let (lhs, rhs) = pop2(stack, "to")?;
            let target = match rhs {
                Value::Unit(u) => u,
                _ => {
                    return Err(CalcError::InvalidOperation(
                        "`to` expects a Unit on top of the stack".into(),
                    ));
                }
            };
            let out = match lhs {
                Value::Quantity(val, src) => {
                    let converted = src.convert_value(val, &target)?;
                    Value::Quantity(converted, target)
                }
                Value::Scalar(_) => {
                    return Err(CalcError::InvalidOperation(
                        "cannot convert a dimensionless scalar; attach a unit with `*` first"
                            .into(),
                    ));
                }
                Value::Unit(_) => {
                    return Err(CalcError::InvalidOperation(
                        "cannot convert a bare unit without a numeric value".into(),
                    ));
                }
            };
            stack.push(out);
        }
        Command::Scalar => {
            let v = pop1(stack, "scalar")?;
            let out = match v {
                Value::Scalar(n) | Value::Quantity(n, _) => Value::Scalar(n),
                Value::Unit(_) => {
                    return Err(CalcError::InvalidOperation(
                        "cannot strip unit from a bare Unit with no numeric value".into(),
                    ));
                }
            };
            stack.push(out);
        }
        Command::Simplify => {
            let v = pop1(stack, "simplify")?;
            let out = match v {
                Value::Scalar(n) => Value::Scalar(n),
                Value::Quantity(n, u) => {
                    if u.temp_scale.is_some() {
                        Value::Quantity(n, u)
                    } else {
                        let (new_val, new_unit) = u.simplify_quantity(n)?;
                        Value::Quantity(new_val, new_unit)
                    }
                }
                Value::Unit(u) => {
                    let (_, new_unit) = u.simplify_quantity(Decimal::ONE)?;
                    Value::Unit(new_unit)
                }
            };
            stack.push(out);
        }
        Command::Si => {
            let v = pop1(stack, "si")?;
            let out = match v {
                Value::Scalar(n) => Value::Scalar(n),
                Value::Quantity(n, u) => {
                    let si_unit = UnitExpr::from_si_base(u.dim);
                    let converted = u.convert_value(n, &si_unit)?;
                    Value::Quantity(converted, si_unit)
                }
                Value::Unit(u) => Value::Unit(UnitExpr::from_si_base(u.dim)),
            };
            stack.push(out);
        }

        // --- Constants ---
        Command::Pi => {
            stack.push(Value::Scalar(
                "3.1415926535897932384626433833".parse().unwrap(),
            ));
        }
        Command::EulerE => {
            stack.push(Value::Scalar(
                "2.7182818284590452353602874714".parse().unwrap(),
            ));
        }
        Command::SpeedOfLight => {
            let m = registry::lookup("m").unwrap();
            let s = registry::lookup("s").unwrap();
            let (_, _, m_per_s) = m.combine(&s, true)?;
            stack.push(Value::Quantity(Decimal::from(299_792_458i64), m_per_s));
        }
        Command::StdGravity => {
            let m = registry::lookup("m").unwrap();
            let s2 = registry::lookup("s").unwrap().powi(2)?;
            let (_, _, m_per_s2) = m.combine(&s2, true)?;
            stack.push(Value::Quantity(Decimal::new(980665, 5), m_per_s2));
        }
        Command::Avogadro => {
            let mol_inv = registry::lookup("mol").unwrap().powi(-1)?;
            stack.push(Value::Quantity(
                Decimal::from_scientific("6.02214076e23").unwrap(),
                mol_inv,
            ));
        }
        Command::Boltzmann => {
            let j = registry::lookup("J").unwrap();
            let k = registry::lookup("K").unwrap();
            let (_, _, j_per_k) = j.combine(&k, true)?;
            stack.push(Value::Quantity(
                Decimal::from_scientific("1.380649e-23").unwrap(),
                j_per_k,
            ));
        }
    }
    Ok(())
}

fn eval_add_sub(lhs: Value, rhs: Value, is_sub: bool) -> Result<Value, CalcError> {
    let op = if is_sub { "subtract" } else { "add" };
    match (lhs, rhs) {
        (Value::Scalar(a), Value::Scalar(b)) => {
            let res = if is_sub {
                a.checked_sub(b)
            } else {
                a.checked_add(b)
            }
            .ok_or(CalcError::Overflow)?;
            Ok(Value::Scalar(res))
        }
        (Value::Quantity(a, ua), Value::Quantity(b, ub)) => {
            if ua.dim != ub.dim {
                return Err(CalcError::DimensionMismatch {
                    op,
                    lhs: ua.dim,
                    rhs: ub.dim,
                });
            }
            if ua.temp_scale.is_some() || ub.temp_scale.is_some() {
                // Allow subtracting two temperatures into a linear delta in ua's scale,
                // but disallow adding two affine Celsius/Fahrenheit temperatures directly.
                if !is_sub
                    && (ua.temp_scale != ub.temp_scale
                        || ua.temp_scale != Some(crate::units::TempScale::Kelvin))
                {
                    return Err(CalcError::InvalidOperation(
                        "cannot add two absolute temperatures; convert to K or strip units".into(),
                    ));
                }
            }
            let b_in_a = ub.convert_value(b, &ua)?;
            let res = if is_sub {
                a.checked_sub(b_in_a)
            } else {
                a.checked_add(b_in_a)
            }
            .ok_or(CalcError::Overflow)?;
            Ok(Value::Quantity(res, ua))
        }
        (Value::Quantity(_, u), Value::Scalar(_)) => Err(CalcError::DimensionMismatch {
            op,
            lhs: u.dim,
            rhs: Dimension::ZERO,
        }),
        (Value::Scalar(_), Value::Quantity(_, u)) => Err(CalcError::DimensionMismatch {
            op,
            lhs: Dimension::ZERO,
            rhs: u.dim,
        }),
        (Value::Unit(_), _) | (_, Value::Unit(_)) => Err(CalcError::InvalidOperation(format!(
            "cannot {op} a bare Unit"
        ))),
    }
}

fn eval_mul_div(lhs: Value, rhs: Value, is_div: bool) -> Result<Value, CalcError> {
    match (lhs, rhs) {
        (Value::Scalar(a), Value::Scalar(b)) => {
            if is_div && b.is_zero() {
                return Err(CalcError::DivisionByZero);
            }
            let res = if is_div {
                a.checked_div(b)
            } else {
                a.checked_mul(b)
            }
            .ok_or(CalcError::Overflow)?;
            Ok(Value::Scalar(res))
        }
        // Scalar * Unit / Scalar / Unit -> attaches unit to scalar!
        (Value::Scalar(a), Value::Unit(u)) => {
            let unit = if is_div { u.powi(-1)? } else { u };
            Ok(Value::Quantity(a, unit))
        }
        (Value::Unit(u), Value::Scalar(b)) => {
            if is_div {
                if b.is_zero() {
                    return Err(CalcError::DivisionByZero);
                }
                let val = Decimal::ONE.checked_div(b).ok_or(CalcError::Overflow)?;
                Ok(Value::Quantity(val, u))
            } else {
                Ok(Value::Quantity(b, u))
            }
        }
        // Unit * Unit / Unit / Unit -> compound Unit!
        (Value::Unit(ua), Value::Unit(ub)) => {
            let (num, den, unit) = ua.combine(&ub, is_div)?;
            if unit.dim.is_zero() {
                let factor = scale_ratio(Decimal::ONE, num, den)?;
                Ok(Value::Scalar(factor))
            } else {
                Ok(Value::Unit(unit))
            }
        }
        // Quantity * Scalar / Quantity / Scalar
        (Value::Quantity(a, u), Value::Scalar(b)) => {
            if is_div && b.is_zero() {
                return Err(CalcError::DivisionByZero);
            }
            let res = if is_div {
                a.checked_div(b)
            } else {
                a.checked_mul(b)
            }
            .ok_or(CalcError::Overflow)?;
            Ok(Value::Quantity(res, u))
        }
        // Scalar * Quantity / Scalar / Quantity
        (Value::Scalar(a), Value::Quantity(b, u)) => {
            if is_div {
                if b.is_zero() {
                    return Err(CalcError::DivisionByZero);
                }
                let res = a.checked_div(b).ok_or(CalcError::Overflow)?;
                Ok(Value::Quantity(res, u.powi(-1)?))
            } else {
                let res = a.checked_mul(b).ok_or(CalcError::Overflow)?;
                Ok(Value::Quantity(res, u))
            }
        }
        // Quantity * Unit / Quantity / Unit
        (Value::Quantity(a, ua), Value::Unit(ub)) => {
            let (num, den, unit) = ua.combine(&ub, is_div)?;
            let res = scale_ratio(a, num, den)?;
            if unit.dim.is_zero() {
                Ok(Value::Scalar(res))
            } else {
                Ok(Value::Quantity(res, unit))
            }
        }
        (Value::Unit(ua), Value::Quantity(b, ub)) => {
            if is_div && b.is_zero() {
                return Err(CalcError::DivisionByZero);
            }
            let (num, den, unit) = ua.combine(&ub, is_div)?;
            let res = if is_div {
                let total_den = b.checked_mul(den).ok_or(CalcError::Overflow)?;
                num.checked_div(total_den).ok_or(CalcError::Overflow)?
            } else {
                scale_ratio(b, num, den)?
            };
            if unit.dim.is_zero() {
                Ok(Value::Scalar(res))
            } else {
                Ok(Value::Quantity(res, unit))
            }
        }
        // Quantity * Quantity / Quantity / Quantity
        (Value::Quantity(a, ua), Value::Quantity(b, ub)) => {
            if is_div && b.is_zero() {
                return Err(CalcError::DivisionByZero);
            }
            let (num, den, unit) = ua.combine(&ub, is_div)?;
            let res = if is_div {
                let total_num = a.checked_mul(num).ok_or(CalcError::Overflow)?;
                let total_den = b.checked_mul(den).ok_or(CalcError::Overflow)?;
                total_num
                    .checked_div(total_den)
                    .ok_or(CalcError::Overflow)?
            } else {
                let raw = a.checked_mul(b).ok_or(CalcError::Overflow)?;
                scale_ratio(raw, num, den)?
            };
            if unit.dim.is_zero() {
                Ok(Value::Scalar(res))
            } else {
                Ok(Value::Quantity(res, unit))
            }
        }
    }
}

fn scale_ratio(val: Decimal, num: Decimal, den: Decimal) -> Result<Decimal, CalcError> {
    if den.is_zero() {
        return Err(CalcError::DivisionByZero);
    }
    if let Some(prod) = val.checked_mul(num) {
        prod.checked_div(den).ok_or(CalcError::Overflow)
    } else {
        let ratio = num.checked_div(den).ok_or(CalcError::Overflow)?;
        val.checked_mul(ratio).ok_or(CalcError::Overflow)
    }
}

fn eval_pow(lhs: Value, rhs: Value) -> Result<Value, CalcError> {
    let exp_dec = match rhs {
        Value::Scalar(n) => n,
        _ => {
            return Err(CalcError::InvalidOperation(
                "exponent must be a dimensionless scalar".into(),
            ));
        }
    };

    match lhs {
        Value::Scalar(base) => {
            if exp_dec.fract().is_zero() {
                if let Some(ei) = exp_dec.to_i8() {
                    return Ok(Value::Scalar(decimal_powi(base, ei)?));
                }
            }
            let b = base.to_f64().ok_or(CalcError::Overflow)?;
            let e = exp_dec.to_f64().ok_or(CalcError::Overflow)?;
            let res = b.powf(e);
            if !res.is_finite() {
                return Err(CalcError::MathDomainError("invalid power result".into()));
            }
            let dec = Decimal::from_f64(res).ok_or(CalcError::Overflow)?;
            Ok(Value::Scalar(dec))
        }
        Value::Unit(u) => {
            let ei = require_int_exp(exp_dec)?;
            let unit = u.powi(ei)?;
            if unit.dim.is_zero() {
                Ok(Value::Scalar(Decimal::ONE))
            } else {
                Ok(Value::Unit(unit))
            }
        }
        Value::Quantity(val, u) => {
            let ei = require_int_exp(exp_dec)?;
            let new_val = decimal_powi(val, ei)?;
            let unit = u.powi(ei)?;
            if unit.dim.is_zero() {
                Ok(Value::Scalar(new_val))
            } else {
                Ok(Value::Quantity(new_val, unit))
            }
        }
    }
}

fn require_int_exp(exp: Decimal) -> Result<i8, CalcError> {
    if !exp.fract().is_zero() {
        return Err(CalcError::InvalidOperation(
            "unit exponents must be integers".into(),
        ));
    }
    exp.to_i8().ok_or(CalcError::Overflow)
}

fn eval_mod(lhs: Value, rhs: Value) -> Result<Value, CalcError> {
    match (lhs, rhs) {
        (Value::Scalar(a), Value::Scalar(b)) => {
            if b.is_zero() {
                return Err(CalcError::DivisionByZero);
            }
            let res = a.checked_rem(b).ok_or(CalcError::Overflow)?;
            Ok(Value::Scalar(res))
        }
        (Value::Quantity(a, ua), Value::Quantity(b, ub)) => {
            if ua.dim != ub.dim {
                return Err(CalcError::DimensionMismatch {
                    op: "modulo",
                    lhs: ua.dim,
                    rhs: ub.dim,
                });
            }
            let b_in_a = ub.convert_value(b, &ua)?;
            if b_in_a.is_zero() {
                return Err(CalcError::DivisionByZero);
            }
            let res = a.checked_rem(b_in_a).ok_or(CalcError::Overflow)?;
            Ok(Value::Quantity(res, ua))
        }
        _ => Err(CalcError::InvalidOperation(
            "modulo requires two scalars or two compatible quantities".into(),
        )),
    }
}

fn eval_sqrt(v: Value) -> Result<Value, CalcError> {
    match v {
        Value::Scalar(n) => {
            if n.is_sign_negative() {
                return Err(CalcError::MathDomainError("sqrt of negative number".into()));
            }
            let f = n.to_f64().ok_or(CalcError::Overflow)?;
            let r = Decimal::from_f64(f.sqrt()).ok_or(CalcError::Overflow)?;
            Ok(Value::Scalar(r))
        }
        Value::Quantity(n, u) => {
            if n.is_sign_negative() {
                return Err(CalcError::MathDomainError("sqrt of negative number".into()));
            }
            let (scale_adj, new_u) = u.sqrt()?;
            let f = n.to_f64().ok_or(CalcError::Overflow)?;
            let r = Decimal::from_f64(f.sqrt())
                .ok_or(CalcError::Overflow)?
                .checked_mul(scale_adj)
                .ok_or(CalcError::Overflow)?;
            Ok(Value::Quantity(r, new_u))
        }
        Value::Unit(u) => {
            let (_, new_u) = u.sqrt()?;
            Ok(Value::Unit(new_u))
        }
    }
}

fn apply_trig(stack: &mut Vec<Value>, op: &str, f: fn(f64) -> f64) -> Result<(), CalcError> {
    let v = pop1(stack, op)?;
    let rad = match v {
        Value::Scalar(n) => n.to_f64().ok_or(CalcError::Overflow)?,
        Value::Quantity(n, u) if u.dim == Dimension::ANGLE => {
            let rad_unit = UnitExpr::from_si_base(Dimension::ANGLE);
            let converted = u.convert_value(n, &rad_unit)?;
            converted.to_f64().ok_or(CalcError::Overflow)?
        }
        _ => {
            return Err(CalcError::InvalidOperation(format!(
                "`{op}` requires a scalar (radians) or angle quantity"
            )));
        }
    };
    let res = f(rad);
    if !res.is_finite() {
        return Err(CalcError::MathDomainError(format!(
            "{op} result not finite"
        )));
    }
    // Snap tiny trig noise (e.g. sin(pi) = 1.22e-16) to clean 0.
    let snapped = if res.abs() < 1e-14 { 0.0 } else { res };
    let dec = Decimal::from_f64(snapped).ok_or(CalcError::Overflow)?;
    stack.push(Value::Scalar(dec));
    Ok(())
}

fn apply_scalar_f64(
    stack: &mut Vec<Value>,
    op: &str,
    f: impl FnOnce(f64) -> Result<f64, CalcError>,
) -> Result<(), CalcError> {
    let v = pop1(stack, op)?;
    let n = match v {
        Value::Scalar(n) => n,
        _ => {
            return Err(CalcError::InvalidOperation(format!(
                "`{op}` requires a dimensionless scalar"
            )));
        }
    };
    let x = n.to_f64().ok_or(CalcError::Overflow)?;
    let res = f(x)?;
    if !res.is_finite() {
        return Err(CalcError::MathDomainError(format!(
            "{op} result not finite"
        )));
    }
    let dec = Decimal::from_f64(res).ok_or(CalcError::Overflow)?;
    stack.push(Value::Scalar(dec));
    Ok(())
}

fn apply_rounding(
    stack: &mut Vec<Value>,
    op: &str,
    f: fn(&Decimal) -> Decimal,
) -> Result<(), CalcError> {
    let v = pop1(stack, op)?;
    let out = match v {
        Value::Scalar(n) => Value::Scalar(f(&n)),
        Value::Quantity(n, u) => Value::Quantity(f(&n), u),
        Value::Unit(_) => {
            return Err(CalcError::InvalidOperation(format!(
                "cannot `{op}` a bare Unit"
            )));
        }
    };
    stack.push(out);
    Ok(())
}
