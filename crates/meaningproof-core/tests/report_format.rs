//! Pins the externally visible format: identifiers, versions, spellings of
//! outcomes and codes, field order, and the presence semantics of each rule.
//!
//! Expected values are written from `docs/design/MVP_CONTRACT_AND_REPORT.md`
//! (formats and the reason and error code registry), not copied from tool output.
//! Changing any expectation here is a Class D change (see
//! `docs/security/PR_GOVERNANCE_POLICY.md`) and needs a written justification,
//! a changelog entry and, for identifiers and versions, a version decision.
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]
mod common;
use common::run;
use meaningproof_core::{
    ErrorCode, Outcome, ReasonCode, CONTRACT_FORMAT, CONTRACT_VERSION, REPORT_FORMAT,
    REPORT_VERSION,
};
use serde_json::Value;

const HEADER: &str =
    r#"{"format":"meaningproof.semantic-contract","version":"0.1.0","id":"t","rules":["#;

fn contract(rule: &str) -> String {
    format!("{HEADER}{rule}]}}")
}

fn identity(flags: &str) -> String {
    contract(&format!(
        r#"{{"kind":"identity","id":"r","source":"/a","target":"/a"{flags}}}"#
    ))
}

fn json(report: &meaningproof_core::Report) -> Value {
    serde_json::from_str(&report.to_json()).unwrap()
}

fn json_of(text: &str) -> Value {
    serde_json::from_str(text).unwrap()
}

fn first_result(report: &meaningproof_core::Report) -> (Outcome, ReasonCode) {
    let r = &report.results[0];
    (r.outcome, r.code)
}

#[test]
fn format_identifiers_and_versions_are_pinned() {
    assert_eq!(CONTRACT_FORMAT, "meaningproof.semantic-contract");
    assert_eq!(CONTRACT_VERSION, "0.1.0");
    assert_eq!(REPORT_FORMAT, "meaningproof.verification-report");
    assert_eq!(REPORT_VERSION, "0.1.0");
}

fn outcome_spelling(o: Outcome) -> &'static str {
    match o {
        Outcome::Pass => "PASS",
        Outcome::Indeterminate => "INDETERMINATE",
        Outcome::Fail => "FAIL",
        Outcome::Error => "ERROR",
    }
}

fn reason_spelling(c: ReasonCode) -> &'static str {
    match c {
        ReasonCode::Ok => "OK",
        ReasonCode::ValueMismatch => "VALUE_MISMATCH",
        ReasonCode::SignChange => "SIGN_CHANGE",
        ReasonCode::CurrencyMismatch => "CURRENCY_MISMATCH",
        ReasonCode::CurrencyMissing => "CURRENCY_MISSING",
        ReasonCode::UnitMismatch => "UNIT_MISMATCH",
        ReasonCode::RequiredValueAbsent => "REQUIRED_VALUE_ABSENT",
        ReasonCode::TargetValueAbsent => "TARGET_VALUE_ABSENT",
        ReasonCode::TargetValueUnexpected => "TARGET_VALUE_UNEXPECTED",
        ReasonCode::NullMismatch => "NULL_MISMATCH",
        ReasonCode::NullNotAllowed => "NULL_NOT_ALLOWED",
        ReasonCode::MalformedValue => "MALFORMED_VALUE",
        ReasonCode::NumericOverflow => "NUMERIC_OVERFLOW",
        ReasonCode::UnsupportedRule => "UNSUPPORTED_RULE",
    }
}

fn error_spelling(c: ErrorCode) -> &'static str {
    match c {
        ErrorCode::InputTooLarge => "INPUT_TOO_LARGE",
        ErrorCode::InvalidEncoding => "INVALID_ENCODING",
        ErrorCode::InvalidJson => "INVALID_JSON",
        ErrorCode::DuplicateKey => "DUPLICATE_KEY",
        ErrorCode::NestingTooDeep => "NESTING_TOO_DEEP",
        ErrorCode::UnsupportedNumber => "UNSUPPORTED_NUMBER",
        ErrorCode::InvalidContract => "INVALID_CONTRACT",
        ErrorCode::UnsupportedContractVersion => "UNSUPPORTED_CONTRACT_VERSION",
    }
}

fn serialized<T: serde::Serialize>(value: T) -> String {
    serde_json::to_string(&value)
        .unwrap()
        .trim_matches('"')
        .to_owned()
}

