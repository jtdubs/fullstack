use super::{EvalCtx, Value};
use crate::error::CalcError;
use crate::lexer::{self, Token};
use crate::number::Number;
use crate::units::Dimension;

use super::ops::{
    apply_token, eval_add_sub, eval_mul_div, eval_sqrt, pop1, pop2, reject_affine_temp,
    require_int_i128, require_real_scalar,
};

const MAX_CALL_DEPTH: usize = 32;
const MAX_LIST_LEN: usize = 100_000;
const MAX_HIGHER_ORDER_STEPS: usize = 200_000;

pub(super) fn pop_list(stack: &mut Vec<Value>, op: &str) -> Result<Vec<Value>, CalcError> {
    match pop1(stack, op)? {
        Value::List(items) => Ok(items),
        _ => Err(CalcError::InvalidOperation(format!(
            "`{op}` requires a list (e.g. `[1 2 3]`)"
        ))),
    }
}

pub(super) fn pop_block(stack: &mut Vec<Value>, op: &str) -> Result<String, CalcError> {
    match pop1(stack, op)? {
        Value::Block(body) => Ok(body),
        _ => Err(CalcError::InvalidOperation(format!(
            "`{op}` expects a quoted block (e.g. `{{2 *}}`) on top of the stack"
        ))),
    }
}

pub(super) fn broadcast_unary<F>(val: Value, f: &F) -> Result<Value, CalcError>
where
    F: Fn(Value) -> Result<Value, CalcError>,
{
    match val {
        Value::List(items) => {
            let mut out = Vec::with_capacity(items.len());
            for item in items {
                out.push(broadcast_unary(item, f)?);
            }
            Ok(Value::List(out))
        }
        other => f(other),
    }
}

pub(super) fn broadcast_binary<F>(
    lhs: Value,
    rhs: Value,
    op: &str,
    f: &F,
) -> Result<Value, CalcError>
where
    F: Fn(Value, Value) -> Result<Value, CalcError>,
{
    match (lhs, rhs) {
        (Value::List(xs), Value::List(ys)) => {
            if xs.len() != ys.len() {
                return Err(CalcError::InvalidOperation(format!(
                    "`{op}` requires lists of equal length (got {} and {})",
                    xs.len(),
                    ys.len()
                )));
            }
            let mut out = Vec::with_capacity(xs.len());
            for (x, y) in xs.into_iter().zip(ys) {
                out.push(broadcast_binary(x, y, op, f)?);
            }
            Ok(Value::List(out))
        }
        (Value::List(xs), r) => {
            let mut out = Vec::with_capacity(xs.len());
            for x in xs {
                out.push(broadcast_binary(x, r.clone(), op, f)?);
            }
            Ok(Value::List(out))
        }
        (l, Value::List(ys)) => {
            let mut out = Vec::with_capacity(ys.len());
            for y in ys {
                out.push(broadcast_binary(l.clone(), y, op, f)?);
            }
            Ok(Value::List(out))
        }
        (l, r) => f(l, r),
    }
}

pub(super) fn eval_list_literal(ctx: &EvalCtx<'_>, tokens: Vec<Token>) -> Result<Value, CalcError> {
    if ctx.call_depth >= MAX_CALL_DEPTH {
        return Err(CalcError::InvalidOperation(
            "list nesting depth limit exceeded".into(),
        ));
    }
    let mut sub = EvalCtx {
        stack: Vec::new(),
        vars: ctx.vars.clone(),
        config_macros: ctx.config_macros,
        last_x: ctx.last_x.clone(),
        opts: ctx.opts,
        angle_mode: ctx.angle_mode,
        call_depth: ctx.call_depth + 1,
        steps: 0,
        block_computed: false,
        read_only: true,
    };
    for tok in tokens {
        apply_token(&mut sub, tok)?;
    }
    Ok(Value::List(sub.stack))
}

// --- Stack <-> List bridges ---

pub(super) fn op_pack(stack: &mut Vec<Value>) {
    let items = std::mem::take(stack);
    stack.push(Value::List(items));
}

