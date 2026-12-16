use std::f64::consts::PI;

use rust_decimal::prelude::*;
use rust_decimal::{Decimal, MathematicalOps};

use super::{AngleMode, EvalCtx, Value};
use crate::error::CalcError;
use crate::format::{NumberBase, NumberFormat};
use crate::lexer::{self, Command, Token};
use crate::units::{Dimension, UnitExpr, decimal_powi, registry};

const MAX_CALL_DEPTH: usize = 32;
const MAX_EVAL_STEPS: usize = 10_000;

pub(super) fn apply_token(ctx: &mut EvalCtx<'_>, token: Token) -> Result<(), CalcError> {
    ctx.steps += 1;
    if ctx.steps > MAX_EVAL_STEPS {
        return Err(CalcError::InvalidOperation(
            "macro evaluation step limit exceeded".into(),
        ));
    }
    match token {
        Token::Number(n) => {
            ctx.stack.push(Value::Scalar(n));
            Ok(())
        }
        Token::Quantity(n, u) => {
            ctx.stack.push(Value::Quantity(n, u));
            Ok(())
        }
        Token::Unit(u) => {
            ctx.stack.push(Value::Unit(u));
            Ok(())
        }
        Token::Ident(name) => {
            ctx.stack.push(Value::Ident(name));
            Ok(())
        }
        Token::Block(body) => {
            ctx.stack.push(Value::Block(body));
            Ok(())
        }
        Token::VarRecall(name) => {
            if let Some(val) = ctx.vars.get(&name).cloned() {
                match val {
                    Value::Block(body) => eval_block(ctx, &body),
                    other => {
                        ctx.stack.push(other);
                        Ok(())
                    }
                }
            } else if let Some(body) = ctx.config_macros.get(&name).cloned() {
                eval_block(ctx, &body)
            } else {
                Err(CalcError::UnknownToken(name))
            }
        }
        Token::Command(cmd) => apply_command(ctx, cmd),
    }
}

