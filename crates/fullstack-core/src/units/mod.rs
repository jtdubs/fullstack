pub mod registry;

use std::fmt;

use rust_decimal::Decimal;
use rust_decimal::prelude::*;
use serde::{Deserialize, Serialize};

use crate::error::CalcError;

/// Fixed 9-element vector of physical dimension exponents:
/// `[Length, Mass, Time, Current, Temperature, Amount, Luminosity, Data, Angle]`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default, Serialize, Deserialize)]
pub struct Dimension(pub [i8; 9]);

impl Dimension {
    pub const ZERO: Self = Self([0; 9]);
    pub const LENGTH: Self = Self([1, 0, 0, 0, 0, 0, 0, 0, 0]);
    pub const MASS: Self = Self([0, 1, 0, 0, 0, 0, 0, 0, 0]);
    pub const TIME: Self = Self([0, 0, 1, 0, 0, 0, 0, 0, 0]);
    pub const CURRENT: Self = Self([0, 0, 0, 1, 0, 0, 0, 0, 0]);
    pub const TEMPERATURE: Self = Self([0, 0, 0, 0, 1, 0, 0, 0, 0]);
    pub const AMOUNT: Self = Self([0, 0, 0, 0, 0, 1, 0, 0, 0]);
    pub const LUMINOSITY: Self = Self([0, 0, 0, 0, 0, 0, 1, 0, 0]);
    pub const DATA: Self = Self([0, 0, 0, 0, 0, 0, 0, 1, 0]);
    pub const ANGLE: Self = Self([0, 0, 0, 0, 0, 0, 0, 0, 1]);

    pub const AREA: Self = Self([2, 0, 0, 0, 0, 0, 0, 0, 0]);
    pub const VOLUME: Self = Self([3, 0, 0, 0, 0, 0, 0, 0, 0]);
    pub const FREQUENCY: Self = Self([0, 0, -1, 0, 0, 0, 0, 0, 0]);
    pub const VELOCITY: Self = Self([1, 0, -1, 0, 0, 0, 0, 0, 0]);
    pub const ACCELERATION: Self = Self([1, 0, -2, 0, 0, 0, 0, 0, 0]);
    pub const FORCE: Self = Self([1, 1, -2, 0, 0, 0, 0, 0, 0]);
    pub const PRESSURE: Self = Self([-1, 1, -2, 0, 0, 0, 0, 0, 0]);
    pub const ENERGY: Self = Self([2, 1, -2, 0, 0, 0, 0, 0, 0]);
    pub const POWER: Self = Self([2, 1, -3, 0, 0, 0, 0, 0, 0]);
    pub const CHARGE: Self = Self([0, 0, 1, 1, 0, 0, 0, 0, 0]);
    pub const VOLTAGE: Self = Self([2, 1, -3, -1, 0, 0, 0, 0, 0]);
    pub const RESISTANCE: Self = Self([2, 1, -3, -2, 0, 0, 0, 0, 0]);
    pub const CONDUCTANCE: Self = Self([-2, -1, 3, 2, 0, 0, 0, 0, 0]);
    pub const CAPACITANCE: Self = Self([-2, -1, 4, 2, 0, 0, 0, 0, 0]);
    pub const INDUCTANCE: Self = Self([2, 1, -2, -2, 0, 0, 0, 0, 0]);
    pub const MAGNETIC_FLUX: Self = Self([2, 1, -2, -1, 0, 0, 0, 0, 0]);
    pub const MAGNETIC_FLUX_DENSITY: Self = Self([0, 1, -2, -1, 0, 0, 0, 0, 0]);

    pub fn is_zero(self) -> bool {
        self.0 == [0; 9]
    }

    pub fn checked_add(self, rhs: Self) -> Result<Self, CalcError> {
        let mut out = [0i8; 9];
        for (i, slot) in out.iter_mut().enumerate() {
            *slot = self.0[i].checked_add(rhs.0[i]).ok_or(CalcError::Overflow)?;
        }
        Ok(Self(out))
    }

