use std::cmp::Ordering;

use dashu_base::{DivRem, Signed, UnsignedAbs};
use dashu_int::{IBig, UBig};
use serde::{Deserialize, Serialize};

use crate::complex::Complex;
use crate::number::Number;

/// Maximum denominator displayed as an exact fraction in `Rational` / `MixedRational` modes
/// before falling back to decimal notation for readability.
const MAX_EXACT_FRAC_DENOM: u64 = 1_000_000;

/// Display notation mode for numeric values.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
pub enum NumberFormat {
    /// Clean decimal for everyday magnitudes (`1e-6 <= |x| < 1e12`),
    /// automatic scientific notation outside that range.
    #[default]
    Normal,
    /// Fixed number of decimal places (`0..=15`).
    Fixed(u32),
    /// Always scientific notation (`1.234e5`).
    Scientific,
    /// Engineering notation (exponent is always a multiple of 3).
    Engineering,
    /// Improper fraction snapped to divisor grid `1/denom` (reduced by gcd, e.g. `11/8`).
    Fraction(u32),
    /// Mixed fraction snapped to divisor grid `1/denom` (reduced by gcd, e.g. `1 3/8`).
    Mixed(u32),
    /// Exact reduced improper rational fraction (e.g. `1/3`, `340/9`); irrationals show decimal.
    Rational,
    /// Exact reduced mixed rational fraction (e.g. `1/3`, `37 7/9`); irrationals show decimal.
    MixedRational,
}

/// Display radix for integer scalar values.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
pub enum NumberBase {
    #[default]
    Dec,
    Hex,
    Bin,
    Oct,
}

/// Formatting preferences owned by `Calculator`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
pub struct FormatOptions {
    pub number_format: NumberFormat,
    pub number_base: NumberBase,
    pub thousands_sep: bool,
}

impl FormatOptions {
    pub const fn raw() -> Self {
        Self {
            number_format: NumberFormat::Normal,
            number_base: NumberBase::Dec,
            thousands_sep: false,
        }
    }

    pub fn status_pills(self) -> Vec<String> {
        let mut pills = Vec::new();
        match self.number_base {
            NumberBase::Dec => {}
            NumberBase::Hex => pills.push("HEX".to_string()),
            NumberBase::Bin => pills.push("BIN".to_string()),
            NumberBase::Oct => pills.push("OCT".to_string()),
        }
        match self.number_format {
            NumberFormat::Normal => {}
            NumberFormat::Fixed(n) => pills.push(format!("FIX {n}")),
            NumberFormat::Scientific => pills.push("SCI".to_string()),
            NumberFormat::Engineering => pills.push("ENG".to_string()),
            NumberFormat::Fraction(d) => pills.push(format!("FRAC {d}")),
            NumberFormat::Mixed(d) => pills.push(format!("MIXED {d}")),
            NumberFormat::Rational => pills.push("RAT".to_string()),
            NumberFormat::MixedRational => pills.push("MRAT".to_string()),
        }
        if self.thousands_sep {
            pills.push("SEP".to_string());
        }
        pills
    }
}

/// Number of significant decimal figures shown in `Normal`, `Scientific`, and `Engineering` modes.
const DISPLAY_SIG_FIGS: usize = 24;

/// Format a `Number` using default raw formatting (clean decimal, auto-scientific for
/// very large/small magnitudes, no thousands separators).
pub fn format_number(n: &Number) -> String {
    format_number_with(n, FormatOptions::raw())
}

/// Format a `Number` according to the given `FormatOptions`.
pub fn format_number_with(n: &Number, opts: FormatOptions) -> String {
    if opts.number_base != NumberBase::Dec
        && let Some(i) = n.to_i128_exact()
    {
        return format_radix(i, opts.number_base);
    }

    match opts.number_format {
        NumberFormat::Normal => format_normal(n, opts.thousands_sep),
        NumberFormat::Fixed(dp) => format_fixed(n, dp, opts.thousands_sep),
        NumberFormat::Scientific => format_sci(n, false),
        NumberFormat::Engineering => format_sci(n, true),
        NumberFormat::Fraction(max_denom) => {
            format_fraction(n, max_denom, false, opts.thousands_sep)
        }
        NumberFormat::Mixed(max_denom) => format_fraction(n, max_denom, true, opts.thousands_sep),
        NumberFormat::Rational => format_exact_rational(n, false, opts.thousands_sep),
        NumberFormat::MixedRational => format_exact_rational(n, true, opts.thousands_sep),
    }
}

