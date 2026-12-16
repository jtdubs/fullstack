use std::cell::RefCell;
use std::cmp::Ordering;
use std::fmt;

use astro_float::{BigFloat, Consts, Radix, RoundingMode, Sign};
use dashu_base::{Abs, BitTest, EstimatedLog2, Signed, SquareRootRem, UnsignedAbs};
use dashu_int::{IBig, UBig};
use dashu_ratio::RBig;
use serde::{Deserialize, Deserializer, Serialize, Serializer};

use crate::error::CalcError;

/// Internal working precision for approximate (`BigFloat`) computations:
/// 256 bits ≈ 77 significant decimal digits.
pub const APPROX_PREC: usize = 256;

/// Maximum bit length of numerator or denominator before an `Exact(RBig)`
/// automatically demotes to `Approx(BigFloat)`.
const MAX_EXACT_BITS: usize = 1024;

/// Maximum absolute base-10 exponent parsed directly as an exact rational.
/// Larger exponents parse directly into `Approx(BigFloat)` to avoid allocating
/// huge powers of 10.
const MAX_EXACT_DEC_EXP: i64 = 300;

/// Maximum absolute integer exponent for exact rational `powi`.
const MAX_EXACT_POW_EXP: u32 = 1024;

const RM: RoundingMode = RoundingMode::ToEven;

thread_local! {
    static CONSTS: RefCell<Consts> = RefCell::new(
        Consts::new().expect("failed to initialize astro_float constants cache")
    );
}

fn with_consts<T>(f: impl FnOnce(&mut Consts) -> T) -> T {
    CONSTS.with(|c| f(&mut c.borrow_mut()))
}

/// Core numeric type of `fullstack`: an exact arbitrary-precision rational (`RBig`)
/// paired with a 256-bit floating-point fallback (`BigFloat`) for irrationals,
/// transcendentals, and rationals whose numerator or denominator exceeds `MAX_EXACT_BITS`.
#[derive(Debug, Clone)]
pub enum Number {
    Exact(RBig),
    Approx(BigFloat),
}

#[derive(Serialize, Deserialize)]
enum NumberSerde {
    Exact(RBig),
    Approx {
        words: Vec<u64>,
        bits: usize,
        neg: bool,
        exp: i32,
        inexact: bool,
    },
}

impl Serialize for Number {
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        let repr = match self {
            Self::Exact(r) => NumberSerde::Exact(r.clone()),
            Self::Approx(bf) => {
                if let Some((words, bits, sign, exp, inexact)) = bf.as_raw_parts() {
                    NumberSerde::Approx {
                        words: words.to_vec(),
                        bits,
                        neg: sign == Sign::Neg,
                        exp,
                        inexact,
                    }
                } else {
                    NumberSerde::Exact(RBig::ZERO)
                }
            }
        };
        repr.serialize(serializer)
    }
}

impl<'de> Deserialize<'de> for Number {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        match NumberSerde::deserialize(deserializer)? {
            NumberSerde::Exact(r) => Ok(Self::Exact(r)),
            NumberSerde::Approx {
                words,
                bits,
                neg,
                exp,
                inexact,
            } => {
                let sign = if neg { Sign::Neg } else { Sign::Pos };
                let bf = BigFloat::from_raw_parts(&words, bits, sign, exp, inexact);
                if bf.is_nan() || bf.is_inf() {
                    return Err(serde::de::Error::custom("invalid BigFloat raw parts"));
                }
                Ok(Self::Approx(bf))
            }
        }
    }
}

impl PartialEq for Number {
    fn eq(&self, other: &Self) -> bool {
        match (self, other) {
            (Self::Exact(a), Self::Exact(b)) => a == b,
            (Self::Approx(a), Self::Approx(b)) => a == b,
            _ => false,
        }
    }
}

impl Eq for Number {}

impl Default for Number {
    fn default() -> Self {
        Self::zero()
    }
}

impl fmt::Display for Number {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}", crate::format::format_number(self))
    }
}

impl Number {
    pub fn zero() -> Self {
        Self::Exact(RBig::ZERO)
    }

    pub fn one() -> Self {
        Self::Exact(RBig::ONE)
    }

    pub fn two() -> Self {
        Self::Exact(RBig::from(2))
    }

    pub fn from_i64(n: i64) -> Self {
        Self::Exact(RBig::from(n))
    }

    pub fn from_u64(n: u64) -> Self {
        Self::Exact(RBig::from(n))
    }

    pub fn from_i128(n: i128) -> Self {
        Self::Exact(RBig::from(n))
    }

    pub fn from_u128(n: u128) -> Self {
        Self::Exact(RBig::from(n))
    }

    pub fn from_usize(n: usize) -> Self {
        Self::Exact(RBig::from(n))
    }

    pub fn from_ibig(n: IBig) -> Result<Self, CalcError> {
        Self::from_rbig(RBig::from(n))
    }

