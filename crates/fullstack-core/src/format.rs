use rust_decimal::Decimal;
use rust_decimal::prelude::ToPrimitive;
use serde::{Deserialize, Serialize};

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
        }
        if self.thousands_sep {
            pills.push("SEP".to_string());
        }
        pills
    }
}

/// Format a `Decimal` using default raw formatting (clean decimal, auto-scientific for
/// very large/small magnitudes, no thousands separators).
pub fn format_decimal(d: Decimal) -> String {
    format_decimal_with(d, FormatOptions::raw())
}

/// Format a `Decimal` according to the given `FormatOptions`.
pub fn format_decimal_with(d: Decimal, opts: FormatOptions) -> String {
    if opts.number_base != NumberBase::Dec
        && d.fract().is_zero()
        && let Some(n) = d.to_i128()
    {
        return format_radix(n, opts.number_base);
    }

    let mut norm = d.round_sf(24).unwrap_or(d).normalize();
    if norm.is_zero() {
        norm = Decimal::ZERO;
    }

    match opts.number_format {
        NumberFormat::Normal => {
            if should_auto_sci(norm) {
                format_sci(norm, false)
            } else {
                let s = norm.to_string();
                if opts.thousands_sep {
                    insert_thousands_sep(&s)
                } else {
                    s
                }
            }
        }
        NumberFormat::Fixed(dp) => {
            let mut rounded = norm.round_dp(dp);
            if rounded.is_zero() {
                rounded = Decimal::ZERO;
            }
            let s = format!("{rounded:.prec$}", prec = dp as usize);
            if opts.thousands_sep {
                insert_thousands_sep(&s)
            } else {
                s
            }
        }
        NumberFormat::Scientific => format_sci(norm, false),
        NumberFormat::Engineering => format_sci(norm, true),
    }
}

fn should_auto_sci(d: Decimal) -> bool {
    if d.is_zero() {
        return false;
    }
    let abs = d.abs();
    let high = Decimal::from(1_000_000_000_000i64); // 1e12
    let low = Decimal::new(1, 6); // 1e-6
    abs >= high || abs < low
}

fn format_sci(d: Decimal, engineering: bool) -> String {
    if d.is_zero() {
        return "0".to_string();
    }
    let neg = d.is_sign_negative();
    let abs = d.abs().normalize();

    // Compute base-10 exponent from normalized decimal string.
    let s = abs.to_string();
    let (digits, mut exp) = extract_sig_digits(&s);

    // Strip trailing zeros from significant digits.
    let trimmed = digits.trim_end_matches('0');
    let sig = if trimmed.is_empty() { "0" } else { trimmed };

    let mut shift = 0usize;
    if engineering {
        let rem = exp.rem_euclid(3) as usize;
        exp -= rem as i32;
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

/// Given a positive non-zero decimal string (e.g. `"0.00123"` or `"45600"` or `"12.34"`),
/// returns `(significant_digits_without_leading_zeros, base10_exponent)`.
fn extract_sig_digits(s: &str) -> (String, i32) {
    let mut digits = String::with_capacity(s.len());
    let mut dot_pos: Option<usize> = None;

    for ch in s.chars() {
        if ch == '.' {
            dot_pos = Some(digits.len());
        } else if ch.is_ascii_digit() {
            digits.push(ch);
        }
    }

    let int_len = dot_pos.unwrap_or(digits.len()) as i32;
    let first_nonzero = digits.find(|c: char| c != '0').unwrap_or(0);
    let exp = int_len - 1 - first_nonzero as i32;
    (digits[first_nonzero..].to_string(), exp)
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