/// Format a `Complex` number according to the given `FormatOptions` (always in decimal radix).
pub fn format_complex_with(z: &Complex, opts: FormatOptions) -> String {
    let dec_opts = FormatOptions {
        number_base: NumberBase::Dec,
        ..opts
    };
    if z.im.is_zero() {
        return format_number_with(&z.re, dec_opts);
    }
    let im_mag_str = format_number_with(&z.im.abs(), dec_opts);
    let im_term = if im_mag_str == "1" {
        "i".to_string()
    } else {
        format!("{im_mag_str}i")
    };
    if z.re.is_zero() {
        if z.im.is_negative() {
            format!("-{im_term}")
        } else {
            im_term
        }
    } else {
        let re_str = format_number_with(&z.re, dec_opts);
        if z.im.is_negative() {
            format!("{re_str} - {im_term}")
        } else {
            format!("{re_str} + {im_term}")
        }
    }
}

fn format_normal(n: &Number, thousands_sep: bool) -> String {
    if n.is_zero() {
        return "0".to_string();
    }
    let (neg, sig, exp) = n.to_decimal_sci(DISPLAY_SIG_FIGS);
    if sig == "0" {
        return "0".to_string();
    }
    if !(-6..12).contains(&exp) {
        format_sci_parts(neg, &sig, exp, false)
    } else {
        let s = format_plain_decimal(neg, &sig, exp);
        if thousands_sep {
            insert_thousands_sep(&s)
        } else {
            s
        }
    }
}

fn format_exact_rational(n: &Number, mixed: bool, thousands_sep: bool) -> String {
    if n.is_zero() {
        return "0".to_string();
    }
    let Some(r) = n.as_exact() else {
        return format_normal(n, thousands_sep);
    };
    if should_auto_sci(n) {
        return format_sci(n, false);
    }

    let den = r.denominator();
    if den.is_one() {
        let s = r.numerator().to_string();
        return if thousands_sep {
            insert_thousands_sep(&s)
        } else {
            s
        };
    }

    if *den > UBig::from(MAX_EXACT_FRAC_DENOM) {
        return format_normal(n, thousands_sep);
    }

    let neg = r.is_negative();
    let sign = if neg { "-" } else { "" };
    let num_mag = r.numerator().unsigned_abs();
    let den_str = den.to_string();

    if mixed {
        let (whole, rem) = num_mag.div_rem(den);
        if whole.is_zero() {
            format!("{sign}{rem}/{den_str}")
        } else {
            let w = if thousands_sep {
                insert_thousands_sep(&whole.to_string())
            } else {
                whole.to_string()
            };
            format!("{sign}{w} {rem}/{den_str}")
        }
    } else {
        let n_str = if thousands_sep {
            insert_thousands_sep(&num_mag.to_string())
        } else {
            num_mag.to_string()
        };
        format!("{sign}{n_str}/{den_str}")
    }
}

fn format_fixed(n: &Number, dp: u32, thousands_sep: bool) -> String {
    if let Some(exp) = n.log10_floor()
        && exp > 40
    {
        return format_sci(n, false);
    }

    let factor = Number::from_i64(10)
        .powi(i64::from(dp))
        .unwrap_or_else(|_| Number::one());
    let scaled = n
        .checked_mul(&factor)
        .and_then(|v| v.round())
        .unwrap_or_else(|_| Number::zero());

    let Some(int_val) = scaled.to_ibig_exact() else {
        return format_sci(n, false);
    };

    let is_neg = int_val < IBig::ZERO;
    let digits = int_val.unsigned_abs().to_string();
    let sign = if is_neg { "-" } else { "" };
    let dp_usize = dp as usize;

    let raw = if dp_usize == 0 {
        format!("{sign}{digits}")
    } else if digits.len() <= dp_usize {
        let zeros = "0".repeat(dp_usize - digits.len());
        format!("{sign}0.{zeros}{digits}")
    } else {
        let split = digits.len() - dp_usize;
        format!("{sign}{}.{}", &digits[..split], &digits[split..])
    };

    if thousands_sep {
        insert_thousands_sep(&raw)
    } else {
        raw
    }
}

