//! Strict contract objects (decisions D-17 and D-21, requirements MPR-CON-012,
//! MPR-CON-013, MPR-CON-016 and MPR-CON-017).
//!
//! Every object of a contract of version 0.1.0 rejects a member that the
//! specification does not list for it, whatever its value, with the documented
//! error: `INVALID_CONTRACT` on the `contract` input, fixed message text, no
//! rule results. Expected results follow from the rule text, not from the engine.
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]
mod common;
use common::monetary_contract;
use meaningproof_core::{verify, ErrorCode, Limits, Outcome, ReasonCode, Report};

// The documents match the pointers of `common::monetary_contract` (`/a`, `/c`):
// 1250 minor units against the decimal 12.50, both USD.
fn good_source() -> Vec<u8> {
    br#"{"a":1250,"c":"USD","id":"tx-1"}"#.to_vec()
}
fn good_target() -> Vec<u8> {
    br#"{"a":"12.50","c":"USD","id":"tx-1"}"#.to_vec()
}

fn check(contract: &str) -> Report {
    verify(
        contract.as_bytes(),
        &good_source(),
        &good_target(),
        Limits::default(),
    )
}

/// The contract is rejected as `INVALID_CONTRACT` on the `contract` input and no
/// rule is evaluated. Returns the report for further checks.
fn assert_invalid(label: &str, contract: &str) -> Report {
    let r = check(contract);
    assert_eq!(r.outcome, Outcome::Error, "{label}: {}", r.to_json());
    let e = r
        .error
        .as_ref()
        .unwrap_or_else(|| panic!("{label}: no error"));
    assert_eq!(e.code, ErrorCode::InvalidContract, "{label}");
    assert_eq!(format!("{:?}", e.input), "Contract", "{label}");
    assert!(r.results.is_empty(), "{label}: no rule is evaluated");
    assert!(
        r.contract.is_none(),
        "{label}: the contract was not accepted"
    );
    r
}

/// As `assert_invalid`, for an unknown or mistyped member: the structural error
/// has the fixed message "contract structure is invalid".
fn assert_rejected(label: &str, contract: &str) {
    let r = assert_invalid(label, contract);
    let e = r.error.as_ref().unwrap();
    assert_eq!(e.message, "contract structure is invalid", "{label}");
}

fn contract_with_rule(rule: &str) -> String {
    format!(
        r#"{{"format":"meaningproof.semantic-contract","version":"0.1.0","id":"c","rules":[{rule}]}}"#
    )
}

// ---- G-25: the unit variants of the two internally tagged objects ----