// The exhaustive matches above stop compiling when a variant is added, so a
// new code cannot be introduced without updating this file and the code
// registry in the format document.
#[test]
fn outcome_and_code_spellings_are_stable() {
    for o in [
        Outcome::Pass,
        Outcome::Indeterminate,
        Outcome::Fail,
        Outcome::Error,
    ] {
        assert_eq!(serialized(o), outcome_spelling(o));
    }
    for c in [
        ReasonCode::Ok,
        ReasonCode::ValueMismatch,
        ReasonCode::SignChange,
        ReasonCode::CurrencyMismatch,
        ReasonCode::CurrencyMissing,
        ReasonCode::UnitMismatch,
        ReasonCode::RequiredValueAbsent,
        ReasonCode::TargetValueAbsent,
        ReasonCode::TargetValueUnexpected,
        ReasonCode::NullMismatch,
        ReasonCode::NullNotAllowed,
        ReasonCode::MalformedValue,
        ReasonCode::NumericOverflow,
        ReasonCode::UnsupportedRule,
    ] {
        assert_eq!(serialized(c), reason_spelling(c));
    }
    for c in [
        ErrorCode::InputTooLarge,
        ErrorCode::InvalidEncoding,
        ErrorCode::InvalidJson,
        ErrorCode::DuplicateKey,
        ErrorCode::NestingTooDeep,
        ErrorCode::UnsupportedNumber,
        ErrorCode::InvalidContract,
        ErrorCode::UnsupportedContractVersion,
    ] {
        assert_eq!(serialized(c), error_spelling(c));
    }
}

fn positions(text: &str, keys: &[&str], from: usize) -> Vec<usize> {
    keys.iter()
        .map(|k| {
            let needle = format!("\"{k}\":");
            from + text[from..]
                .find(&needle)
                .unwrap_or_else(|| panic!("missing key {k}"))
        })
        .collect()
}

fn assert_increasing(p: &[usize], what: &str) {
    assert!(p.windows(2).all(|w| w[0] < w[1]), "{what} order changed");
}