    pub fn from_ubig(n: UBig) -> Result<Self, CalcError> {
        Self::from_rbig(RBig::from(n))
    }

    pub fn from_ratio(num: i64, den: u64) -> Self {
        debug_assert!(den != 0);
        Self::Exact(RBig::from_parts(IBig::from(num), UBig::from(den)))
    }

    /// Wrap an `RBig`, automatically demoting to `Approx` if numerator or denominator
    /// exceeds `MAX_EXACT_BITS`.
    pub fn from_rbig(r: RBig) -> Result<Self, CalcError> {
        if r.numerator().bit_len() > MAX_EXACT_BITS || r.denominator().bit_len() > MAX_EXACT_BITS {
            let bf = rbig_to_bigfloat(&r)?;
            Self::from_bigfloat(bf)
        } else {
            Ok(Self::Exact(r))
        }
    }

    /// Wrap a `BigFloat`, rejecting `NaN` and `±Inf` and canonicalizing `-0.0` to `+0.0`.
    pub fn from_bigfloat(bf: BigFloat) -> Result<Self, CalcError> {
        if bf.is_nan() {
            return Err(CalcError::MathDomainError(
                "undefined numeric result".into(),
            ));
        }
        if bf.is_inf() {
            return Err(CalcError::Overflow);
        }
        if bf.is_zero() {
            return Ok(Self::Approx(BigFloat::new(APPROX_PREC)));
        }
        Ok(Self::Approx(bf))
    }

    pub fn pi() -> Self {
        let bf = with_consts(|cc| cc.pi(APPROX_PREC, RM));
        Self::Approx(bf)
    }

    pub fn tau() -> Self {
        Self::pi().checked_mul(&Self::two()).expect("valid tau")
    }

    pub fn phi() -> Self {
        let sqrt5 = Self::from_i64(5).sqrt().expect("valid sqrt(5)");
        Self::one()
            .checked_add(&sqrt5)
            .expect("valid 1+sqrt(5)")
            .checked_div(&Self::two())
            .expect("valid phi")
    }

    pub fn e() -> Self {
        let bf = with_consts(|cc| cc.e(APPROX_PREC, RM));
        Self::Approx(bf)
    }

    /// Parse a decimal or scientific literal (e.g. `"42"`, `"-3.14"`, `"6.626e-34"`, `"1_000.5"`).
    pub fn parse_decimal(s: &str) -> Result<Self, CalcError> {
        let cleaned: String = s.chars().filter(|&c| c != '_').collect();
        if cleaned.is_empty() {
            return Err(CalcError::UnknownToken(s.to_string()));
        }

        let (neg, rest) = if let Some(r) = cleaned.strip_prefix('-') {
            (true, r)
        } else if let Some(r) = cleaned.strip_prefix('+') {
            (false, r)
        } else {
            (false, cleaned.as_str())
        };

        let (mantissa, exp_part) = match rest.find(['e', 'E']) {
            Some(idx) => (&rest[..idx], Some(&rest[idx + 1..])),
            None => (rest, None),
        };

        let exp10: i64 = match exp_part {
            Some(e) => e.parse::<i64>().map_err(|_| CalcError::Overflow)?,
            None => 0,
        };

        let (int_part, frac_part) = match mantissa.split_once('.') {
            Some((i, f)) => (i, f),
            None => (mantissa, ""),
        };

        if (int_part.is_empty() && frac_part.is_empty())
            || !int_part.bytes().all(|b| b.is_ascii_digit())
            || !frac_part.bytes().all(|b| b.is_ascii_digit())
        {
            return Err(CalcError::UnknownToken(s.to_string()));
        }

        let frac_len = frac_part.len() as i64;
        let total_exp = exp10.checked_sub(frac_len).ok_or(CalcError::Overflow)?;

        let mut digits = String::with_capacity(int_part.len() + frac_part.len());
        digits.push_str(int_part);
        digits.push_str(frac_part);
        let digits_trimmed = digits.trim_start_matches('0');

        if digits_trimmed.is_empty() {
            return Ok(Self::zero());
        }

        // If the decimal exponent is huge, parse directly into BigFloat to avoid allocating 10^|exp|.
        if total_exp.abs() > MAX_EXACT_DEC_EXP || digits_trimmed.len() > 300 {
            let bf = with_consts(|cc| BigFloat::parse(&cleaned, Radix::Dec, APPROX_PREC, RM, cc));
            return Self::from_bigfloat(bf);
        }

        let mag = UBig::from_str_radix(digits_trimmed, 10)
            .map_err(|_| CalcError::UnknownToken(s.to_string()))?;
        let mut num = IBig::from(mag);
        if neg {
            num = -num;
        }

        let r = if total_exp >= 0 {
            let pow10 = UBig::from(10u8).pow(total_exp as usize);
            RBig::from(num * IBig::from(pow10))
        } else {
            let pow10 = UBig::from(10u8).pow((-total_exp) as usize);
            RBig::from_parts(num, pow10)
        };

        Self::from_rbig(r)
    }

