use std::cmp::Ordering;
use std::sync::OnceLock;

use crate::error::CalcError;
use crate::number::Number;

/// Maximum iterations for Brent–Dekker root-finding.
const MAX_SOLVE_ITERS: usize = 200;

/// Maximum subintervals for global adaptive Gauss–Kronrod quadrature (at most 1 + 2*N panels).
const MAX_QUAD_SUBINTERVALS: usize = 256;

/// Convert a `Number` to its 256-bit `Approx` representation for fast, fixed-cost
/// iterative numerical work without rational denominator growth.
fn to_approx_num(n: &Number) -> Result<Number, CalcError> {
    Number::from_bigfloat(n.to_approx()?)
}

/// Bracketed Brent–Dekker root-finder on `[a, b]`.
///
/// Requires `f(a)` and `f(b)` to have opposite signs (or either endpoint to be an exact root).
/// Converges to ~1e-40 relative/absolute tolerance in 256-bit `Number` precision.
pub fn brent_solve<F>(a: &Number, b: &Number, mut f: F) -> Result<Number, CalcError>
where
    F: FnMut(&Number) -> Result<Number, CalcError>,
{
    let fa_init = f(a)?;
    if fa_init.is_zero() {
        return Ok(a.clone());
    }
    let fb_init = f(b)?;
    if fb_init.is_zero() {
        return Ok(b.clone());
    }
    if fa_init.is_negative() == fb_init.is_negative() {
        return Err(CalcError::MathDomainError(
            "solve: f(a) and f(b) must have opposite signs to bracket a root".into(),
        ));
    }

    let tol_abs = to_approx_num(&Number::from_static_decimal("1e-40"))?;
    let tol_rel = to_approx_num(&Number::from_static_decimal("1e-40"))?;
    let half = to_approx_num(&Number::from_static_decimal("0.5"))?;
    let two = to_approx_num(&Number::two())?;
    let three = to_approx_num(&Number::from_i64(3))?;
    let quarter = to_approx_num(&Number::from_static_decimal("0.25"))?;

    let mut a = to_approx_num(a)?;
    let mut b = to_approx_num(b)?;
    let mut fa = to_approx_num(&fa_init)?;
    let mut fb = to_approx_num(&fb_init)?;

    // Maintain |f(b)| <= |f(a)| so `b` is always the best current estimate.
    if fa.abs().cmp_numeric(&fb.abs()) == Ordering::Less {
        std::mem::swap(&mut a, &mut b);
        std::mem::swap(&mut fa, &mut fb);
    }

    let mut c = a.clone();
    let mut fc = fa.clone();
    let mut d = b.checked_sub(&a)?;
    let mut mflag = true;

    for _ in 0..MAX_SOLVE_ITERS {
        if fb.is_zero() {
            return Ok(b);
        }

        let tol = tol_rel.checked_mul(&b.abs())?.checked_add(&tol_abs)?;
        let span = b.checked_sub(&a)?.abs();
        if span.cmp_numeric(&tol) != Ordering::Greater {
            return Ok(b);
        }

        // Compute candidate `s` via inverse quadratic interpolation or secant method.
        let mut s =
            if fa.cmp_numeric(&fc) != Ordering::Equal && fb.cmp_numeric(&fc) != Ordering::Equal {
                // Inverse quadratic interpolation.
                let t1 = a
                    .checked_mul(&fb)?
                    .checked_mul(&fc)?
                    .checked_div(&fa.checked_sub(&fb)?.checked_mul(&fa.checked_sub(&fc)?)?)?;
                let t2 = b
                    .checked_mul(&fa)?
                    .checked_mul(&fc)?
                    .checked_div(&fb.checked_sub(&fa)?.checked_mul(&fb.checked_sub(&fc)?)?)?;
                let t3 = c
                    .checked_mul(&fa)?
                    .checked_mul(&fb)?
                    .checked_div(&fc.checked_sub(&fa)?.checked_mul(&fc.checked_sub(&fb)?)?)?;
                t1.checked_add(&t2)?.checked_add(&t3)?
            } else {
                // Secant step.
                let num = fb.checked_mul(&b.checked_sub(&a)?)?;
                let den = fb.checked_sub(&fa)?;
                b.checked_sub(&num.checked_div(&den)?)?
            };

        // Brent's acceptance conditions: fall back to bisection when interpolation is unsafe.
        let bound_lo = three
            .checked_mul(&a)?
            .checked_add(&b)?
            .checked_mul(&quarter)?;
        let (min_ab, max_ab) = if bound_lo.cmp_numeric(&b) != Ordering::Greater {
            (&bound_lo, &b)
        } else {
            (&b, &bound_lo)
        };
        let cond1 =
            s.cmp_numeric(min_ab) == Ordering::Less || s.cmp_numeric(max_ab) == Ordering::Greater;
        let sb_abs = s.checked_sub(&b)?.abs();
        let bc_abs = b.checked_sub(&c)?.abs();
        let cd_abs = c.checked_sub(&d)?.abs();
        let cond2 = mflag && sb_abs.cmp_numeric(&bc_abs.checked_mul(&half)?) != Ordering::Less;
        let cond3 = !mflag && sb_abs.cmp_numeric(&cd_abs.checked_mul(&half)?) != Ordering::Less;
        let cond4 = mflag && bc_abs.cmp_numeric(&tol) == Ordering::Less;
        let cond5 = !mflag && cd_abs.cmp_numeric(&tol) == Ordering::Less;

        if cond1 || cond2 || cond3 || cond4 || cond5 {
            s = a.checked_add(&b)?.checked_mul(&half)?;
            mflag = true;
        } else {
            mflag = false;
        }

        let fs = to_approx_num(&f(&s)?)?;
        d = c;
        c = b.clone();
        fc = fb.clone();

        if fa.is_negative() != fs.is_negative() {
            b = s;
            fb = fs;
        } else {
            a = s;
            fa = fs;
        }

        if fa.abs().cmp_numeric(&fb.abs()) == Ordering::Less {
            std::mem::swap(&mut a, &mut b);
            std::mem::swap(&mut fa, &mut fb);
        }

        // Extra early exit when bracket is within 2*tol.
        if b.checked_sub(&a)?
            .abs()
            .cmp_numeric(&two.checked_mul(&tol)?)
            != Ordering::Greater
            && fb.abs().cmp_numeric(&tol_abs) != Ordering::Greater
        {
            return Ok(b);
        }
    }

    Err(CalcError::MathDomainError(
        "solve: failed to converge within iteration limit".into(),
    ))
}

