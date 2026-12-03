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

/// A non-negative integer of up to 256 bits, little-endian 64-bit limbs. Large
/// enough for the product of two 96-bit coefficients (at most 192 bits), so a
/// product is never truncated or wrapped before it is judged.
type Wide = [u64; 4];

fn wide_mul(a: u128, b: u128) -> Wide {
    let a = [a as u64, (a >> 64) as u64];
    let b = [b as u64, (b >> 64) as u64];
    let mut out = [0u64; 4];
    for (i, x) in a.iter().enumerate() {
        let mut carry: u128 = 0;
        for (j, y) in b.iter().enumerate() {
            // At most (2^64 - 1) + (2^64 - 1)^2 + (2^64 - 1) = 2^128 - 1: no overflow.
            let cell = u128::from(out[i + j]) + u128::from(*x) * u128::from(*y) + carry;
            out[i + j] = cell as u64;
            carry = cell >> 64;
        }
        out[i + 2] = carry as u64;
    }
    out
}

/// Divides by ten in place and returns the remainder.
fn wide_div10(value: &mut Wide) -> u64 {
    let mut remainder: u128 = 0;
    for limb in value.iter_mut().rev() {
        let cell = (remainder << 64) | u128::from(*limb);
        *limb = (cell / 10) as u64;
        remainder = cell % 10;
    }
    remainder as u64
}

/// The value as a coefficient if it is at most 2^96 - 1, which is the largest
/// coefficient a `Decimal` holds.
fn wide_as_coefficient(value: &Wide) -> Option<u128> {
    if value[3] != 0 || value[2] != 0 || value[1] >> 32 != 0 {
        return None;
    }
    Some((u128::from(value[1]) << 64) | u128::from(value[0]))
}

/// Multiplies exactly, or returns `None`.
///
/// The result is the exact mathematical product. It is returned if and only if it
/// is representable: with the trailing zeros of its fraction removed as far as
/// needed, its scale is at most 28 and its coefficient is at most 2^96 - 1.
/// Otherwise `None`: the engine never rounds a product, and the `*` operator and
/// `checked_mul` of `Decimal` are not used because they round silently when the
/// product needs more than 28 decimal places.
///
/// The coefficients are multiplied in 256-bit arithmetic, so the decision does not
/// depend on the size of an intermediate integer. Trailing zeros of the fraction
/// are removed only while the scale exceeds 28 or the coefficient exceeds
/// 2^96 - 1, which keeps the written form of every product that was already
/// accepted unchanged (for example 2.5 x 1000 is `2500.0`). A representation that
/// fits exists if and only if the fully reduced one fits, so the decision is
/// value-based and independent of the form of the operands.
pub(crate) fn exact_mul(a: Decimal, b: Decimal) -> Option<Decimal> {
    let (a, b) = (a.normalize(), b.normalize());
    let negative = a.is_sign_negative() != b.is_sign_negative();
    let mut magnitude = wide_mul(a.mantissa().unsigned_abs(), b.mantissa().unsigned_abs());
    let mut scale = a.scale() + b.scale();
    // A zero product is zero at any scale; a product that is not zero is reduced.
    if magnitude == [0u64; 4] {
        return Some(Decimal::ZERO);
    }
    loop {
        let must_reduce = scale > MAX_SCALE || wide_as_coefficient(&magnitude).is_none();
        if !must_reduce {
            break;
        }
        if scale == 0 {
            return None; // an integer cannot lose trailing zeros
        }
        let mut quotient = magnitude;
        if wide_div10(&mut quotient) != 0 {
            return None; // not divisible: the value has no shorter form
        }
        magnitude = quotient;
        scale -= 1;
    }
    let coefficient = i128::try_from(wide_as_coefficient(&magnitude)?).ok()?;
    let mantissa = if negative { -coefficient } else { coefficient };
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
