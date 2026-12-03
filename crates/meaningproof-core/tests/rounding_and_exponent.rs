//! Rounding semantics and the minor-unit exponent range (decision D-18 evidence,
//! requirements MPR-DEC-005, MPR-DEC-006, MPR-CON-012, MPR-CON-013).
//!
//! `half_even` rounds a tie to the neighbor whose last digit is even; `half_up`
//! rounds a tie to the neighbor with the larger absolute value (away from zero).
//! Rounding applies to the expected value computed from the source, never to the
//! target. Expected values were computed with Python's `decimal` module
//! (`ROUND_HALF_EVEN`, and `ROUND_HALF_UP`, which rounds ties away from zero), not
//! with the engine.
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]
mod common;
use common::{monetary_contract, run};
use meaningproof_core::{verify, ErrorCode, Limits, Outcome, ReasonCode};

fn rounding_contract(mode: &str, scale: u32) -> String {
    format!(
        r#"{{"format":"meaningproof.semantic-contract","version":"0.1.0","id":"t","rules":[{{
      "kind":"quantity","id":"w","factor":"1","rounding":{{"mode":"{mode}","scale":{scale}}},
      "source":{{"value":"/w","unit":"/u","expected_unit":"a"}},
      "target":{{"value":"/w","unit":"/u","expected_unit":"b"}}}}]}}"#
    )
}

fn check(mode: &str, scale: u32, value: &str, target: &str) -> (Outcome, ReasonCode) {
    let r = run(
        &rounding_contract(mode, scale),
        &format!(r#"{{"w":"{value}","u":"a"}}"#),
        &format!(r#"{{"w":"{target}","u":"b"}}"#),
    );
    (r.results[0].outcome, r.results[0].code)
}

const PASS: (Outcome, ReasonCode) = (Outcome::Pass, ReasonCode::Ok);

#[test]
fn ties_follow_the_named_mode_for_positive_and_negative_values() {
    // (value, scale, half_even result, half_up result)
    let cases = [
        ("2.5", 0, "2", "3"),
        ("-2.5", 0, "-2", "-3"),
        ("3.5", 0, "4", "4"),
        ("-3.5", 0, "-4", "-4"),
        ("0.5", 0, "0", "1"),
        ("-0.5", 0, "0", "-1"),
        ("0.25", 1, "0.2", "0.3"),
        ("-0.25", 1, "-0.2", "-0.3"),
        ("0.35", 1, "0.4", "0.4"),
        ("-0.35", 1, "-0.4", "-0.4"),
        ("1.005", 2, "1.00", "1.01"),
        ("-1.005", 2, "-1.00", "-1.01"),
    ];
    for (value, scale, even, up) in cases {
        assert_eq!(
            check("half_even", scale, value, even),
            PASS,
            "half_even {value}"
        );
        assert_eq!(check("half_up", scale, value, up), PASS, "half_up {value}");
        if even != up {
            // The other mode's result is a different value and must not pass.
            assert_ne!(
                check("half_even", scale, value, up),
                PASS,
                "half_even {value}"
            );
            assert_ne!(
                check("half_up", scale, value, even),
                PASS,
                "half_up {value}"
            );
        }
    }
}

#[test]
fn values_that_are_not_ties_round_to_the_nearer_neighbor_in_both_modes() {
    for (value, scale, expected) in [
        ("2.4999999999", 0, "2"),
        ("-2.5000000001", 0, "-3"),
        ("2.5000000001", 0, "3"),
    ] {
        assert_eq!(check("half_even", scale, value, expected), PASS, "{value}");
        assert_eq!(check("half_up", scale, value, expected), PASS, "{value}");
    }
}

#[test]
fn the_target_is_never_rounded() {
    // Expected 3 (half_up of 2.5). The unrounded 2.5 is not accepted, nor is 2.50.
    assert_ne!(check("half_up", 0, "2.5", "2.5"), PASS);
    assert_ne!(check("half_up", 0, "2.5", "2.50"), PASS);
    // Equal values written with trailing zeros are the same value.
    assert_eq!(check("half_up", 0, "2.5", "3.0"), PASS);
}

#[test]
fn the_rounding_scale_is_valid_from_0_to_28_and_invalid_above() {
    for scale in [0, 1, 27, 28] {
        let r = run(
            &rounding_contract("half_up", scale),
            r#"{"w":"1","u":"a"}"#,
            r#"{"w":"1","u":"b"}"#,
        );
        assert!(r.error.is_none(), "scale {scale}: {}", r.to_json());
        assert_eq!(r.outcome, Outcome::Pass, "scale {scale}");
    }
    for scale in [29, 30, 99] {
        let r = verify(
            rounding_contract("half_even", scale).as_bytes(),
            br#"{"w":"1","u":"a"}"#,
            br#"{"w":"1","u":"b"}"#,
            Limits::default(),
        );
        assert_eq!(
            r.error.map(|e| e.code),
            Some(ErrorCode::InvalidContract),
            "scale {scale}"
        );
    }
}

#[test]
fn rounding_to_scale_28_keeps_a_28_place_value_exactly() {
    // A value with 28 places rounded to 28 places is unchanged; with 29 places it
    // cannot be a literal at all.
    let value = "0.0000000000000000000000000005";
    assert_eq!(check("half_up", 28, value, value), PASS);
    assert_eq!(check("half_even", 28, value, value), PASS);
}

// ---- minor-unit exponent: 0 to 18 inclusive ----

fn minor_units(exponent: u32, amount: &str, target: &str) -> (Outcome, ReasonCode) {
    let contract =
        monetary_contract("").replace(r#""exponent":2"#, &format!(r#""exponent":{exponent}"#));
    let r = run(
        &contract,
        &format!(r#"{{"a":{amount},"c":"USD"}}"#),
        &format!(r#"{{"a":"{target}","c":"USD"}}"#),
    );
    let first = r
        .results
        .first()
        .unwrap_or_else(|| panic!("{}", r.to_json()));
    (first.outcome, first.code)
}

#[test]
fn exponent_zero_and_eighteen_work_and_are_exact() {
    // exponent 0: the integer is already in major units
    assert_eq!(minor_units(0, "5", "5"), PASS);
    assert_ne!(minor_units(0, "5", "0.05"), PASS);
    // exponent 1 and 2
    assert_eq!(minor_units(1, "12", "1.2"), PASS);
    assert_eq!(minor_units(2, "1250", "12.50"), PASS);
    // exponent 18 (the maximum): 5 / 10^18
    assert_eq!(minor_units(18, "5", "0.000000000000000005"), PASS);
    assert_ne!(minor_units(18, "5", "0.000000000000000006"), PASS);
    // the largest coefficient with the largest exponent: (2^96 - 1) / 10^18
    assert_eq!(
        minor_units(
            18,
            r#""79228162514264337593543950335""#,
            "79228162514.264337593543950335"
        ),
        PASS
    );
}

#[test]
fn exponent_nineteen_is_an_invalid_contract() {
    let contract = monetary_contract("").replace(r#""exponent":2"#, r#""exponent":19"#);
    let r = verify(
        contract.as_bytes(),
        br#"{"a":1,"c":"USD"}"#,
        br#"{"a":"0","c":"USD"}"#,
        Limits::default(),
    );
    assert_eq!(r.error.map(|e| e.code), Some(ErrorCode::InvalidContract));
}
