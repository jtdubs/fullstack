use std::cmp::Ordering;
use std::fmt;
use std::sync::OnceLock;

use serde::{Deserialize, Serialize};

use crate::error::CalcError;
use crate::format::{FormatOptions, format_complex_with};
use crate::number::Number;

/// Relative threshold below which a tiny floating-point component (from 256-bit
/// transcendental rounding, e.g. `sin(pi) ~ 1e-77`) is snapped to exact zero when
/// the orthogonal component is non-zero.
fn dust_ratio() -> &'static Number {
    static DUST: OnceLock<Number> = OnceLock::new();
    DUST.get_or_init(|| Number::from_static_decimal("1e-65"))
}

/// A first-class complex number `re + im*i` backed by `fullstack`'s hybrid exact/256-bit `Number`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Complex {
    pub re: Number,
    pub im: Number,
}

impl Complex {
    pub fn new(re: Number, im: Number) -> Self {
        Self { re, im }
    }

    pub fn from_real(re: Number) -> Self {
        Self {
            re,
            im: Number::zero(),
        }
    }

    pub fn from_imag(im: Number) -> Self {
        Self {
            re: Number::zero(),
            im,
        }
    }

    pub fn i() -> Self {
        Self {
            re: Number::zero(),
            im: Number::one(),
        }
    }

    pub fn is_zero(&self) -> bool {
        self.re.is_zero() && self.im.is_zero()
    }

    pub fn is_real(&self) -> bool {
        self.im.is_zero()
    }

    /// Snap floating-point rounding dust in one component when the orthogonal
    /// component is non-zero and at least 1e65 times larger. Never clobbers
    /// intentionally tiny pure-real or pure-imaginary values.
    pub fn clean_dust(mut self) -> Self {
        if !self.re.is_zero() && !self.im.is_zero() {
            let abs_re = self.re.abs();
            let abs_im = self.im.abs();
            if let Ok(re_thresh) = abs_re.checked_mul(dust_ratio())
                && abs_im.cmp_numeric(&re_thresh) == Ordering::Less
            {
                self.im = Number::zero();
            } else if let Ok(im_thresh) = abs_im.checked_mul(dust_ratio())
                && abs_re.cmp_numeric(&im_thresh) == Ordering::Less
            {
                self.re = Number::zero();
            }
        }
        self
    }

    /// Construct from polar coordinates `(r, theta_rad)`.
    pub fn from_polar(r: &Number, theta_rad: &Number) -> Result<Self, CalcError> {
        let re = r.checked_mul(&theta_rad.cos()?)?;
        let im = r.checked_mul(&theta_rad.sin()?)?;
        Ok(Self::new(re, im).clean_dust())
    }

    pub fn conj(&self) -> Self {
        Self::new(self.re.clone(), self.im.neg())
    }

    pub fn neg(&self) -> Self {
        Self::new(self.re.neg(), self.im.neg())
    }

    pub fn abs(&self) -> Result<Number, CalcError> {
        Number::hypot(&self.re, &self.im)
    }

    /// Principal argument `atan2(im, re)` in radians `(-pi, pi]`.
    pub fn arg(&self) -> Result<Number, CalcError> {
        if self.is_zero() {
            return Err(CalcError::MathDomainError("arg: undefined for 0".into()));
        }
        Number::atan2(&self.im, &self.re)
    }

    pub fn checked_add(&self, rhs: &Self) -> Result<Self, CalcError> {
        Ok(Self::new(
            self.re.checked_add(&rhs.re)?,
            self.im.checked_add(&rhs.im)?,
        ))
    }

    pub fn checked_sub(&self, rhs: &Self) -> Result<Self, CalcError> {
        Ok(Self::new(
            self.re.checked_sub(&rhs.re)?,
            self.im.checked_sub(&rhs.im)?,
        ))
    }

    pub fn checked_mul(&self, rhs: &Self) -> Result<Self, CalcError> {
        let re = self
            .re
            .checked_mul(&rhs.re)?
            .checked_sub(&self.im.checked_mul(&rhs.im)?)?;
        let im = self
            .re
            .checked_mul(&rhs.im)?
            .checked_add(&self.im.checked_mul(&rhs.re)?)?;
        Ok(Self::new(re, im).clean_dust())
    }

    pub fn checked_div(&self, rhs: &Self) -> Result<Self, CalcError> {
        let den = rhs
            .re
            .checked_mul(&rhs.re)?
            .checked_add(&rhs.im.checked_mul(&rhs.im)?)?;
        if den.is_zero() {
            return Err(CalcError::DivisionByZero);
        }
        let re = self
            .re
            .checked_mul(&rhs.re)?
            .checked_add(&self.im.checked_mul(&rhs.im)?)?
            .checked_div(&den)?;
        let im = self
            .im
            .checked_mul(&rhs.re)?
            .checked_sub(&self.re.checked_mul(&rhs.im)?)?
            .checked_div(&den)?;
        Ok(Self::new(re, im).clean_dust())
    }