fn format_plain_decimal(neg: bool, sig: &str, exp: i64) -> String {
    let sign = if neg { "-" } else { "" };
    if exp < 0 {
        let zeros = "0".repeat((-exp - 1) as usize);
        format!("{sign}0.{zeros}{sig}")
    } else {
        let int_digits = (exp + 1) as usize;
        if sig.len() <= int_digits {
            let zeros = "0".repeat(int_digits - sig.len());
            format!("{sign}{sig}{zeros}")
        } else {
            format!("{sign}{}.{}", &sig[..int_digits], &sig[int_digits..])
        }
    }
}

fn format_fraction(n: &Number, denom_grid: u32, mixed: bool, thousands_sep: bool) -> String {
    if n.is_zero() {
        return "0".to_string();
    }
    if should_auto_sci(n) {
        return format_sci(n, false);
    }

    let neg = n.is_negative();
    let abs = n.abs();
    let Ok(whole_num) = abs.floor() else {
        return format_sci(n, false);
    };
    let Some(mut whole) = whole_num.to_u128_exact() else {
        return format_sci(n, false);
    };
    let Ok(frac) = abs.checked_sub(&whole_num) else {
        return format_sci(n, false);
    };

    let (mut num, mut den) = snap_divisor_grid(&frac, u64::from(denom_grid.max(1)));
    if num == den {
        whole += 1;
        num = 0;
        den = 1;
    }

    let sign = if neg && (whole > 0 || num > 0) {
        "-"
    } else {
        ""
    };

    if num == 0 {
        let s = format!("{sign}{whole}");
        return if thousands_sep {
            insert_thousands_sep(&s)
        } else {
            s
        };
    }

    if mixed {
        if whole == 0 {
            format!("{sign}{num}/{den}")
        } else {
            let w = if thousands_sep {
                insert_thousands_sep(&whole.to_string())
            } else {
                whole.to_string()
            };
            format!("{sign}{w} {num}/{den}")
        }
    } else {
        let Some(total_num) = whole
            .checked_mul(u128::from(den))
            .and_then(|v| v.checked_add(u128::from(num)))
        else {
            return format_sci(n, false);
        };
        let n_str = if thousands_sep {
            insert_thousands_sep(&total_num.to_string())
        } else {
            total_num.to_string()
        };
        format!("{sign}{n_str}/{den}")
    }
}

/// Snap fractional part `f` in `[0, 1)` to the nearest multiple of `1 / denom` and reduce by gcd.
/// The reduced denominator always divides `denom` (e.g. `16` -> `{1,2,4,8,16}`, `24` -> `{1,2,3,4,6,8,12,24}`).
fn snap_divisor_grid(f: &Number, denom: u64) -> (u64, u64) {
    if f.is_zero() || denom <= 1 {
        let half = Number::from_ratio(1, 2);
        return if f.cmp_numeric(&half) != Ordering::Less {
            (1, 1)
        } else {
            (0, 1)
        };
    }
    let scaled = f
        .checked_mul(&Number::from_u64(denom))
        .and_then(|v| v.round())
        .ok();
    let num = scaled
        .and_then(|v| v.to_u64_exact())
        .unwrap_or(0)
        .min(denom);
    if num == 0 {
        return (0, 1);
    }
    if num == denom {
        return (1, 1);
    }
    let g = gcd_u64(num, denom);
    (num / g, denom / g)
}

fn gcd_u64(mut a: u64, mut b: u64) -> u64 {
    while b != 0 {
        let r = a % b;
        a = b;
        b = r;
    }
    a
}