pub(super) fn op_to_list(stack: &mut Vec<Value>) -> Result<(), CalcError> {
    let count_val = pop1(stack, "->list")?;
    let count_i = require_int_i128(count_val, "->list")?;
    if count_i < 0 {
        return Err(CalcError::InvalidOperation(
            "`->list` requires a non-negative integer count".into(),
        ));
    }
    let count = usize::try_from(count_i).map_err(|_| CalcError::Overflow)?;
    if count > stack.len() {
        return Err(CalcError::StackUnderflow {
            op: "->list".into(),
            needed: count,
            available: stack.len(),
        });
    }
    let split = stack.len() - count;
    let items: Vec<Value> = stack.drain(split..).collect();
    stack.push(Value::List(items));
    Ok(())
}

pub(super) fn op_unpack(stack: &mut Vec<Value>) -> Result<(), CalcError> {
    let items = pop_list(stack, "unpack")?;
    stack.extend(items);
    Ok(())
}

// --- Vector operations ---

pub(super) fn op_dot(stack: &mut Vec<Value>) -> Result<(), CalcError> {
    let (lhs, rhs) = pop2(stack, "dot")?;
    let (xs, ys) = match (lhs, rhs) {
        (Value::List(xs), Value::List(ys)) => (xs, ys),
        _ => {
            return Err(CalcError::InvalidOperation(
                "`dot` requires two lists".into(),
            ));
        }
    };
    if xs.len() != ys.len() {
        return Err(CalcError::InvalidOperation(format!(
            "`dot` requires lists of equal length (got {} and {})",
            xs.len(),
            ys.len()
        )));
    }
    if xs.is_empty() {
        stack.push(Value::Scalar(Number::zero()));
        return Ok(());
    }
    let mut acc: Option<Value> = None;
    for (x, y) in xs.into_iter().zip(ys) {
        if matches!(
            x,
            Value::Unit(_) | Value::Ident(_) | Value::Block(_) | Value::List(_)
        ) || matches!(
            y,
            Value::Unit(_) | Value::Ident(_) | Value::Block(_) | Value::List(_)
        ) {
            return Err(CalcError::InvalidOperation(
                "`dot` requires numeric or quantity elements".into(),
            ));
        }
        // Hermitian inner product: conjugate left operand when complex.
        let x_conj = match x {
            Value::Complex(z) => Value::from_complex(z.conj()),
            other => other,
        };
        let prod = eval_mul_div(x_conj, y, false)?;
        acc = Some(match acc {
            None => prod,
            Some(prev) => eval_add_sub(prev, prod, false)?,
        });
    }
    stack.push(acc.expect("non-empty"));
    Ok(())
}

pub(super) fn op_cross(stack: &mut Vec<Value>) -> Result<(), CalcError> {
    let (lhs, rhs) = pop2(stack, "cross")?;
    let (xs, ys) = match (lhs, rhs) {
        (Value::List(xs), Value::List(ys)) => (xs, ys),
        _ => {
            return Err(CalcError::InvalidOperation(
                "`cross` requires two 3-element lists".into(),
            ));
        }
    };
    if xs.len() != 3 || ys.len() != 3 {
        return Err(CalcError::InvalidOperation(format!(
            "`cross` requires two 3-element lists (got {} and {})",
            xs.len(),
            ys.len()
        )));
    }
    for v in xs.iter().chain(ys.iter()) {
        if matches!(
            v,
            Value::Unit(_) | Value::Ident(_) | Value::Block(_) | Value::List(_)
        ) {
            return Err(CalcError::InvalidOperation(
                "`cross` requires numeric or quantity elements".into(),
            ));
        }
    }
    let c0 = eval_add_sub(
        eval_mul_div(xs[1].clone(), ys[2].clone(), false)?,
        eval_mul_div(xs[2].clone(), ys[1].clone(), false)?,
        true,
    )?;
    let c1 = eval_add_sub(
        eval_mul_div(xs[2].clone(), ys[0].clone(), false)?,
        eval_mul_div(xs[0].clone(), ys[2].clone(), false)?,
        true,
    )?;
    let c2 = eval_add_sub(
        eval_mul_div(xs[0].clone(), ys[1].clone(), false)?,
        eval_mul_div(xs[1].clone(), ys[0].clone(), false)?,
        true,
    )?;
    stack.push(Value::List(vec![c0, c1, c2]));
    Ok(())
}