    /// Parse a static valid decimal literal (used by unit registry and constants).
    pub fn from_static_decimal(s: &str) -> Self {
        Self::parse_decimal(s).expect("valid static decimal literal")
    }

    pub fn as_exact(&self) -> Option<&RBig> {
        match self {
            Self::Exact(r) => Some(r),
            Self::Approx(_) => None,
        }
    }

    pub fn to_approx(&self) -> Result<BigFloat, CalcError> {
        match self {
            Self::Exact(r) => rbig_to_bigfloat(r),
            Self::Approx(bf) => Ok(bf.clone()),
        }
    }

    pub fn is_zero(&self) -> bool {
        match self {
            Self::Exact(r) => r.is_zero(),
            Self::Approx(bf) => bf.is_zero(),
        }
    }

    pub fn is_one(&self) -> bool {
        match self {
            Self::Exact(r) => *r == RBig::ONE,
            Self::Approx(bf) => {
                let one = BigFloat::from_u8(1, APPROX_PREC);
                bf == &one
            }
        }
    }

    pub fn is_negative(&self) -> bool {
        match self {
            Self::Exact(r) => !r.is_zero() && r.is_negative(),
            Self::Approx(bf) => bf.is_negative() && !bf.is_zero(),
        }
    }

    pub fn is_positive(&self) -> bool {
        match self {
            Self::Exact(r) => !r.is_zero() && !r.is_negative(),
            Self::Approx(bf) => bf.is_positive() && !bf.is_zero(),
        }
    }

    pub fn is_integer(&self) -> bool {
        match self {
            Self::Exact(r) => r.denominator().is_one(),
            Self::Approx(bf) => bf.fract().is_zero(),
        }
    }

    pub fn abs(&self) -> Self {
        match self {
            Self::Exact(r) => Self::Exact(r.clone().abs()),
            Self::Approx(bf) => Self::Approx(bf.abs()),
        }
    }

    pub fn neg(&self) -> Self {
        match self {
            Self::Exact(r) => Self::Exact(-r.clone()),
            Self::Approx(bf) => {
                if bf.is_zero() {
                    Self::Approx(BigFloat::new(APPROX_PREC))
                } else {
                    Self::Approx(bf.neg())
                }
            }
        }
    }

    /// Numeric ordering across both `Exact` and `Approx` values.
    pub fn cmp_numeric(&self, other: &Self) -> Ordering {
        match (self, other) {
            (Self::Exact(a), Self::Exact(b)) => a.cmp(b),
            (Self::Approx(a), Self::Approx(b)) => a.partial_cmp(b).unwrap_or(Ordering::Equal),
            (Self::Exact(a), Self::Approx(b)) => match rbig_to_bigfloat(a) {
                Ok(af) => af.partial_cmp(b).unwrap_or(Ordering::Equal),
                Err(_) => {
                    if a.is_negative() {
                        Ordering::Less
                    } else {
                        Ordering::Greater
                    }
                }
            },
            (Self::Approx(a), Self::Exact(b)) => match rbig_to_bigfloat(b) {
                Ok(bf) => a.partial_cmp(&bf).unwrap_or(Ordering::Equal),
                Err(_) => {
                    if b.is_negative() {
                        Ordering::Greater
                    } else {
                        Ordering::Less
                    }
                }
            },
        }
    }

    pub fn checked_add(&self, rhs: &Self) -> Result<Self, CalcError> {
        match (self, rhs) {
            (Self::Exact(a), Self::Exact(b)) => Self::from_rbig(a + b),
            _ => {
                let a = self.to_approx()?;
                let b = rhs.to_approx()?;
                Self::from_bigfloat(a.add(&b, APPROX_PREC, RM))
            }
        }
    }

    pub fn checked_sub(&self, rhs: &Self) -> Result<Self, CalcError> {
        match (self, rhs) {
            (Self::Exact(a), Self::Exact(b)) => Self::from_rbig(a - b),
            _ => {
                let a = self.to_approx()?;
                let b = rhs.to_approx()?;
                Self::from_bigfloat(a.sub(&b, APPROX_PREC, RM))
            }
        }
    }

    pub fn checked_mul(&self, rhs: &Self) -> Result<Self, CalcError> {
        if self.is_zero() || rhs.is_zero() {
            return match (self, rhs) {
                (Self::Exact(_), Self::Exact(_)) => Ok(Self::zero()),
                _ => Ok(Self::Approx(BigFloat::new(APPROX_PREC))),
            };
        }
        match (self, rhs) {
            (Self::Exact(a), Self::Exact(b)) => Self::from_rbig(a * b),
            _ => {
                let a = self.to_approx()?;
                let b = rhs.to_approx()?;
                Self::from_bigfloat(a.mul(&b, APPROX_PREC, RM))
            }
        }
    }