struct Gk15Table {
    /// Positive half-nodes sorted from 0 to 1 (8 points; index 0 is 0.0, even indices are G7 nodes).
    nodes: [Number; 8],
    /// K15 weights corresponding to `nodes`.
    k_weights: [Number; 8],
    /// G7 weights corresponding to even indices `0, 2, 4, 6` of `nodes`.
    g_weights: [Number; 4],
    half: Number,
    tol_abs: Number,
    tol_rel: Number,
}

static GK15: OnceLock<Gk15Table> = OnceLock::new();

fn gk15_table() -> &'static Gk15Table {
    GK15.get_or_init(|| {
        let dec = |s: &str| {
            to_approx_num(&Number::from_static_decimal(s)).expect("valid static GK15 constant")
        };
        Gk15Table {
            nodes: [
                Number::zero(),
                dec("0.20778495500789846760068940377324491348"),
                dec("0.40584515137739716690660641207696146335"),
                dec("0.58608723546769113029414483825872959844"),
                dec("0.74153118559939443986386477328078840707"),
                dec("0.86486442335976907278971278864092620121"),
                dec("0.94910791234275852452618968404785126240"),
                dec("0.99145537112081263920685469752632851664"),
            ],
            k_weights: [
                dec("0.20948214108472782801299917489171426370"),
                dec("0.20443294007529889241416199923464908472"),
                dec("0.19035057806478540991325640242101368283"),
                dec("0.16900472663926790282658342659855028411"),
                dec("0.14065325971552591874518959051023792040"),
                dec("0.10479001032225018383987632254151801744"),
                dec("0.06309209262997855329070066318920428667"),
                dec("0.02293532201052922496373200805896959199"),
            ],
            g_weights: [
                dec("0.41795918367346938775510204081632653061"),
                dec("0.38183005050511894495036977548897513388"),
                dec("0.27970539148927666790146777142377958249"),
                dec("0.12948496616886969327061143267908201833"),
            ],
            half: dec("0.5"),
            tol_abs: dec("1e-20"),
            tol_rel: dec("1e-20"),
        }
    })
}

/// Evaluate one 15-point Gauss–Kronrod panel on `[a, b]`, returning `(k15, abs_err)`.
fn gk15_panel<F>(a: &Number, b: &Number, f: &mut F) -> Result<(Number, Number), CalcError>
where
    F: FnMut(&Number) -> Result<Number, CalcError>,
{
    let tbl = gk15_table();
    let mid = a.checked_add(b)?.checked_mul(&tbl.half)?;
    let half_len = b.checked_sub(a)?.checked_mul(&tbl.half)?;

    let f_mid = to_approx_num(&f(&mid)?)?;
    let mut k_sum = f_mid.checked_mul(&tbl.k_weights[0])?;
    let mut g_sum = f_mid.checked_mul(&tbl.g_weights[0])?;

    for i in 1..8 {
        let dx = half_len.checked_mul(&tbl.nodes[i])?;
        let fl = to_approx_num(&f(&mid.checked_sub(&dx)?)?)?;
        let fr = to_approx_num(&f(&mid.checked_add(&dx)?)?)?;
        let pair = fl.checked_add(&fr)?;

        k_sum = k_sum.checked_add(&pair.checked_mul(&tbl.k_weights[i])?)?;
        if i % 2 == 0 {
            g_sum = g_sum.checked_add(&pair.checked_mul(&tbl.g_weights[i / 2])?)?;
        }
    }

    let k_val = k_sum.checked_mul(&half_len)?;
    let g_val = g_sum.checked_mul(&half_len)?;
    let err = k_val.checked_sub(&g_val)?.abs();
    Ok((k_val, err))
}