pub(super) fn compute_mag(items: &[Value]) -> Result<Value, CalcError> {
    if items.is_empty() {
        return Ok(Value::Scalar(Number::zero()));
    }
    let mut acc: Option<Value> = None;
    for item in items {
        let sq = match item {
            Value::Scalar(n) => Value::Scalar(n.checked_mul(n)?),
            Value::Complex(z) => {
                let re2 = z.re.checked_mul(&z.re)?;
                let im2 = z.im.checked_mul(&z.im)?;
                Value::Scalar(re2.checked_add(&im2)?)
            }
            Value::Quantity(n, u) => {
                reject_affine_temp(u, "mag")?;
                let n2 = n.checked_mul(n)?;
                let u2 = u.powi(2)?;
                if u2.dim.is_zero() {
                    Value::Scalar(n2)
                } else {
                    Value::Quantity(n2, u2)
                }
            }
            _ => {
                return Err(CalcError::InvalidOperation(
                    "`mag` requires numeric or quantity elements".into(),
                ));
            }
        };
        acc = Some(match acc {
            None => sq,
            Some(prev) => eval_add_sub(prev, sq, false)?,
        });
    }
    eval_sqrt(acc.expect("non-empty"))
}

pub(super) fn op_mag(stack: &mut Vec<Value>) -> Result<(), CalcError> {
    let items = pop_list(stack, "mag")?;
    let m = compute_mag(&items)?;
    stack.push(m);
    Ok(())
}

pub(super) fn op_normalize(stack: &mut Vec<Value>) -> Result<(), CalcError> {
    let items = pop_list(stack, "normalize")?;
    if items.is_empty() {
        return Err(CalcError::InvalidOperation(
            "cannot normalize an empty list".into(),
        ));
    }
    let m = compute_mag(&items)?;
    let is_zero = match &m {
        Value::Scalar(n) | Value::Quantity(n, _) => n.is_zero(),
        _ => false,
    };
    if is_zero {
        return Err(CalcError::DivisionByZero);
    }
    let out = eval_mul_div(Value::List(items), m, true)?;
    stack.push(out);
    Ok(())
}

// --- List manipulation & generators ---

pub(super) fn op_len(stack: &mut Vec<Value>) -> Result<(), CalcError> {
    let items = pop_list(stack, "len")?;
    stack.push(Value::Scalar(Number::from_usize(items.len())));
    Ok(())
}

fn resolve_index(idx: i128, len: usize) -> Option<usize> {
    let len_i = len as i128;
    let resolved = if idx < 0 { len_i + idx } else { idx };
    if resolved < 0 || resolved >= len_i {
        None
    } else {
        usize::try_from(resolved).ok()
    }
}

fn clamp_slice_bound(idx: i128, len: usize) -> usize {
    let len_i = len as i128;
    let resolved = if idx < 0 { len_i + idx } else { idx };
    if resolved <= 0 {
        0
    } else if resolved >= len_i {
        len
    } else {
        resolved as usize
    }
}

pub(super) fn op_nth(stack: &mut Vec<Value>) -> Result<(), CalcError> {
    let (list_val, idx_val) = pop2(stack, "nth")?;
    let items = match list_val {
        Value::List(items) => items,
        _ => {
            return Err(CalcError::InvalidOperation(
                "`nth` expects `list idx`".into(),
            ));
        }
    };
    let idx = require_int_i128(idx_val, "nth")?;
    let pos = resolve_index(idx, items.len()).ok_or_else(|| {
        CalcError::InvalidOperation(format!(
            "index {idx} out of bounds for list of length {}",
            items.len()
        ))
    })?;
    stack.push(items[pos].clone());
    Ok(())
}