    pub fn checked_div(&self, rhs: &Self) -> Result<Self, CalcError> {
        if rhs.is_zero() {
            return Err(CalcError::DivisionByZero);
        }
        match (self, rhs) {
            (Self::Exact(a), Self::Exact(b)) => Self::from_rbig(a / b),
            _ => {
                let a = self.to_approx()?;
                let b = rhs.to_approx()?;
                Self::from_bigfloat(a.div(&b, APPROX_PREC, RM))
            }
        }
    }

    pub fn checked_rem(&self, rhs: &Self) -> Result<Self, CalcError> {
        if rhs.is_zero() {
            return Err(CalcError::DivisionByZero);
        }
        match (self, rhs) {
            (Self::Exact(a), Self::Exact(b)) => Self::from_rbig(a % b),
            _ => {
                let a = self.to_approx()?;
                let b = rhs.to_approx()?;
                Self::from_bigfloat(a.rem(&b))
            }
        }
    }

    pub fn powi(&self, exp: i64) -> Result<Self, CalcError> {
        if exp == 0 {
            return Ok(Self::one());
        }
        if exp == 1 {
            return Ok(self.clone());
        }
        if self.is_zero() {
            return if exp < 0 {
                Err(CalcError::DivisionByZero)
            } else {
                Ok(Self::zero())
            };
        }

        if let Self::Exact(r) = self {
            let abs_exp = exp.unsigned_abs();
            // Estimate resulting bit size before raising to a power so we don't blow memory.
            let max_bits = r.numerator().bit_len().max(r.denominator().bit_len()) as u64;
            if abs_exp <= u64::from(MAX_EXACT_POW_EXP)
                && max_bits.saturating_mul(abs_exp) <= MAX_EXACT_BITS as u64
            {
                let p = r.pow(exp as isize);
                return Self::from_rbig(p);
            }
        }

        let base = self.to_approx()?;
        let exp_bf = BigFloat::from_i64(exp, APPROX_PREC);
        let res = with_consts(|cc| base.pow(&exp_bf, APPROX_PREC, RM, cc));
        Self::from_bigfloat(res)
    }

    pub fn pow(&self, exp: &Self) -> Result<Self, CalcError> {
        if let Some(ei) = exp.to_i64_exact() {
            return self.powi(ei);
        }
        if self.is_zero() {
            return if exp.is_negative() {
                Err(CalcError::DivisionByZero)
            } else {
                Ok(Self::zero())
            };
        }
        if self.is_negative() {
            return Err(CalcError::MathDomainError(
                "negative base with non-integer exponent".into(),
            ));
        }
        let base = self.to_approx()?;
        let exp_bf = exp.to_approx()?;
        let res = with_consts(|cc| base.pow(&exp_bf, APPROX_PREC, RM, cc));
        Self::from_bigfloat(res)
    }

    pub fn sqrt(&self) -> Result<Self, CalcError> {
        if self.is_negative() {
            return Err(CalcError::MathDomainError("sqrt of negative number".into()));
        }
        if self.is_zero() {
            return Ok(Self::zero());
        }
        if let Self::Exact(r) = self {
            let (num_sign, num_mag) = r.numerator().clone().into_parts();
            debug_assert_eq!(num_sign, dashu_base::Sign::Positive);
            let den_mag = r.denominator();
            let (sn, rn) = num_mag.sqrt_rem();
            if rn.is_zero() {
                let (sd, rd) = den_mag.sqrt_rem();
                if rd.is_zero() {
                    return Self::from_rbig(RBig::from_parts(IBig::from(sn), sd));
                }
            }
        }
        let bf = self.to_approx()?;
        Self::from_bigfloat(bf.sqrt(APPROX_PREC, RM))
    }

    pub fn floor(&self) -> Result<Self, CalcError> {
        match self {
            Self::Exact(r) => Self::from_ibig(r.floor()),
            Self::Approx(bf) => Self::from_bigfloat(bf.floor()),
        }
    }

    pub fn ceil(&self) -> Result<Self, CalcError> {
        match self {
            Self::Exact(r) => Self::from_ibig(r.ceil()),
            Self::Approx(bf) => Self::from_bigfloat(bf.ceil()),
        }
    }

    /// Round half away from zero to the nearest integer (matching `Decimal::round`).
    pub fn round(&self) -> Result<Self, CalcError> {
        match self {
            Self::Exact(r) => {
                let half = RBig::from_parts(IBig::ONE, UBig::from(2u8));
                let rounded = if r.is_negative() {
                    (r - &half).ceil()
                } else {
                    (r + &half).floor()
                };
                Self::from_ibig(rounded)
            }
            Self::Approx(bf) => {
                let half = BigFloat::from_f64(0.5, APPROX_PREC);
                let res = if bf.is_negative() {
                    bf.sub(&half, APPROX_PREC, RM).ceil()
                } else {
                    bf.add(&half, APPROX_PREC, RM).floor()
                };
                Self::from_bigfloat(res)
            }
        }
    }

