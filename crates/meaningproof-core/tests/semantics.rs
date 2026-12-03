#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]
mod common;
use common::{monetary_contract, run};
use meaningproof_core::{Outcome, ReasonCode};

fn amount(rounding: &str, source: &str, target: &str) -> (Outcome, ReasonCode) {
    let r = run(&monetary_contract(rounding), source, target);
    let first = r
        .results
        .first()
        .map_or((r.outcome, ReasonCode::MalformedValue), |x| {
            (x.outcome, x.code)
        });
    first
}

#[test]
fn rounding_policy_half_even_and_half_up_differ_on_midpoints() {
    // 1250 minor units exponent 2 is 12.50; use a decimal source instead for midpoints.
    let contract = r#"{"format":"meaningproof.semantic-contract","version":"0.1.0","id":"t","rules":[{
      "kind":"monetary","id":"m","rounding":{"mode":"half_even","scale":2},
      "source":{"amount":"/a","currency":"/c","representation":{"type":"decimal"}},
      "target":{"amount":"/a","currency":"/c","representation":{"type":"decimal"}}}]}"#;
    let half_up = contract.replace("half_even", "half_up");
    let src = r#"{"a":"0.125","c":"USD"}"#;
    let even = run(contract, src, r#"{"a":"0.12","c":"USD"}"#);
    let up = run(&half_up, src, r#"{"a":"0.13","c":"USD"}"#);
    assert_eq!(even.outcome, Outcome::Pass, "{}", even.to_json());
    assert_eq!(up.outcome, Outcome::Pass, "{}", up.to_json());
    assert_eq!(
        run(contract, src, r#"{"a":"0.13","c":"USD"}"#).outcome,
        Outcome::Fail
    );
    assert_eq!(
        run(&half_up, src, r#"{"a":"0.12","c":"USD"}"#).outcome,
        Outcome::Fail
    );
}

#[test]
fn no_tolerance_one_minor_unit_off_fails() {
    assert_eq!(
        amount("", r#"{"a":1250,"c":"USD"}"#, r#"{"a":"12.51","c":"USD"}"#).0,
        Outcome::Fail
    );
}

#[test]
fn null_is_not_absent_and_not_a_value() {
    let src = r#"{"a":1250,"c":"USD"}"#;
    assert_eq!(
        amount("", src, r#"{"a":null,"c":"USD"}"#),
        (Outcome::Fail, ReasonCode::NullMismatch)
    );
    assert_eq!(
        amount("", src, r#"{"c":"USD"}"#),
        (Outcome::Fail, ReasonCode::TargetValueAbsent)
    );
    assert_eq!(
        amount("", r#"{"c":"USD"}"#, r#"{"a":"1","c":"USD"}"#),
        (Outcome::Fail, ReasonCode::TargetValueUnexpected)
    );
    assert_eq!(
        amount("", r#"{"c":"USD"}"#, r#"{"c":"USD"}"#),
        (Outcome::Fail, ReasonCode::RequiredValueAbsent)
    );
}

#[test]
fn optional_and_nullable_flags_are_explicit() {
    let base = |flags: &str| {
        format!(
            r#"{{"format":"meaningproof.semantic-contract","version":"0.1.0","id":"t","rules":[{{
            "kind":"identity","id":"i","source":"/x","target":"/x"{flags}}}]}}"#
        )
    };
    assert_eq!(
        run(&base(r#","optional":true"#), "{}", "{}").outcome,
        Outcome::Pass
    );
    assert_eq!(run(&base(""), "{}", "{}").outcome, Outcome::Fail);
    assert_eq!(
        run(
            &base(r#","nullable":true"#),
            r#"{"x":null}"#,
            r#"{"x":null}"#
        )
        .outcome,
        Outcome::Pass
    );
    assert_eq!(
        run(&base(""), r#"{"x":null}"#, r#"{"x":null}"#).outcome,
        Outcome::Fail
    );
}

#[test]
fn currency_is_compared_exactly_and_must_be_well_formed() {
    let src = r#"{"a":1250,"c":"USD"}"#;
    assert_eq!(
        amount("", src, r#"{"a":"12.50","c":"usd"}"#).0,
        Outcome::Error
    );
    assert_eq!(
        amount("", src, r#"{"a":"12.50","c":"$"}"#).0,
        Outcome::Error
    );
    assert_eq!(
        amount("", src, r#"{"a":"12.50","c":"GBP"}"#),
        (Outcome::Fail, ReasonCode::CurrencyMismatch)
    );
}

#[test]
fn minor_units_must_be_integers() {
    assert_eq!(
        amount(
            "",
            r#"{"a":"12.5","c":"USD"}"#,
            r#"{"a":"0.125","c":"USD"}"#
        )
        .0,
        Outcome::Error
    );
}

#[test]
fn decimal_literals_outside_the_grammar_are_errors() {
    for bad in [
        "\"+1\"", "\".5\"", "\"1.\"", "\"1e2\"", "\"012\"", "\" 1\"", "\"\"", "\"NaN\"", "true",
        "[]",
    ] {
        let target = format!(r#"{{"a":{bad},"c":"USD"}}"#);
        assert_eq!(
            amount("", r#"{"a":1250,"c":"USD"}"#, &target).0,
            Outcome::Error,
            "{bad}"
        );
    }
}

#[test]
fn more_than_28_digits_is_an_error_not_a_rounded_pass() {
    let target = r#"{"a":"12.5000000000000000000000000000001","c":"USD"}"#;
    assert_eq!(
        amount("", r#"{"a":1250,"c":"USD"}"#, target).0,
        Outcome::Error
    );
}

#[test]
fn quantity_conversion_uses_the_declared_factor() {
    let contract = r#"{"format":"meaningproof.semantic-contract","version":"0.1.0","id":"t","rules":[{
      "kind":"quantity","id":"w","factor":"1000",
      "source":{"value":"/w","unit":"/u","expected_unit":"kg"},
      "target":{"value":"/w","unit":"/u","expected_unit":"g"}}]}"#;
    assert_eq!(
        run(
            contract,
            r#"{"w":"2.5","u":"kg"}"#,
            r#"{"w":"2500","u":"g"}"#
        )
        .outcome,
        Outcome::Pass
    );
    let wrong = run(
        contract,
        r#"{"w":"2.5","u":"kg"}"#,
        r#"{"w":"2.5","u":"g"}"#,
    );
    assert_eq!(
        (wrong.outcome, wrong.results[0].code),
        (Outcome::Fail, ReasonCode::ValueMismatch)
    );
    let unit = run(
        contract,
        r#"{"w":"2.5","u":"lb"}"#,
        r#"{"w":"2500","u":"g"}"#,
    );
    assert_eq!(
        (unit.outcome, unit.results[0].code),
        (Outcome::Fail, ReasonCode::UnitMismatch)
    );
    assert_eq!(
        run(contract, r#"{"w":"2.5"}"#, r#"{"w":"2500","u":"g"}"#).outcome,
        Outcome::Fail
    );
}

#[test]
fn quantity_overflow_is_an_error() {
    let contract = r#"{"format":"meaningproof.semantic-contract","version":"0.1.0","id":"t","rules":[{
      "kind":"quantity","id":"w","factor":"79228162514264337593543950335",
      "source":{"value":"/w","unit":"/u","expected_unit":"a"},
      "target":{"value":"/w","unit":"/u","expected_unit":"b"}}]}"#;
    let r = run(contract, r#"{"w":"2","u":"a"}"#, r#"{"w":"1","u":"b"}"#);
    assert_eq!(
        (r.outcome, r.results[0].code),
        (Outcome::Error, ReasonCode::NumericOverflow)
    );
}

fn quantity_with_factor(factor: &str) -> String {
    format!(
        r#"{{"format":"meaningproof.semantic-contract","version":"0.1.0","id":"t","rules":[{{
      "kind":"quantity","id":"w","factor":"{factor}",
      "source":{{"value":"/w","unit":"/u","expected_unit":"a"}},
      "target":{{"value":"/w","unit":"/u","expected_unit":"b"}}}}]}}"#
    )
}

// 1.5 x 0.0000000000000000000000000001 is exactly 1.5e-28, which needs 29 decimal
// places; the supported maximum is 28. The engine must not round the product and
// compare against the rounded value. A silent rounding here would turn 2e-28 into a PASS.
#[test]
fn a_product_that_cannot_be_represented_exactly_is_an_error_not_a_rounded_pass() {
    let contract = quantity_with_factor("0.0000000000000000000000000001");
    for target in [
        "0.0000000000000000000000000002",
        "0.0000000000000000000000000001",
    ] {
        let r = run(
            &contract,
            r#"{"w":"1.5","u":"a"}"#,
            &format!(r#"{{"w":"{target}","u":"b"}}"#),
        );
        assert_eq!(
            (r.outcome, r.results[0].code),
            (Outcome::Error, ReasonCode::NumericOverflow),
            "target {target}"
        );
    }
}

// Products that are exact within the supported range keep working, including
// operands that carry trailing zeros (scale 28 and scale 1 here).
#[test]
fn exact_products_inside_the_range_are_unchanged() {
    let tiny = quantity_with_factor("0.0000000000000000000000000001");
    let r = run(
        &tiny,
        r#"{"w":"1","u":"a"}"#,
        r#"{"w":"0.0000000000000000000000000001","u":"b"}"#,
    );
    assert_eq!(
        (r.outcome, r.results[0].code),
        (Outcome::Pass, ReasonCode::Ok)
    );
    let zeros = quantity_with_factor("1.0");
    let r = run(
        &zeros,
        r#"{"w":"1.0000000000000000000000000000","u":"a"}"#,
        r#"{"w":"1","u":"b"}"#,
    );
    assert_eq!(
        (r.outcome, r.results[0].code),
        (Outcome::Pass, ReasonCode::Ok)
    );
    let r = run(
        &zeros,
        r#"{"w":"1.0000000000000000000000000000","u":"a"}"#,
        r#"{"w":"2","u":"b"}"#,
    );
    assert_eq!(
        (r.outcome, r.results[0].code),
        (Outcome::Fail, ReasonCode::ValueMismatch)
    );
}