pub(super) fn op_slice(stack: &mut Vec<Value>) -> Result<(), CalcError> {
    if stack.len() < 3 {
        return Err(CalcError::StackUnderflow {
            op: "slice".into(),
            needed: 3,
            available: stack.len(),
        });
    }
    let end_val = stack.pop().expect("len >= 3");
    let start_val = stack.pop().expect("len >= 3");
    let list_val = stack.pop().expect("len >= 3");
    let items = match list_val {
        Value::List(items) => items,
        _ => {
            return Err(CalcError::InvalidOperation(
                "`slice` expects `list start end`".into(),
            ));
        }
    };
    let start_i = require_int_i128(start_val, "slice")?;
    let end_i = require_int_i128(end_val, "slice")?;
    let start = clamp_slice_bound(start_i, items.len());
    let end = clamp_slice_bound(end_i, items.len());
    let sub = if start >= end {
        Vec::new()
    } else {
        items[start..end].to_vec()
    };
    stack.push(Value::List(sub));
    Ok(())
}

pub(super) fn op_concat(stack: &mut Vec<Value>) -> Result<(), CalcError> {
    let (lhs, rhs) = pop2(stack, "concat")?;
    let (mut xs, ys) = match (lhs, rhs) {
        (Value::List(xs), Value::List(ys)) => (xs, ys),
        _ => {
            return Err(CalcError::InvalidOperation(
                "`concat` requires two lists".into(),
            ));
        }
    };
    if xs.len().saturating_add(ys.len()) > MAX_LIST_LEN {
        return Err(CalcError::InvalidOperation(format!(
            "resulting list exceeds maximum length of {MAX_LIST_LEN}"
        )));
    }
    xs.extend(ys);
    stack.push(Value::List(xs));
    Ok(())
}

pub(super) fn op_append(stack: &mut Vec<Value>) -> Result<(), CalcError> {
    let (list_val, elem) = pop2(stack, "append")?;
    let mut items = match list_val {
        Value::List(items) => items,
        _ => {
            return Err(CalcError::InvalidOperation(
                "`append` expects `list value`".into(),
            ));
        }
    };
    if items.len() >= MAX_LIST_LEN {
        return Err(CalcError::InvalidOperation(format!(
            "list exceeds maximum length of {MAX_LIST_LEN}"
        )));
    }
    items.push(elem);
    stack.push(Value::List(items));
    Ok(())
}

pub(super) fn op_rev_list(stack: &mut Vec<Value>) -> Result<(), CalcError> {
    let mut items = pop_list(stack, "lrev")?;
    items.reverse();
    stack.push(Value::List(items));
    Ok(())
}

pub(super) fn op_sort(stack: &mut Vec<Value>) -> Result<(), CalcError> {
    let items = pop_list(stack, "sort")?;
    if items.len() <= 1 {
        stack.push(Value::List(items));
        return Ok(());
    }
    // Build sortable (key, original_value) pairs, converting compatible quantities to the
    // first element's unit while preserving original units in the sorted output.
    let mut keyed: Vec<(Number, Value)> = Vec::with_capacity(items.len());
    match &items[0] {
        Value::Scalar(_) => {
            for item in items {
                match &item {
                    Value::Scalar(n) => keyed.push((n.clone(), item)),
                    Value::Quantity(_, u) => {
                        return Err(CalcError::DimensionMismatch {
                            op: "sort",
                            lhs: Dimension::ZERO,
                            rhs: u.dim,
                        });
                    }
                    _ => {
                        return Err(CalcError::InvalidOperation(
                            "`sort` requires homogeneous real scalars or compatible quantities"
                                .into(),
                        ));
                    }
                }
            }
        }
        Value::Quantity(_, u0) => {
            let u0 = u0.clone();
            for item in items {
                match &item {
                    Value::Quantity(n, u) => {
                        if u.dim != u0.dim {
                            return Err(CalcError::DimensionMismatch {
                                op: "sort",
                                lhs: u0.dim,
                                rhs: u.dim,
                            });
                        }
                        let conv = u.convert_value(n, &u0)?;
                        keyed.push((conv, item));
                    }
                    Value::Scalar(_) => {
                        return Err(CalcError::DimensionMismatch {
                            op: "sort",
                            lhs: u0.dim,
                            rhs: Dimension::ZERO,
                        });
                    }
                    _ => {
                        return Err(CalcError::InvalidOperation(
                            "`sort` requires homogeneous real scalars or compatible quantities"
                                .into(),
                        ));
                    }
                }
            }
        }
        _ => {
            return Err(CalcError::InvalidOperation(
                "`sort` requires homogeneous real scalars or compatible quantities".into(),
            ));
        }
    }
    keyed.sort_by(|(a, _), (b, _)| a.cmp_numeric(b));
    let sorted = keyed.into_iter().map(|(_, v)| v).collect();
    stack.push(Value::List(sorted));
    Ok(())
}