struct SubInterval {
    a: Number,
    b: Number,
    val: Number,
    err: Number,
}

/// Global adaptive 15-point Gauss–Kronrod quadrature of `f` over `[a, b]`.
///
/// Repeatedly bisects the subinterval with the largest error estimate (QUADPACK QAG style),
/// converging to ~1e-20 relative/absolute tolerance in 256-bit `Number` precision even in
/// the presence of integrable endpoint singularities, with a hard subinterval cap.
pub fn integrate_gk15<F>(a: &Number, b: &Number, mut f: F) -> Result<Number, CalcError>
where
    F: FnMut(&Number) -> Result<Number, CalcError>,
{
    match a.cmp_numeric(b) {
        Ordering::Equal => return Ok(Number::zero()),
        Ordering::Greater => {
            return Ok(integrate_gk15(b, a, f)?.neg());
        }
        Ordering::Less => {}
    }

    let a_apx = to_approx_num(a)?;
    let b_apx = to_approx_num(b)?;
    let tbl = gk15_table();

    let (val0, err0) = gk15_panel(&a_apx, &b_apx, &mut f)?;
    let mut total_val = val0.clone();
    let mut total_err = err0.clone();
    let mut intervals = vec![SubInterval {
        a: a_apx,
        b: b_apx,
        val: val0,
        err: err0,
    }];

    for _ in 0..MAX_QUAD_SUBINTERVALS {
        let target = tbl
            .tol_abs
            .checked_add(&tbl.tol_rel.checked_mul(&total_val.abs())?)?;
        if total_err.cmp_numeric(&target) != Ordering::Greater {
            return Ok(total_val);
        }

        // Pick the subinterval with the largest error estimate.
        let mut worst_idx = 0usize;
        for i in 1..intervals.len() {
            if intervals[i].err.cmp_numeric(&intervals[worst_idx].err) == Ordering::Greater {
                worst_idx = i;
            }
        }

        let worst = intervals.swap_remove(worst_idx);
        let mid = worst.a.checked_add(&worst.b)?.checked_mul(&tbl.half)?;
        let (l_val, l_err) = gk15_panel(&worst.a, &mid, &mut f)?;
        let (r_val, r_err) = gk15_panel(&mid, &worst.b, &mut f)?;

        total_val = total_val
            .checked_sub(&worst.val)?
            .checked_add(&l_val)?
            .checked_add(&r_val)?;
        total_err = total_err
            .checked_sub(&worst.err)?
            .checked_add(&l_err)?
            .checked_add(&r_err)?;

        intervals.push(SubInterval {
            a: worst.a,
            b: mid.clone(),
            val: l_val,
            err: l_err,
        });
        intervals.push(SubInterval {
            a: mid,
            b: worst.b,
            val: r_val,
            err: r_err,
        });
    }

    Err(CalcError::MathDomainError(
        "integrate: failed to converge within subdivision limit".into(),
    ))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn assert_close(actual: &Number, expected: &Number, tol_str: &str) {
        let diff = actual.checked_sub(expected).unwrap().abs();
        let tol = Number::from_static_decimal(tol_str);
        assert!(
            diff.cmp_numeric(&tol) != Ordering::Greater,
            "expected {expected}, got {actual} (diff = {diff})"
        );
    }

    #[test]
    fn brent_finds_sqrt_two_to_high_precision() {
        let two = Number::two();
        let root = brent_solve(&Number::zero(), &two, |x| {
            x.checked_mul(x)?.checked_sub(&two)
        })
        .unwrap();
        let expected = Number::two().sqrt().unwrap();
        assert_close(&root, &expected, "1e-35");
    }

    #[test]
    fn brent_rejects_unbracketed_interval() {
        let err = brent_solve(&Number::one(), &Number::two(), |x| {
            x.checked_mul(x)?.checked_add(&Number::one())
        });
        assert!(matches!(err, Err(CalcError::MathDomainError(_))));
    }

    #[test]
    fn gk15_exact_for_polynomials_up_to_degree_22() {
        let neg_one = Number::from_i64(-1);
        let one = Number::one();
        let two = Number::two();
        for deg in (0..=22i64).step_by(2) {
            let integral = integrate_gk15(&neg_one, &one, |x| x.powi(deg)).unwrap();
            let expected = two.checked_div(&Number::from_i64(deg + 1)).unwrap();
            assert_close(&integral, &expected, "1e-30");
        }
    }

    #[test]
    fn gk15_integrates_sin_and_endpoint_sqrt() {
        let sin_int = integrate_gk15(&Number::zero(), &Number::pi(), |x| x.sin()).unwrap();
        assert_close(&sin_int, &Number::two(), "1e-20");

        let sqrt_int = integrate_gk15(&Number::zero(), &Number::one(), |x| x.sqrt()).unwrap();
        let two_thirds = Number::from_ratio(2, 3);
        assert_close(&sqrt_int, &two_thirds, "1e-19");

        // Reversed bounds negate the integral.
        let rev = integrate_gk15(&Number::pi(), &Number::zero(), |x| x.sin()).unwrap();
        assert_close(&rev, &Number::from_i64(-2), "1e-20");
    }
}