    pub fn inv(&self) -> Result<Self, CalcError> {
        Self::from_real(Number::one()).checked_div(self)
    }

    pub fn powi(&self, exp: i64) -> Result<Self, CalcError> {
        if exp == 0 {
            return Ok(Self::from_real(Number::one()));
        }
        let (mut base, mut n) = if exp < 0 {
            (self.inv()?, exp.unsigned_abs())
        } else {
            (self.clone(), exp as u64)
        };
        let mut acc = Self::from_real(Number::one());
        while n > 0 {
            if n & 1 == 1 {
                acc = acc.checked_mul(&base)?;
            }
            n >>= 1;
            if n > 0 {
                base = base.checked_mul(&base)?;
            }
        }
        Ok(acc.clean_dust())
    }

    pub fn pow(&self, exp: &Self) -> Result<Self, CalcError> {
        if exp.im.is_zero()
            && let Some(n) = exp.re.to_i64_exact()
            && n.unsigned_abs() <= 1024
        {
            return self.powi(n);
        }
        if self.is_zero() {
            if exp.is_zero() {
                return Ok(Self::from_real(Number::one()));
            }
            if exp.re.is_positive() {
                return Ok(Self::from_real(Number::zero()));
            }
            return Err(CalcError::DivisionByZero);
        }
        let log_z = self.ln()?;
        exp.checked_mul(&log_z)?.exp()
    }

    pub fn sqrt(&self) -> Result<Self, CalcError> {
        if self.im.is_zero() {
            if !self.re.is_negative() {
                return Ok(Self::from_real(self.re.sqrt()?));
            }
            return Ok(Self::from_imag(self.re.neg().sqrt()?));
        }
        let r = self.abs()?;
        let two = Number::two();
        let u_sq = r.checked_add(&self.re)?.checked_div(&two)?;
        let v_sq = r.checked_sub(&self.re)?.checked_div(&two)?;
        let u = if u_sq.is_negative() {
            Number::zero()
        } else {
            u_sq.sqrt()?
        };
        let mut v = if v_sq.is_negative() {
            Number::zero()
        } else {
            v_sq.sqrt()?
        };
        if self.im.is_negative() {
            v = v.neg();
        }
        Ok(Self::new(u, v).clean_dust())
    }

    /// Principal complex cube root `r^(1/3) * exp(i * arg(z) / 3)`.
    pub fn cbrt(&self) -> Result<Self, CalcError> {
        if self.is_zero() {
            return Ok(Self::from_real(Number::zero()));
        }
        let r_cbrt = self.abs()?.cbrt()?;
        let theta = self.arg()?.checked_div(&Number::from_i64(3))?;
        Self::from_polar(&r_cbrt, &theta)
    }

    pub fn exp(&self) -> Result<Self, CalcError> {
        let ea = self.re.exp()?;
        let re = ea.checked_mul(&self.im.cos()?)?;
        let im = ea.checked_mul(&self.im.sin()?)?;
        Ok(Self::new(re, im).clean_dust())
    }

    pub fn ln(&self) -> Result<Self, CalcError> {
        if self.is_zero() {
            return Err(CalcError::MathDomainError("ln: undefined for 0".into()));
        }
        let re = self.abs()?.ln()?;
        let im = self.arg()?;
        Ok(Self::new(re, im).clean_dust())
    }

    pub fn log10(&self) -> Result<Self, CalcError> {
        let ln10 = Number::from_i64(10).ln()?;
        self.ln()?.checked_div(&Self::from_real(ln10))
    }

    pub fn log2(&self) -> Result<Self, CalcError> {
        let ln2 = Number::two().ln()?;
        self.ln()?.checked_div(&Self::from_real(ln2))
    }

    pub fn log_base(&self, base: &Self) -> Result<Self, CalcError> {
        let lb = base.ln()?;
        if lb.is_zero() {
            return Err(CalcError::MathDomainError("logn: base cannot be 1".into()));
        }
        self.ln()?.checked_div(&lb)
    }

    pub fn sin(&self) -> Result<Self, CalcError> {
        let re = self.re.sin()?.checked_mul(&self.im.cosh()?)?;
        let im = self.re.cos()?.checked_mul(&self.im.sinh()?)?;
        Ok(Self::new(re, im).clean_dust())
    }

    pub fn cos(&self) -> Result<Self, CalcError> {
        let re = self.re.cos()?.checked_mul(&self.im.cosh()?)?;
        let im = self.re.sin()?.checked_mul(&self.im.sinh()?)?.neg();
        Ok(Self::new(re, im).clean_dust())
    }

    pub fn tan(&self) -> Result<Self, CalcError> {
        self.sin()?.checked_div(&self.cos()?)
    }

    /// Principal `asin(z) = -i * ln(i*z + sqrt(1 - z^2))`.
    pub fn asin(&self) -> Result<Self, CalcError> {
        let one = Self::from_real(Number::one());
        let iz = Self::i().checked_mul(self)?;
        let z2 = self.checked_mul(self)?;
        let root = one.checked_sub(&z2)?.sqrt()?;
        let ln_arg = iz.checked_add(&root)?;
        let neg_i = Self::from_imag(Number::from_i64(-1));
        neg_i.checked_mul(&ln_arg.ln()?)
    }