    pub fn trunc(&self) -> Result<Self, CalcError> {
        if self.is_negative() {
            self.ceil()
        } else {
            self.floor()
        }
    }

    pub fn fract(&self) -> Result<Self, CalcError> {
        let t = self.trunc()?;
        self.checked_sub(&t)
    }

    pub fn signum(&self) -> Self {
        if self.is_zero() {
            Self::zero()
        } else if self.is_negative() {
            Self::from_i64(-1)
        } else {
            Self::one()
        }
    }

    pub fn cbrt(&self) -> Result<Self, CalcError> {
        if self.is_zero() {
            return Ok(Self::zero());
        }
        let neg = self.is_negative();
        let mag = self.abs();
        if let Self::Exact(r) = &mag {
            let num = r.numerator().unsigned_abs();
            let den = r.denominator().clone();
            if let (Some(rn), Some(rd)) = (exact_cube_root_ubig(&num), exact_cube_root_ubig(&den)) {
                let signed_num = if neg { -IBig::from(rn) } else { IBig::from(rn) };
                return Self::from_rbig(RBig::from_parts(signed_num, rd));
            }
        }
        let bf = mag.to_approx()?;
        let root = Self::from_bigfloat(bf.cbrt(APPROX_PREC, RM))?;
        Ok(if neg { root.neg() } else { root })
    }

    pub fn sin(&self) -> Result<Self, CalcError> {
        let bf = self.to_approx()?;
        let res = with_consts(|cc| bf.sin(APPROX_PREC, RM, cc));
        Self::from_bigfloat(res)
    }

    pub fn cos(&self) -> Result<Self, CalcError> {
        let bf = self.to_approx()?;
        let res = with_consts(|cc| bf.cos(APPROX_PREC, RM, cc));
        Self::from_bigfloat(res)
    }

    pub fn tan(&self) -> Result<Self, CalcError> {
        let bf = self.to_approx()?;
        let res = with_consts(|cc| bf.tan(APPROX_PREC, RM, cc));
        Self::from_bigfloat(res)
    }

    pub fn asin(&self) -> Result<Self, CalcError> {
        let one = Self::one();
        let neg_one = Self::from_i64(-1);
        if self.cmp_numeric(&neg_one) == Ordering::Less
            || self.cmp_numeric(&one) == Ordering::Greater
        {
            return Err(CalcError::MathDomainError("asin domain is [-1, 1]".into()));
        }
        let bf = self.to_approx()?;
        let res = with_consts(|cc| bf.asin(APPROX_PREC, RM, cc));
        Self::from_bigfloat(res)
    }

    pub fn acos(&self) -> Result<Self, CalcError> {
        let one = Self::one();
        let neg_one = Self::from_i64(-1);
        if self.cmp_numeric(&neg_one) == Ordering::Less
            || self.cmp_numeric(&one) == Ordering::Greater
        {
            return Err(CalcError::MathDomainError("acos domain is [-1, 1]".into()));
        }
        let bf = self.to_approx()?;
        let res = with_consts(|cc| bf.acos(APPROX_PREC, RM, cc));
        Self::from_bigfloat(res)
    }

    pub fn atan(&self) -> Result<Self, CalcError> {
        let bf = self.to_approx()?;
        let res = with_consts(|cc| bf.atan(APPROX_PREC, RM, cc));
        Self::from_bigfloat(res)
    }

    /// Four-quadrant `atan2(y, x)` at 256-bit precision.
    pub fn atan2(y: &Self, x: &Self) -> Result<Self, CalcError> {
        if x.is_zero() {
            if y.is_zero() {
                return Ok(Self::zero());
            }
            let half_pi = Self::pi().checked_div(&Self::two())?;
            return Ok(if y.is_positive() {
                half_pi
            } else {
                half_pi.neg()
            });
        }
        let ratio = y.checked_div(x)?;
        let base = ratio.atan()?;
        if x.is_positive() {
            Ok(base)
        } else if y.is_negative() {
            base.checked_sub(&Self::pi())
        } else {
            base.checked_add(&Self::pi())
        }
    }

    pub fn hypot(a: &Self, b: &Self) -> Result<Self, CalcError> {
        let a2 = a.checked_mul(a)?;
        let b2 = b.checked_mul(b)?;
        a2.checked_add(&b2)?.sqrt()
    }

    pub fn sinh(&self) -> Result<Self, CalcError> {
        let bf = self.to_approx()?;
        let res = with_consts(|cc| bf.sinh(APPROX_PREC, RM, cc));
        Self::from_bigfloat(res)
    }

