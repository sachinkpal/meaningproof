//! Decimal model M2 and the value-based exact product (decisions D-3 and D-22).
//!
//! Every expected value in this file comes from the written rules in
//! `docs/specification/PROTOCOL_SPECIFICATION.md` (sections 6 and 9) and
//! `docs/architecture/decisions/ADR-0006-decimal-semantics.md`, computed with
//! exact arithmetic that does not use this engine: Python's `decimal` module with
//! the `Inexact` and `Rounded` traps enabled, and, for the property test, the
//! digit-string multiplication in this file.
//!
//! Model M2: a literal is accepted if and only if its scale is at most 28 and its
//! coefficient is at most 2^96 - 1 (79228162514264337593543950335). A product is
//! representable if and only if the exact product, with all trailing zeros of its
//! fraction removed, has a scale of at most 28 and a coefficient of at most
//! 2^96 - 1. Nothing is ever rounded.
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]
mod common;
use common::run;
use meaningproof_core::{Outcome, ReasonCode};
use proptest::prelude::*;
use std::cmp::Ordering;

const LIMIT: &str = "79228162514264337593543950335"; // 2^96 - 1

fn quantity_contract(factor: &str) -> String {
    format!(
        r#"{{"format":"meaningproof.semantic-contract","version":"0.1.0","id":"t","rules":[{{
      "kind":"quantity","id":"w","factor":"{factor}",
      "source":{{"value":"/w","unit":"/u","expected_unit":"a"}},
      "target":{{"value":"/w","unit":"/u","expected_unit":"b"}}}}]}}"#
    )
}

