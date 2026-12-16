use crate::error::CalcError;
use crate::number::Number;
use crate::numerical::brent_solve;

fn checked_one_plus_r(rate: &Number, op: &str) -> Result<Number, CalcError> {
    let one_plus_r = Number::one().checked_add(rate)?;
    if !one_plus_r.is_positive() {
        return Err(CalcError::MathDomainError(format!(
            "{op}: periodic rate must be greater than -1"
        )));
    }
    Ok(one_plus_r)
}

/// Present value of an ordinary annuity: `PV*(1+r)^n + PMT*((1+r)^n - 1)/r + FV = 0`.
pub fn pv(rate: &Number, nper: &Number, pmt: &Number, fv: &Number) -> Result<Number, CalcError> {
    if rate.is_zero() {
        return Ok(pmt.checked_mul(nper)?.checked_add(fv)?.neg());
    }
    let one_plus_r = checked_one_plus_r(rate, "pv")?;
    let factor = one_plus_r.pow(nper)?;
    let annuity = factor.checked_sub(&Number::one())?.checked_div(rate)?;
    let num = pmt.checked_mul(&annuity)?.checked_add(fv)?;
    Ok(num.checked_div(&factor)?.neg())
}

/// Future value of an ordinary annuity: `PV*(1+r)^n + PMT*((1+r)^n - 1)/r + FV = 0`.
pub fn fv(
    rate: &Number,
    nper: &Number,
    pmt: &Number,
    pv_val: &Number,
) -> Result<Number, CalcError> {
    if rate.is_zero() {
        return Ok(pv_val.checked_add(&pmt.checked_mul(nper)?)?.neg());
    }
    let one_plus_r = checked_one_plus_r(rate, "fv")?;
    let factor = one_plus_r.pow(nper)?;
    let annuity = factor.checked_sub(&Number::one())?.checked_div(rate)?;
    let total = pv_val
        .checked_mul(&factor)?
        .checked_add(&pmt.checked_mul(&annuity)?)?;
    Ok(total.neg())
}

/// Periodic payment of an ordinary annuity: `PV*(1+r)^n + PMT*((1+r)^n - 1)/r + FV = 0`.
pub fn pmt(
    rate: &Number,
    nper: &Number,
    pv_val: &Number,
    fv_val: &Number,
) -> Result<Number, CalcError> {
    if nper.is_zero() {
        return Err(CalcError::MathDomainError(
            "pmt: number of periods cannot be zero".into(),
        ));
    }
    if rate.is_zero() {
        return Ok(pv_val.checked_add(fv_val)?.checked_div(nper)?.neg());
    }
    let one_plus_r = checked_one_plus_r(rate, "pmt")?;
    let factor = one_plus_r.pow(nper)?;
    let annuity = factor.checked_sub(&Number::one())?.checked_div(rate)?;
    if annuity.is_zero() {
        return Err(CalcError::MathDomainError(
            "pmt: degenerate annuity factor".into(),
        ));
    }
    let num = pv_val.checked_mul(&factor)?.checked_add(fv_val)?;
    Ok(num.checked_div(&annuity)?.neg())
}

/// Number of periods of an ordinary annuity: `PV*(1+r)^n + PMT*((1+r)^n - 1)/r + FV = 0`.
pub fn nper(
    rate: &Number,
    pmt_val: &Number,
    pv_val: &Number,
    fv_val: &Number,
) -> Result<Number, CalcError> {
    if rate.is_zero() {
        if pmt_val.is_zero() {
            return Err(CalcError::MathDomainError(
                "nper: payment cannot be zero when rate is zero".into(),
            ));
        }
        return Ok(pv_val.checked_add(fv_val)?.checked_div(pmt_val)?.neg());
    }
    let one_plus_r = checked_one_plus_r(rate, "nper")?;
    let num = pmt_val.checked_sub(&fv_val.checked_mul(rate)?)?;
    let den = pmt_val.checked_add(&pv_val.checked_mul(rate)?)?;
    if den.is_zero() {
        return Err(CalcError::MathDomainError(
            "nper: no finite solution for given cash flows".into(),
        ));
    }
    let ratio = num.checked_div(&den)?;
    if !ratio.is_positive() {
        return Err(CalcError::MathDomainError(
            "nper: no real solution for given cash flows".into(),
        ));
    }
    ratio.ln()?.checked_div(&one_plus_r.ln()?)
}

/// Net present value `sum_{t=0}^{n} cf_t / (1 + r)^t` using Horner's method.
pub fn npv(rate: &Number, cash_flows: &[Number]) -> Result<Number, CalcError> {
    if cash_flows.is_empty() {
        return Err(CalcError::StackUnderflow {
            op: "npv".into(),
            needed: 2,
            available: 1,
        });
    }
    if cash_flows.len() == 1 {
        return Ok(cash_flows[0].clone());
    }
    let one_plus_r = Number::one().checked_add(rate)?;
    if one_plus_r.is_zero() {
        return Err(CalcError::MathDomainError(
            "npv: discount rate cannot be -1".into(),
        ));
    }

    let mut acc = Number::zero();
    for cf in cash_flows.iter().rev() {
        acc = acc.checked_div(&one_plus_r)?.checked_add(cf)?;
    }
    Ok(acc)
}