    pub fn cosh(&self) -> Result<Self, CalcError> {
        let bf = self.to_approx()?;
        let res = with_consts(|cc| bf.cosh(APPROX_PREC, RM, cc));
        Self::from_bigfloat(res)
    }

    pub fn tanh(&self) -> Result<Self, CalcError> {
        let bf = self.to_approx()?;
        let res = with_consts(|cc| bf.tanh(APPROX_PREC, RM, cc));
        Self::from_bigfloat(res)
    }

    pub fn asinh(&self) -> Result<Self, CalcError> {
        let bf = self.to_approx()?;
        let res = with_consts(|cc| bf.asinh(APPROX_PREC, RM, cc));
        Self::from_bigfloat(res)
    }

    pub fn acosh(&self) -> Result<Self, CalcError> {
        let one = Self::one();
        if self.cmp_numeric(&one) == Ordering::Less {
            return Err(CalcError::MathDomainError("acosh requires x >= 1".into()));
        }
        let bf = self.to_approx()?;
        let res = with_consts(|cc| bf.acosh(APPROX_PREC, RM, cc));
        Self::from_bigfloat(res)
    }

    pub fn atanh(&self) -> Result<Self, CalcError> {
        let one = Self::one();
        let neg_one = Self::from_i64(-1);
        if self.cmp_numeric(&neg_one) != Ordering::Greater
            || self.cmp_numeric(&one) != Ordering::Less
        {
            return Err(CalcError::MathDomainError("atanh domain is (-1, 1)".into()));
        }
        let bf = self.to_approx()?;
        let res = with_consts(|cc| bf.atanh(APPROX_PREC, RM, cc));
        Self::from_bigfloat(res)
    }

    pub fn log_base(&self, base: &Self) -> Result<Self, CalcError> {
        if !self.is_positive() {
            return Err(CalcError::MathDomainError("logn requires x > 0".into()));
        }
        if !base.is_positive() || base.is_one() {
            return Err(CalcError::MathDomainError(
                "logn requires base > 0 and base != 1".into(),
            ));
        }
        let ln_x = self.ln()?;
        let ln_b = base.ln()?;
        ln_x.checked_div(&ln_b)
    }

    pub fn ln(&self) -> Result<Self, CalcError> {
        if !self.is_positive() {
            return Err(CalcError::MathDomainError("ln requires x > 0".into()));
        }
        let bf = self.to_approx()?;
        let res = with_consts(|cc| bf.ln(APPROX_PREC, RM, cc));
        Self::from_bigfloat(res)
    }

    pub fn log10(&self) -> Result<Self, CalcError> {
        if !self.is_positive() {
            return Err(CalcError::MathDomainError("log10 requires x > 0".into()));
        }
        let bf = self.to_approx()?;
        let res = with_consts(|cc| bf.log10(APPROX_PREC, RM, cc));
        Self::from_bigfloat(res)
    }

    pub fn log2(&self) -> Result<Self, CalcError> {
        if !self.is_positive() {
            return Err(CalcError::MathDomainError("log2 requires x > 0".into()));
        }
        let bf = self.to_approx()?;
        let res = with_consts(|cc| bf.log2(APPROX_PREC, RM, cc));
        Self::from_bigfloat(res)
    }

    pub fn exp(&self) -> Result<Self, CalcError> {
        let bf = self.to_approx()?;
        let res = with_consts(|cc| bf.exp(APPROX_PREC, RM, cc));
        Self::from_bigfloat(res)
    }

    /// Return `Some(i64)` if this number is an exact integer fitting in `i64`.
    pub fn to_i64_exact(&self) -> Option<i64> {
        let n = self.to_i128_exact()?;
        i64::try_from(n).ok()
    }

    /// Return `Some(i128)` if this number is an exact integer fitting in `i128`.
    pub fn to_i128_exact(&self) -> Option<i128> {
        match self {
            Self::Exact(r) => {
                if !r.denominator().is_one() {
                    return None;
                }
                i128::try_from(r.numerator()).ok()
            }
            Self::Approx(bf) => {
                if !bf.fract().is_zero() {
                    return None;
                }
                bigfloat_to_i128(bf)
            }
        }
    }

    /// Return `Some(u64)` if this number is a non-negative exact integer fitting in `u64`.
    pub fn to_u64_exact(&self) -> Option<u64> {
        let n = self.to_i128_exact()?;
        u64::try_from(n).ok()
    }

    /// Return `Some(u128)` if this number is a non-negative exact integer fitting in `u128`.
    pub fn to_u128_exact(&self) -> Option<u128> {
        match self {
            Self::Exact(r) => {
                if !r.denominator().is_one() || r.is_negative() {
                    return None;
                }
                u128::try_from(r.numerator()).ok()
            }
            Self::Approx(bf) => {
                if !bf.fract().is_zero() || bf.is_negative() {
                    return None;
                }
                bigfloat_to_u128(bf)
            }
        }
    }

