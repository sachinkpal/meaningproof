//! Exact decimal handling.
//!
//! Decimals are accepted only as JSON strings matching
//! `-?(0|[1-9][0-9]*)(\.[0-9]+)?` or as JSON integers. At most 28 significant
//! digits are supported (the range of `rust_decimal`); anything larger is
//! rejected, never rounded. Products are exact or refused (`exact_mul`).
//! Negative zero compares equal to zero.

use rust_decimal::prelude::ToPrimitive;
use rust_decimal::{Decimal, RoundingStrategy};
use serde_json::Value;

/// Why a value could not be used as a decimal.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) enum DecimalError {
    NotANumber,
    BadLiteral,
    OutOfRange,
    NotAnInteger,
}

impl DecimalError {
    pub(crate) fn describe(&self) -> &'static str {
        match self {
            DecimalError::NotANumber => "value is neither a decimal string nor an integer",
            DecimalError::BadLiteral => "value is not a valid decimal literal",
            DecimalError::OutOfRange => {
                "value exceeds the supported range of 28 significant digits"
            }
            DecimalError::NotAnInteger => "value must be an integer",
        }
    }
}

fn is_valid_literal(s: &str) -> bool {
    let b = s.as_bytes();
    let mut i = usize::from(b.first() == Some(&b'-'));
    let int_start = i;
    while i < b.len() && b[i].is_ascii_digit() {
        i += 1;
    }
    let int_len = i - int_start;
    if int_len == 0 || (int_len > 1 && b[int_start] == b'0') {
        return false;
    }
    if i == b.len() {
        return true;
    }
    if b[i] != b'.' {
        return false;
    }
    i += 1;
    let frac_start = i;
    while i < b.len() && b[i].is_ascii_digit() {
        i += 1;
    }
    i > frac_start && i == b.len()
}

pub(crate) fn parse_literal(s: &str) -> Result<Decimal, DecimalError> {
    if !is_valid_literal(s) {
        return Err(DecimalError::BadLiteral);
    }
    Decimal::from_str_exact(s).map_err(|_| DecimalError::OutOfRange)
}

/// Reads a decimal from a JSON string or integer.
pub(crate) fn parse_value(value: &Value) -> Result<Decimal, DecimalError> {
    match value {
        Value::String(s) => parse_literal(s),
        Value::Number(n) => {
            if let Some(i) = n.as_i64() {
                Ok(Decimal::from(i))
            } else if let Some(u) = n.as_u64() {
                Ok(Decimal::from(u))
            } else {
                Err(DecimalError::NotANumber)
            }
        }
        _ => Err(DecimalError::NotANumber),
    }
}

/// Converts an integer count of minor units to major units: `n / 10^exponent`.
pub(crate) fn minor_to_major(minor: Decimal, exponent: u32) -> Result<Decimal, DecimalError> {
    if !minor.fract().is_zero() {
        return Err(DecimalError::NotAnInteger);
    }
    let mantissa = minor.to_i128().ok_or(DecimalError::OutOfRange)?;
    Decimal::try_from_i128_with_scale(mantissa, exponent).map_err(|_| DecimalError::OutOfRange)
}

/// Largest number of decimal places a `Decimal` can hold.
const MAX_SCALE: u32 = 28;

/// Multiplies exactly, or returns `None`.
///
/// The `*` operator of `Decimal` rounds silently when the exact product needs
/// more than 28 decimal places, and `checked_mul` does the same. A verifier
/// that compares against a rounded product could report PASS for a value that
/// differs from the exact result, so this function refuses instead: it returns
/// `None` when the exact product has more than 28 decimal places once trailing
/// zeros are dropped, or does not fit the 96-bit mantissa.
pub(crate) fn exact_mul(a: Decimal, b: Decimal) -> Option<Decimal> {
    let (a, b) = (a.normalize(), b.normalize());
    let mut mantissa = a.mantissa().checked_mul(b.mantissa())?;
    let mut scale = a.scale() + b.scale();
    while scale > MAX_SCALE {
        if mantissa % 10 != 0 {
            return None;
        }
        mantissa /= 10;
        scale -= 1;
    }
    Decimal::try_from_i128_with_scale(mantissa, scale).ok()
}

/// Rounding policy applied to the expected target value.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum RoundingMode {
    None,
    HalfEven { scale: u32 },
    HalfUp { scale: u32 },
}

pub(crate) fn apply_rounding(value: Decimal, mode: RoundingMode) -> Decimal {
    match mode {
        RoundingMode::None => value,
        RoundingMode::HalfEven { scale } => {
            value.round_dp_with_strategy(scale, RoundingStrategy::MidpointNearestEven)
        }
        RoundingMode::HalfUp { scale } => {
            value.round_dp_with_strategy(scale, RoundingStrategy::MidpointAwayFromZero)
        }
    }
}