    /// Principal `acos(z) = pi/2 - asin(z)`.
    pub fn acos(&self) -> Result<Self, CalcError> {
        let half_pi = Self::from_real(Number::pi().checked_div(&Number::two())?);
        Ok(half_pi.checked_sub(&self.asin()?)?.clean_dust())
    }

    /// Principal `atan(z) = (i/2) * ln((i + z) / (i - z))`.
    pub fn atan(&self) -> Result<Self, CalcError> {
        let i = Self::i();
        let num = i.checked_add(self)?;
        let den = i.checked_sub(self)?;
        if num.is_zero() || den.is_zero() {
            return Err(CalcError::MathDomainError("atan: pole at +/-i".into()));
        }
        let half_i = Self::from_imag(Number::from_ratio(1, 2));
        half_i.checked_mul(&num.checked_div(&den)?.ln()?)
    }

    pub fn sinh(&self) -> Result<Self, CalcError> {
        let re = self.re.sinh()?.checked_mul(&self.im.cos()?)?;
        let im = self.re.cosh()?.checked_mul(&self.im.sin()?)?;
        Ok(Self::new(re, im).clean_dust())
    }

    pub fn cosh(&self) -> Result<Self, CalcError> {
        let re = self.re.cosh()?.checked_mul(&self.im.cos()?)?;
        let im = self.re.sinh()?.checked_mul(&self.im.sin()?)?;
        Ok(Self::new(re, im).clean_dust())
    }

    pub fn tanh(&self) -> Result<Self, CalcError> {
        self.sinh()?.checked_div(&self.cosh()?)
    }

    /// Principal `asinh(z) = ln(z + sqrt(z^2 + 1))`.
    pub fn asinh(&self) -> Result<Self, CalcError> {
        let one = Self::from_real(Number::one());
        let root = self.checked_mul(self)?.checked_add(&one)?.sqrt()?;
        self.checked_add(&root)?.ln()
    }

    /// Principal `acosh(z) = ln(z + sqrt(z - 1) * sqrt(z + 1))`.
    pub fn acosh(&self) -> Result<Self, CalcError> {
        let one = Self::from_real(Number::one());
        let s1 = self.checked_sub(&one)?.sqrt()?;
        let s2 = self.checked_add(&one)?.sqrt()?;
        self.checked_add(&s1.checked_mul(&s2)?)?.ln()
    }

    /// Principal `atanh(z) = (1/2) * ln((1 + z) / (1 - z))`.
    pub fn atanh(&self) -> Result<Self, CalcError> {
        let one = Self::from_real(Number::one());
        let num = one.checked_add(self)?;
        let den = one.checked_sub(self)?;
        if num.is_zero() || den.is_zero() {
            return Err(CalcError::MathDomainError("atanh: pole at +/-1".into()));
        }
        let half = Self::from_real(Number::from_ratio(1, 2));
        half.checked_mul(&num.checked_div(&den)?.ln()?)
    }
}

impl fmt::Display for Complex {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}", format_complex_with(self, FormatOptions::raw()))
    }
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
    fn euler_identity_and_exact_powers() {
        // e^(i*pi) = -1 (imaginary dust snapped to 0).
        let ipi = Complex::from_imag(Number::pi());
        let res = ipi.exp().unwrap();
        assert!(res.im.is_zero());
        assert_close(&res.re, &Number::from_i64(-1), "1e-60");

        // e^(i*pi/2) = i (real dust snapped to 0).
        let half_ipi = Complex::from_imag(Number::pi().checked_div(&Number::two()).unwrap());
        let res2 = half_ipi.exp().unwrap();
        assert!(res2.re.is_zero());
        assert_close(&res2.im, &Number::one(), "1e-60");

        // (1 + i)^4 = -4 exactly.
        let z = Complex::new(Number::one(), Number::one());
        let p4 = z.powi(4).unwrap();
        assert_eq!(p4, Complex::from_real(Number::from_i64(-4)));
    }

    #[test]
    fn trig_and_hyperbolic_roundtrips() {
        let z = Complex::new(
            Number::from_static_decimal("0.4"),
            Number::from_static_decimal("0.7"),
        );
        for round in [
            z.sin().unwrap().asin().unwrap(),
            z.cos().unwrap().acos().unwrap(),
            z.tan().unwrap().atan().unwrap(),
            z.sinh().unwrap().asinh().unwrap(),
            z.cosh().unwrap().acosh().unwrap(),
            z.tanh().unwrap().atanh().unwrap(),
        ] {
            assert_close(&round.re, &z.re, "1e-50");
            assert_close(&round.im, &z.im, "1e-50");
        }
    }

    #[test]
    fn tiny_pure_imaginary_not_clobbered() {
        let tiny = Complex::from_imag(Number::from_static_decimal("1e-70")).clean_dust();
        assert!(!tiny.im.is_zero());
    }
}