fn should_auto_sci(n: &Number) -> bool {
    let Some(exp) = n.log10_floor() else {
        return false;
    };
    !(-6..12).contains(&exp)
}

fn format_sci(n: &Number, engineering: bool) -> String {
    if n.is_zero() {
        return "0".to_string();
    }
    let (neg, sig, exp) = n.to_decimal_sci(DISPLAY_SIG_FIGS);
    if sig == "0" {
        return "0".to_string();
    }
    format_sci_parts(neg, &sig, exp, engineering)
}

fn format_sci_parts(neg: bool, sig: &str, mut exp: i64, engineering: bool) -> String {
    let mut shift = 0usize;
    if engineering {
        let rem = exp.rem_euclid(3) as usize;
        exp -= rem as i64;
        shift = rem;
    }

    let mut mantissa = String::new();
    let lead_len = 1 + shift;
    if sig.len() <= lead_len {
        mantissa.push_str(sig);
        for _ in 0..(lead_len - sig.len()) {
            mantissa.push('0');
        }
    } else {
        mantissa.push_str(&sig[..lead_len]);
        mantissa.push('.');
        mantissa.push_str(&sig[lead_len..]);
    }

    let sign = if neg { "-" } else { "" };
    format!("{sign}{mantissa}e{exp}")
}

fn insert_thousands_sep(s: &str) -> String {
    let (sign, rest) = if let Some(r) = s.strip_prefix('-') {
        ("-", r)
    } else {
        ("", s)
    };
    let (int_part, frac_part) = match rest.split_once('.') {
        Some((i, f)) => (i, Some(f)),
        None => (rest, None),
    };

    let mut out = String::with_capacity(s.len() + int_part.len() / 3);
    out.push_str(sign);
    let len = int_part.len();
    for (idx, ch) in int_part.chars().enumerate() {
        if idx > 0 && (len - idx) % 3 == 0 {
            out.push(',');
        }
        out.push(ch);
    }
    if let Some(f) = frac_part {
        out.push('.');
        out.push_str(f);
    }
    out
}

/// Compact single-line multi-base summary for programmer modes (`Hex`/`Bin`/`Oct`).
///
/// Returns `None` in `Dec` mode or when `n` is not an exact `i128` integer.
pub fn format_multibase_summary(n: &Number, active_base: NumberBase) -> Option<String> {
    if active_base == NumberBase::Dec {
        return None;
    }
    let i = n.to_i128_exact()?;
    let mag = i.unsigned_abs();
    let bit_len = 128 - mag.leading_zeros();

    let mut parts = Vec::with_capacity(4);
    for (base, label) in [
        (NumberBase::Dec, "DEC"),
        (NumberBase::Hex, "HEX"),
        (NumberBase::Oct, "OCT"),
        (NumberBase::Bin, "BIN"),
    ] {
        if base == active_base {
            continue;
        }
        if base == NumberBase::Bin && bit_len > 32 {
            continue;
        }
        parts.push(format!("{label} {}", format_radix(i, base)));
    }
    if i >= 0 {
        parts.push(format!("{bit_len}b"));
    }
    Some(parts.join("  ·  "))
}

fn format_radix(n: i128, base: NumberBase) -> String {
    let sign = if n < 0 { "-" } else { "" };
    let mag = n.unsigned_abs();
    let (prefix, digits, group) = match base {
        NumberBase::Hex => ("0x", format!("{mag:x}"), 4),
        NumberBase::Bin => ("0b", format!("{mag:b}"), 4),
        NumberBase::Oct => ("0o", format!("{mag:o}"), 3),
        NumberBase::Dec => return n.to_string(),
    };

    let len = digits.len();
    let mut out = String::with_capacity(sign.len() + prefix.len() + len + len / group);
    out.push_str(sign);
    out.push_str(prefix);
    for (idx, ch) in digits.chars().enumerate() {
        if idx > 0 && (len - idx) % group == 0 {
            out.push('_');
        }
        out.push(ch);
    }
    out
}