    pub fn checked_sub(self, rhs: Self) -> Result<Self, CalcError> {
        let mut out = [0i8; 9];
        for (i, slot) in out.iter_mut().enumerate() {
            *slot = self.0[i].checked_sub(rhs.0[i]).ok_or(CalcError::Overflow)?;
        }
        Ok(Self(out))
    }

    pub fn scale(self, factor: i8) -> Result<Self, CalcError> {
        let mut out = [0i8; 9];
        for (i, slot) in out.iter_mut().enumerate() {
            *slot = self.0[i].checked_mul(factor).ok_or(CalcError::Overflow)?;
        }
        Ok(Self(out))
    }

    pub fn div_exact(self, divisor: i8) -> Option<Self> {
        if divisor == 0 {
            return None;
        }
        let mut out = [0i8; 9];
        for (i, slot) in out.iter_mut().enumerate() {
            if self.0[i] % divisor != 0 {
                return None;
            }
            *slot = self.0[i] / divisor;
        }
        Some(Self(out))
    }

    pub fn to_si_terms(self) -> Vec<UnitTerm> {
        const BASE_SYMBOLS: [&str; 9] = ["m", "kg", "s", "A", "K", "mol", "cd", "B", "rad"];
        const BASE_DIMS: [Dimension; 9] = [
            Dimension::LENGTH,
            Dimension::MASS,
            Dimension::TIME,
            Dimension::CURRENT,
            Dimension::TEMPERATURE,
            Dimension::AMOUNT,
            Dimension::LUMINOSITY,
            Dimension::DATA,
            Dimension::ANGLE,
        ];
        let mut terms = Vec::new();
        for i in 0..9 {
            if self.0[i] != 0 {
                terms.push(UnitTerm {
                    symbol: BASE_SYMBOLS[i].to_string(),
                    exp: self.0[i],
                    base_dim: BASE_DIMS[i],
                    base_scale: Decimal::ONE,
                });
            }
        }
        terms
    }
}

impl fmt::Display for Dimension {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        const NAMES: [&str; 9] = ["L", "M", "T", "I", "Θ", "N", "J", "Data", "Angle"];
        if self.is_zero() {
            return write!(f, "dimensionless");
        }
        let mut first = true;
        for (i, &exp) in self.0.iter().enumerate() {
            if exp == 0 {
                continue;
            }
            if !first {
                write!(f, "·")?;
            }
            first = false;
            if exp == 1 {
                write!(f, "{}", NAMES[i])?;
            } else {
                write!(f, "{}^{}", NAMES[i], exp)?;
            }
        }
        Ok(())
    }
}

/// Affine temperature scale for pure temperature quantities.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum TempScale {
    Kelvin,
    Celsius,
    Fahrenheit,
}

impl TempScale {
    pub fn to_kelvin(self, value: Decimal) -> Result<Decimal, CalcError> {
        match self {
            Self::Kelvin => Ok(value),
            Self::Celsius => value
                .checked_add(Decimal::new(27315, 2))
                .ok_or(CalcError::Overflow),
            Self::Fahrenheit => {
                // (F - 32) * 5 / 9 + 273.15
                let c = value
                    .checked_sub(Decimal::from(32))
                    .ok_or(CalcError::Overflow)?
                    .checked_mul(Decimal::from(5))
                    .ok_or(CalcError::Overflow)?
                    .checked_div(Decimal::from(9))
                    .ok_or(CalcError::Overflow)?;
                c.checked_add(Decimal::new(27315, 2))
                    .ok_or(CalcError::Overflow)
            }
        }
    }

    pub fn from_kelvin(self, kelvin: Decimal) -> Result<Decimal, CalcError> {
        match self {
            Self::Kelvin => Ok(kelvin),
            Self::Celsius => kelvin
                .checked_sub(Decimal::new(27315, 2))
                .ok_or(CalcError::Overflow),
            Self::Fahrenheit => {
                // (K - 273.15) * 9 / 5 + 32
                let c = kelvin
                    .checked_sub(Decimal::new(27315, 2))
                    .ok_or(CalcError::Overflow)?;
                c.checked_mul(Decimal::from(9))
                    .ok_or(CalcError::Overflow)?
                    .checked_div(Decimal::from(5))
                    .ok_or(CalcError::Overflow)?
                    .checked_add(Decimal::from(32))
                    .ok_or(CalcError::Overflow)
            }
        }
    }
}

