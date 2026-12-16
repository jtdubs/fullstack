use std::cmp::Ordering;
use std::collections::hash_map::RandomState;
use std::hash::BuildHasher;

use dashu_int::UBig;

use super::lists::{self, broadcast_binary, broadcast_unary, eval_list_literal, pop_list};
use super::{AngleMode, EvalCtx, Value};
use crate::complex::Complex;
use crate::error::CalcError;
use crate::financial;
use crate::format::{NumberBase, NumberFormat};
use crate::lexer::{self, Command, Token};
use crate::number::Number;
use crate::numerical;
use crate::units::{Dimension, UnitExpr, registry};

const MAX_CALL_DEPTH: usize = 32;
const MAX_EVAL_STEPS: usize = 10_000;
const MAX_FACTORIAL_N: u64 = 10_000;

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
        Token::Complex(z) => {
            ctx.stack.push(Value::from_complex(z));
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
        Token::List(inner) => {
            let list = eval_list_literal(ctx, inner)?;
            ctx.stack.push(list);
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

pub(super) fn pop1(stack: &mut Vec<Value>, op: &str) -> Result<Value, CalcError> {
    stack.pop().ok_or_else(|| CalcError::StackUnderflow {
        op: op.to_string(),
        needed: 1,
        available: 0,
    })
}

pub(super) fn pop2(stack: &mut Vec<Value>, op: &str) -> Result<(Value, Value), CalcError> {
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
            | Command::Pct
            | Command::PctChg
            | Command::PctTot
            | Command::Neg
            | Command::Inv
            | Command::Sqrt
            | Command::Cbrt
            | Command::Abs
            | Command::Sign
            | Command::Sin
            | Command::Cos
            | Command::Tan
            | Command::Asin
            | Command::Acos
            | Command::Atan
            | Command::Atan2
            | Command::Hypot
            | Command::Fact
            | Command::Comb
            | Command::Perm
            | Command::Gcd
            | Command::Lcm
            | Command::IsPrime
            | Command::Factor
            | Command::Sinh
            | Command::Cosh
            | Command::Tanh
            | Command::Asinh
            | Command::Acosh
            | Command::Atanh
            | Command::Ln
            | Command::Log10
            | Command::Log2
            | Command::LogN
            | Command::Exp
            | Command::Floor
            | Command::Ceil
            | Command::Round
            | Command::Trunc
            | Command::Fract
            | Command::Min2
            | Command::Max2
            | Command::Clamp
            | Command::ToHms
            | Command::FromHms
            | Command::Solve
            | Command::Integrate
            | Command::Pv
            | Command::Fv
            | Command::Pmt
            | Command::Nper
            | Command::Npv
            | Command::Irr
            | Command::Re
            | Command::Im
            | Command::Conj
            | Command::Arg
            | Command::Rect
            | Command::Polar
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
            | Command::Dot
            | Command::Cross
            | Command::Mag
            | Command::Normalize
            | Command::Len
            | Command::Nth
            | Command::Slice
            | Command::Concat
            | Command::Append
            | Command::RevList
            | Command::Sort
            | Command::CumSum
            | Command::Diff
            | Command::Map
            | Command::Filter
            | Command::Fold
            | Command::Reduce
    )
}

fn is_disallowed_in_pure_ctx(cmd: &Command) -> bool {
    matches!(
        cmd,
        Command::Store
            | Command::Del
            | Command::Vars
            | Command::Undo
            | Command::Redo
            | Command::Clear
            | Command::Norm
            | Command::Fix
            | Command::Sci
            | Command::Eng
            | Command::Frac
            | Command::Mixed
            | Command::Rat
            | Command::Mrat
            | Command::Sep
            | Command::Hex
            | Command::Bin
            | Command::Oct
            | Command::Dec
            | Command::DegMode
            | Command::RadMode
            | Command::GradMode
    )
}

fn apply_command(ctx: &mut EvalCtx<'_>, cmd: Command) -> Result<(), CalcError> {
    if ctx.read_only && is_disallowed_in_pure_ctx(&cmd) {
        return Err(CalcError::InvalidOperation(
            "state-mutating and mode commands are not allowed inside a list literal or pure block"
                .into(),
        ));
    }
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
        Command::Pct => {
            let (base, pct) = pop2(stack, "pct")?;
            let part = eval_pct(&base, pct)?;
            stack.push(base);
            stack.push(part);
        }
        Command::PctChg => {
            let (old, new) = pop2(stack, "pctchg")?;
            stack.push(eval_pct_chg(old, new)?);
        }
        Command::PctTot => {
            let (total, part) = pop2(stack, "pcttot")?;
            stack.push(eval_pct_tot(total, part)?);
        }
        Command::Neg => {
            let v = pop1(stack, "neg")?;
            let out = broadcast_unary(v, &|v| match v {
                Value::Scalar(n) => Ok(Value::Scalar(n.neg())),
                Value::Complex(z) => Ok(Value::from_complex(z.neg())),
                Value::Quantity(n, u) => Ok(Value::Quantity(n.neg(), u)),
                Value::Unit(_) | Value::Ident(_) | Value::Block(_) | Value::List(_) => {
                    Err(CalcError::InvalidOperation(
                        "cannot negate a bare unit, identifier, or block".into(),
                    ))
                }
            })?;
            stack.push(out);
        }
        Command::Inv => {
            let v = pop1(stack, "inv")?;
            stack.push(eval_mul_div(Value::Scalar(Number::one()), v, true)?);
        }
        Command::Sqrt => {
            let v = pop1(stack, "sqrt")?;
            stack.push(eval_sqrt(v)?);
        }
        Command::Cbrt => {
            let v = pop1(stack, "cbrt")?;
            stack.push(eval_cbrt(v)?);
        }
        Command::Abs => {
            let v = pop1(stack, "abs")?;
            let out = broadcast_unary(v, &|v| match v {
                Value::Scalar(n) => Ok(Value::Scalar(n.abs())),
                Value::Complex(z) => Ok(Value::Scalar(z.abs()?)),
                Value::Quantity(n, u) => Ok(Value::Quantity(n.abs(), u)),
                Value::Unit(_) | Value::Ident(_) | Value::Block(_) | Value::List(_) => {
                    Err(CalcError::InvalidOperation(
                        "cannot take abs of a bare unit, identifier, or block".into(),
                    ))
                }
            })?;
            stack.push(out);
        }
        Command::Sign => {
            let v = pop1(stack, "sign")?;
            let out = broadcast_unary(v, &|v| match v {
                Value::Scalar(n) | Value::Quantity(n, _) => Ok(Value::Scalar(n.signum())),
                Value::Complex(_)
                | Value::Unit(_)
                | Value::Ident(_)
                | Value::Block(_)
                | Value::List(_) => Err(CalcError::InvalidOperation(
                    "cannot take sign of a complex number, bare unit, identifier, or block".into(),
                )),
            })?;
            stack.push(out);
        }
        Command::Sin => apply_trig(stack, ctx.angle_mode, "sin", Number::sin, Complex::sin)?,
        Command::Cos => apply_trig(stack, ctx.angle_mode, "cos", Number::cos, Complex::cos)?,
        Command::Tan => apply_trig(stack, ctx.angle_mode, "tan", Number::tan, Complex::tan)?,
        Command::Asin => apply_inv_trig(
            stack,
            ctx.angle_mode,
            "asin",
            Number::asin,
            Complex::asin,
            true,
        )?,
        Command::Acos => apply_inv_trig(
            stack,
            ctx.angle_mode,
            "acos",
            Number::acos,
            Complex::acos,
            true,
        )?,
        Command::Atan => apply_inv_trig(
            stack,
            ctx.angle_mode,
            "atan",
            Number::atan,
            Complex::atan,
            false,
        )?,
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
        Command::Comb => {
            let (n, k) = pop2(stack, "comb")?;
            stack.push(eval_comb(n, k)?);
        }
        Command::Perm => {
            let (n, k) = pop2(stack, "perm")?;
            stack.push(eval_perm(n, k)?);
        }
        Command::Gcd => {
            let (a, b) = pop2(stack, "gcd")?;
            stack.push(eval_gcd(a, b)?);
        }
        Command::Lcm => {
            let (a, b) = pop2(stack, "lcm")?;
            stack.push(eval_lcm(a, b)?);
        }
        Command::IsPrime => {
            let v = pop1(stack, "isprime")?;
            stack.push(eval_is_prime(v)?);
        }
        Command::Factor => {
            let v = pop1(stack, "factor")?;
            let factors = eval_factor(v)?;
            for p in factors {
                stack.push(Value::Scalar(Number::from_u64(p)));
            }
        }
        Command::Sinh => apply_analytic_unary(stack, "sinh", Number::sinh, Complex::sinh, false)?,
        Command::Cosh => apply_analytic_unary(stack, "cosh", Number::cosh, Complex::cosh, false)?,
        Command::Tanh => apply_analytic_unary(stack, "tanh", Number::tanh, Complex::tanh, false)?,
        Command::Asinh => {
            apply_analytic_unary(stack, "asinh", Number::asinh, Complex::asinh, false)?
        }
        Command::Acosh => {
            apply_analytic_unary(stack, "acosh", Number::acosh, Complex::acosh, true)?
        }
        Command::Atanh => {
            apply_analytic_unary(stack, "atanh", Number::atanh, Complex::atanh, true)?
        }
        Command::Ln => apply_analytic_unary(stack, "ln", Number::ln, Complex::ln, true)?,
        Command::Log10 => {
            apply_analytic_unary(stack, "log10", Number::log10, Complex::log10, true)?
        }
        Command::Log2 => apply_analytic_unary(stack, "log2", Number::log2, Complex::log2, true)?,
        Command::LogN => {
            let (x, base) = pop2(stack, "logn")?;
            stack.push(eval_logn(x, base)?);
        }
        Command::Exp => apply_analytic_unary(stack, "exp", Number::exp, Complex::exp, false)?,
        Command::Floor => apply_rounding(stack, "floor", Number::floor)?,
        Command::Ceil => apply_rounding(stack, "ceil", Number::ceil)?,
        Command::Round => apply_rounding(stack, "round", Number::round)?,
        Command::Trunc => apply_rounding(stack, "trunc", Number::trunc)?,
        Command::Fract => apply_rounding(stack, "fract", Number::fract)?,
        Command::Min2 => {
            let (a, b) = pop2(stack, "min2")?;
            stack.push(eval_min2_max2(a, b, false)?);
        }
        Command::Max2 => {
            let (a, b) = pop2(stack, "max2")?;
            stack.push(eval_min2_max2(a, b, true)?);
        }
        Command::Clamp => {
            if stack.len() < 3 {
                return Err(CalcError::StackUnderflow {
                    op: "clamp".into(),
                    needed: 3,
                    available: stack.len(),
                });
            }
            let hi = stack.pop().expect("len >= 3");
            let lo = stack.pop().expect("len >= 3");
            let x = stack.pop().expect("len >= 3");
            stack.push(eval_clamp(x, lo, hi)?);
        }
        Command::Rand => {
            stack.push(Value::Scalar(eval_rand()));
        }
        Command::ToHms => {
            let v = pop1(stack, "->hms")?;
            stack.push(eval_to_hms(v)?);
        }
        Command::FromHms => {
            let v = pop1(stack, "hms->")?;
            stack.push(eval_from_hms(v)?);
        }

        // --- Bitwise operations ---
        Command::BitAnd => apply_bitwise_bin(stack, "and", |a, b| a & b)?,
        Command::BitOr => apply_bitwise_bin(stack, "or", |a, b| a | b)?,
        Command::BitXor => apply_bitwise_bin(stack, "xor", |a, b| a ^ b)?,
        Command::BitNot => {
            let v = pop1(stack, "not")?;
            let out = broadcast_unary(v, &|v| {
                let a = require_int_i128(v, "not")?;
                Ok(Value::Scalar(Number::from_i128(!a)))
            })?;
            stack.push(out);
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
        Command::Roll => {
            let level = pop_stack_level(stack, "roll")?;
            let len = stack.len();
            let item = stack.remove(len - level);
            stack.push(item);
        }
        Command::RollD => {
            let level = pop_stack_level(stack, "rolld")?;
            let top = stack.pop().expect("len >= level >= 1");
            let insert_at = stack.len() + 1 - level;
            stack.insert(insert_at, top);
        }
        Command::Nip => {
            let (_a, b) = pop2(stack, "nip")?;
            stack.push(b);
        }
        Command::Tuck => {
            let (a, b) = pop2(stack, "tuck")?;
            stack.push(b.clone());
            stack.push(a);
            stack.push(b);
        }
        Command::Dup2 => {
            if stack.len() < 2 {
                return Err(CalcError::StackUnderflow {
                    op: "2dup".into(),
                    needed: 2,
                    available: stack.len(),
                });
            }
            let a = stack[stack.len() - 2].clone();
            let b = stack[stack.len() - 1].clone();
            stack.push(a);
            stack.push(b);
        }
        Command::Drop2 => {
            pop2(stack, "2drop")?;
        }
        Command::DropN => {
            let count_val = pop1(stack, "dropn")?;
            let count = match count_val {
                Value::Scalar(n) if n.is_integer() && !n.is_negative() => {
                    let u = n.to_u64_exact().ok_or(CalcError::Overflow)?;
                    usize::try_from(u).map_err(|_| CalcError::Overflow)?
                }
                _ => {
                    return Err(CalcError::InvalidOperation(
                        "`dropn` requires a non-negative integer count".into(),
                    ));
                }
            };
            if count > stack.len() {
                return Err(CalcError::StackUnderflow {
                    op: "dropn".into(),
                    needed: count,
                    available: stack.len(),
                });
            }
            let new_len = stack.len() - count;
            stack.truncate(new_len);
        }
        Command::Reverse => {
            stack.reverse();
        }
        Command::Depth => {
            stack.push(Value::Scalar(Number::from_usize(stack.len())));
        }
        Command::Pick => {
            let idx_val = pop1(stack, "pick")?;
            let level = match idx_val {
                Value::Scalar(n) if n.is_integer() && n.is_positive() => {
                    let u = n.to_u64_exact().ok_or(CalcError::Overflow)?;
                    usize::try_from(u).map_err(|_| CalcError::Overflow)?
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
                        "`eval` expects a block (e.g. `{2 *}`) on top of the stack".into(),
                    ));
                }
            };
            eval_block(ctx, &body)?;
            return Ok(());
        }
        Command::Sum => {
            let list = pop_list(stack, "sum")?;
            if list.is_empty() {
                return Err(CalcError::InvalidOperation(
                    "`sum` requires a non-empty list".into(),
                ));
            }
            let mut items = list.into_iter();
            let mut acc = items.next().expect("non-empty");
            if matches!(
                acc,
                Value::Unit(_) | Value::Ident(_) | Value::Block(_) | Value::List(_)
            ) {
                return Err(CalcError::InvalidOperation(
                    "cannot sum a bare Unit, identifier, block, or nested list".into(),
                ));
            }
            for item in items {
                if matches!(item, Value::List(_)) {
                    return Err(CalcError::InvalidOperation(
                        "cannot sum a nested list".into(),
                    ));
                }
                acc = eval_add_sub(acc, item, false)?;
            }
            stack.push(acc);
        }
        Command::Mean => {
            let list = pop_list(stack, "mean")?;
            if list.is_empty() {
                return Err(CalcError::InvalidOperation(
                    "`mean` requires a non-empty list".into(),
                ));
            }
            let count = Number::from_usize(list.len());
            let mut items = list.into_iter();
            let mut acc = items.next().expect("non-empty");
            if matches!(
                acc,
                Value::Unit(_) | Value::Ident(_) | Value::Block(_) | Value::List(_)
            ) {
                return Err(CalcError::InvalidOperation(
                    "cannot compute mean of a bare Unit, identifier, block, or nested list".into(),
                ));
            }
            for item in items {
                if matches!(item, Value::List(_)) {
                    return Err(CalcError::InvalidOperation(
                        "cannot compute mean of a nested list".into(),
                    ));
                }
                acc = eval_add_sub(acc, item, false)?;
            }
            let avg = eval_mul_div(acc, Value::Scalar(count), true)?;
            stack.push(avg);
        }
        Command::Min => {
            let list = pop_list(stack, "smin")?;
            let (nums, unit) = collect_compatible_values(list, "smin", 1)?;
            let val = nums
                .into_iter()
                .min_by(Number::cmp_numeric)
                .expect("len >= 1");
            stack.push(wrap_stat_value(val, unit));
        }
        Command::Max => {
            let list = pop_list(stack, "smax")?;
            let (nums, unit) = collect_compatible_values(list, "smax", 1)?;
            let val = nums
                .into_iter()
                .max_by(Number::cmp_numeric)
                .expect("len >= 1");
            stack.push(wrap_stat_value(val, unit));
        }
        Command::Median => {
            let list = pop_list(stack, "median")?;
            let (mut nums, unit) = collect_compatible_values(list, "median", 1)?;
            nums.sort_by(Number::cmp_numeric);
            let mid = nums.len() / 2;
            let med = if nums.len() % 2 == 1 {
                nums[mid].clone()
            } else {
                nums[mid - 1]
                    .checked_add(&nums[mid])?
                    .checked_div(&Number::two())?
            };
            stack.push(wrap_stat_value(med, unit));
        }
        Command::Prod => {
            let list = pop_list(stack, "prod")?;
            if list.is_empty() {
                return Err(CalcError::InvalidOperation(
                    "`prod` requires a non-empty list".into(),
                ));
            }
            let mut items = list.into_iter();
            let mut acc = items.next().expect("non-empty");
            if matches!(
                acc,
                Value::Unit(_) | Value::Ident(_) | Value::Block(_) | Value::List(_)
            ) {
                return Err(CalcError::InvalidOperation(
                    "cannot compute product of a bare Unit, identifier, block, or nested list"
                        .into(),
                ));
            }
            for item in items {
                if matches!(
                    item,
                    Value::Unit(_) | Value::Ident(_) | Value::Block(_) | Value::List(_)
                ) {
                    return Err(CalcError::InvalidOperation(
                        "cannot compute product of a bare Unit, identifier, block, or nested list"
                            .into(),
                    ));
                }
                acc = eval_mul_div(acc, item, false)?;
            }
            stack.push(acc);
        }
        Command::Stdev => {
            let list = pop_list(stack, "stdev")?;
            let (nums, unit) = collect_compatible_values(list, "stdev", 2)?;
            if let Some(ref u) = unit {
                reject_affine_temp(u, "stdev")?;
            }
            let var = compute_variance(&nums, true)?;
            let sd = var.sqrt()?;
            stack.push(wrap_stat_value(sd, unit));
        }
        Command::Pstdev => {
            let list = pop_list(stack, "pstdev")?;
            let (nums, unit) = collect_compatible_values(list, "pstdev", 1)?;
            if let Some(ref u) = unit {
                reject_affine_temp(u, "pstdev")?;
            }
            let var = compute_variance(&nums, false)?;
            let sd = var.sqrt()?;
            stack.push(wrap_stat_value(sd, unit));
        }
        Command::Var => {
            let list = pop_list(stack, "var")?;
            let (nums, unit) = collect_compatible_values(list, "var", 2)?;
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
            let list = pop_list(stack, "pvar")?;
            let (nums, unit) = collect_compatible_values(list, "pvar", 1)?;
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
                Value::Scalar(n) if n.is_integer() && !n.is_negative() => {
                    let u = n
                        .to_u64_exact()
                        .and_then(|v| u32::try_from(v).ok())
                        .ok_or(CalcError::Overflow)?;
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
        Command::Rat => {
            ctx.opts.number_format = NumberFormat::Rational;
        }
        Command::Mrat => {
            ctx.opts.number_format = NumberFormat::MixedRational;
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
            let out = broadcast_unary(lhs, &|v| match v {
                Value::Quantity(val, src) => {
                    let converted = src.convert_value(&val, &target)?;
                    Ok(Value::Quantity(converted, target.clone()))
                }
                Value::Scalar(_) | Value::Complex(_) => Err(CalcError::InvalidOperation(
                    "cannot convert a dimensionless value; attach a unit with `*` first".into(),
                )),
                Value::Unit(_) | Value::Ident(_) | Value::Block(_) | Value::List(_) => {
                    Err(CalcError::InvalidOperation(
                        "cannot convert a bare unit, identifier, or block without a numeric value"
                            .into(),
                    ))
                }
            })?;
            stack.push(out);
        }
        Command::Scalar => {
            let v = pop1(stack, "scalar")?;
            let out = broadcast_unary(v, &|v| match v {
                Value::Scalar(n) | Value::Quantity(n, _) => Ok(Value::Scalar(n)),
                Value::Complex(z) => Ok(Value::Complex(z)),
                Value::Unit(_) | Value::Ident(_) | Value::Block(_) | Value::List(_) => {
                    Err(CalcError::InvalidOperation(
                        "cannot strip unit from a bare Unit, identifier, or block".into(),
                    ))
                }
            })?;
            stack.push(out);
        }
        Command::Simplify => {
            let v = pop1(stack, "simplify")?;
            let out = broadcast_unary(v, &|v| match v {
                Value::Scalar(n) => Ok(Value::Scalar(n)),
                Value::Complex(z) => Ok(Value::from_complex(z)),
                Value::Quantity(n, u) => {
                    if u.temp_scale.is_some() {
                        Ok(Value::Quantity(n, u))
                    } else {
                        let (new_val, new_unit) = u.simplify_quantity(&n)?;
                        Ok(Value::Quantity(new_val, new_unit))
                    }
                }
                Value::Unit(u) => {
                    if u.temp_scale.is_some() {
                        Ok(Value::Unit(u))
                    } else {
                        let (factor, new_unit) = u.simplify_quantity(&Number::one())?;
                        if !factor.is_one() {
                            return Err(CalcError::InvalidOperation(
                                "cannot simplify a bare unit with a non-unitary scale factor; attach a value first"
                                    .into(),
                            ));
                        }
                        Ok(Value::Unit(new_unit))
                    }
                }
                Value::Ident(_) | Value::Block(_) | Value::List(_) => Err(
                    CalcError::InvalidOperation("cannot simplify an identifier or block".into()),
                ),
            })?;
            stack.push(out);
        }
        Command::Si => {
            let v = pop1(stack, "si")?;
            let out = broadcast_unary(v, &|v| match v {
                Value::Scalar(n) => Ok(Value::Scalar(n)),
                Value::Complex(z) => Ok(Value::from_complex(z)),
                Value::Quantity(n, u) => {
                    let si_unit = UnitExpr::from_si_base(u.dim);
                    let converted = u.convert_value(&n, &si_unit)?;
                    Ok(Value::Quantity(converted, si_unit))
                }
                Value::Unit(u) => Ok(Value::Unit(UnitExpr::from_si_base(u.dim))),
                Value::Ident(_) | Value::Block(_) | Value::List(_) => {
                    Err(CalcError::InvalidOperation(
                        "cannot convert an identifier or block to SI units".into(),
                    ))
                }
            })?;
            stack.push(out);
        }

        // --- Numerical blocks ---
        Command::Solve => {
            let (a, b, body) = pop_numerical_args(stack, "solve")?;
            let tokens = lexer::tokenize(&body)?;
            let root =
                numerical::brent_solve(&a, &b, |x| eval_block_scalar(ctx, &tokens, x, "solve"))?;
            ctx.stack.push(Value::Scalar(root));
        }
        Command::Integrate => {
            let (a, b, body) = pop_numerical_args(stack, "integrate")?;
            let tokens = lexer::tokenize(&body)?;
            let area = numerical::integrate_gk15(&a, &b, |x| {
                eval_block_scalar(ctx, &tokens, x, "integrate")
            })?;
            ctx.stack.push(Value::Scalar(area));
        }

        // --- Financial / TVM ---
        Command::Pv => {
            let (r, n, pmt, fv) = pop4_scalars(stack, "pv")?;
            stack.push(Value::Scalar(financial::pv(&r, &n, &pmt, &fv)?));
        }
        Command::Fv => {
            let (r, n, pmt, pv) = pop4_scalars(stack, "fv")?;
            stack.push(Value::Scalar(financial::fv(&r, &n, &pmt, &pv)?));
        }
        Command::Pmt => {
            let (r, n, pv, fv) = pop4_scalars(stack, "pmt")?;
            stack.push(Value::Scalar(financial::pmt(&r, &n, &pv, &fv)?));
        }
        Command::Nper => {
            let (r, pmt, pv, fv) = pop4_scalars(stack, "nper")?;
            stack.push(Value::Scalar(financial::nper(&r, &pmt, &pv, &fv)?));
        }
        Command::Npv => {
            let (cfs_val, rate_val) = pop2(stack, "npv")?;
            let rate = require_real_scalar(rate_val, "npv")?;
            let items = match cfs_val {
                Value::List(items) => items,
                _ => {
                    return Err(CalcError::InvalidOperation(
                        "`npv` expects a cash-flow list and rate (`[cf0 cf1 ...] r npv`)".into(),
                    ));
                }
            };
            let cfs = collect_scalar_cash_flows(items, "npv", 1)?;
            stack.push(Value::Scalar(financial::npv(&rate, &cfs)?));
        }
        Command::Irr => {
            let items = pop_list(stack, "irr")?;
            let cfs = collect_scalar_cash_flows(items, "irr", 2)?;
            stack.push(Value::Scalar(financial::irr(&cfs)?));
        }

        // --- Complex ---
        Command::ImagUnit => {
            stack.push(Value::Complex(Complex::i()));
        }
        Command::NegImagUnit => {
            stack.push(Value::Complex(Complex::from_imag(Number::from_i64(-1))));
        }
        Command::Re => {
            let v = pop1(stack, "re")?;
            let out = broadcast_unary(v, &|v| match v {
                Value::Scalar(n) => Ok(Value::Scalar(n)),
                Value::Complex(z) => Ok(Value::Scalar(z.re)),
                _ => Err(CalcError::InvalidOperation(
                    "`re` requires a scalar or complex number".into(),
                )),
            })?;
            stack.push(out);
        }
        Command::Im => {
            let v = pop1(stack, "im")?;
            let out = broadcast_unary(v, &|v| match v {
                Value::Scalar(_) => Ok(Value::Scalar(Number::zero())),
                Value::Complex(z) => Ok(Value::Scalar(z.im)),
                _ => Err(CalcError::InvalidOperation(
                    "`im` requires a scalar or complex number".into(),
                )),
            })?;
            stack.push(out);
        }
        Command::Conj => {
            let v = pop1(stack, "conj")?;
            let out = broadcast_unary(v, &|v| match v {
                Value::Scalar(n) => Ok(Value::Scalar(n)),
                Value::Complex(z) => Ok(Value::from_complex(z.conj())),
                _ => Err(CalcError::InvalidOperation(
                    "`conj` requires a scalar or complex number".into(),
                )),
            })?;
            stack.push(out);
        }
        Command::Arg => {
            let v = pop1(stack, "arg")?;
            let angle_mode = ctx.angle_mode;
            let out = broadcast_unary(v, &|v| {
                let z = match v {
                    Value::Scalar(n) => Complex::from_real(n),
                    Value::Complex(z) => z,
                    _ => {
                        return Err(CalcError::InvalidOperation(
                            "`arg` requires a scalar or complex number".into(),
                        ));
                    }
                };
                let rad = z.arg()?;
                Ok(Value::Scalar(snap_trig_zero(from_radians(
                    &rad, angle_mode,
                )?)))
            })?;
            stack.push(out);
        }
        Command::Rect => {
            let (re_val, im_val) = pop2(stack, "rect")?;
            let re = require_real_scalar(re_val, "rect")?;
            let im = require_real_scalar(im_val, "rect")?;
            stack.push(Value::from_complex(Complex::new(re, im)));
        }
        Command::Polar => {
            let (r_val, theta_val) = pop2(stack, "polar")?;
            let r = require_real_scalar(r_val, "polar")?;
            let rad = match theta_val {
                Value::Scalar(n) => to_radians(&n, ctx.angle_mode)?,
                Value::Quantity(n, u) if u.dim == Dimension::ANGLE => {
                    let rad_unit = UnitExpr::from_si_base(Dimension::ANGLE);
                    u.convert_value(&n, &rad_unit)?
                }
                _ => {
                    return Err(CalcError::InvalidOperation(
                        "`polar` expects a real radius and a scalar or angle quantity".into(),
                    ));
                }
            };
            stack.push(Value::from_complex(Complex::from_polar(&r, &rad)?));
        }

        // --- Lists & vectors ---
        Command::Pack => lists::op_pack(stack),
        Command::ToList => lists::op_to_list(stack)?,
        Command::Unpack => lists::op_unpack(stack)?,
        Command::Dot => lists::op_dot(stack)?,
        Command::Cross => lists::op_cross(stack)?,
        Command::Mag => lists::op_mag(stack)?,
        Command::Normalize => lists::op_normalize(stack)?,
        Command::Len => lists::op_len(stack)?,
        Command::Nth => lists::op_nth(stack)?,
        Command::Slice => lists::op_slice(stack)?,
        Command::Concat => lists::op_concat(stack)?,
        Command::Append => lists::op_append(stack)?,
        Command::RevList => lists::op_rev_list(stack)?,
        Command::Sort => lists::op_sort(stack)?,
        Command::CumSum => lists::op_cumsum(stack)?,
        Command::Diff => lists::op_diff(stack)?,
        Command::Range => lists::op_range(stack)?,
        Command::LinSpace => lists::op_linspace(stack)?,
        Command::Repeat => lists::op_repeat(stack)?,
        Command::Map => lists::op_map(ctx)?,
        Command::Filter => lists::op_filter(ctx)?,
        Command::Fold => lists::op_fold(ctx)?,
        Command::Reduce => lists::op_reduce(ctx)?,

        // --- Constants ---
        Command::Pi => {
            stack.push(Value::Scalar(Number::pi()));
        }
        Command::Tau => {
            stack.push(Value::Scalar(Number::tau()));
        }
        Command::Phi => {
            stack.push(Value::Scalar(Number::phi()));
        }
        Command::EulerE => {
            stack.push(Value::Scalar(Number::e()));
        }
        Command::SpeedOfLight => {
            stack.push(const_qty(Number::from_i64(299_792_458), "m/s")?);
        }
        Command::StdGravity => {
            stack.push(const_qty(Number::from_ratio(980_665, 100_000), "m/s^2")?);
        }
        Command::Avogadro => {
            stack.push(const_qty(
                Number::from_static_decimal("6.02214076e23"),
                "mol^-1",
            )?);
        }
        Command::Boltzmann => {
            stack.push(const_qty(
                Number::from_static_decimal("1.380649e-23"),
                "J/K",
            )?);
        }
        Command::Planck => {
            stack.push(const_qty(
                Number::from_static_decimal("6.62607015e-34"),
                "J*s",
            )?);
        }
        Command::ReducedPlanck => {
            let val = Number::from_static_decimal("6.62607015e-34").checked_div(&Number::tau())?;
            stack.push(const_qty(val, "J*s")?);
        }
        Command::ElemCharge => {
            stack.push(const_qty(
                Number::from_static_decimal("1.602176634e-19"),
                "C",
            )?);
        }
        Command::GravConst => {
            stack.push(const_qty(
                Number::from_static_decimal("6.67430e-11"),
                "m^3/(kg*s^2)",
            )?);
        }
        Command::GasConst => {
            // Exact 2019 SI: R = Na * k_B = 8.31446261815324 J/(mol*K)
            stack.push(const_qty(
                Number::from_static_decimal("8.31446261815324"),
                "J/(mol*K)",
            )?);
        }
        Command::VacuumPermittivity => {
            stack.push(const_qty(
                Number::from_static_decimal("8.8541878188e-12"),
                "F/m",
            )?);
        }
        Command::VacuumPermeability => {
            stack.push(const_qty(
                Number::from_static_decimal("1.25663706127e-6"),
                "H/m",
            )?);
        }
        Command::VacuumImpedance => {
            stack.push(const_qty(
                Number::from_static_decimal("376.730313412"),
                "ohm",
            )?);
        }
        Command::CoulombConst => {
            stack.push(const_qty(
                Number::from_static_decimal("8.9875517923e9"),
                "N*m^2/C^2",
            )?);
        }
        Command::Faraday => {
            // Exact 2019 SI: F = Na * q_e = 96485.3321233100184 C/mol
            stack.push(const_qty(
                Number::from_static_decimal("96485.3321233100184"),
                "C/mol",
            )?);
        }
        Command::StefanBoltzmann => {
            stack.push(const_qty(
                Number::from_static_decimal("5.670374419e-8"),
                "W/(m^2*K^4)",
            )?);
        }
        Command::FineStructure => {
            stack.push(Value::Scalar(Number::from_static_decimal(
                "7.2973525643e-3",
            )));
        }
        Command::ElectronMass => {
            stack.push(const_qty(
                Number::from_static_decimal("9.1093837139e-31"),
                "kg",
            )?);
        }
        Command::ProtonMass => {
            stack.push(const_qty(
                Number::from_static_decimal("1.67262192595e-27"),
                "kg",
            )?);
        }
        Command::NeutronMass => {
            stack.push(const_qty(
                Number::from_static_decimal("1.67492750056e-27"),
                "kg",
            )?);
        }
        Command::AtomicMassUnit => {
            stack.push(const_qty(
                Number::from_static_decimal("1.66053906892e-27"),
                "kg",
            )?);
        }
        Command::BohrRadius => {
            stack.push(const_qty(
                Number::from_static_decimal("5.29177210544e-11"),
                "m",
            )?);
        }
        Command::StdAtm => {
            stack.push(const_qty(Number::from_i64(101_325), "Pa")?);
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

pub(super) fn eval_add_sub(lhs: Value, rhs: Value, is_sub: bool) -> Result<Value, CalcError> {
    let op = if is_sub { "subtract" } else { "add" };
    if matches!(lhs, Value::List(_)) || matches!(rhs, Value::List(_)) {
        return broadcast_binary(lhs, rhs, if is_sub { "-" } else { "+" }, &|a, b| {
            eval_add_sub(a, b, is_sub)
        });
    }
    match (lhs, rhs) {
        (Value::Scalar(a), Value::Scalar(b)) => {
            let res = if is_sub {
                a.checked_sub(&b)?
            } else {
                a.checked_add(&b)?
            };
            Ok(Value::Scalar(res))
        }
        (Value::Complex(a), Value::Complex(b)) => {
            let res = if is_sub {
                a.checked_sub(&b)?
            } else {
                a.checked_add(&b)?
            };
            Ok(Value::from_complex(res))
        }
        (Value::Complex(a), Value::Scalar(b)) => {
            let b = Complex::from_real(b);
            let res = if is_sub {
                a.checked_sub(&b)?
            } else {
                a.checked_add(&b)?
            };
            Ok(Value::from_complex(res))
        }
        (Value::Scalar(a), Value::Complex(b)) => {
            let a = Complex::from_real(a);
            let res = if is_sub {
                a.checked_sub(&b)?
            } else {
                a.checked_add(&b)?
            };
            Ok(Value::from_complex(res))
        }
        (Value::Quantity(_, u), Value::Complex(_)) => Err(CalcError::DimensionMismatch {
            op,
            lhs: u.dim,
            rhs: Dimension::ZERO,
        }),
        (Value::Complex(_), Value::Quantity(_, u)) => Err(CalcError::DimensionMismatch {
            op,
            lhs: Dimension::ZERO,
            rhs: u.dim,
        }),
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
            let b_in_a = ub.convert_value(&b, &ua)?;
            let res = if is_sub {
                a.checked_sub(&b_in_a)?
            } else {
                a.checked_add(&b_in_a)?
            };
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
        | (_, Value::Block(_))
        | (Value::List(_), _)
        | (_, Value::List(_)) => Err(CalcError::InvalidOperation(format!(
            "cannot {op} a bare Unit, identifier, or block"
        ))),
    }
}

pub(super) fn reject_affine_temp(u: &UnitExpr, op: &str) -> Result<(), CalcError> {
    if u.is_affine_temp() {
        return Err(CalcError::InvalidOperation(format!(
            "cannot {op} affine temperature `{u}`; convert to K or strip units"
        )));
    }
    Ok(())
}

pub(super) fn eval_mul_div(lhs: Value, rhs: Value, is_div: bool) -> Result<Value, CalcError> {
    let op = if is_div { "divide" } else { "multiply" };
    if matches!(lhs, Value::List(_)) || matches!(rhs, Value::List(_)) {
        return broadcast_binary(lhs, rhs, if is_div { "/" } else { "*" }, &|a, b| {
            eval_mul_div(a, b, is_div)
        });
    }
    match (lhs, rhs) {
        (Value::Scalar(a), Value::Scalar(b)) => {
            let res = if is_div {
                a.checked_div(&b)?
            } else {
                a.checked_mul(&b)?
            };
            Ok(Value::Scalar(res))
        }
        (Value::Complex(a), Value::Complex(b)) => {
            let res = if is_div {
                a.checked_div(&b)?
            } else {
                a.checked_mul(&b)?
            };
            Ok(Value::from_complex(res))
        }
        (Value::Complex(a), Value::Scalar(b)) => {
            let b = Complex::from_real(b);
            let res = if is_div {
                a.checked_div(&b)?
            } else {
                a.checked_mul(&b)?
            };
            Ok(Value::from_complex(res))
        }
        (Value::Scalar(a), Value::Complex(b)) => {
            let a = Complex::from_real(a);
            let res = if is_div {
                a.checked_div(&b)?
            } else {
                a.checked_mul(&b)?
            };
            Ok(Value::from_complex(res))
        }
        (Value::Complex(_), Value::Quantity(_, _) | Value::Unit(_))
        | (Value::Quantity(_, _) | Value::Unit(_), Value::Complex(_)) => {
            Err(CalcError::InvalidOperation(format!(
                "cannot {op} a complex number with a unit or quantity"
            )))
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
                let val = Number::one().checked_div(&b)?;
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
                let factor = scale_ratio(&Number::one(), &num, &den)?;
                Ok(Value::Scalar(factor))
            } else {
                Ok(Value::Unit(unit))
            }
        }
        // Quantity * Scalar / Quantity / Scalar
        (Value::Quantity(a, u), Value::Scalar(b)) => {
            reject_affine_temp(&u, op)?;
            let res = if is_div {
                a.checked_div(&b)?
            } else {
                a.checked_mul(&b)?
            };
            Ok(Value::Quantity(res, u))
        }
        // Scalar * Quantity / Scalar / Quantity
        (Value::Scalar(a), Value::Quantity(b, u)) => {
            reject_affine_temp(&u, op)?;
            if is_div {
                let res = a.checked_div(&b)?;
                Ok(Value::Quantity(res, u.powi(-1)?))
            } else {
                let res = a.checked_mul(&b)?;
                Ok(Value::Quantity(res, u))
            }
        }
        // Quantity * Unit / Quantity / Unit
        (Value::Quantity(a, ua), Value::Unit(ub)) => {
            reject_affine_temp(&ua, op)?;
            reject_affine_temp(&ub, op)?;
            let (num, den, unit) = ua.combine(&ub, is_div)?;
            let res = scale_ratio(&a, &num, &den)?;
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
                let total_den = b.checked_mul(&den)?;
                num.checked_div(&total_den)?
            } else {
                scale_ratio(&b, &num, &den)?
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
                let total_num = a.checked_mul(&num)?;
                let total_den = b.checked_mul(&den)?;
                total_num.checked_div(&total_den)?
            } else {
                let raw = a.checked_mul(&b)?;
                scale_ratio(&raw, &num, &den)?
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
        | (_, Value::Block(_))
        | (Value::List(_), _)
        | (_, Value::List(_)) => Err(CalcError::InvalidOperation(format!(
            "cannot {op} an identifier or block"
        ))),
    }
}

fn scale_ratio(val: &Number, num: &Number, den: &Number) -> Result<Number, CalcError> {
    if den.is_zero() {
        return Err(CalcError::DivisionByZero);
    }
    val.checked_mul(num)?.checked_div(den)
}

fn eval_pow(lhs: Value, rhs: Value) -> Result<Value, CalcError> {
    if matches!(lhs, Value::List(_)) || matches!(rhs, Value::List(_)) {
        return broadcast_binary(lhs, rhs, "^", &eval_pow);
    }
    match (lhs, rhs) {
        (Value::Scalar(base), Value::Scalar(exp)) => match base.pow(&exp) {
            Ok(val) => Ok(Value::Scalar(val)),
            Err(CalcError::MathDomainError(_)) => {
                let z = Complex::from_real(base).pow(&Complex::from_real(exp))?;
                Ok(Value::from_complex(z))
            }
            Err(e) => Err(e),
        },
        (Value::Complex(base), Value::Scalar(exp)) => {
            Ok(Value::from_complex(base.pow(&Complex::from_real(exp))?))
        }
        (Value::Scalar(base), Value::Complex(exp)) => {
            Ok(Value::from_complex(Complex::from_real(base).pow(&exp)?))
        }
        (Value::Complex(base), Value::Complex(exp)) => Ok(Value::from_complex(base.pow(&exp)?)),
        (Value::Unit(u), Value::Scalar(exp_num)) => {
            reject_affine_temp(&u, "exponentiate")?;
            let ei = require_int_exp(&exp_num)?;
            let unit = u.powi(ei)?;
            if unit.dim.is_zero() {
                Ok(Value::Scalar(Number::one()))
            } else {
                Ok(Value::Unit(unit))
            }
        }
        (Value::Quantity(val, u), Value::Scalar(exp_num)) => {
            reject_affine_temp(&u, "exponentiate")?;
            let ei = require_int_exp(&exp_num)?;
            let new_val = val.powi(i64::from(ei))?;
            let unit = u.powi(ei)?;
            if unit.dim.is_zero() {
                Ok(Value::Scalar(new_val))
            } else {
                Ok(Value::Quantity(new_val, unit))
            }
        }
        (Value::Unit(_) | Value::Quantity(_, _), _) => Err(CalcError::InvalidOperation(
            "unit/quantity exponent must be a real integer scalar".into(),
        )),
        (Value::Ident(_) | Value::Block(_) | Value::List(_), _) => Err(
            CalcError::InvalidOperation("cannot raise an identifier or block to a power".into()),
        ),
        (
            _,
            Value::Unit(_)
            | Value::Quantity(_, _)
            | Value::Ident(_)
            | Value::Block(_)
            | Value::List(_),
        ) => Err(CalcError::InvalidOperation(
            "exponent must be a dimensionless scalar or complex number".into(),
        )),
    }
}

fn require_int_exp(exp: &Number) -> Result<i8, CalcError> {
    if !exp.is_integer() {
        return Err(CalcError::InvalidOperation(
            "unit exponents must be integers".into(),
        ));
    }
    exp.to_i64_exact()
        .and_then(|v| i8::try_from(v).ok())
        .ok_or(CalcError::Overflow)
}

fn eval_mod(lhs: Value, rhs: Value) -> Result<Value, CalcError> {
    if matches!(lhs, Value::List(_)) || matches!(rhs, Value::List(_)) {
        return broadcast_binary(lhs, rhs, "%", &eval_mod);
    }
    match (lhs, rhs) {
        (Value::Scalar(a), Value::Scalar(b)) => Ok(Value::Scalar(a.checked_rem(&b)?)),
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
            let b_in_a = ub.convert_value(&b, &ua)?;
            let res = a.checked_rem(&b_in_a)?;
            Ok(Value::Quantity(res, ua))
        }
        _ => Err(CalcError::InvalidOperation(
            "modulo requires two scalars or two compatible quantities".into(),
        )),
    }
}

pub(super) fn eval_sqrt(v: Value) -> Result<Value, CalcError> {
    broadcast_unary(v, &|v| match v {
        Value::Scalar(n) => {
            if n.is_negative() {
                Ok(Value::from_complex(Complex::from_imag(n.neg().sqrt()?)))
            } else {
                Ok(Value::Scalar(n.sqrt()?))
            }
        }
        Value::Complex(z) => Ok(Value::from_complex(z.sqrt()?)),
        Value::Quantity(n, u) => {
            let root_n = n.sqrt()?;
            let (scale_adj, new_u) = u.sqrt()?;
            let r = root_n.checked_mul(&scale_adj)?;
            Ok(Value::Quantity(r, new_u))
        }
        Value::Unit(u) => {
            let (scale_adj, new_u) = u.sqrt()?;
            if !scale_adj.is_one() {
                return Err(CalcError::InvalidOperation(
                    "cannot take sqrt of a bare unit with a non-unitary scale factor; attach a value first"
                        .into(),
                ));
            }
            Ok(Value::Unit(new_u))
        }
        Value::Ident(_) | Value::Block(_) | Value::List(_) => Err(CalcError::InvalidOperation(
            "cannot take sqrt of an identifier or block".into(),
        )),
    })
}

/// Snap tiny trig/inverse-trig residual noise (e.g. `sin(pi) ≈ 1e-77`) to exact 0.
fn snap_trig_zero(n: Number) -> Number {
    if matches!(n, Number::Approx(_))
        && let Some(exp) = n.log10_floor()
        && exp < -70
    {
        return Number::zero();
    }
    n
}

fn to_radians(n: &Number, angle_mode: AngleMode) -> Result<Number, CalcError> {
    match angle_mode {
        AngleMode::Radians => Ok(n.clone()),
        AngleMode::Degrees => n
            .checked_mul(&Number::pi())?
            .checked_div(&Number::from_i64(180)),
        AngleMode::Gradians => n
            .checked_mul(&Number::pi())?
            .checked_div(&Number::from_i64(200)),
    }
}

fn from_radians(rad: &Number, angle_mode: AngleMode) -> Result<Number, CalcError> {
    match angle_mode {
        AngleMode::Radians => Ok(rad.clone()),
        AngleMode::Degrees => rad
            .checked_mul(&Number::from_i64(180))?
            .checked_div(&Number::pi()),
        AngleMode::Gradians => rad
            .checked_mul(&Number::from_i64(200))?
            .checked_div(&Number::pi()),
    }
}

fn apply_trig(
    stack: &mut Vec<Value>,
    angle_mode: AngleMode,
    op: &str,
    real_fn: fn(&Number) -> Result<Number, CalcError>,
    complex_fn: fn(&Complex) -> Result<Complex, CalcError>,
) -> Result<(), CalcError> {
    let v = pop1(stack, op)?;
    let out = broadcast_unary(v, &|v| match v {
        Value::Complex(z) => Ok(Value::from_complex(complex_fn(&z)?)),
        Value::Scalar(n) => {
            let rad = to_radians(&n, angle_mode)?;
            let res = snap_trig_zero(real_fn(&rad)?);
            Ok(Value::Scalar(res))
        }
        Value::Quantity(n, u) if u.dim == Dimension::ANGLE => {
            let rad_unit = UnitExpr::from_si_base(Dimension::ANGLE);
            let rad = u.convert_value(&n, &rad_unit)?;
            let res = snap_trig_zero(real_fn(&rad)?);
            Ok(Value::Scalar(res))
        }
        _ => Err(CalcError::InvalidOperation(format!(
            "`{op}` requires a scalar, complex number, or angle quantity"
        ))),
    })?;
    stack.push(out);
    Ok(())
}

fn apply_inv_trig(
    stack: &mut Vec<Value>,
    angle_mode: AngleMode,
    op: &str,
    real_fn: fn(&Number) -> Result<Number, CalcError>,
    complex_fn: fn(&Complex) -> Result<Complex, CalcError>,
    promote_on_domain_err: bool,
) -> Result<(), CalcError> {
    let v = pop1(stack, op)?;
    let out = broadcast_unary(v, &|v| match v {
        Value::Scalar(n) => match real_fn(&n) {
            Ok(rad) => {
                let out = snap_trig_zero(from_radians(&rad, angle_mode)?);
                Ok(Value::Scalar(out))
            }
            Err(CalcError::MathDomainError(_)) if promote_on_domain_err => {
                let z = complex_fn(&Complex::from_real(n))?;
                Ok(Value::from_complex(z))
            }
            Err(e) => Err(e),
        },
        Value::Complex(z) => Ok(Value::from_complex(complex_fn(&z)?)),
        _ => Err(CalcError::InvalidOperation(format!(
            "`{op}` requires a dimensionless scalar or complex number"
        ))),
    })?;
    stack.push(out);
    Ok(())
}

fn eval_atan2(y: Value, x: Value, angle_mode: AngleMode) -> Result<Value, CalcError> {
    if matches!(y, Value::List(_)) || matches!(x, Value::List(_)) {
        return broadcast_binary(y, x, "atan2", &|a, b| eval_atan2(a, b, angle_mode));
    }
    let (yn, xn) = match (y, x) {
        (Value::Scalar(a), Value::Scalar(b)) => (a, b),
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
            let b_in_a = ub.convert_value(&b, &ua)?;
            (a, b_in_a)
        }
        _ => {
            return Err(CalcError::InvalidOperation(
                "`atan2` requires two scalars or two dimensionally compatible quantities".into(),
            ));
        }
    };
    let rad = Number::atan2(&yn, &xn)?;
    let out = snap_trig_zero(from_radians(&rad, angle_mode)?);
    Ok(Value::Scalar(out))
}

fn eval_hypot(lhs: Value, rhs: Value) -> Result<Value, CalcError> {
    if matches!(lhs, Value::List(_)) || matches!(rhs, Value::List(_)) {
        return broadcast_binary(lhs, rhs, "hypot", &eval_hypot);
    }
    match (lhs, rhs) {
        (Value::Scalar(a), Value::Scalar(b)) => Ok(Value::Scalar(Number::hypot(&a, &b)?)),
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
            let b_in_a = ub.convert_value(&b, &ua)?;
            let r = Number::hypot(&a, &b_in_a)?;
            Ok(Value::Quantity(r, ua))
        }
        _ => Err(CalcError::InvalidOperation(
            "`hypot` requires two scalars or two dimensionally compatible quantities".into(),
        )),
    }
}

fn eval_fact(v: Value) -> Result<Value, CalcError> {
    let n = match v {
        Value::Scalar(d) if d.is_integer() && !d.is_negative() => {
            d.to_u64_exact().ok_or(CalcError::Overflow)?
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
    if n > MAX_FACTORIAL_N {
        return Err(CalcError::Overflow);
    }
    let mut acc = Number::one();
    for i in 2..=n {
        acc = acc.checked_mul(&Number::from_u64(i))?;
    }
    Ok(Value::Scalar(acc))
}

fn eval_gcd(lhs: Value, rhs: Value) -> Result<Value, CalcError> {
    let a = require_int_i128(lhs, "gcd")?.unsigned_abs();
    let b = require_int_i128(rhs, "gcd")?.unsigned_abs();
    let g = gcd_u128(a, b);
    Ok(Value::Scalar(Number::from_u128(g)))
}

fn eval_lcm(lhs: Value, rhs: Value) -> Result<Value, CalcError> {
    let a = require_int_i128(lhs, "lcm")?.unsigned_abs();
    let b = require_int_i128(rhs, "lcm")?.unsigned_abs();
    if a == 0 || b == 0 {
        return Ok(Value::Scalar(Number::zero()));
    }
    let g = gcd_u128(a, b);
    let res = (a / g).checked_mul(b).ok_or(CalcError::Overflow)?;
    Ok(Value::Scalar(Number::from_u128(res)))
}

fn gcd_u128(mut a: u128, mut b: u128) -> u128 {
    while b != 0 {
        let r = a % b;
        a = b;
        b = r;
    }
    a
}

pub(super) fn require_int_i128(v: Value, op: &str) -> Result<i128, CalcError> {
    match v {
        Value::Scalar(d) if d.is_integer() => d.to_i128_exact().ok_or(CalcError::Overflow),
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
    let out = broadcast_binary(lhs, rhs, op, &|l, r| {
        let a = require_int_i128(l, op)?;
        let b = require_int_i128(r, op)?;
        Ok(Value::Scalar(Number::from_i128(f(a, b))))
    })?;
    stack.push(out);
    Ok(())
}

fn apply_int_transform(
    stack: &mut Vec<Value>,
    op: &str,
    f: impl Fn(i128) -> Result<i128, CalcError>,
) -> Result<(), CalcError> {
    let v = pop1(stack, op)?;
    let out = broadcast_unary(v, &|v| {
        let a = require_int_i128(v, op)?;
        let res = f(a)?;
        Ok(Value::Scalar(Number::from_i128(res)))
    })?;
    stack.push(out);
    Ok(())
}

fn collect_compatible_values(
    list: Vec<Value>,
    op: &'static str,
    min_items: usize,
) -> Result<(Vec<Number>, Option<UnitExpr>), CalcError> {
    if list.len() < min_items {
        return Err(CalcError::InvalidOperation(format!(
            "`{op}` requires a list with at least {min_items} element(s) (got {})",
            list.len()
        )));
    }
    let mut items = list.into_iter();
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
                    Value::Complex(_)
                    | Value::Unit(_)
                    | Value::Ident(_)
                    | Value::Block(_)
                    | Value::List(_) => {
                        return Err(CalcError::InvalidOperation(format!(
                            "cannot compute `{op}` of a complex number, bare Unit, identifier, block, or nested list"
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
                        nums.push(u.convert_value(&v, &u0)?);
                    }
                    Value::Scalar(_) => {
                        return Err(CalcError::DimensionMismatch {
                            op,
                            lhs: u0.dim,
                            rhs: Dimension::ZERO,
                        });
                    }
                    Value::Complex(_)
                    | Value::Unit(_)
                    | Value::Ident(_)
                    | Value::Block(_)
                    | Value::List(_) => {
                        return Err(CalcError::InvalidOperation(format!(
                            "cannot compute `{op}` of a complex number, bare Unit, identifier, block, or nested list"
                        )));
                    }
                }
            }
            Ok((nums, Some(u0)))
        }
        Value::Complex(_) | Value::Unit(_) | Value::Ident(_) | Value::Block(_) | Value::List(_) => {
            Err(CalcError::InvalidOperation(format!(
                "cannot compute `{op}` of a complex number, bare Unit, identifier, block, or nested list"
            )))
        }
    }
}

fn wrap_stat_value(val: Number, unit: Option<UnitExpr>) -> Value {
    match unit {
        Some(u) => Value::Quantity(val, u),
        None => Value::Scalar(val),
    }
}

fn compute_variance(nums: &[Number], sample: bool) -> Result<Number, CalcError> {
    let count = Number::from_usize(nums.len());
    let mut sum = Number::zero();
    for x in nums {
        sum = sum.checked_add(x)?;
    }
    let mean = sum.checked_div(&count)?;
    let mut sq_sum = Number::zero();
    for x in nums {
        let diff = x.checked_sub(&mean)?;
        let sq = diff.checked_mul(&diff)?;
        sq_sum = sq_sum.checked_add(&sq)?;
    }
    let denom = if sample {
        Number::from_usize(nums.len() - 1)
    } else {
        count
    };
    sq_sum.checked_div(&denom)
}

fn apply_bitwise_shift(stack: &mut Vec<Value>, op: &str, is_right: bool) -> Result<(), CalcError> {
    let (lhs, rhs) = pop2(stack, op)?;
    let out = broadcast_binary(lhs, rhs, op, &|l, r| {
        let a = require_int_i128(l, op)?;
        let shift = match r {
            Value::Scalar(d) if d.is_integer() && !d.is_negative() => d
                .to_u64_exact()
                .and_then(|v| u32::try_from(v).ok())
                .ok_or(CalcError::Overflow)?,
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
        Ok(Value::Scalar(Number::from_i128(res)))
    })?;
    stack.push(out);
    Ok(())
}

fn apply_analytic_unary(
    stack: &mut Vec<Value>,
    op: &str,
    real_fn: fn(&Number) -> Result<Number, CalcError>,
    complex_fn: fn(&Complex) -> Result<Complex, CalcError>,
    promote_on_domain_err: bool,
) -> Result<(), CalcError> {
    let v = pop1(stack, op)?;
    let out = broadcast_unary(v, &|v| match v {
        Value::Scalar(n) => match real_fn(&n) {
            Ok(res) => Ok(Value::Scalar(res)),
            Err(CalcError::MathDomainError(_)) if promote_on_domain_err => {
                let z = complex_fn(&Complex::from_real(n))?;
                Ok(Value::from_complex(z))
            }
            Err(e) => Err(e),
        },
        Value::Complex(z) => Ok(Value::from_complex(complex_fn(&z)?)),
        _ => Err(CalcError::InvalidOperation(format!(
            "`{op}` requires a dimensionless scalar or complex number"
        ))),
    })?;
    stack.push(out);
    Ok(())
}

fn apply_rounding(
    stack: &mut Vec<Value>,
    op: &str,
    f: fn(&Number) -> Result<Number, CalcError>,
) -> Result<(), CalcError> {
    let v = pop1(stack, op)?;
    let out = broadcast_unary(v, &|v| match v {
        Value::Scalar(n) => Ok(Value::Scalar(f(&n)?)),
        Value::Quantity(n, u) => Ok(Value::Quantity(f(&n)?, u)),
        Value::Complex(_) | Value::Unit(_) | Value::Ident(_) | Value::Block(_) | Value::List(_) => {
            Err(CalcError::InvalidOperation(format!(
                "cannot `{op}` a complex number, bare Unit, identifier, or block"
            )))
        }
    })?;
    stack.push(out);
    Ok(())
}

fn pop_frac_denom(stack: &mut Vec<Value>, op: &str) -> Result<u32, CalcError> {
    let v = pop1(stack, op)?;
    match v {
        Value::Scalar(n) if n.is_integer() && !n.is_negative() => {
            let d = n
                .to_u64_exact()
                .and_then(|v| u32::try_from(v).ok())
                .ok_or(CalcError::Overflow)?;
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

fn const_qty(val: Number, unit_str: &str) -> Result<Value, CalcError> {
    let mut tokens = lexer::tokenize(unit_str)?;
    match tokens.pop() {
        Some(Token::Unit(u)) if tokens.is_empty() => Ok(Value::Quantity(val, u)),
        _ => Err(CalcError::InvalidOperation(format!(
            "invalid constant unit `{unit_str}`"
        ))),
    }
}

fn pop_stack_level(stack: &mut Vec<Value>, op: &str) -> Result<usize, CalcError> {
    let idx_val = pop1(stack, op)?;
    let level = match idx_val {
        Value::Scalar(n) if n.is_integer() && n.is_positive() => {
            let u = n.to_u64_exact().ok_or(CalcError::Overflow)?;
            usize::try_from(u).map_err(|_| CalcError::Overflow)?
        }
        _ => {
            return Err(CalcError::InvalidOperation(format!(
                "`{op}` requires a positive integer stack level (1 = top)"
            )));
        }
    };
    if level > stack.len() {
        return Err(CalcError::StackUnderflow {
            op: op.into(),
            needed: level,
            available: stack.len(),
        });
    }
    Ok(level)
}

fn eval_pct(base: &Value, pct: Value) -> Result<Value, CalcError> {
    if matches!(base, Value::List(_)) || matches!(pct, Value::List(_)) {
        return broadcast_binary(base.clone(), pct, "pct", &|b, p| eval_pct(&b, p));
    }
    let p = match pct {
        Value::Scalar(n) => n,
        _ => {
            return Err(CalcError::InvalidOperation(
                "`pct` expects a dimensionless percentage scalar on top of the stack".into(),
            ));
        }
    };
    let factor = p.checked_div(&Number::from_i64(100))?;
    match base {
        Value::Scalar(b) => Ok(Value::Scalar(b.checked_mul(&factor)?)),
        Value::Quantity(b, u) => {
            reject_affine_temp(u, "pct")?;
            Ok(Value::Quantity(b.checked_mul(&factor)?, u.clone()))
        }
        Value::Complex(_) | Value::Unit(_) | Value::Ident(_) | Value::Block(_) | Value::List(_) => {
            Err(CalcError::InvalidOperation(
                "cannot compute `pct` of a complex number, bare unit, identifier, or block".into(),
            ))
        }
    }
}

fn eval_pct_chg(old: Value, new: Value) -> Result<Value, CalcError> {
    if matches!(old, Value::List(_)) || matches!(new, Value::List(_)) {
        return broadcast_binary(old, new, "pctchg", &eval_pct_chg);
    }
    let (a, b) = extract_compatible_pair(old, new, "pctchg")?;
    if a.is_zero() {
        return Err(CalcError::DivisionByZero);
    }
    let diff = b.checked_sub(&a)?;
    let ratio = diff.checked_div(&a)?;
    Ok(Value::Scalar(ratio.checked_mul(&Number::from_i64(100))?))
}

fn eval_pct_tot(total: Value, part: Value) -> Result<Value, CalcError> {
    if matches!(total, Value::List(_)) || matches!(part, Value::List(_)) {
        return broadcast_binary(total, part, "pcttot", &eval_pct_tot);
    }
    let (tot, p) = extract_compatible_pair(total, part, "pcttot")?;
    if tot.is_zero() {
        return Err(CalcError::DivisionByZero);
    }
    let ratio = p.checked_div(&tot)?;
    Ok(Value::Scalar(ratio.checked_mul(&Number::from_i64(100))?))
}

fn extract_compatible_pair(
    lhs: Value,
    rhs: Value,
    op: &'static str,
) -> Result<(Number, Number), CalcError> {
    match (lhs, rhs) {
        (Value::Scalar(a), Value::Scalar(b)) => Ok((a, b)),
        (Value::Quantity(a, ua), Value::Quantity(b, ub)) => {
            if ua.dim != ub.dim {
                return Err(CalcError::DimensionMismatch {
                    op,
                    lhs: ua.dim,
                    rhs: ub.dim,
                });
            }
            reject_affine_temp(&ua, op)?;
            reject_affine_temp(&ub, op)?;
            let b_conv = ub.convert_value(&b, &ua)?;
            Ok((a, b_conv))
        }
        (Value::Quantity(_, ua), Value::Scalar(_)) => Err(CalcError::DimensionMismatch {
            op,
            lhs: ua.dim,
            rhs: Dimension::ZERO,
        }),
        (Value::Scalar(_), Value::Quantity(_, ub)) => Err(CalcError::DimensionMismatch {
            op,
            lhs: Dimension::ZERO,
            rhs: ub.dim,
        }),
        _ => Err(CalcError::InvalidOperation(format!(
            "`{op}` requires scalars or dimensionally compatible quantities"
        ))),
    }
}

fn eval_cbrt(v: Value) -> Result<Value, CalcError> {
    broadcast_unary(v, &|v| match v {
        Value::Scalar(n) => Ok(Value::Scalar(n.cbrt()?)),
        Value::Complex(z) => Ok(Value::from_complex(z.cbrt()?)),
        Value::Quantity(n, u) => {
            reject_affine_temp(&u, "cbrt")?;
            let root_n = n.cbrt()?;
            let (scale_adj, new_u) = u.cbrt()?;
            let r = root_n.checked_mul(&scale_adj)?;
            Ok(Value::Quantity(r, new_u))
        }
        Value::Unit(u) => {
            let (scale_adj, new_u) = u.cbrt()?;
            if !scale_adj.is_one() {
                return Err(CalcError::InvalidOperation(
                    "cannot take cbrt of a bare unit with a non-unitary scale factor; attach a value first"
                        .into(),
                ));
            }
            Ok(Value::Unit(new_u))
        }
        Value::Ident(_) | Value::Block(_) | Value::List(_) => Err(CalcError::InvalidOperation(
            "cannot take cbrt of an identifier or block".into(),
        )),
    })
}

fn eval_logn(x: Value, base: Value) -> Result<Value, CalcError> {
    if matches!(x, Value::List(_)) || matches!(base, Value::List(_)) {
        return broadcast_binary(x, base, "logn", &eval_logn);
    }
    match (x, base) {
        (Value::Scalar(xv), Value::Scalar(bv)) => match xv.log_base(&bv) {
            Ok(res) => Ok(Value::Scalar(res)),
            Err(CalcError::MathDomainError(_)) => {
                let z = Complex::from_real(xv).log_base(&Complex::from_real(bv))?;
                Ok(Value::from_complex(z))
            }
            Err(e) => Err(e),
        },
        (Value::Complex(xz), Value::Scalar(bv)) => {
            Ok(Value::from_complex(xz.log_base(&Complex::from_real(bv))?))
        }
        (Value::Scalar(xv), Value::Complex(bz)) => {
            Ok(Value::from_complex(Complex::from_real(xv).log_base(&bz)?))
        }
        (Value::Complex(xz), Value::Complex(bz)) => Ok(Value::from_complex(xz.log_base(&bz)?)),
        _ => Err(CalcError::InvalidOperation(
            "`logn` requires dimensionless scalars or complex numbers (x base logn)".into(),
        )),
    }
}

fn extract_nk(n_val: Value, k_val: Value, op: &str) -> Result<(u64, u64), CalcError> {
    let n = match n_val {
        Value::Scalar(v) if v.is_integer() && !v.is_negative() => {
            v.to_u64_exact().ok_or(CalcError::Overflow)?
        }
        _ => {
            return Err(CalcError::InvalidOperation(format!(
                "`{op}` requires non-negative integer arguments (n k {op})"
            )));
        }
    };
    let k = match k_val {
        Value::Scalar(v) if v.is_integer() && !v.is_negative() => {
            v.to_u64_exact().ok_or(CalcError::Overflow)?
        }
        _ => {
            return Err(CalcError::InvalidOperation(format!(
                "`{op}` requires non-negative integer arguments (n k {op})"
            )));
        }
    };
    if n > MAX_FACTORIAL_N {
        return Err(CalcError::Overflow);
    }
    if k > n {
        return Err(CalcError::MathDomainError(format!(
            "`{op}` requires 0 <= k <= n"
        )));
    }
    Ok((n, k))
}

fn eval_comb(n_val: Value, k_val: Value) -> Result<Value, CalcError> {
    let (n, k) = extract_nk(n_val, k_val, "comb")?;
    let k = k.min(n - k);
    let mut acc = UBig::ONE;
    for i in 1..=k {
        acc = (acc * UBig::from(n - k + i)) / UBig::from(i);
    }
    Ok(Value::Scalar(Number::from_ubig(acc)?))
}

fn eval_perm(n_val: Value, k_val: Value) -> Result<Value, CalcError> {
    let (n, k) = extract_nk(n_val, k_val, "perm")?;
    let mut acc = UBig::ONE;
    for i in (n - k + 1)..=n {
        acc *= UBig::from(i);
    }
    Ok(Value::Scalar(Number::from_ubig(acc)?))
}

fn eval_min2_max2(a: Value, b: Value, take_max: bool) -> Result<Value, CalcError> {
    let op = if take_max { "max2" } else { "min2" };
    if matches!(a, Value::List(_)) || matches!(b, Value::List(_)) {
        return broadcast_binary(a, b, op, &|x, y| eval_min2_max2(x, y, take_max));
    }
    match (a, b) {
        (Value::Scalar(x), Value::Scalar(y)) => {
            let pick_y = if take_max {
                y.cmp_numeric(&x) == Ordering::Greater
            } else {
                y.cmp_numeric(&x) == Ordering::Less
            };
            Ok(Value::Scalar(if pick_y { y } else { x }))
        }
        (Value::Quantity(x, ux), Value::Quantity(y, uy)) => {
            if ux.dim != uy.dim {
                return Err(CalcError::DimensionMismatch {
                    op,
                    lhs: ux.dim,
                    rhs: uy.dim,
                });
            }
            let y_conv = uy.convert_value(&y, &ux)?;
            let pick_y = if take_max {
                y_conv.cmp_numeric(&x) == Ordering::Greater
            } else {
                y_conv.cmp_numeric(&x) == Ordering::Less
            };
            Ok(Value::Quantity(if pick_y { y_conv } else { x }, ux))
        }
        (Value::Quantity(_, ux), Value::Scalar(_)) => Err(CalcError::DimensionMismatch {
            op,
            lhs: ux.dim,
            rhs: Dimension::ZERO,
        }),
        (Value::Scalar(_), Value::Quantity(_, uy)) => Err(CalcError::DimensionMismatch {
            op,
            lhs: Dimension::ZERO,
            rhs: uy.dim,
        }),
        _ => Err(CalcError::InvalidOperation(format!(
            "`{op}` requires scalars or dimensionally compatible quantities"
        ))),
    }
}

fn eval_clamp(x: Value, lo: Value, hi: Value) -> Result<Value, CalcError> {
    if let Value::List(xs) = x {
        let len = xs.len();
        let los = match lo {
            Value::List(ls) => {
                if ls.len() != len {
                    return Err(CalcError::InvalidOperation(format!(
                        "`clamp` requires lists of equal length (got {len} and {})",
                        ls.len()
                    )));
                }
                ls
            }
            other => vec![other; len],
        };
        let his = match hi {
            Value::List(hs) => {
                if hs.len() != len {
                    return Err(CalcError::InvalidOperation(format!(
                        "`clamp` requires lists of equal length (got {len} and {})",
                        hs.len()
                    )));
                }
                hs
            }
            other => vec![other; len],
        };
        let mut out = Vec::with_capacity(len);
        for ((xv, lv), hv) in xs.into_iter().zip(los).zip(his) {
            out.push(eval_clamp(xv, lv, hv)?);
        }
        return Ok(Value::List(out));
    }
    match (x, lo, hi) {
        (Value::Scalar(xv), Value::Scalar(lv), Value::Scalar(hv)) => {
            if lv.cmp_numeric(&hv) == Ordering::Greater {
                return Err(CalcError::InvalidOperation(
                    "`clamp` requires lo <= hi".into(),
                ));
            }
            let out = if xv.cmp_numeric(&lv) == Ordering::Less {
                lv
            } else if xv.cmp_numeric(&hv) == Ordering::Greater {
                hv
            } else {
                xv
            };
            Ok(Value::Scalar(out))
        }
        (Value::Quantity(xv, ux), Value::Quantity(lv, ul), Value::Quantity(hv, uh)) => {
            if ux.dim != ul.dim {
                return Err(CalcError::DimensionMismatch {
                    op: "clamp",
                    lhs: ux.dim,
                    rhs: ul.dim,
                });
            }
            if ux.dim != uh.dim {
                return Err(CalcError::DimensionMismatch {
                    op: "clamp",
                    lhs: ux.dim,
                    rhs: uh.dim,
                });
            }
            let lv_c = ul.convert_value(&lv, &ux)?;
            let hv_c = uh.convert_value(&hv, &ux)?;
            if lv_c.cmp_numeric(&hv_c) == Ordering::Greater {
                return Err(CalcError::InvalidOperation(
                    "`clamp` requires lo <= hi".into(),
                ));
            }
            let out = if xv.cmp_numeric(&lv_c) == Ordering::Less {
                lv_c
            } else if xv.cmp_numeric(&hv_c) == Ordering::Greater {
                hv_c
            } else {
                xv
            };
            Ok(Value::Quantity(out, ux))
        }
        _ => Err(CalcError::InvalidOperation(
            "`clamp` requires three scalars or three dimensionally compatible quantities".into(),
        )),
    }
}

fn eval_rand() -> Number {
    // 53-bit uniform sample in [0, 1) using OS-seeded RandomState (no external crate).
    let bits = RandomState::new().hash_one(0u64) >> 11;
    Number::from_ratio(bits as i64, 1u64 << 53)
}

fn eval_is_prime(v: Value) -> Result<Value, CalcError> {
    let n = match v {
        Value::Scalar(num) if num.is_integer() => {
            if num.is_negative() {
                return Ok(Value::Scalar(Number::zero()));
            }
            num.to_u64_exact().ok_or(CalcError::Overflow)?
        }
        _ => {
            return Err(CalcError::InvalidOperation(
                "`isprime` requires an integer scalar".into(),
            ));
        }
    };
    let ans = if is_prime_u64(n) {
        Number::one()
    } else {
        Number::zero()
    };
    Ok(Value::Scalar(ans))
}

fn eval_factor(v: Value) -> Result<Vec<u64>, CalcError> {
    let n = match v {
        Value::Scalar(num) if num.is_integer() && num.is_positive() => {
            num.to_u64_exact().ok_or(CalcError::Overflow)?
        }
        _ => {
            return Err(CalcError::InvalidOperation(
                "`factor` requires an integer >= 2".into(),
            ));
        }
    };
    if n < 2 {
        return Err(CalcError::MathDomainError(
            "`factor` requires an integer >= 2".into(),
        ));
    }
    let mut factors = Vec::new();
    factor_u64(n, &mut factors);
    factors.sort_unstable();
    Ok(factors)
}

fn mod_mul(a: u64, b: u64, m: u64) -> u64 {
    ((u128::from(a) * u128::from(b)) % u128::from(m)) as u64
}

fn mod_pow(mut base: u64, mut exp: u64, m: u64) -> u64 {
    let mut res = 1u64;
    base %= m;
    while exp > 0 {
        if exp & 1 == 1 {
            res = mod_mul(res, base, m);
        }
        base = mod_mul(base, base, m);
        exp >>= 1;
    }
    res
}

/// Deterministic Miller-Rabin primality test exact for all `u64`.
fn is_prime_u64(n: u64) -> bool {
    if n < 2 {
        return false;
    }
    for &p in &[2u64, 3, 5, 7, 11, 13, 17, 19, 23, 29, 31, 37] {
        if n == p {
            return true;
        }
        if n.is_multiple_of(p) {
            return false;
        }
    }
    let d = (n - 1) >> (n - 1).trailing_zeros();
    let s = (n - 1).trailing_zeros();
    for &a in &[2u64, 325, 9375, 28178, 450775, 9780504, 1795265022] {
        if a.is_multiple_of(n) {
            continue;
        }
        let mut x = mod_pow(a, d, n);
        if x == 1 || x == n - 1 {
            continue;
        }
        let mut composite = true;
        for _ in 1..s {
            x = mod_mul(x, x, n);
            if x == n - 1 {
                composite = false;
                break;
            }
        }
        if composite {
            return false;
        }
    }
    true
}

fn gcd_u64(mut a: u64, mut b: u64) -> u64 {
    while b != 0 {
        let t = a % b;
        a = b;
        b = t;
    }
    a
}

fn pollard_rho(n: u64) -> u64 {
    if n.is_multiple_of(2) {
        return 2;
    }
    for c in 1u64.. {
        let f = |x: u64| (mod_mul(x, x, n) + c) % n;
        let mut x = 2u64;
        let mut y = 2u64;
        let mut d = 1u64;
        while d == 1 {
            x = f(x);
            y = f(f(y));
            d = gcd_u64(x.abs_diff(y), n);
        }
        if d != n {
            return d;
        }
    }
    n
}

fn factor_u64(mut n: u64, out: &mut Vec<u64>) {
    for &p in &[2u64, 3, 5, 7, 11, 13, 17, 19, 23, 29, 31, 37] {
        while n.is_multiple_of(p) {
            out.push(p);
            n /= p;
        }
    }
    if n == 1 {
        return;
    }
    if is_prime_u64(n) {
        out.push(n);
        return;
    }
    let d = pollard_rho(n);
    factor_u64(d, out);
    factor_u64(n / d, out);
}

fn eval_to_hms(v: Value) -> Result<Value, CalcError> {
    let val = match v {
        Value::Scalar(n) => n,
        Value::Quantity(n, u) => {
            if u.dim == Dimension::TIME {
                let hr = registry::lookup("hr").unwrap();
                u.convert_value(&n, &hr)?
            } else if u.dim == Dimension::ANGLE {
                let deg = registry::lookup("deg").unwrap();
                u.convert_value(&n, &deg)?
            } else {
                return Err(CalcError::InvalidOperation(
                    "`->hms` expects a scalar, time quantity, or angle quantity".into(),
                ));
            }
        }
        _ => {
            return Err(CalcError::InvalidOperation(
                "`->hms` expects a scalar, time quantity, or angle quantity".into(),
            ));
        }
    };

    let neg = val.is_negative();
    let mag = val.abs();
    let hours = mag.floor()?;
    let rem_min = mag
        .checked_sub(&hours)?
        .checked_mul(&Number::from_i64(60))?;
    let mins = rem_min.floor()?;
    let secs = rem_min
        .checked_sub(&mins)?
        .checked_mul(&Number::from_i64(60))?;

    // Pack as H + M/100 + S/10000 (classic HP H.MMSSss format).
    let packed = hours
        .checked_add(&mins.checked_div(&Number::from_i64(100))?)?
        .checked_add(&secs.checked_div(&Number::from_i64(10_000))?)?;
    Ok(Value::Scalar(if neg { packed.neg() } else { packed }))
}

fn eval_from_hms(v: Value) -> Result<Value, CalcError> {
    let val = match v {
        Value::Scalar(n) => n,
        _ => {
            return Err(CalcError::InvalidOperation(
                "`hms->` expects a packed H.MMSS scalar".into(),
            ));
        }
    };
    let neg = val.is_negative();
    let mag = val.abs();
    let hours = mag.floor()?;
    let frac = mag.checked_sub(&hours)?;
    let mm_ss = frac.checked_mul(&Number::from_i64(100))?;
    let mins = mm_ss.floor()?;
    let secs = mm_ss
        .checked_sub(&mins)?
        .checked_mul(&Number::from_i64(100))?;

    let dec = hours
        .checked_add(&mins.checked_div(&Number::from_i64(60))?)?
        .checked_add(&secs.checked_div(&Number::from_i64(3600))?)?;
    Ok(Value::Scalar(if neg { dec.neg() } else { dec }))
}

pub(super) fn require_real_scalar(v: Value, op: &str) -> Result<Number, CalcError> {
    match v {
        Value::Scalar(n) => Ok(n),
        _ => Err(CalcError::InvalidOperation(format!(
            "`{op}` requires real dimensionless scalar argument(s)"
        ))),
    }
}

fn pop4_scalars(
    stack: &mut Vec<Value>,
    op: &str,
) -> Result<(Number, Number, Number, Number), CalcError> {
    if stack.len() < 4 {
        return Err(CalcError::StackUnderflow {
            op: op.into(),
            needed: 4,
            available: stack.len(),
        });
    }
    let d = require_real_scalar(stack.pop().expect("len >= 4"), op)?;
    let c = require_real_scalar(stack.pop().expect("len >= 4"), op)?;
    let b = require_real_scalar(stack.pop().expect("len >= 4"), op)?;
    let a = require_real_scalar(stack.pop().expect("len >= 4"), op)?;
    Ok((a, b, c, d))
}

fn collect_scalar_cash_flows(
    items: Vec<Value>,
    op: &str,
    min_flows: usize,
) -> Result<Vec<Number>, CalcError> {
    if items.len() < min_flows {
        return Err(CalcError::InvalidOperation(format!(
            "`{op}` requires a list with at least {min_flows} cash flow(s) (got {})",
            items.len()
        )));
    }
    let mut flows = Vec::with_capacity(items.len());
    for v in items {
        flows.push(require_real_scalar(v, op)?);
    }
    Ok(flows)
}

fn pop_numerical_args(
    stack: &mut Vec<Value>,
    op: &str,
) -> Result<(Number, Number, String), CalcError> {
    if stack.len() < 3 {
        return Err(CalcError::StackUnderflow {
            op: op.into(),
            needed: 3,
            available: stack.len(),
        });
    }
    let block_val = stack.pop().expect("len >= 3");
    let b_val = stack.pop().expect("len >= 3");
    let a_val = stack.pop().expect("len >= 3");
    let body = match block_val {
        Value::Block(body) => body,
        _ => {
            return Err(CalcError::InvalidOperation(format!(
                "`{op}` expects `a b {{f}}` with a quoted block on top of the stack"
            )));
        }
    };
    let a = require_real_scalar(a_val, op)?;
    let b = require_real_scalar(b_val, op)?;
    Ok((a, b, body))
}

fn eval_block_scalar(
    ctx: &EvalCtx<'_>,
    tokens: &[Token],
    x: &Number,
    op: &str,
) -> Result<Number, CalcError> {
    if ctx.call_depth >= MAX_CALL_DEPTH {
        return Err(CalcError::InvalidOperation(
            "macro call depth limit exceeded".into(),
        ));
    }
    let mut sub = EvalCtx {
        stack: vec![Value::Scalar(x.clone())],
        vars: ctx.vars.clone(),
        config_macros: ctx.config_macros,
        last_x: None,
        opts: ctx.opts,
        angle_mode: ctx.angle_mode,
        call_depth: ctx.call_depth + 1,
        steps: 0,
        block_computed: false,
        read_only: true,
    };
    for tok in tokens {
        apply_token(&mut sub, tok.clone())?;
    }
    if sub.stack.len() != 1 {
        return Err(CalcError::InvalidOperation(format!(
            "`{op}` block must produce exactly 1 real scalar, left {} item(s)",
            sub.stack.len()
        )));
    }
    match sub.stack.pop().expect("len == 1") {
        Value::Scalar(y) => Ok(y),
        Value::Complex(_) => Err(CalcError::MathDomainError(format!(
            "`{op}` block produced a complex value; expected a real scalar"
        ))),
        _ => Err(CalcError::InvalidOperation(format!(
            "`{op}` block must produce a real scalar"
        ))),
    }
}