fn eval_block(ctx: &mut EvalCtx<'_>, body: &str) -> Result<(), CalcError> {
    if ctx.call_depth >= MAX_CALL_DEPTH {
        return Err(CalcError::InvalidOperation(
            "macro call depth limit exceeded".into(),
        ));
    }
    let is_top_level = ctx.call_depth == 0;
    let saved_x = if is_top_level {
        ctx.block_computed = false;
        ctx.stack.last().cloned()
    } else {
        None
    };

    let tokens = lexer::tokenize(body)?;
    ctx.call_depth += 1;
    let result = (|| {
        for tok in tokens {
            apply_token(ctx, tok)?;
        }
        Ok(())
    })();
    ctx.call_depth -= 1;
    result?;

    if is_top_level
        && ctx.block_computed
        && let Some(x) = saved_x
    {
        ctx.last_x = Some(x);
    }
    Ok(())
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

fn saves_last_x(cmd: &Command) -> bool {
    matches!(
        cmd,
        Command::Add
            | Command::Sub
            | Command::Mul
            | Command::Div
            | Command::Pow
            | Command::Mod
            | Command::Neg
            | Command::Inv
            | Command::Sqrt
            | Command::Abs
            | Command::Sin
            | Command::Cos
            | Command::Tan
            | Command::Asin
            | Command::Acos
            | Command::Atan
            | Command::Atan2
            | Command::Hypot
            | Command::Fact
            | Command::Gcd
            | Command::Lcm
            | Command::Sinh
            | Command::Cosh
            | Command::Tanh
            | Command::Ln
            | Command::Log10
            | Command::Log2
            | Command::Exp
            | Command::Floor
            | Command::Ceil
            | Command::Round
            | Command::BitAnd
            | Command::BitOr
            | Command::BitXor
            | Command::BitNot
            | Command::Shl
            | Command::Shr
            | Command::U8
            | Command::U16
            | Command::U32
            | Command::U64
            | Command::I8
            | Command::I16
            | Command::I32
            | Command::I64
            | Command::PopCnt
            | Command::Ctz
            | Command::BitLen
            | Command::Bswap16
            | Command::Bswap32
            | Command::Bswap64
            | Command::Mask
            | Command::Pow2
            | Command::Sum
            | Command::Mean
            | Command::Min
            | Command::Max
            | Command::Median
            | Command::Prod
            | Command::Stdev
            | Command::Pstdev
            | Command::Var
            | Command::Pvar
            | Command::To
            | Command::Scalar
            | Command::Simplify
            | Command::Si
    )
}

fn apply_command(ctx: &mut EvalCtx<'_>, cmd: Command) -> Result<(), CalcError> {
    let tracks_last_x = saves_last_x(&cmd);
    let saved_x = if tracks_last_x && ctx.call_depth == 0 {
        ctx.stack.last().cloned()
    } else {
        None
    };
    let stack = &mut ctx.stack;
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
                Value::Unit(_) | Value::Ident(_) | Value::Block(_) => {
                    return Err(CalcError::InvalidOperation(
                        "cannot negate a bare unit, identifier, or block".into(),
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
                Value::Unit(_) | Value::Ident(_) | Value::Block(_) => {
                    return Err(CalcError::InvalidOperation(
                        "cannot take abs of a bare unit, identifier, or block".into(),
                    ));
                }
            };
            stack.push(out);
        }
        Command::Sin => apply_trig(stack, ctx.angle_mode, "sin", f64::sin)?,
        Command::Cos => apply_trig(stack, ctx.angle_mode, "cos", f64::cos)?,
        Command::Tan => apply_trig(stack, ctx.angle_mode, "tan", f64::tan)?,
        Command::Asin => apply_inv_trig(stack, ctx.angle_mode, "asin", |x| {
            if !(-1.0..=1.0).contains(&x) {
                Err(CalcError::MathDomainError("asin domain is [-1, 1]".into()))
            } else {
                Ok(x.asin())
            }
        })?,
        Command::Acos => apply_inv_trig(stack, ctx.angle_mode, "acos", |x| {
            if !(-1.0..=1.0).contains(&x) {
                Err(CalcError::MathDomainError("acos domain is [-1, 1]".into()))
            } else {
                Ok(x.acos())
            }
        })?,
        Command::Atan => apply_inv_trig(stack, ctx.angle_mode, "atan", |x| Ok(x.atan()))?,
        Command::Atan2 => {
            let (y, x) = pop2(stack, "atan2")?;
            stack.push(eval_atan2(y, x, ctx.angle_mode)?);
        }
        Command::Hypot => {
            let (a, b) = pop2(stack, "hypot")?;
            stack.push(eval_hypot(a, b)?);
        }
        Command::Fact => {
            let v = pop1(stack, "!")?;
            stack.push(eval_fact(v)?);
        }
        Command::Gcd => {
            let (a, b) = pop2(stack, "gcd")?;
            stack.push(eval_gcd(a, b)?);
        }
        Command::Lcm => {
            let (a, b) = pop2(stack, "lcm")?;
            stack.push(eval_lcm(a, b)?);
        }
        Command::Sinh => apply_scalar_f64(stack, "sinh", |x| Ok(x.sinh()))?,
        Command::Cosh => apply_scalar_f64(stack, "cosh", |x| Ok(x.cosh()))?,
        Command::Tanh => apply_scalar_f64(stack, "tanh", |x| Ok(x.tanh()))?,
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

        // --- Bitwise operations ---
        Command::BitAnd => apply_bitwise_bin(stack, "and", |a, b| a & b)?,
        Command::BitOr => apply_bitwise_bin(stack, "or", |a, b| a | b)?,
        Command::BitXor => apply_bitwise_bin(stack, "xor", |a, b| a ^ b)?,
        Command::BitNot => {
            let v = pop1(stack, "not")?;
            let a = require_int_i128(v, "not")?;
            let dec = i128_to_decimal(!a)?;
            stack.push(Value::Scalar(dec));
        }
        Command::Shl => apply_bitwise_shift(stack, "shl", false)?,
        Command::Shr => apply_bitwise_shift(stack, "shr", true)?,
        Command::U8 => apply_int_transform(stack, "u8", |a| Ok(i128::from(a as u8)))?,
        Command::U16 => apply_int_transform(stack, "u16", |a| Ok(i128::from(a as u16)))?,
        Command::U32 => apply_int_transform(stack, "u32", |a| Ok(i128::from(a as u32)))?,
        Command::U64 => apply_int_transform(stack, "u64", |a| Ok(i128::from(a as u64)))?,
        Command::I8 => apply_int_transform(stack, "i8", |a| Ok(i128::from(a as i8)))?,
        Command::I16 => apply_int_transform(stack, "i16", |a| Ok(i128::from(a as i16)))?,
        Command::I32 => apply_int_transform(stack, "i32", |a| Ok(i128::from(a as i32)))?,
        Command::I64 => apply_int_transform(stack, "i64", |a| Ok(i128::from(a as i64)))?,
        Command::PopCnt => apply_int_transform(stack, "popcnt", |a| {
            if a < 0 {
                return Err(CalcError::MathDomainError(
                    "`popcnt` requires a non-negative integer (mask with e.g. `u64` first)".into(),
                ));
            }
            Ok(i128::from((a as u128).count_ones()))
        })?,
        Command::Ctz => apply_int_transform(stack, "ctz", |a| {
            if a == 0 {
                return Err(CalcError::MathDomainError(
                    "`ctz` is undefined for 0".into(),
                ));
            }
            Ok(i128::from(a.trailing_zeros()))
        })?,
        Command::BitLen => apply_int_transform(stack, "bitlen", |a| {
            if a < 0 {
                return Err(CalcError::MathDomainError(
                    "`bitlen` requires a non-negative integer (mask with e.g. `u64` first)".into(),
                ));
            }
            Ok(i128::from(128 - (a as u128).leading_zeros()))
        })?,
        Command::Bswap16 => apply_int_transform(stack, "bswap16", |a| {
            Ok(i128::from((a as u16).swap_bytes()))
        })?,
        Command::Bswap32 => apply_int_transform(stack, "bswap32", |a| {
            Ok(i128::from((a as u32).swap_bytes()))
        })?,
        Command::Bswap64 => apply_int_transform(stack, "bswap64", |a| {
            Ok(i128::from((a as u64).swap_bytes()))
        })?,
        Command::Mask => apply_int_transform(stack, "mask", |n| {
            if n < 0 {
                return Err(CalcError::MathDomainError(
                    "`mask` requires a non-negative bit width".into(),
                ));
            }
            if n > 96 {
                return Err(CalcError::Overflow);
            }
            let width = n as u32;
            Ok(((1u128 << width) - 1) as i128)
        })?,
        Command::Pow2 => apply_int_transform(stack, "pow2", |n| {
            if n < 0 {
                return Err(CalcError::MathDomainError(
                    "`pow2` requires a non-negative integer exponent".into(),
                ));
            }
            if n > 95 {
                return Err(CalcError::Overflow);
            }
            Ok((1u128 << (n as u32)) as i128)
        })?,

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
        Command::LastX => {
            let last = ctx.last_x.clone().ok_or_else(|| {
                CalcError::InvalidOperation("no previous X value stored yet".into())
            })?;
            stack.push(last);
        }
        Command::Eval => {
            let v = pop1(stack, "eval")?;
            let body = match v {
                Value::Block(body) => body,
                _ => {
                    return Err(CalcError::InvalidOperation(
                        "`eval` expects a block (e.g. `[2 *]`) on top of the stack".into(),
                    ));
                }
            };
            eval_block(ctx, &body)?;
            return Ok(());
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
            if matches!(acc, Value::Unit(_) | Value::Ident(_) | Value::Block(_)) {
                return Err(CalcError::InvalidOperation(
                    "cannot sum a bare Unit, identifier, or block".into(),
                ));
            }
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
            if matches!(acc, Value::Unit(_) | Value::Ident(_) | Value::Block(_)) {
                return Err(CalcError::InvalidOperation(
                    "cannot compute mean of a bare Unit, identifier, or block".into(),
                ));
            }
            for item in items {
                acc = eval_add_sub(acc, item, false)?;
            }
            let avg = eval_mul_div(acc, Value::Scalar(count), true)?;
            stack.push(avg);
        }
        Command::Min => {
            let (nums, unit) = collect_compatible_values(stack, "smin", 1)?;
            let val = nums.into_iter().min().expect("len >= 1");
            stack.push(wrap_stat_value(val, unit));
        }
        Command::Max => {
            let (nums, unit) = collect_compatible_values(stack, "smax", 1)?;
            let val = nums.into_iter().max().expect("len >= 1");
            stack.push(wrap_stat_value(val, unit));
        }
        Command::Median => {
            let (mut nums, unit) = collect_compatible_values(stack, "median", 1)?;
            nums.sort();
            let mid = nums.len() / 2;
            let med = if nums.len() % 2 == 1 {
                nums[mid]
            } else {
                nums[mid - 1]
                    .checked_add(nums[mid])
                    .ok_or(CalcError::Overflow)?
                    .checked_div(Decimal::TWO)
                    .ok_or(CalcError::Overflow)?
            };
            stack.push(wrap_stat_value(med, unit));
        }
        Command::Prod => {
            if stack.is_empty() {
                return Err(CalcError::StackUnderflow {
                    op: "prod".into(),
                    needed: 1,
                    available: 0,
                });
            }
            let mut items = stack.drain(..);
            let mut acc = items.next().expect("non-empty");
            if matches!(acc, Value::Unit(_) | Value::Ident(_) | Value::Block(_)) {
                return Err(CalcError::InvalidOperation(
                    "cannot compute product of a bare Unit, identifier, or block".into(),
                ));
            }
            for item in items {
                if matches!(item, Value::Unit(_) | Value::Ident(_) | Value::Block(_)) {
                    return Err(CalcError::InvalidOperation(
                        "cannot compute product of a bare Unit, identifier, or block".into(),
                    ));
                }
                acc = eval_mul_div(acc, item, false)?;
            }
            stack.push(acc);
        }
        Command::Stdev => {
            let (nums, unit) = collect_compatible_values(stack, "stdev", 2)?;
            if let Some(ref u) = unit {
                reject_affine_temp(u, "stdev")?;
            }
            let var = compute_variance(&nums, true)?;
            let sd = var.sqrt().ok_or(CalcError::Overflow)?;
            stack.push(wrap_stat_value(sd, unit));
        }
        Command::Pstdev => {
            let (nums, unit) = collect_compatible_values(stack, "pstdev", 1)?;
            if let Some(ref u) = unit {
                reject_affine_temp(u, "pstdev")?;
            }
            let var = compute_variance(&nums, false)?;
            let sd = var.sqrt().ok_or(CalcError::Overflow)?;
            stack.push(wrap_stat_value(sd, unit));
        }
        Command::Var => {
            let (nums, unit) = collect_compatible_values(stack, "var", 2)?;
            if let Some(ref u) = unit {
                reject_affine_temp(u, "var")?;
            }
            let var = compute_variance(&nums, true)?;
            let out = match unit {
                Some(u) => {
                    let u2 = u.powi(2)?;
                    if u2.dim.is_zero() {
                        Value::Scalar(var)
                    } else {
                        Value::Quantity(var, u2)
                    }
                }
                None => Value::Scalar(var),
            };
            stack.push(out);
        }
        Command::Pvar => {
            let (nums, unit) = collect_compatible_values(stack, "pvar", 1)?;
            if let Some(ref u) = unit {
                reject_affine_temp(u, "pvar")?;
            }
            let var = compute_variance(&nums, false)?;
            let out = match unit {
                Some(u) => {
                    let u2 = u.powi(2)?;
                    if u2.dim.is_zero() {
                        Value::Scalar(var)
                    } else {
                        Value::Quantity(var, u2)
                    }
                }
                None => Value::Scalar(var),
            };
            stack.push(out);
        }
        Command::Clear => {
            stack.clear();
        }
        Command::Undo | Command::Redo => {
            return Err(CalcError::InvalidOperation(
                "`undo`/`redo` must be invoked as a standalone command".into(),
            ));
        }

        // --- Formatting & modes ---
        Command::Norm => {
            ctx.opts.number_format = NumberFormat::Normal;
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
            ctx.opts.number_format = NumberFormat::Fixed(dp);
        }
        Command::Sci => {
            ctx.opts.number_format = NumberFormat::Scientific;
        }
        Command::Eng => {
            ctx.opts.number_format = NumberFormat::Engineering;
        }
        Command::Frac => {
            let max_denom = pop_frac_denom(stack, "frac")?;
            ctx.opts.number_format = NumberFormat::Fraction(max_denom);
        }
        Command::Mixed => {
            let max_denom = pop_frac_denom(stack, "mixed")?;
            ctx.opts.number_format = NumberFormat::Mixed(max_denom);
        }
        Command::Sep => {
            ctx.opts.thousands_sep = !ctx.opts.thousands_sep;
        }
        Command::Hex => {
            ctx.opts.number_base = NumberBase::Hex;
        }
        Command::Bin => {
            ctx.opts.number_base = NumberBase::Bin;
        }
        Command::Oct => {
            ctx.opts.number_base = NumberBase::Oct;
        }
        Command::Dec => {
            ctx.opts.number_base = NumberBase::Dec;
        }
        Command::DegMode => {
            ctx.angle_mode = AngleMode::Degrees;
        }
        Command::RadMode => {
            ctx.angle_mode = AngleMode::Radians;
        }
        Command::GradMode => {
            ctx.angle_mode = AngleMode::Gradians;
        }

        // --- Variables ---
        Command::Store => {
            let (val, ident) = pop2(stack, "store")?;
            let name = match ident {
                Value::Ident(name) => name,
                _ => {
                    return Err(CalcError::InvalidOperation(
                        "`store` expects an identifier (e.g. `'x`) on top of the stack".into(),
                    ));
                }
            };
            ctx.vars.insert(name, val);
        }
        Command::Load => {
            let ident = pop1(stack, "load")?;
            let name = match ident {
                Value::Ident(name) => name,
                _ => {
                    return Err(CalcError::InvalidOperation(
                        "`load` expects an identifier (e.g. `'x`) on top of the stack".into(),
                    ));
                }
            };
            let val = ctx
                .vars
                .get(&name)
                .cloned()
                .or_else(|| ctx.config_macros.get(&name).cloned().map(Value::Block))
                .ok_or(CalcError::UndefinedVariable(name))?;
            stack.push(val);
        }
        Command::Vars => {
            for name in ctx.vars.keys() {
                stack.push(Value::Ident(name.clone()));
            }
        }
        Command::Del => {
            let ident = pop1(stack, "del")?;
            let name = match ident {
                Value::Ident(name) => name,
                _ => {
                    return Err(CalcError::InvalidOperation(
                        "`del` expects an identifier (e.g. `'x`) on top of the stack".into(),
                    ));
                }
            };
            if ctx.vars.remove(&name).is_none() {
                return Err(CalcError::UndefinedVariable(name));
            }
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
                Value::Unit(_) | Value::Ident(_) | Value::Block(_) => {
                    return Err(CalcError::InvalidOperation(
                        "cannot convert a bare unit, identifier, or block without a numeric value"
                            .into(),
                    ));
                }
            };
            stack.push(out);
        }
        Command::Scalar => {
            let v = pop1(stack, "scalar")?;
            let out = match v {
                Value::Scalar(n) | Value::Quantity(n, _) => Value::Scalar(n),
                Value::Unit(_) | Value::Ident(_) | Value::Block(_) => {
                    return Err(CalcError::InvalidOperation(
                        "cannot strip unit from a bare Unit, identifier, or block".into(),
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
                    if u.temp_scale.is_some() {
                        Value::Unit(u)
                    } else {
                        let (factor, new_unit) = u.simplify_quantity(Decimal::ONE)?;
                        if factor != Decimal::ONE {
                            return Err(CalcError::InvalidOperation(
                                "cannot simplify a bare unit with a non-unitary scale factor; attach a value first"
                                    .into(),
                            ));
                        }
                        Value::Unit(new_unit)
                    }
                }
                Value::Ident(_) | Value::Block(_) => {
                    return Err(CalcError::InvalidOperation(
                        "cannot simplify an identifier or block".into(),
                    ));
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
                Value::Ident(_) | Value::Block(_) => {
                    return Err(CalcError::InvalidOperation(
                        "cannot convert an identifier or block to SI units".into(),
                    ));
                }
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
    if tracks_last_x {
        if ctx.call_depth > 0 {
            ctx.block_computed = true;
        } else if let Some(x) = saved_x {
            ctx.last_x = Some(x);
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
        (Value::Quantity(a, mut ua), Value::Quantity(b, ub)) => {
            if ua.dim != ub.dim {
                return Err(CalcError::DimensionMismatch {
                    op,
                    lhs: ua.dim,
                    rhs: ub.dim,
                });
            }
            let both_absolute = ua.temp_scale.is_some() && ub.temp_scale.is_some();
            let any_affine = ua.is_affine_temp() || ub.is_affine_temp();
            if !is_sub && both_absolute && any_affine {
                return Err(CalcError::InvalidOperation(
                    "cannot add two absolute temperatures; convert to K or strip units".into(),
                ));
            }
            let b_in_a = ub.convert_value(b, &ua)?;
            let res = if is_sub {
                a.checked_sub(b_in_a)
            } else {
                a.checked_add(b_in_a)
            }
            .ok_or(CalcError::Overflow)?;
            // Subtracting two absolute temperatures yields a linear temperature delta.
            if is_sub && both_absolute && any_affine {
                ua.temp_scale = None;
            }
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
        (Value::Unit(_), _)
        | (_, Value::Unit(_))
        | (Value::Ident(_), _)
        | (_, Value::Ident(_))
        | (Value::Block(_), _)
        | (_, Value::Block(_)) => Err(CalcError::InvalidOperation(format!(
            "cannot {op} a bare Unit, identifier, or block"
        ))),
    }
}

fn reject_affine_temp(u: &UnitExpr, op: &str) -> Result<(), CalcError> {
    if u.is_affine_temp() {
        return Err(CalcError::InvalidOperation(format!(
            "cannot {op} affine temperature `{u}`; convert to K or strip units"
        )));
    }
    Ok(())
}

fn eval_mul_div(lhs: Value, rhs: Value, is_div: bool) -> Result<Value, CalcError> {
    let op = if is_div { "divide" } else { "multiply" };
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
            if is_div {
                reject_affine_temp(&u, op)?;
                Ok(Value::Quantity(a, u.powi(-1)?))
            } else {
                Ok(Value::Quantity(a, u))
            }
        }
        (Value::Unit(u), Value::Scalar(b)) => {
            if is_div {
                reject_affine_temp(&u, op)?;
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
            reject_affine_temp(&ua, op)?;
            reject_affine_temp(&ub, op)?;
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
            reject_affine_temp(&u, op)?;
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
            reject_affine_temp(&u, op)?;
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
            reject_affine_temp(&ua, op)?;
            reject_affine_temp(&ub, op)?;
            let (num, den, unit) = ua.combine(&ub, is_div)?;
            let res = scale_ratio(a, num, den)?;
            if unit.dim.is_zero() {
                Ok(Value::Scalar(res))
            } else {
                Ok(Value::Quantity(res, unit))
            }
        }
        (Value::Unit(ua), Value::Quantity(b, ub)) => {
            reject_affine_temp(&ua, op)?;
            reject_affine_temp(&ub, op)?;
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
            reject_affine_temp(&ua, op)?;
            reject_affine_temp(&ub, op)?;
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
        (Value::Ident(_), _)
        | (_, Value::Ident(_))
        | (Value::Block(_), _)
        | (_, Value::Block(_)) => Err(CalcError::InvalidOperation(format!(
            "cannot {op} an identifier or block"
        ))),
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
            if exp_dec.fract().is_zero()
                && let Some(ei) = exp_dec.to_i8()
            {
                return Ok(Value::Scalar(decimal_powi(base, ei)?));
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
            reject_affine_temp(&u, "exponentiate")?;
            let ei = require_int_exp(exp_dec)?;
            let unit = u.powi(ei)?;
            if unit.dim.is_zero() {
                Ok(Value::Scalar(Decimal::ONE))
            } else {
                Ok(Value::Unit(unit))
            }
        }
        Value::Quantity(val, u) => {
            reject_affine_temp(&u, "exponentiate")?;
            let ei = require_int_exp(exp_dec)?;
            let new_val = decimal_powi(val, ei)?;
            let unit = u.powi(ei)?;
            if unit.dim.is_zero() {
                Ok(Value::Scalar(new_val))
            } else {
                Ok(Value::Quantity(new_val, unit))
            }
        }
        Value::Ident(_) | Value::Block(_) => Err(CalcError::InvalidOperation(
            "cannot raise an identifier or block to a power".into(),
        )),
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
            reject_affine_temp(&ua, "modulo")?;
            reject_affine_temp(&ub, "modulo")?;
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
            let r = n.sqrt().ok_or(CalcError::Overflow)?;
            Ok(Value::Scalar(r))
        }
        Value::Quantity(n, u) => {
            if n.is_sign_negative() {
                return Err(CalcError::MathDomainError("sqrt of negative number".into()));
            }
            let (scale_adj, new_u) = u.sqrt()?;
            let r = n
                .sqrt()
                .ok_or(CalcError::Overflow)?
                .checked_mul(scale_adj)
                .ok_or(CalcError::Overflow)?;
            Ok(Value::Quantity(r, new_u))
        }
        Value::Unit(u) => {
            let (scale_adj, new_u) = u.sqrt()?;
            if scale_adj != Decimal::ONE {
                return Err(CalcError::InvalidOperation(
                    "cannot take sqrt of a bare unit with a non-unitary scale factor; attach a value first"
                        .into(),
                ));
            }
            Ok(Value::Unit(new_u))
        }
        Value::Ident(_) | Value::Block(_) => Err(CalcError::InvalidOperation(
            "cannot take sqrt of an identifier or block".into(),
        )),
    }
}

fn apply_trig(
    stack: &mut Vec<Value>,
    angle_mode: AngleMode,
    op: &str,
    f: fn(f64) -> f64,
) -> Result<(), CalcError> {
    let v = pop1(stack, op)?;
    let rad = match v {
        Value::Scalar(n) => {
            let x = n.to_f64().ok_or(CalcError::Overflow)?;
            match angle_mode {
                AngleMode::Radians => x,
                AngleMode::Degrees => x.to_radians(),
                AngleMode::Gradians => x * PI / 200.0,
            }
        }
        Value::Quantity(n, u) if u.dim == Dimension::ANGLE => {
            let rad_unit = UnitExpr::from_si_base(Dimension::ANGLE);
            let converted = u.convert_value(n, &rad_unit)?;
            converted.to_f64().ok_or(CalcError::Overflow)?
        }
        _ => {
            return Err(CalcError::InvalidOperation(format!(
                "`{op}` requires a scalar or angle quantity"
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

fn apply_inv_trig(
    stack: &mut Vec<Value>,
    angle_mode: AngleMode,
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
    let rad = f(x)?;
    if !rad.is_finite() {
        return Err(CalcError::MathDomainError(format!(
            "{op} result not finite"
        )));
    }
    let out = match angle_mode {
        AngleMode::Radians => rad,
        AngleMode::Degrees => rad.to_degrees(),
        AngleMode::Gradians => rad * 200.0 / PI,
    };
    let snapped = if out.abs() < 1e-14 { 0.0 } else { out };
    let dec = Decimal::from_f64(snapped).ok_or(CalcError::Overflow)?;
    stack.push(Value::Scalar(dec));
    Ok(())
}

fn eval_atan2(y: Value, x: Value, angle_mode: AngleMode) -> Result<Value, CalcError> {
    let (yf, xf) = match (y, x) {
        (Value::Scalar(a), Value::Scalar(b)) => (
            a.to_f64().ok_or(CalcError::Overflow)?,
            b.to_f64().ok_or(CalcError::Overflow)?,
        ),
        (Value::Quantity(a, ua), Value::Quantity(b, ub)) => {
            if ua.dim != ub.dim {
                return Err(CalcError::DimensionMismatch {
                    op: "atan2",
                    lhs: ua.dim,
                    rhs: ub.dim,
                });
            }
            reject_affine_temp(&ua, "atan2")?;
            reject_affine_temp(&ub, "atan2")?;
            let b_in_a = ub.convert_value(b, &ua)?;
            (
                a.to_f64().ok_or(CalcError::Overflow)?,
                b_in_a.to_f64().ok_or(CalcError::Overflow)?,
            )
        }
        _ => {
            return Err(CalcError::InvalidOperation(
                "`atan2` requires two scalars or two dimensionally compatible quantities".into(),
            ));
        }
    };
    let rad = yf.atan2(xf);
    if !rad.is_finite() {
        return Err(CalcError::MathDomainError("atan2 result not finite".into()));
    }
    let out = match angle_mode {
        AngleMode::Radians => rad,
        AngleMode::Degrees => rad.to_degrees(),
        AngleMode::Gradians => rad * 200.0 / PI,
    };
    let snapped = if out.abs() < 1e-14 { 0.0 } else { out };
    let dec = Decimal::from_f64(snapped).ok_or(CalcError::Overflow)?;
    Ok(Value::Scalar(dec))
}

fn eval_hypot(lhs: Value, rhs: Value) -> Result<Value, CalcError> {
    match (lhs, rhs) {
        (Value::Scalar(a), Value::Scalar(b)) => {
            let af = a.to_f64().ok_or(CalcError::Overflow)?;
            let bf = b.to_f64().ok_or(CalcError::Overflow)?;
            let r = af.hypot(bf);
            if !r.is_finite() {
                return Err(CalcError::Overflow);
            }
            let dec = Decimal::from_f64(r).ok_or(CalcError::Overflow)?;
            Ok(Value::Scalar(dec))
        }
        (Value::Quantity(a, ua), Value::Quantity(b, ub)) => {
            if ua.dim != ub.dim {
                return Err(CalcError::DimensionMismatch {
                    op: "hypot",
                    lhs: ua.dim,
                    rhs: ub.dim,
                });
            }
            reject_affine_temp(&ua, "hypot")?;
            reject_affine_temp(&ub, "hypot")?;
            let b_in_a = ub.convert_value(b, &ua)?;
            let af = a.to_f64().ok_or(CalcError::Overflow)?;
            let bf = b_in_a.to_f64().ok_or(CalcError::Overflow)?;
            let r = af.hypot(bf);
            if !r.is_finite() {
                return Err(CalcError::Overflow);
            }
            let dec = Decimal::from_f64(r).ok_or(CalcError::Overflow)?;
            Ok(Value::Quantity(dec, ua))
        }
        _ => Err(CalcError::InvalidOperation(
            "`hypot` requires two scalars or two dimensionally compatible quantities".into(),
        )),
    }
}

fn eval_fact(v: Value) -> Result<Value, CalcError> {
    let n = match v {
        Value::Scalar(d) if d.fract().is_zero() && !d.is_sign_negative() => {
            d.to_u64().ok_or(CalcError::Overflow)?
        }
        Value::Scalar(_) => {
            return Err(CalcError::MathDomainError(
                "factorial requires a non-negative integer".into(),
            ));
        }
        _ => {
            return Err(CalcError::InvalidOperation(
                "factorial requires a non-negative integer scalar".into(),
            ));
        }
    };
    let mut acc = Decimal::ONE;
    for i in 2..=n {
        acc = acc
            .checked_mul(Decimal::from(i))
            .ok_or(CalcError::Overflow)?;
    }
    Ok(Value::Scalar(acc))
}

fn eval_gcd(lhs: Value, rhs: Value) -> Result<Value, CalcError> {
    let a = require_int_i128(lhs, "gcd")?.unsigned_abs();
    let b = require_int_i128(rhs, "gcd")?.unsigned_abs();
    let g = gcd_u128(a, b);
    let dec = u128_to_decimal(g)?;
    Ok(Value::Scalar(dec))
}

fn eval_lcm(lhs: Value, rhs: Value) -> Result<Value, CalcError> {
    let a = require_int_i128(lhs, "lcm")?.unsigned_abs();
    let b = require_int_i128(rhs, "lcm")?.unsigned_abs();
    if a == 0 || b == 0 {
        return Ok(Value::Scalar(Decimal::ZERO));
    }
    let g = gcd_u128(a, b);
    let res = (a / g).checked_mul(b).ok_or(CalcError::Overflow)?;
    let dec = u128_to_decimal(res)?;
    Ok(Value::Scalar(dec))
}

fn i128_to_decimal(v: i128) -> Result<Decimal, CalcError> {
    Decimal::try_from_i128_with_scale(v, 0).map_err(|_| CalcError::Overflow)
}

fn u128_to_decimal(v: u128) -> Result<Decimal, CalcError> {
    let signed = i128::try_from(v).map_err(|_| CalcError::Overflow)?;
    i128_to_decimal(signed)
}

fn gcd_u128(mut a: u128, mut b: u128) -> u128 {
    while b != 0 {
        let r = a % b;
        a = b;
        b = r;
    }
    a
}

fn require_int_i128(v: Value, op: &str) -> Result<i128, CalcError> {
    match v {
        Value::Scalar(d) if d.fract().is_zero() => d.to_i128().ok_or(CalcError::Overflow),
        _ => Err(CalcError::InvalidOperation(format!(
            "`{op}` requires integer scalar operand(s)"
        ))),
    }
}

fn apply_bitwise_bin(
    stack: &mut Vec<Value>,
    op: &str,
    f: fn(i128, i128) -> i128,
) -> Result<(), CalcError> {
    let (lhs, rhs) = pop2(stack, op)?;
    let a = require_int_i128(lhs, op)?;
    let b = require_int_i128(rhs, op)?;
    let dec = i128_to_decimal(f(a, b))?;
    stack.push(Value::Scalar(dec));
    Ok(())
}

fn apply_int_transform(
    stack: &mut Vec<Value>,
    op: &str,
    f: impl FnOnce(i128) -> Result<i128, CalcError>,
) -> Result<(), CalcError> {
    let v = pop1(stack, op)?;
    let a = require_int_i128(v, op)?;
    let res = f(a)?;
    let dec = i128_to_decimal(res)?;
    stack.push(Value::Scalar(dec));
    Ok(())
}

fn collect_compatible_values(
    stack: &mut Vec<Value>,
    op: &'static str,
    min_items: usize,
) -> Result<(Vec<Decimal>, Option<UnitExpr>), CalcError> {
    if stack.len() < min_items {
        return Err(CalcError::StackUnderflow {
            op: op.to_string(),
            needed: min_items,
            available: stack.len(),
        });
    }
    let mut items = stack.drain(..);
    let first = items.next().expect("non-empty");
    match first {
        Value::Scalar(n) => {
            let mut nums = Vec::with_capacity(items.len() + 1);
            nums.push(n);
            for item in items {
                match item {
                    Value::Scalar(v) => nums.push(v),
                    Value::Quantity(_, u) => {
                        return Err(CalcError::DimensionMismatch {
                            op,
                            lhs: Dimension::ZERO,
                            rhs: u.dim,
                        });
                    }
                    Value::Unit(_) | Value::Ident(_) | Value::Block(_) => {
                        return Err(CalcError::InvalidOperation(format!(
                            "cannot compute `{op}` of a bare Unit, identifier, or block"
                        )));
                    }
                }
            }
            Ok((nums, None))
        }
        Value::Quantity(n, u0) => {
            let mut nums = Vec::with_capacity(items.len() + 1);
            nums.push(n);
            for item in items {
                match item {
                    Value::Quantity(v, u) => {
                        if u.dim != u0.dim {
                            return Err(CalcError::DimensionMismatch {
                                op,
                                lhs: u0.dim,
                                rhs: u.dim,
                            });
                        }
                        nums.push(u.convert_value(v, &u0)?);
                    }
                    Value::Scalar(_) => {
                        return Err(CalcError::DimensionMismatch {
                            op,
                            lhs: u0.dim,
                            rhs: Dimension::ZERO,
                        });
                    }
                    Value::Unit(_) | Value::Ident(_) | Value::Block(_) => {
                        return Err(CalcError::InvalidOperation(format!(
                            "cannot compute `{op}` of a bare Unit, identifier, or block"
                        )));
                    }
                }
            }
            Ok((nums, Some(u0)))
        }
        Value::Unit(_) | Value::Ident(_) | Value::Block(_) => Err(CalcError::InvalidOperation(
            format!("cannot compute `{op}` of a bare Unit, identifier, or block"),
        )),
    }
}

fn wrap_stat_value(val: Decimal, unit: Option<UnitExpr>) -> Value {
    match unit {
        Some(u) => Value::Quantity(val, u),
        None => Value::Scalar(val),
    }
}

fn compute_variance(nums: &[Decimal], sample: bool) -> Result<Decimal, CalcError> {
    let count = Decimal::from(nums.len());
    let mut sum = Decimal::ZERO;
    for &x in nums {
        sum = sum.checked_add(x).ok_or(CalcError::Overflow)?;
    }
    let mean = sum.checked_div(count).ok_or(CalcError::Overflow)?;
    let mut sq_sum = Decimal::ZERO;
    for &x in nums {
        let diff = x.checked_sub(mean).ok_or(CalcError::Overflow)?;
        let sq = diff.checked_mul(diff).ok_or(CalcError::Overflow)?;
        sq_sum = sq_sum.checked_add(sq).ok_or(CalcError::Overflow)?;
    }
    let denom = if sample {
        Decimal::from(nums.len() - 1)
    } else {
        count
    };
    sq_sum.checked_div(denom).ok_or(CalcError::Overflow)
}

fn apply_bitwise_shift(stack: &mut Vec<Value>, op: &str, is_right: bool) -> Result<(), CalcError> {
    let (lhs, rhs) = pop2(stack, op)?;
    let a = require_int_i128(lhs, op)?;
    let shift = match rhs {
        Value::Scalar(d) if d.fract().is_zero() && !d.is_sign_negative() => {
            d.to_u32().ok_or(CalcError::Overflow)?
        }
        _ => {
            return Err(CalcError::InvalidOperation(format!(
                "`{op}` requires a non-negative integer shift count"
            )));
        }
    };
    let res = if is_right {
        if shift >= 128 {
            if a < 0 { -1 } else { 0 }
        } else {
            a >> shift
        }
    } else if a == 0 {
        0
    } else {
        if shift >= 96 {
            return Err(CalcError::Overflow);
        }
        let shifted = a.checked_shl(shift).ok_or(CalcError::Overflow)?;
        if (shifted >> shift) != a {
            return Err(CalcError::Overflow);
        }
        shifted
    };
    let dec = i128_to_decimal(res)?;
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
        Value::Unit(_) | Value::Ident(_) | Value::Block(_) => {
            return Err(CalcError::InvalidOperation(format!(
                "cannot `{op}` a bare Unit, identifier, or block"
            )));
        }
    };
    stack.push(out);
    Ok(())
}

fn pop_frac_denom(stack: &mut Vec<Value>, op: &str) -> Result<u32, CalcError> {
    let v = pop1(stack, op)?;
    match v {
        Value::Scalar(n) if n.fract().is_zero() && !n.is_sign_negative() => {
            let d = n.to_u32().ok_or(CalcError::Overflow)?;
            if !(2..=100_000).contains(&d) {
                return Err(CalcError::InvalidOperation(format!(
                    "`{op}` max denominator must be between 2 and 100000"
                )));
            }
            Ok(d)
        }
        _ => Err(CalcError::InvalidOperation(format!(
            "`{op}` requires an integer max denominator (2..=100000)"
        ))),
    }
}