pub(super) fn op_cumsum(stack: &mut Vec<Value>) -> Result<(), CalcError> {
    let items = pop_list(stack, "cumsum")?;
    if items.is_empty() {
        stack.push(Value::List(Vec::new()));
        return Ok(());
    }
    let mut out = Vec::with_capacity(items.len());
    let mut iter = items.into_iter();
    let mut acc = iter.next().expect("non-empty");
    if matches!(
        acc,
        Value::Unit(_) | Value::Ident(_) | Value::Block(_) | Value::List(_)
    ) {
        return Err(CalcError::InvalidOperation(
            "`cumsum` requires numeric or quantity elements".into(),
        ));
    }
    out.push(acc.clone());
    for item in iter {
        acc = eval_add_sub(acc, item, false)?;
        out.push(acc.clone());
    }
    stack.push(Value::List(out));
    Ok(())
}

pub(super) fn op_diff(stack: &mut Vec<Value>) -> Result<(), CalcError> {
    let items = pop_list(stack, "diff")?;
    if items.len() < 2 {
        return Err(CalcError::InvalidOperation(
            "`diff` requires a list with at least 2 elements".into(),
        ));
    }
    let mut out = Vec::with_capacity(items.len() - 1);
    for pair in items.windows(2) {
        out.push(eval_add_sub(pair[1].clone(), pair[0].clone(), true)?);
    }
    stack.push(Value::List(out));
    Ok(())
}

pub(super) fn op_range(stack: &mut Vec<Value>) -> Result<(), CalcError> {
    if stack.len() < 3 {
        return Err(CalcError::StackUnderflow {
            op: "range".into(),
            needed: 3,
            available: stack.len(),
        });
    }
    let step_val = stack.pop().expect("len >= 3");
    let end_val = stack.pop().expect("len >= 3");
    let start_val = stack.pop().expect("len >= 3");

    let (start_n, end_n, step_n, unit) = match (start_val, end_val, step_val) {
        (Value::Scalar(s), Value::Scalar(e), Value::Scalar(st)) => (s, e, st, None),
        (Value::Quantity(s, us), Value::Quantity(e, ue), Value::Quantity(st, ust)) => {
            if us.dim != ue.dim {
                return Err(CalcError::DimensionMismatch {
                    op: "range",
                    lhs: us.dim,
                    rhs: ue.dim,
                });
            }
            if us.dim != ust.dim {
                return Err(CalcError::DimensionMismatch {
                    op: "range",
                    lhs: us.dim,
                    rhs: ust.dim,
                });
            }
            reject_affine_temp(&us, "range")?;
            let e_conv = ue.convert_value(&e, &us)?;
            let st_conv = ust.convert_value(&st, &us)?;
            (s, e_conv, st_conv, Some(us))
        }
        _ => {
            return Err(CalcError::InvalidOperation(
                "`range` expects `start end step` as real scalars or compatible quantities".into(),
            ));
        }
    };

    if step_n.is_zero() {
        return Err(CalcError::InvalidOperation(
            "`range` step cannot be zero".into(),
        ));
    }
    let ascending = step_n.is_positive();
    let mut out = Vec::new();
    let mut cur = start_n;
    loop {
        let keep = if ascending {
            cur.cmp_numeric(&end_n).is_lt()
        } else {
            cur.cmp_numeric(&end_n).is_gt()
        };
        if !keep {
            break;
        }
        if out.len() >= MAX_LIST_LEN {
            return Err(CalcError::InvalidOperation(format!(
                "`range` exceeds maximum length of {MAX_LIST_LEN}"
            )));
        }
        out.push(match &unit {
            Some(u) => Value::Quantity(cur.clone(), u.clone()),
            None => Value::Scalar(cur.clone()),
        });
        cur = cur.checked_add(&step_n)?;
    }
    stack.push(Value::List(out));
    Ok(())
}