    /// Return `Some(IBig)` if this number is an exact integer.
    pub fn to_ibig_exact(&self) -> Option<IBig> {
        match self {
            Self::Exact(r) => {
                if r.denominator().is_one() {
                    Some(r.numerator().clone())
                } else {
                    None
                }
            }
            Self::Approx(bf) => {
                if !bf.fract().is_zero() {
                    return None;
                }
                bigfloat_to_ibig(bf)
            }
        }
    }

    /// Return `(is_negative, significant_decimal_digits, base10_exponent)` rounded
    /// half-away-from-zero to `sig_figs` significant decimal digits.
    ///
    /// For zero, returns `(false, "0".into(), 0)`.
    /// For example, `-123.45` with `sig_figs = 24` returns `(true, "12345".into(), 2)`
    /// (with trailing zeros stripped).
    pub fn to_decimal_sci(&self, sig_figs: usize) -> (bool, String, i64) {
        if self.is_zero() {
            return (false, "0".to_string(), 0);
        }

        let (neg, raw_digits, raw_exp) = match self {
            Self::Exact(r) => rbig_to_decimal_sci(r, sig_figs),
            Self::Approx(bf) => bigfloat_to_decimal_sci(bf, sig_figs),
        };

        let trimmed = raw_digits.trim_end_matches('0');
        if trimmed.is_empty() {
            (false, "0".to_string(), 0)
        } else {
            (neg, trimmed.to_string(), raw_exp)
        }
    }

    /// Approximate base-10 exponent `floor(log10(|self|))` for range checks (e.g. auto-sci, SI prefix).
    pub fn log10_floor(&self) -> Option<i64> {
        if self.is_zero() {
            return None;
        }
        let (_, _, exp) = self.to_decimal_sci(4);
        Some(exp)
    }

    /// Best-effort conversion to `f64` (primarily for tests and approximate comparisons).
    pub fn to_f64(&self) -> Option<f64> {
        if self.is_zero() {
            return Some(0.0);
        }
        let (neg, sig, exp) = self.to_decimal_sci(17);
        let sign = if neg { "-" } else { "" };
        let s = if sig.len() == 1 {
            format!("{sign}{sig}e{exp}")
        } else {
            format!("{sign}{}.{}e{exp}", &sig[..1], &sig[1..])
        };
        s.parse::<f64>().ok().filter(|v| v.is_finite())
    }
}

/// Convert `RBig` to `BigFloat` at `APPROX_PREC` via exact hex parsing of numerator & denominator.
fn rbig_to_bigfloat(r: &RBig) -> Result<BigFloat, CalcError> {
    if r.is_zero() {
        return Ok(BigFloat::new(APPROX_PREC));
    }
    let num = r.numerator();
    let den = r.denominator();

    let num_hex = num.in_radix(16).to_string();
    let den_hex = den.in_radix(16).to_string();
    let num_prec = num.bit_len().max(APPROX_PREC + 64);
    let den_prec = den.bit_len().max(APPROX_PREC + 64);

    let (num_bf, den_bf) = with_consts(|cc| {
        let nb = BigFloat::parse(&num_hex, Radix::Hex, num_prec, RM, cc);
        let db = BigFloat::parse(&den_hex, Radix::Hex, den_prec, RM, cc);
        (nb, db)
    });

    let q = num_bf.div(&den_bf, APPROX_PREC, RM);
    if q.is_nan() {
        return Err(CalcError::MathDomainError(
            "invalid rational conversion".into(),
        ));
    }
    if q.is_inf() {
        return Err(CalcError::Overflow);
    }
    Ok(q)
}