#[test]
fn field_order_is_fixed_in_both_disclosure_modes() {
    let contract = identity("");
    let redacted = run(&contract, r#"{"a":"x"}"#, r#"{"a":"y"}"#).to_json();
    let results_at = redacted.find("\"results\":").unwrap();
    assert_increasing(
        &positions(
            &redacted,
            &[
                "report_format",
                "report_version",
                "engine_version",
                "contract",
                "outcome",
                "disclosure",
                "summary",
                "results",
            ],
            0,
        ),
        "top-level",
    );
    assert_increasing(
        &positions(
            &redacted,
            &["rule_id", "kind", "outcome", "code", "message"],
            results_at,
        ),
        "result (redacted)",
    );
    assert!(json_of(&redacted).get("error").is_none());
    for omitted in [
        "\"source_value\":",
        "\"expected_target_value\":",
        "\"target_value\":",
        "\"detail\":",
    ] {
        assert!(!redacted.contains(omitted), "{omitted} must be omitted");
    }

    let full = meaningproof_core::verify(
        contract.as_bytes(),
        br#"{"a":"x"}"#,
        br#"{"a":"y"}"#,
        meaningproof_core::Options {
            limits: meaningproof_core::Limits::default(),
            disclosure: meaningproof_core::Disclosure::Full,
        },
    )
    .to_json();
    let results_at = full.find("\"results\":").unwrap();
    assert_increasing(
        &positions(
            &full,
            &[
                "rule_id",
                "kind",
                "outcome",
                "code",
                "message",
                "source_value",
                "expected_target_value",
                "target_value",
            ],
            results_at,
        ),
        "result (full)",
    );
}

#[test]
fn each_headline_outcome_has_the_documented_shape() {
    // PASS
    let r = run(&identity(""), r#"{"a":"x"}"#, r#"{"a":"x"}"#);
    let v = json(&r);
    assert_eq!(v["outcome"], "PASS");
    assert_eq!(v["report_format"], "meaningproof.verification-report");
    assert_eq!(v["report_version"], "0.1.0");
    assert_eq!(v["contract"]["id"], "t");
    assert_eq!(v["contract"]["version"], "0.1.0");
    assert_eq!(v["disclosure"], "redacted");
    assert_eq!(v["summary"]["pass"], 1);
    assert_eq!(v["results"][0]["code"], "OK");
    assert!(v.get("error").is_none());

    // FAIL
    let v = json(&run(&identity(""), r#"{"a":"x"}"#, r#"{"a":"y"}"#));
    assert_eq!(v["outcome"], "FAIL");
    assert_eq!(v["summary"]["fail"], 1);
    assert_eq!(v["results"][0]["code"], "VALUE_MISMATCH");

    // INDETERMINATE: a reserved rule kind is never PASS
    let reserved = contract(r#"{"kind":"relationship","id":"r"}"#);
    let v = json(&run(&reserved, "{}", "{}"));
    assert_eq!(v["outcome"], "INDETERMINATE");
    assert_eq!(v["summary"]["indeterminate"], 1);
    assert_eq!(v["results"][0]["code"], "UNSUPPORTED_RULE");

    // ERROR at rule level: a value that cannot be used
    let amount = contract(
        r#"{"kind":"quantity","id":"r","factor":"1",
            "source":{"value":"/v","unit":"/u","expected_unit":"a"},
            "target":{"value":"/v","unit":"/u","expected_unit":"a"}}"#,
    );
    let v = json(&run(
        &amount,
        r#"{"v":"1,5","u":"a"}"#,
        r#"{"v":"1","u":"a"}"#,
    ));
    assert_eq!(v["outcome"], "ERROR");
    assert_eq!(v["summary"]["error"], 1);
    assert_eq!(v["results"][0]["code"], "MALFORMED_VALUE");

    // ERROR at input level: no rule is evaluated and the contract is unknown
    let v = json(&run("{not json", "{}", "{}"));
    assert_eq!(v["outcome"], "ERROR");
    assert_eq!(v["error"]["code"], "INVALID_JSON");
    assert_eq!(v["error"]["input"], "contract");
    assert_eq!(v["results"].as_array().unwrap().len(), 0);
    assert!(v.get("contract").is_none());
}

#[test]
fn identity_presence_follows_the_documented_table() {
    let c = identity("");
    let optional = identity(r#","optional":true"#);
    let nullable = identity(r#","nullable":true"#);
    let cases: [(&str, &str, &str, Outcome, ReasonCode); 9] = [
        (
            c.as_str(),
            r#"{}"#,
            r#"{}"#,
            Outcome::Fail,
            ReasonCode::RequiredValueAbsent,
        ),
        (
            optional.as_str(),
            r#"{}"#,
            r#"{}"#,
            Outcome::Pass,
            ReasonCode::Ok,
        ),
        (
            c.as_str(),
            r#"{"a":"x"}"#,
            r#"{}"#,
            Outcome::Fail,
            ReasonCode::TargetValueAbsent,
        ),
        (
            c.as_str(),
            r#"{}"#,
            r#"{"a":"x"}"#,
            Outcome::Fail,
            ReasonCode::TargetValueUnexpected,
        ),
        (
            c.as_str(),
            r#"{"a":null}"#,
            r#"{"a":null}"#,
            Outcome::Fail,
            ReasonCode::NullNotAllowed,
        ),
        (
            nullable.as_str(),
            r#"{"a":null}"#,
            r#"{"a":null}"#,
            Outcome::Pass,
            ReasonCode::Ok,
        ),
        (
            c.as_str(),
            r#"{"a":null}"#,
            r#"{"a":"x"}"#,
            Outcome::Fail,
            ReasonCode::NullMismatch,
        ),
        (
            c.as_str(),
            r#"{"a":"x"}"#,
            r#"{"a":null}"#,
            Outcome::Fail,
            ReasonCode::NullMismatch,
        ),
        (
            c.as_str(),
            r#"{"a":"x"}"#,
            r#"{"a":"x"}"#,
            Outcome::Pass,
            ReasonCode::Ok,
        ),
    ];
    for (contract, source, target, outcome, code) in cases {
        let report = run(contract, source, target);
        assert_eq!(
            first_result(&report),
            (outcome, code),
            "source {source} target {target}"
        );
        assert_eq!(report.outcome, outcome);
    }
}

#[test]
fn quantity_sign_change_is_reported_as_such() {
    let q = contract(
        r#"{"kind":"quantity","id":"r","factor":"1",
            "source":{"value":"/v","unit":"/u","expected_unit":"a"},
            "target":{"value":"/w","unit":"/x","expected_unit":"b"}}"#,
    );
    let report = run(&q, r#"{"v":"5","u":"a"}"#, r#"{"w":"-5","x":"b"}"#);
    assert_eq!(
        first_result(&report),
        (Outcome::Fail, ReasonCode::SignChange)
    );
}