/// Runs `value * factor` against `target` and returns the outcome and reason code.
fn product(value: &str, factor: &str, target: &str) -> (Outcome, ReasonCode) {
    let r = run(
        &quantity_contract(factor),
        &format!(r#"{{"w":"{value}","u":"a"}}"#),
        &format!(r#"{{"w":"{target}","u":"b"}}"#),
    );
    assert_eq!(r.results.len(), 1, "{value} * {factor}: {}", r.to_json());
    (r.results[0].outcome, r.results[0].code)
}

const PASS: (Outcome, ReasonCode) = (Outcome::Pass, ReasonCode::Ok);
const MISMATCH: (Outcome, ReasonCode) = (Outcome::Fail, ReasonCode::ValueMismatch);
const OVERFLOW: (Outcome, ReasonCode) = (Outcome::Error, ReasonCode::NumericOverflow);

/// A different value that is still a valid literal: a last digit other than zero
/// becomes zero (never larger), a last digit of zero becomes one. A value that
/// ends in zero is at most 2^96 - 6, so adding one stays inside the bound.
fn neighbor(literal: &str) -> String {
    let mut chars: Vec<char> = literal.chars().collect();
    let last = chars.pop().unwrap();
    chars.push(if last == '0' { '1' } else { '0' });
    chars.into_iter().collect()
}

/// A product that must be accepted: the exact value passes and a different value
/// never does.
fn assert_representable(value: &str, factor: &str, exact: &str) {
    assert_eq!(product(value, factor, exact), PASS, "{value} * {factor}");
    let other = neighbor(exact);
    assert_eq!(
        product(value, factor, &other),
        MISMATCH,
        "{value} * {factor} must not accept {other}"
    );
}

/// A product that is genuinely unrepresentable: always ERROR, never PASS, whatever
/// the target says, so nothing was rounded before the comparison.
fn assert_unrepresentable(value: &str, factor: &str, targets: &[&str]) {
    for target in targets {
        assert_eq!(
            product(value, factor, target),
            OVERFLOW,
            "{value} * {factor} vs target {target}"
        );
    }
}

// Counterexample 1 (G-03): the exact product is 2^96 - 1, which is representable
// as `79228162514264337593543950335`. The operand coefficients multiply to
// 792281625142643375935439503350 (exceeding 2^96 - 1) while the scale is only 1,
// and an implementation that checks the coefficient before removing the trailing
// zero of the fraction refuses it.
#[test]
fn counterexample_one_coefficient_exceeds_the_bound_before_trailing_zeros_are_removed() {
    assert_representable(
        "7922816251426433759354395033.5",
        "10",
        "79228162514264337593543950335",
    );
    // The same value written with its trailing zero is NOT an acceptable literal:
    // trailing zeros count toward the coefficient, so 792281625142643375935439503350
    // exceeds 2^96 - 1 (decision D-3). This is a property of the literal, not of the
    // product, and the product above is still accepted.
    assert_eq!(
        product(
            "7922816251426433759354395033.5",
            "10",
            "79228162514264337593543950335.0"
        ),
        (Outcome::Error, ReasonCode::MalformedValue)
    );
}

// Counterexample 2 (G-03): the exact product is 0.000000035184372088832, scale 21.
// The two coefficients are 2^80 and 5^35; their product is about 3.5e48 and needs
// more than 127 bits, so a 128-bit intermediate overflows although the result is
// small.
#[test]
fn counterexample_two_intermediate_product_exceeds_128_bits() {
    assert_representable(
        "0.0001208925819614629174706176",
        "0.0002910383045673370361328125",
        "0.000000035184372088832",
    );
    // Written with trailing zeros up to scale 28 it is the same value.
    assert_eq!(
        product(
            "0.0001208925819614629174706176",
            "0.0002910383045673370361328125",
            "0.0000000351843720888320000000"
        ),
        PASS
    );
}

// The case that proptest shrank to when the property test first failed against the
// previous implementation (kept as an explicit test so that it survives even if the
// seed file is removed). Exact product, computed independently:
// 111263585747922.65639451587375 x 40960000 = 4557356472234912005919.3701888.
#[test]
fn the_case_found_by_the_property_test_against_the_previous_implementation() {
    assert_representable(
        "111263585747922.65639451587375",
        "40960000",
        "4557356472234912005919.3701888",
    );
}

// 2 x 7.9228162514264337593543950335 = 15.845632502852867518708790067 exactly:
// coefficient 15845632502852867518708790067, scale 27 (both bounds hold). The
// unreduced product 158456325028528675187087900670 at scale 28 exceeds 2^96 - 1.
#[test]
fn a_product_whose_unreduced_coefficient_is_too_large_but_whose_value_fits() {
    assert_representable(
        "2",
        "7.9228162514264337593543950335",
        "15.845632502852867518708790067",
    );
}

#[test]
fn coefficient_boundary_of_the_product() {
    // 3 x 26409387504754779197847983445 = 2^96 - 1, representable.
    assert_representable("3", "26409387504754779197847983445", LIMIT);
    assert_representable(LIMIT, "1", LIMIT);
    assert_representable("1", LIMIT, LIMIT);
    // 2 x 2^95 = 2^96 (79228162514264337593543950336): one above the bound.
    // 2^95 itself is a valid literal (29 digits, below the bound).
    assert_unrepresentable(
        "39614081257132168796771975168",
        "2",
        &["79228162514264337593543950335", "0"],
    );
    // Largest operands: the product has 192 bits and must neither panic nor pass.
    assert_unrepresentable(LIMIT, LIMIT, &["1", LIMIT]);
    assert_unrepresentable(
        "7.9228162514264337593543950335",
        "7.9228162514264337593543950335",
        &["62.771017353866807638357894230", "1"],
    );
}

#[test]
fn scale_boundary_of_the_product() {
    // 1e-14 x 1e-14 = 1e-28: scale 28, representable.
    assert_representable(
        "0.00000000000001",
        "0.00000000000001",
        "0.0000000000000000000000000001",
    );
    // 1e-13 x 1e-16 = 1e-29: scale 29 and no trailing zero to remove. The value
    // must not be rounded to 0 or to 1e-28 for the comparison.
    assert_unrepresentable(
        "0.0000000000001",
        "0.0000000000000001",
        &[
            "0",
            "0.0000000000000000000000000001",
            "0.0000000000000000000000000000",
        ],
    );
    // 1.5e-28 needs 29 decimal places (existing regression, kept here as a boundary).
    assert_unrepresentable(
        "1.5",
        "0.0000000000000000000000000001",
        &[
            "0.0000000000000000000000000001",
            "0.0000000000000000000000000002",
        ],
    );
}

#[test]
fn products_that_need_trailing_zeros_removed_to_fit_the_scale() {
    // 1.5e-14 x 4e-14 = 6e-28. The coefficients 15 and 4 multiply to 60 at scale
    // 29; one trailing zero is removed to reach scale 28.
    assert_representable(
        "0.000000000000015",
        "0.00000000000004",
        "0.0000000000000000000000000006",
    );
    // Operands written with trailing zeros: 1.00e-14 x 1.00e-14 = 1e-28.
    assert_representable(
        "0.0000000000000100000000000000",
        "0.0000000000000100000000000000",
        "0.0000000000000000000000000001",
    );
    // Trailing zeros in operands and product do not change the value.
    assert_representable("1.50", "2", "3");
    assert_eq!(product("1.50", "2", "3.00"), PASS);
    assert_eq!(product("1.50", "2.000", "3.0000000000"), PASS);
}

#[test]
fn zero_and_negative_values() {
    assert_eq!(product("0", "1000", "0"), PASS);
    assert_eq!(product("0.0", "0.5", "-0"), PASS);
    assert_eq!(product("-1.5", "2", "-3"), PASS);
    // A reversed sign is reported as such and never passes.
    assert_eq!(
        product("-1.5", "2", "3"),
        (Outcome::Fail, ReasonCode::SignChange)
    );
}

#[test]
fn products_that_already_worked_are_unchanged() {
    assert_representable("2.5", "1000", "2500");
    assert_representable("120", "0.1", "12");
    assert_representable(
        "5000000000000000000000000000",
        "10",
        "50000000000000000000000000000",
    );
    // 1e27 x 1000 = 1e30 > 2^96 - 1.
    assert_unrepresentable("1000000000000000000000000000", "1000", &["1", "0"]);
}

// ---- Literal model M2 (D-3): the existing parsing behavior, pinned at its edges ----

fn accepts(literal: &str) -> bool {
    // Same literal on both sides with factor 1: PASS if accepted, MALFORMED_VALUE if not.
    let (outcome, code) = product(literal, "1", literal);
    match (outcome, code) {
        (Outcome::Pass, ReasonCode::Ok) => true,
        (Outcome::Error, ReasonCode::MalformedValue) => false,
        other => panic!("{literal}: unexpected {other:?}"),
    }
}

#[test]
fn literal_capacity_is_a_coefficient_bound_and_a_scale_bound() {
    for (literal, accepted) in [
        // digits versus coefficient: 28 digits always fit; 29 digits fit up to 2^96 - 1
        ("9999999999999999999999999999", true),
        ("10000000000000000000000000000", true),
        ("79228162514264337593543950335", true),
        ("79228162514264337593543950336", false),
        ("99999999999999999999999999999", false),
        ("-79228162514264337593543950335", true),
        ("-79228162514264337593543950336", false),
        // coefficient bound applies to the digit string with the point removed
        ("7.9228162514264337593543950335", true),
        ("7.9228162514264337593543950336", false),
        ("1234567890123456789012345678.9", true),
        // scale bound; trailing zeros count
        ("0.0000000000000000000000000001", true),
        ("0.00000000000000000000000000001", false),
        ("1.0000000000000000000000000000", true),
        ("1.00000000000000000000000000000", false),
        ("0.0000000000000000000000000000", true),
        ("0.00000000000000000000000000000", false),
        // zero and sign
        ("0", true),
        ("-0", true),
        ("0.0", true),
        // outside the grammar: no exponent, plus sign, leading zero, bare point
        ("1e3", false),
        ("1E3", false),
        ("+1", false),
        ("01", false),
        (".5", false),
        ("5.", false),
    ] {
        assert_eq!(accepts(literal), accepted, "{literal}");
    }
}

// ---- Independent exact arithmetic for the property test ----

/// Product of two non-negative integers written as decimal digit strings
/// (schoolbook multiplication on digits; shares no code with the engine).
fn mul_digits(a: &str, b: &str) -> String {
    let a: Vec<u32> = a.bytes().rev().map(|c| u32::from(c - b'0')).collect();
    let b: Vec<u32> = b.bytes().rev().map(|c| u32::from(c - b'0')).collect();
    let mut cells = vec![0u32; a.len() + b.len() + 1];
    for (i, x) in a.iter().enumerate() {
        for (j, y) in b.iter().enumerate() {
            cells[i + j] += x * y;
        }
    }
    let mut carry = 0;
    for cell in &mut cells {
        let total = *cell + carry;
        *cell = total % 10;
        carry = total / 10;
    }
    while cells.len() > 1 && cells.last() == Some(&0) {
        cells.pop();
    }
    cells
        .iter()
        .rev()
        .map(|d| char::from_digit(*d, 10).unwrap())
        .collect()
}

fn compare_digits(a: &str, b: &str) -> Ordering {
    a.len().cmp(&b.len()).then_with(|| a.cmp(b))
}

fn literal(coefficient: u128, scale: u32) -> String {
    let digits = coefficient.to_string();
    if scale == 0 {
        return digits;
    }
    let scale = scale as usize;
    let padded = format!("{digits:0>width$}", width = scale + 1);
    let (whole, fraction) = padded.split_at(padded.len() - scale);
    format!("{whole}.{fraction}")
}

/// The exact product of two positive decimals as a literal, or `None` when it is
/// not representable under the rule: scale at most 28 and coefficient at most
/// 2^96 - 1 after removing every trailing zero of the fraction.
fn oracle(c1: u128, s1: u32, c2: u128, s2: u32) -> Option<String> {
    let mut digits = mul_digits(&c1.to_string(), &c2.to_string());
    let mut scale = s1 + s2;
    while scale > 0 && digits.ends_with('0') {
        digits.pop();
        scale -= 1;
    }
    if scale > 28 || compare_digits(&digits, LIMIT) == Ordering::Greater {
        return None;
    }
    let width = scale as usize + 1;
    let padded = format!("{digits:0>width$}");
    Some(if scale == 0 {
        padded
    } else {
        let (whole, fraction) = padded.split_at(padded.len() - scale as usize);
        format!("{whole}.{fraction}")
    })
}

/// Coefficients: small, anywhere below 2^96, or of the form 2^i * 5^j, whose
/// products have many trailing zeros.
fn coefficient() -> impl Strategy<Value = u128> {
    let smooth = (0u32..96, 0u32..42).prop_filter_map("below 2^96", |(i, j)| {
        let value = 2u128.checked_pow(i)?.checked_mul(5u128.checked_pow(j)?)?;
        (value < (1u128 << 96)).then_some(value)
    });
    prop_oneof![
        1u128..1_000_000,
        1u128..(1u128 << 96),
        ((1u128 << 96) - 1_000..(1u128 << 96)),
        smooth,
    ]
}

proptest! {
    #![proptest_config(ProptestConfig::with_cases(400))]

    /// For random positive operands the engine agrees with the independent exact
    /// arithmetic: a representable product passes with its exact value and never
    /// with another value; an unrepresentable product is NUMERIC_OVERFLOW whatever
    /// the target is, so it is never rounded into a PASS.
    #[test]
    fn engine_agrees_with_independent_exact_arithmetic(
        c1 in coefficient(), s1 in 0u32..=28, c2 in coefficient(), s2 in 0u32..=28,
    ) {
        let value = literal(c1, s1);
        let factor = literal(c2, s2);
        match oracle(c1, s1, c2, s2) {
            Some(exact) => {
                prop_assert_eq!(product(&value, &factor, &exact), PASS, "{} * {}", value, factor);
                prop_assert_eq!(product(&value, &factor, &neighbor(&exact)), MISMATCH);
            }
            None => {
                for target in ["0", "1", LIMIT, "0.0000000000000000000000000001"] {
                    prop_assert_eq!(product(&value, &factor, target), OVERFLOW, "{} * {}", value, factor);
                }
            }
        }
    }
}

// The oracle is checked against values computed independently of both the engine
// and this file (Python `decimal`, `Inexact` and `Rounded` trapped).
#[test]
fn the_oracle_reproduces_the_independently_computed_examples() {
    // 7922816251426433759354395033.5 x 10 = 79228162514264337593543950335
    assert_eq!(
        oracle((1u128 << 96) - 1, 1, 10, 0).as_deref(),
        Some("79228162514264337593543950335")
    );
    // 0.0001208925819614629174706176 x 0.0002910383045673370361328125
    assert_eq!(
        oracle(
            1_208_925_819_614_629_174_706_176,
            28,
            2_910_383_045_673_370_361_328_125,
            28
        )
        .as_deref(),
        Some("0.000000035184372088832")
    );
    // 2 x 7.9228162514264337593543950335 = 15.845632502852867518708790067
    assert_eq!(
        oracle(2, 0, (1u128 << 96) - 1, 28).as_deref(),
        Some("15.845632502852867518708790067")
    );
    // 1e-13 x 1e-16 = 1e-29: scale 29, nothing to remove
    assert_eq!(oracle(1, 13, 1, 16), None);
    // 2^95 x 2 = 2^96
    assert_eq!(oracle(1u128 << 95, 0, 2, 0), None);
}