/// Convert a non-zero `RBig` to `(is_neg, sig_digits, exp10)` rounded to `sig_figs` digits.
fn rbig_to_decimal_sci(r: &RBig, sig_figs: usize) -> (bool, String, i64) {
    let neg = r.is_negative();
    let abs_r = r.clone().abs();
    let num = abs_r.numerator().unsigned_abs();
    let den = abs_r.denominator();

    // Estimate exp10 = floor(log10(num / den)) using bit lengths: log10(2) ≈ 0.30103.
    let (lo, _) = num.log2_bounds();
    let (_, dhi) = den.log2_bounds();
    let log2_est = lo as i64 - dhi as i64;
    let mut exp10 = ((log2_est as f64) * std::f64::consts::LOG10_2).floor() as i64;

    // We want floor(abs_r * 10^(sig_figs - 1 - exp10)) to have exactly `sig_figs` digits.
    // Adjust exp10 so that 10^(sig_figs - 1) <= scaled < 10^sig_figs.
    let low_bound = UBig::from(10u8).pow(sig_figs - 1);
    let high_bound = UBig::from(10u8).pow(sig_figs);

    loop {
        let shift = (sig_figs as i64 - 1) - exp10;
        let (s_num, s_den) = if shift >= 0 {
            (
                num.clone() * UBig::from(10u8).pow(shift as usize),
                den.clone(),
            )
        } else {
            (
                num.clone(),
                den.clone() * UBig::from(10u8).pow((-shift) as usize),
            )
        };

        let q = &s_num / &s_den;
        if q < low_bound {
            exp10 -= 1;
            continue;
        }
        if q >= high_bound {
            exp10 += 1;
            continue;
        }

        // Round half-away-from-zero: if 2 * rem >= s_den, round up.
        let rem = &s_num % &s_den;
        let mut rounded = q;
        if (&rem << 1) >= s_den {
            rounded += UBig::ONE;
            if rounded >= high_bound {
                rounded /= UBig::from(10u8);
                exp10 += 1;
            }
        }
        return (neg, rounded.to_string(), exp10);
    }
}

/// Convert a non-zero `BigFloat` to `(is_neg, sig_digits, exp10)` rounded to `sig_figs` digits.
fn bigfloat_to_decimal_sci(bf: &BigFloat, sig_figs: usize) -> (bool, String, i64) {
    let Ok((sign, digits, exp)) = with_consts(|cc| bf.convert_to_radix(Radix::Dec, RM, cc)) else {
        return (false, "0".to_string(), 0);
    };
    let neg = sign == Sign::Neg;

    // `astro_float::convert_to_radix` returns `digits` as base-10 digits (0..=9)
    // representing `0.d_0 d_1 ... * 10^exp`, so the value is `d_0.d_1... * 10^(exp - 1)`.
    let first_nz = match digits.iter().position(|&d| d != 0) {
        Some(i) => i,
        None => return (false, "0".to_string(), 0),
    };
    let sig = &digits[first_nz..];
    let mut exp10 = (exp as i64) - 1 - (first_nz as i64);

    if sig.len() <= sig_figs {
        let s: String = sig.iter().map(|&d| (b'0' + d) as char).collect();
        return (neg, s, exp10);
    }

    // Round half-away-from-zero at `sig_figs`.
    let mut kept: Vec<u8> = sig[..sig_figs].to_vec();
    let round_up = sig[sig_figs] >= 5;
    if round_up {
        let mut carry = 1u8;
        for d in kept.iter_mut().rev() {
            let sum = *d + carry;
            if sum >= 10 {
                *d = 0;
                carry = 1;
            } else {
                *d = sum;
                carry = 0;
                break;
            }
        }
        if carry > 0 {
            kept.insert(0, 1);
            kept.pop();
            exp10 += 1;
        }
    }

    let s: String = kept.iter().map(|&d| (b'0' + d) as char).collect();
    (neg, s, exp10)
}

fn bigfloat_to_ibig(bf: &BigFloat) -> Option<IBig> {
    if bf.is_zero() {
        return Some(IBig::ZERO);
    }
    let (sign, digits, exp) = with_consts(|cc| bf.convert_to_radix(Radix::Dec, RM, cc)).ok()?;
    if exp <= 0 {
        return Some(IBig::ZERO);
    }
    let exp_u = exp as usize;
    if exp_u > 10_000 {
        return None;
    }
    let mut s = String::with_capacity(exp_u);
    for i in 0..exp_u {
        let d = digits.get(i).copied().unwrap_or(0);
        s.push((b'0' + d) as char);
    }
    let mag = UBig::from_str_radix(&s, 10).ok()?;
    let mut out = IBig::from(mag);
    if sign == Sign::Neg {
        out = -out;
    }
    Some(out)
}

fn bigfloat_to_i128(bf: &BigFloat) -> Option<i128> {
    let ib = bigfloat_to_ibig(bf)?;
    i128::try_from(&ib).ok()
}

fn bigfloat_to_u128(bf: &BigFloat) -> Option<u128> {
    let ib = bigfloat_to_ibig(bf)?;
    u128::try_from(&ib).ok()
}

fn exact_cube_root_ubig(n: &UBig) -> Option<UBig> {
    if n.is_zero() || n.is_one() {
        return Some(n.clone());
    }
    let bits = n.bit_len();
    let mut lo = UBig::ONE;
    let mut hi = UBig::ONE << (bits.div_ceil(3) + 1);
    while lo <= hi {
        let mid = (&lo + &hi) >> 1;
        let cube = &mid * &mid * &mid;
        match cube.cmp(n) {
            Ordering::Equal => return Some(mid),
            Ordering::Less => lo = mid + UBig::ONE,
            Ordering::Greater => {
                if mid.is_zero() {
                    break;
                }
                hi = mid - UBig::ONE;
            }
        }
    }
    None
}