/// A single symbolic unit factor in a compound unit expression (e.g., `km^1` or `hr^-1`).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct UnitTerm {
    pub symbol: String,
    pub exp: i8,
    pub base_dim: Dimension,
    pub base_scale: Decimal,
}

/// A runtime unit expression combining dimensional exponents, SI scale factor,
/// optional affine temperature scale, and display terms.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct UnitExpr {
    pub dim: Dimension,
    /// Linear scale factor to canonical SI base units.
    pub scale: Decimal,
    /// Present only for pure single affine temperature units (`K`, `degC`, `degF`).
    pub temp_scale: Option<TempScale>,
    pub terms: Vec<UnitTerm>,
}

impl UnitExpr {
    pub fn is_affine_temp(&self) -> bool {
        matches!(
            self.temp_scale,
            Some(TempScale::Celsius | TempScale::Fahrenheit)
        )
    }

    pub fn from_si_base(dim: Dimension) -> Self {
        let temp_scale = if dim == Dimension::TEMPERATURE {
            Some(TempScale::Kelvin)
        } else {
            None
        };
        Self {
            dim,
            scale: Decimal::ONE,
            temp_scale,
            terms: dim.to_si_terms(),
        }
    }

    /// Convert a numeric value from `self` into `target`.
    pub fn convert_value(&self, value: Decimal, target: &Self) -> Result<Decimal, CalcError> {
        if self.dim != target.dim {
            return Err(CalcError::DimensionMismatch {
                op: "convert",
                lhs: self.dim,
                rhs: target.dim,
            });
        }
        if let (Some(src_t), Some(dst_t)) = (self.temp_scale, target.temp_scale) {
            let k = src_t.to_kelvin(value)?;
            return dst_t.from_kelvin(k);
        }
        let in_si = value.checked_mul(self.scale).ok_or(CalcError::Overflow)?;
        if target.scale.is_zero() {
            return Err(CalcError::DivisionByZero);
        }
        in_si.checked_div(target.scale).ok_or(CalcError::Overflow)
    }

    /// Combine two units via multiplication (`invert_rhs = false`) or division (`invert_rhs = true`),
    /// folding any terms that share the same base dimension and returning
    /// `(num_factor, den_factor, new_unit)` so callers can multiply before dividing.
    pub fn combine(
        &self,
        rhs: &Self,
        invert_rhs: bool,
    ) -> Result<(Decimal, Decimal, Self), CalcError> {
        let new_dim = if invert_rhs {
            self.dim.checked_sub(rhs.dim)?
        } else {
            self.dim.checked_add(rhs.dim)?
        };

        if new_dim.is_zero() {
            let (num, den) = if invert_rhs {
                (self.scale, rhs.scale)
            } else {
                (
                    self.scale
                        .checked_mul(rhs.scale)
                        .ok_or(CalcError::Overflow)?,
                    Decimal::ONE,
                )
            };
            return Ok((
                num,
                den,
                Self {
                    dim: Dimension::ZERO,
                    scale: Decimal::ONE,
                    temp_scale: None,
                    terms: Vec::new(),
                },
            ));
        }

        let mut terms = self.terms.clone();
        let mut num_factor = Decimal::ONE;
        let mut den_factor = Decimal::ONE;

        for rterm in &rhs.terms {
            let signed_exp = if invert_rhs {
                rterm.exp.checked_neg().ok_or(CalcError::Overflow)?
            } else {
                rterm.exp
            };

            if let Some(existing) = terms.iter_mut().find(|t| t.base_dim == rterm.base_dim) {
                // Convert rterm into existing's scale before adding exponents,
                // keeping numerator and denominator separate to avoid premature rounding.
                let abs_exp = i32::from(signed_exp.unsigned_abs());
                let r_pow = decimal_powu(rterm.base_scale, abs_exp as u32)?;
                let e_pow = decimal_powu(existing.base_scale, abs_exp as u32)?;
                if signed_exp > 0 {
                    num_factor = num_factor.checked_mul(r_pow).ok_or(CalcError::Overflow)?;
                    den_factor = den_factor.checked_mul(e_pow).ok_or(CalcError::Overflow)?;
                } else if signed_exp < 0 {
                    num_factor = num_factor.checked_mul(e_pow).ok_or(CalcError::Overflow)?;
                    den_factor = den_factor.checked_mul(r_pow).ok_or(CalcError::Overflow)?;
                }
                existing.exp = existing
                    .exp
                    .checked_add(signed_exp)
                    .ok_or(CalcError::Overflow)?;
            } else {
                terms.push(UnitTerm {
                    symbol: rterm.symbol.clone(),
                    exp: signed_exp,
                    base_dim: rterm.base_dim,
                    base_scale: rterm.base_scale,
                });
            }
        }

        terms.retain(|t| t.exp != 0);
        let new_scale = compute_terms_scale(&terms)?;

        Ok((
            num_factor,
            den_factor,
            Self {
                dim: new_dim,
                scale: new_scale,
                temp_scale: None,
                terms,
            },
        ))
    }