/// Internal rate of return: discount rate `r > -1` where `npv(r, cash_flows) = 0`.
pub fn irr(cash_flows: &[Number]) -> Result<Number, CalcError> {
    if cash_flows.len() < 2 {
        return Err(CalcError::StackUnderflow {
            op: "irr".into(),
            needed: 2,
            available: cash_flows.len(),
        });
    }
    let has_pos = cash_flows.iter().any(Number::is_positive);
    let has_neg = cash_flows.iter().any(Number::is_negative);
    if !has_pos || !has_neg {
        return Err(CalcError::MathDomainError(
            "irr: cash flows must contain at least one sign change".into(),
        ));
    }

    // Search outward from 0%: positive rates first, then negative rates in (-1, 0].
    let pos_grid: &[&str] = &[
        "0", "0.005", "0.01", "0.02", "0.05", "0.1", "0.15", "0.2", "0.3", "0.5", "0.75", "1",
        "1.5", "2", "3", "5", "10", "25", "100", "1000",
    ];
    let neg_grid: &[&str] = &[
        "0", "-0.01", "-0.05", "-0.1", "-0.25", "-0.5", "-0.75", "-0.9", "-0.95", "-0.99",
        "-0.9999",
    ];

    for grid in [pos_grid, neg_grid] {
        let mut prev_r = Number::from_static_decimal(grid[0]);
        let mut prev_f = npv(&prev_r, cash_flows)?;
        if prev_f.is_zero() {
            return Ok(prev_r);
        }
        for &r_str in &grid[1..] {
            let curr_r = Number::from_static_decimal(r_str);
            let curr_f = npv(&curr_r, cash_flows)?;
            if curr_f.is_zero() {
                return Ok(curr_r);
            }
            if prev_f.is_negative() != curr_f.is_negative() {
                return brent_solve(&prev_r, &curr_r, |r| npv(r, cash_flows));
            }
            prev_r = curr_r;
            prev_f = curr_f;
        }
    }

    Err(CalcError::MathDomainError(
        "irr: could not bracket a rate of return in (-1, 1000]".into(),
    ))
}

#[cfg(test)]
mod tests {
    use std::cmp::Ordering;

    use super::*;

    fn dec(s: &str) -> Number {
        Number::from_static_decimal(s)
    }

    fn assert_close(actual: &Number, expected: &Number, tol_str: &str) {
        let diff = actual.checked_sub(expected).unwrap().abs();
        let tol = dec(tol_str);
        assert!(
            diff.cmp_numeric(&tol) != Ordering::Greater,
            "expected {expected}, got {actual} (diff = {diff})"
        );
    }

    #[test]
    fn tvm_mortgage_roundtrip() {
        // $200,000 loan, 6% APR (0.5%/month), 360 months, FV = 0.
        let r = dec("0.005");
        let n = dec("360");
        let pv_val = dec("200000");
        let fv_val = Number::zero();

        let payment = pmt(&r, &n, &pv_val, &fv_val).unwrap();
        // Standard monthly payment: -$1199.1010503055048...
        assert_close(&payment, &dec("-1199.101050305505"), "1e-10");

        let pv_back = pv(&r, &n, &payment, &fv_val).unwrap();
        assert_close(&pv_back, &pv_val, "1e-20");

        let fv_back = fv(&r, &n, &payment, &pv_val).unwrap();
        assert_close(&fv_back, &fv_val, "1e-20");

        let n_back = nper(&r, &payment, &pv_val, &fv_val).unwrap();
        assert_close(&n_back, &n, "1e-20");
    }

    #[test]
    fn tvm_zero_rate_edge_cases() {
        let r = Number::zero();
        let n = dec("12");
        assert_eq!(
            pmt(&r, &n, &dec("1200"), &Number::zero()).unwrap(),
            dec("-100")
        );
        assert_eq!(
            pv(&r, &n, &dec("-100"), &Number::zero()).unwrap(),
            dec("1200")
        );
        assert_eq!(
            fv(&r, &n, &dec("-100"), &dec("1200")).unwrap(),
            Number::zero()
        );
        assert_eq!(
            nper(&r, &dec("-100"), &dec("1200"), &Number::zero()).unwrap(),
            dec("12")
        );
    }

    #[test]
    fn npv_and_irr_consistency() {
        let cfs = [dec("-1000"), dec("300"), dec("400"), dec("500")];
        let rate = irr(&cfs).unwrap();
        assert_close(&rate, &dec("0.088963394692"), "1e-10");

        let residual = npv(&rate, &cfs).unwrap();
        assert_close(&residual, &Number::zero(), "1e-25");

        // Negative IRR case.
        let loss_cfs = [dec("-1000"), dec("400"), dec("400")];
        let neg_rate = irr(&loss_cfs).unwrap();
        assert!(neg_rate.is_negative());
        assert_close(
            &npv(&neg_rate, &loss_cfs).unwrap(),
            &Number::zero(),
            "1e-25",
        );
    }

    #[test]
    fn irr_rejects_no_sign_change() {
        let err = irr(&[dec("100"), dec("200"), dec("300")]);
        assert!(matches!(err, Err(CalcError::MathDomainError(_))));
    }
}