#[test]
fn decimal_representation_rejects_unknown_members() {
    let base = monetary_contract("");
    assert!(base.contains(r#""representation":{"type":"decimal"}"#));
    for (label, extra) in [
        ("exponent", r#","exponent":2"#),
        ("unknown member", r#","x":1"#),
        ("null value", r#","x":null"#),
        ("object value", r#","x":{"y":1}"#),
        ("array value", r#","x":[1]"#),
    ] {
        let contract = base.replace(
            r#""representation":{"type":"decimal"}"#,
            &format!(r#""representation":{{"type":"decimal"{extra}}}"#),
        );
        assert_rejected(&format!("decimal + {label}"), &contract);
    }
}

#[test]
fn rounding_none_rejects_unknown_members() {
    for (label, extra) in [
        ("scale", r#","scale":1"#),
        ("unknown member", r#","x":1"#),
        ("null value", r#","x":null"#),
    ] {
        let contract = monetary_contract(&format!(r#","rounding":{{"mode":"none"{extra}}}"#));
        assert_rejected(&format!("none + {label}"), &contract);
    }
}

#[test]
fn strict_shapes_are_still_accepted() {
    for contract in [
        monetary_contract(""),
        monetary_contract(r#","rounding":{"mode":"none"}"#),
        monetary_contract(r#","rounding":{"mode":"half_even","scale":2}"#),
        monetary_contract(r#","rounding":{"mode":"half_up","scale":2}"#),
    ] {
        let r = check(&contract);
        assert!(r.error.is_none(), "{contract}: {}", r.to_json());
        assert_eq!(r.outcome, Outcome::Pass, "{contract}");
    }
}

// ---- objects that were already strict stay strict ----

#[test]
fn every_other_contract_object_rejects_unknown_members() {
    let base = monetary_contract("");
    let cases: Vec<(&str, String)> = vec![
        (
            "contract root",
            base.replacen(r#""id":"t""#, r#""id":"t","x":1"#, 1),
        ),
        (
            "monetary rule",
            base.replacen(r#""kind":"monetary""#, r#""kind":"monetary","x":1"#, 1),
        ),
        (
            "monetary source side",
            base.replacen(r#""source":{"amount""#, r#""source":{"x":1,"amount""#, 1),
        ),
        (
            "monetary target side",
            base.replacen(r#""target":{"amount""#, r#""target":{"x":1,"amount""#, 1),
        ),
        (
            "minor_units representation",
            base.replacen(r#""exponent":2"#, r#""exponent":2,"x":1"#, 1),
        ),
        (
            "half_even rounding",
            monetary_contract(r#","rounding":{"mode":"half_even","scale":2,"x":1}"#),
        ),
        (
            "half_up rounding",
            monetary_contract(r#","rounding":{"mode":"half_up","scale":2,"x":1}"#),
        ),
        (
            "identity rule",
            contract_with_rule(
                r#"{"kind":"identity","id":"i","source":"/id","target":"/id","x":1}"#,
            ),
        ),
        (
            "quantity rule",
            contract_with_rule(
                r#"{"kind":"quantity","id":"q","factor":"1","x":1,
                "source":{"value":"/a","unit":"/u","expected_unit":"g"},
                "target":{"value":"/a","unit":"/u","expected_unit":"g"}}"#,
            ),
        ),
        (
            "quantity source side",
            contract_with_rule(
                r#"{"kind":"quantity","id":"q","factor":"1",
                "source":{"value":"/a","unit":"/u","expected_unit":"g","x":1},
                "target":{"value":"/a","unit":"/u","expected_unit":"g"}}"#,
            ),
        ),
        (
            "quantity target side",
            contract_with_rule(
                r#"{"kind":"quantity","id":"q","factor":"1",
                "source":{"value":"/a","unit":"/u","expected_unit":"g"},
                "target":{"value":"/a","unit":"/u","expected_unit":"g","x":1}}"#,
            ),
        ),
    ];
    for (label, contract) in cases {
        assert_rejected(label, &contract);
    }
}

#[test]
fn member_names_are_case_sensitive() {
    assert_rejected("Mode", &monetary_contract(r#","rounding":{"Mode":"none"}"#));
    assert_rejected(
        "Kind",
        &contract_with_rule(r#"{"Kind":"identity","id":"i","source":"/id","target":"/id"}"#),
    );
}

// ---- D-21: reserved rules ----

const RESERVED: [&str; 2] = ["currency_conversion", "relationship"];

#[test]
fn reserved_rules_reject_unknown_members_of_every_kind_of_value() {
    for kind in RESERVED {
        for (label, members) in [
            ("string", r#","note":"x""#),
            ("number", r#","x":1"#),
            ("null", r#","x":null"#),
            ("boolean", r#","x":true"#),
            ("object", r#","x":{"y":1}"#),
            ("array", r#","x":[1,2]"#),
            ("a pointer-like member", r#","source":"/a","target":"/b""#),
            (
                "the members of an identity rule",
                r#","source":"not a pointer","bogus":1"#,
            ),
        ] {
            let contract = contract_with_rule(&format!(r#"{{"kind":"{kind}","id":"r"{members}}}"#));
            assert_rejected(&format!("{kind} + {label}"), &contract);
        }
    }
}

#[test]
fn reserved_rules_with_only_kind_and_id_are_still_indeterminate() {
    for kind in RESERVED {
        let r = check(&contract_with_rule(&format!(
            r#"{{"kind":"{kind}","id":"r"}}"#
        )));
        assert!(r.error.is_none(), "{kind}: {}", r.to_json());
        assert_eq!(r.outcome, Outcome::Indeterminate, "{kind}");
        assert_eq!(r.results.len(), 1);
        assert_eq!(
            (r.results[0].outcome, r.results[0].code),
            (Outcome::Indeterminate, ReasonCode::UnsupportedRule),
            "{kind}"
        );
    }
}

#[test]
fn reserved_rules_still_need_a_unique_non_empty_id() {
    for kind in RESERVED {
        assert_invalid(
            &format!("{kind} without id"),
            &contract_with_rule(&format!(r#"{{"kind":"{kind}"}}"#)),
        );
        assert_invalid(
            &format!("{kind} with empty id"),
            &contract_with_rule(&format!(r#"{{"kind":"{kind}","id":""}}"#)),
        );
    }
    assert_invalid(
        "duplicate reserved ids",
        &contract_with_rule(
            r#"{"kind":"relationship","id":"r"},{"kind":"currency_conversion","id":"r"}"#,
        ),
    );
}

#[test]
fn the_error_is_deterministic_and_the_default_report_names_no_member() {
    let contract =
        contract_with_rule(r#"{"kind":"relationship","id":"r","SENTINEL_MEMBER_5531":1}"#);
    let first = check(&contract).to_json();
    assert_eq!(first, check(&contract).to_json());
    assert!(!first.contains("SENTINEL_MEMBER_5531"), "{first}");
    assert!(first.contains(r#""code": "INVALID_CONTRACT""#), "{first}");
    assert!(first.contains(r#""input": "contract""#), "{first}");
}