    pub fn powi(&self, exp: i8) -> Result<Self, CalcError> {
        let new_dim = self.dim.scale(exp)?;
        if new_dim.is_zero() {
            return Ok(Self {
                dim: Dimension::ZERO,
                scale: Decimal::ONE,
                temp_scale: None,
                terms: Vec::new(),
            });
        }
        let mut terms = Vec::with_capacity(self.terms.len());
        for t in &self.terms {
            let e = t.exp.checked_mul(exp).ok_or(CalcError::Overflow)?;
            if e != 0 {
                terms.push(UnitTerm {
                    symbol: t.symbol.clone(),
                    exp: e,
                    base_dim: t.base_dim,
                    base_scale: t.base_scale,
                });
            }
        }
        let new_scale = compute_terms_scale(&terms)?;
        Ok(Self {
            dim: new_dim,
            scale: new_scale,
            temp_scale: None,
            terms,
        })
    }

    pub fn sqrt(&self) -> Result<(Decimal, Self), CalcError> {
        let new_dim = self.dim.div_exact(2).ok_or_else(|| {
            CalcError::InvalidOperation(format!(
                "cannot take square root of unit with odd dimension exponents ({})",
                self
            ))
        })?;
        // Check if every term exponent is even; if so, preserve unit symbols cleanly.
        if self.terms.iter().all(|t| t.exp % 2 == 0) {
            let terms: Vec<UnitTerm> = self
                .terms
                .iter()
                .map(|t| UnitTerm {
                    symbol: t.symbol.clone(),
                    exp: t.exp / 2,
                    base_dim: t.base_dim,
                    base_scale: t.base_scale,
                })
                .collect();
            let new_scale = compute_terms_scale(&terms)?;
            return Ok((
                Decimal::ONE,
                Self {
                    dim: new_dim,
                    scale: new_scale,
                    temp_scale: None,
                    terms,
                },
            ));
        }

        // Otherwise convert to SI base units first using full Decimal precision.
        let sqrt_scale = self.scale.sqrt().ok_or(CalcError::Overflow)?;
        Ok((sqrt_scale, Self::from_si_base(new_dim)))
    }

    /// Canonicalize a quantity `(value, self)` into a named SI derived unit (with an appropriate
    /// SI prefix) when one exists for `self.dim`, otherwise into SI base units.
    pub fn simplify_quantity(&self, value: Decimal) -> Result<(Decimal, Self), CalcError> {
        if let Some(ts) = self.temp_scale {
            // Pure temperatures convert to Kelvin when simplified through this helper.
            let k = ts.to_kelvin(value)?;
            let target = Self::from_si_base(Dimension::TEMPERATURE);
            return Ok((k, target));
        }

        let in_si = value.checked_mul(self.scale).ok_or(CalcError::Overflow)?;

        if let Some((canonical_symbol, dim, allow_si_prefix)) =
            registry::canonical_si_unit(self.dim)
        {
            if allow_si_prefix && !in_si.is_zero() {
                let (scaled_val, prefix, prefix_scale) = choose_si_prefix(in_si);
                let sym = format!("{prefix}{canonical_symbol}");
                return Ok((
                    scaled_val,
                    Self {
                        dim,
                        scale: prefix_scale,
                        temp_scale: None,
                        terms: vec![UnitTerm {
                            symbol: sym,
                            exp: 1,
                            base_dim: dim,
                            base_scale: prefix_scale,
                        }],
                    },
                ));
            }
            return Ok((
                in_si,
                Self {
                    dim,
                    scale: Decimal::ONE,
                    temp_scale: None,
                    terms: vec![UnitTerm {
                        symbol: canonical_symbol.to_string(),
                        exp: 1,
                        base_dim: dim,
                        base_scale: Decimal::ONE,
                    }],
                },
            ));
        }

        Ok((in_si, Self::from_si_base(self.dim)))
    }
}