pub(super) fn op_linspace(stack: &mut Vec<Value>) -> Result<(), CalcError> {
    if stack.len() < 3 {
        return Err(CalcError::StackUnderflow {
            op: "linspace".into(),
            needed: 3,
            available: stack.len(),
        });
    }
    let n_val = stack.pop().expect("len >= 3");
    let end_val = stack.pop().expect("len >= 3");
    let start_val = stack.pop().expect("len >= 3");

    let n_i = require_int_i128(n_val, "linspace")?;
    if n_i < 1 {
        return Err(CalcError::InvalidOperation(
            "`linspace` requires n >= 1".into(),
        ));
    }
    let n = usize::try_from(n_i).map_err(|_| CalcError::Overflow)?;
    if n > MAX_LIST_LEN {
        return Err(CalcError::InvalidOperation(format!(
            "`linspace` exceeds maximum length of {MAX_LIST_LEN}"
        )));
    }

    let (start_n, end_n, unit) = match (start_val, end_val) {
        (Value::Scalar(s), Value::Scalar(e)) => (s, e, None),
        (Value::Quantity(s, us), Value::Quantity(e, ue)) => {
            if us.dim != ue.dim {
                return Err(CalcError::DimensionMismatch {
                    op: "linspace",
                    lhs: us.dim,
                    rhs: ue.dim,
                });
            }
            reject_affine_temp(&us, "linspace")?;
            let e_conv = ue.convert_value(&e, &us)?;
            (s, e_conv, Some(us))
        }
        _ => {
            return Err(CalcError::InvalidOperation(
                "`linspace` expects `start end n` with real scalars or compatible quantities"
                    .into(),
            ));
        }
    };

    let wrap = |v: Number| match &unit {
        Some(u) => Value::Quantity(v, u.clone()),
        None => Value::Scalar(v),
    };

    if n == 1 {
        stack.push(Value::List(vec![wrap(start_n)]));
        return Ok(());
    }
    let span = end_n.checked_sub(&start_n)?;
    let denom = Number::from_usize(n - 1);
    let mut out = Vec::with_capacity(n);
    for i in 0..n {
        if i == 0 {
            out.push(wrap(start_n.clone()));
        } else if i == n - 1 {
            out.push(wrap(end_n.clone()));
        } else {
            let frac = Number::from_usize(i).checked_div(&denom)?;
            let val = start_n.checked_add(&span.checked_mul(&frac)?)?;
            out.push(wrap(val));
        }
    }
    stack.push(Value::List(out));
    Ok(())
}

pub(super) fn op_repeat(stack: &mut Vec<Value>) -> Result<(), CalcError> {
    let (val, n_val) = pop2(stack, "repeat")?;
    let n_i = require_int_i128(n_val, "repeat")?;
    if n_i < 0 {
        return Err(CalcError::InvalidOperation(
            "`repeat` requires a non-negative integer count".into(),
        ));
    }
    let n = usize::try_from(n_i).map_err(|_| CalcError::Overflow)?;
    if n > MAX_LIST_LEN {
        return Err(CalcError::InvalidOperation(format!(
            "`repeat` exceeds maximum length of {MAX_LIST_LEN}"
        )));
    }
    stack.push(Value::List(vec![val; n]));
    Ok(())
}

// --- Higher-order operations (map, filter, fold, reduce) ---