impl fmt::Display for UnitExpr {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        if self.terms.is_empty() {
            return Ok(());
        }
        let num: Vec<&UnitTerm> = self.terms.iter().filter(|t| t.exp > 0).collect();
        let den: Vec<&UnitTerm> = self.terms.iter().filter(|t| t.exp < 0).collect();

        if num.is_empty() {
            write!(f, "1")?;
        } else {
            for (i, t) in num.iter().enumerate() {
                if i > 0 {
                    write!(f, "*")?;
                }
                if t.exp == 1 {
                    write!(f, "{}", t.symbol)?;
                } else {
                    write!(f, "{}^{}", t.symbol, t.exp)?;
                }
            }
        }

        if !den.is_empty() {
            write!(f, "/")?;
            if den.len() > 1 {
                write!(f, "(")?;
            }
            for (i, t) in den.iter().enumerate() {
                if i > 0 {
                    write!(f, "*")?;
                }
                let abs_exp = t.exp.unsigned_abs();
                if abs_exp == 1 {
                    write!(f, "{}", t.symbol)?;
                } else {
                    write!(f, "{}^{}", t.symbol, abs_exp)?;
                }
            }
            if den.len() > 1 {
                write!(f, ")")?;
            }
        }
        Ok(())
    }
}

fn compute_terms_scale(terms: &[UnitTerm]) -> Result<Decimal, CalcError> {
    let mut scale = Decimal::ONE;
    for t in terms {
        let factor = decimal_powi(t.base_scale, t.exp)?;
        scale = scale.checked_mul(factor).ok_or(CalcError::Overflow)?;
    }
    Ok(scale)
}

fn decimal_powu(base: Decimal, exp: u32) -> Result<Decimal, CalcError> {
    let mut acc = Decimal::ONE;
    for _ in 0..exp {
        acc = acc.checked_mul(base).ok_or(CalcError::Overflow)?;
    }
    Ok(acc)
}

pub fn decimal_powi(base: Decimal, exp: i8) -> Result<Decimal, CalcError> {
    if exp == 0 {
        return Ok(Decimal::ONE);
    }
    let acc = decimal_powu(base, u32::from(exp.unsigned_abs()))?;
    if exp < 0 {
        if acc.is_zero() {
            return Err(CalcError::DivisionByZero);
        }
        Decimal::ONE.checked_div(acc).ok_or(CalcError::Overflow)
    } else {
        Ok(acc)
    }
}

fn choose_si_prefix(val: Decimal) -> (Decimal, &'static str, Decimal) {
    let abs = val.abs();
    let prefixes: [(&str, Decimal); 9] = [
        ("T", Decimal::from(1_000_000_000_000i64)),
        ("G", Decimal::from(1_000_000_000i64)),
        ("M", Decimal::from(1_000_000i64)),
        ("k", Decimal::from(1_000i64)),
        ("", Decimal::ONE),
        ("m", Decimal::new(1, 3)),
        ("u", Decimal::new(1, 6)),
        ("n", Decimal::new(1, 9)),
        ("p", Decimal::new(1, 12)),
    ];
    for (prefix, scale) in prefixes {
        if abs >= scale
            && let Some(scaled) = val.checked_div(scale)
        {
            return (scaled, prefix, scale);
        }
    }
    (val, "", Decimal::ONE)
}