fn eval_isolated_step(
    ctx: &EvalCtx<'_>,
    initial_stack: Vec<Value>,
    tokens: &[Token],
    total_steps: &mut usize,
    op: &str,
) -> Result<Value, CalcError> {
    if ctx.call_depth >= MAX_CALL_DEPTH {
        return Err(CalcError::InvalidOperation(
            "macro call depth limit exceeded".into(),
        ));
    }
    let mut sub = EvalCtx {
        stack: initial_stack,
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
    *total_steps = total_steps.saturating_add(sub.steps);
    if *total_steps > MAX_HIGHER_ORDER_STEPS {
        return Err(CalcError::InvalidOperation(format!(
            "`{op}` exceeded evaluation step limit"
        )));
    }
    if sub.stack.len() != 1 {
        return Err(CalcError::InvalidOperation(format!(
            "`{op}` block must produce exactly 1 value, left {} item(s)",
            sub.stack.len()
        )));
    }
    Ok(sub.stack.pop().expect("len == 1"))
}

pub(super) fn op_map(ctx: &mut EvalCtx<'_>) -> Result<(), CalcError> {
    if ctx.stack.len() < 2 {
        return Err(CalcError::StackUnderflow {
            op: "map".into(),
            needed: 2,
            available: ctx.stack.len(),
        });
    }
    let body = pop_block(&mut ctx.stack, "map")?;
    let items = pop_list(&mut ctx.stack, "map")?;
    let tokens = lexer::tokenize(&body)?;
    let mut out = Vec::with_capacity(items.len());
    let mut total_steps = 0usize;
    for item in items {
        let res = eval_isolated_step(ctx, vec![item], &tokens, &mut total_steps, "map")?;
        out.push(res);
    }
    ctx.stack.push(Value::List(out));
    Ok(())
}

pub(super) fn op_filter(ctx: &mut EvalCtx<'_>) -> Result<(), CalcError> {
    if ctx.stack.len() < 2 {
        return Err(CalcError::StackUnderflow {
            op: "filter".into(),
            needed: 2,
            available: ctx.stack.len(),
        });
    }
    let body = pop_block(&mut ctx.stack, "filter")?;
    let items = pop_list(&mut ctx.stack, "filter")?;
    let tokens = lexer::tokenize(&body)?;
    let mut out = Vec::new();
    let mut total_steps = 0usize;
    for item in items {
        let pred =
            eval_isolated_step(ctx, vec![item.clone()], &tokens, &mut total_steps, "filter")?;
        let keep = !require_real_scalar(pred, "filter")?.is_zero();
        if keep {
            out.push(item);
        }
    }
    ctx.stack.push(Value::List(out));
    Ok(())
}

pub(super) fn op_fold(ctx: &mut EvalCtx<'_>) -> Result<(), CalcError> {
    if ctx.stack.len() < 3 {
        return Err(CalcError::StackUnderflow {
            op: "fold".into(),
            needed: 3,
            available: ctx.stack.len(),
        });
    }
    let body = pop_block(&mut ctx.stack, "fold")?;
    let init = pop1(&mut ctx.stack, "fold")?;
    let items = pop_list(&mut ctx.stack, "fold")?;
    let tokens = lexer::tokenize(&body)?;
    let mut acc = init;
    let mut total_steps = 0usize;
    for item in items {
        acc = eval_isolated_step(ctx, vec![acc, item], &tokens, &mut total_steps, "fold")?;
    }
    ctx.stack.push(acc);
    Ok(())
}

pub(super) fn op_reduce(ctx: &mut EvalCtx<'_>) -> Result<(), CalcError> {
    if ctx.stack.len() < 2 {
        return Err(CalcError::StackUnderflow {
            op: "reduce".into(),
            needed: 2,
            available: ctx.stack.len(),
        });
    }
    let body = pop_block(&mut ctx.stack, "reduce")?;
    let items = pop_list(&mut ctx.stack, "reduce")?;
    if items.is_empty() {
        return Err(CalcError::InvalidOperation(
            "`reduce` requires a non-empty list".into(),
        ));
    }
    let tokens = lexer::tokenize(&body)?;
    let mut iter = items.into_iter();
    let mut acc = iter.next().expect("non-empty");
    let mut total_steps = 0usize;
    for item in iter {
        acc = eval_isolated_step(ctx, vec![acc, item], &tokens, &mut total_steps, "reduce")?;
    }
    ctx.stack.push(acc);
    Ok(())
}
