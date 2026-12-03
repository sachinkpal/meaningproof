//! Disclosure policy for error paths.
//!
//! The documented policy (docs/design/MVP_CONTRACT_AND_REPORT.md): in the
//! default (redacted) report, `error.message` is fixed text and text derived
//! from an input appears only in `error.detail`, which is present only with
//! full disclosure. Error codes stay stable in both modes.
//!
//! Every input here carries the marker below, in the place named by the case.
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]
use meaningproof_core::{verify, Disclosure, ErrorCode, Limits, Options, Outcome, Report};
use serde_json::{json, Value};

const MARKER: &str = "PRIVATE_SENTINEL_92817";

fn contract_with(rule: Value) -> String {
    json!({
        "format": "meaningproof.semantic-contract",
        "version": "0.1.0",
        "id": "c",
        "rules": [rule]
    })
    .to_string()
}

fn identity() -> Value {
    json!({"kind": "identity", "id": "r", "source": "/a", "target": "/a"})
}

fn quantity(extra: Value) -> String {
    let mut rule = json!({
        "kind": "quantity", "id": "q", "factor": "1",
        "source": {"value": "/v", "unit": "/u", "expected_unit": "a"},
        "target": {"value": "/v", "unit": "/u", "expected_unit": "a"}
    });
    for (k, v) in extra.as_object().unwrap() {
        rule[k] = v.clone();
    }
    contract_with(rule)
}

fn run(contract: &str, source: &str, target: &str, disclosure: Disclosure) -> Report {
    verify(
        contract.as_bytes(),
        source.as_bytes(),
        target.as_bytes(),
        Options {
            limits: Limits::default(),
            disclosure,
        },
    )
}

struct Case {
    name: &'static str,
    contract: String,
    source: String,
    target: String,
    code: ErrorCode,
    /// The marker is part of an input-derived explanation that full disclosure shows in `detail`.
    detail_has_marker: bool,
}

fn ok_doc() -> String {
    json!({"a": "x"}).to_string()
}

fn cases() -> Vec<Case> {
    let base = contract_with(identity());
    let with_member = |k: &str, v: Value| {
        let mut c: Value = serde_json::from_str(&base).unwrap();
        c[k] = v;
        c.to_string()
    };
    let case =
        |name, contract: String, source: String, target: String, code, detail_has_marker| Case {
            name,
            contract,
            source,
            target,
            code,
            detail_has_marker,
        };
    vec![
        case(
            "contract: unknown top-level member",
            with_member(MARKER, json!(1)),
            ok_doc(),
            ok_doc(),
            ErrorCode::InvalidContract,
            true,
        ),
        case(
            "contract: unknown rule kind",
            contract_with(json!({"kind": MARKER, "id": "r"})),
            ok_doc(),
            ok_doc(),
            ErrorCode::InvalidContract,
            true,
        ),
        case(
            "contract: wrong type for a number",
            quantity(json!({"rounding": {"mode": "half_even", "scale": MARKER}})),
            json!({"v": "1", "u": "a"}).to_string(),
            json!({"v": "1", "u": "a"}).to_string(),
            ErrorCode::InvalidContract,
            true,
        ),
        case(
            "contract: unsupported version",
            with_member("version", json!(MARKER)),
            ok_doc(),
            ok_doc(),
            ErrorCode::UnsupportedContractVersion,
            true,
        ),
        case(
            "contract: duplicate rule id",
            json!({
                "format": "meaningproof.semantic-contract", "version": "0.1.0", "id": "c",
                "rules": [
                    {"kind": "identity", "id": MARKER, "source": "/a", "target": "/a"},
                    {"kind": "identity", "id": MARKER, "source": "/a", "target": "/a"}
                ]
            })
            .to_string(),
            ok_doc(),
            ok_doc(),
            ErrorCode::InvalidContract,
            true,
        ),
        case(
            "contract: invalid JSON Pointer",
            contract_with(json!({"kind": "identity", "id": "r", "source": MARKER, "target": "/a"})),
            ok_doc(),
            ok_doc(),
            ErrorCode::InvalidContract,
            true,
        ),
        case(
            "contract: factor is not a decimal",
            quantity(json!({"factor": MARKER})),
            json!({"v": "1", "u": "a"}).to_string(),
            json!({"v": "1", "u": "a"}).to_string(),
            ErrorCode::InvalidContract,
            true,
        ),
        case(
            "contract: wrong format identifier",
            with_member("format", json!(MARKER)),
            ok_doc(),
            ok_doc(),
            ErrorCode::InvalidContract,
            true,
        ),
        case(
            "source: syntax error beside the marker",
            base.clone(),
            format!("{{\"a\": {MARKER}}}"),
            ok_doc(),
            ErrorCode::InvalidJson,
            false,
        ),
        case(
            "source: truncated string holding the marker",
            base.clone(),
            format!("{{\"a\": \"{MARKER}"),
            ok_doc(),
            ErrorCode::InvalidJson,
            false,
        ),
        case(
            "source: duplicate key equal to the marker",
            base.clone(),
            format!("{{\"{MARKER}\":1,\"{MARKER}\":2}}"),
            ok_doc(),
            ErrorCode::DuplicateKey,
            true,
        ),
        case(
            "source: float next to a marker key",
            base.clone(),
            format!("{{\"{MARKER}\":1.5}}"),
            ok_doc(),
            ErrorCode::UnsupportedNumber,
            false,
        ),
        case(
            "target: invalid escape after the marker",
            base.clone(),
            ok_doc(),
            format!("{{\"a\":\"{MARKER}\\x\"}}"),
            ErrorCode::InvalidJson,
            false,
        ),
        case(
            "target: nesting too deep around the marker",
            base.clone(),
            ok_doc(),
            format!("{}\"{MARKER}\"{}", "[".repeat(500), "]".repeat(500)),
            ErrorCode::NestingTooDeep,
            false,
        ),
    ]
}

#[test]
fn default_error_reports_contain_no_input_derived_text() {
    for c in cases() {
        let report = run(&c.contract, &c.source, &c.target, Disclosure::Redacted);
        let text = report.to_json();
        assert_eq!(report.outcome, Outcome::Error, "{}", c.name);
        assert_eq!(report.error.as_ref().unwrap().code, c.code, "{}", c.name);
        assert!(
            !text.contains(MARKER),
            "{} leaks the marker:\n{text}",
            c.name
        );
        assert!(
            report.error.as_ref().unwrap().detail.is_none(),
            "{}",
            c.name
        );
    }
}

#[test]
fn oversized_input_reports_fixed_text_and_the_sizes_only_in_detail() {
    let limits = Limits {
        max_input_bytes: 64,
    };
    let big = format!("{{\"a\":\"{}\"}}", MARKER.repeat(10));
    let options = |disclosure| Options { limits, disclosure };
    let redacted = verify(
        contract_with(identity()).as_bytes(),
        big.as_bytes(),
        ok_doc().as_bytes(),
        options(Disclosure::Redacted),
    );
    let text = redacted.to_json();
    assert_eq!(
        redacted.error.as_ref().unwrap().code,
        ErrorCode::InputTooLarge
    );
    assert!(!text.contains(MARKER));
    assert!(
        !redacted
            .error
            .as_ref()
            .unwrap()
            .message
            .chars()
            .any(|c| c.is_ascii_digit()),
        "the fixed message must not carry sizes: {}",
        redacted.error.as_ref().unwrap().message
    );
    let full = verify(
        contract_with(identity()).as_bytes(),
        big.as_bytes(),
        ok_doc().as_bytes(),
        options(Disclosure::Full),
    );
    let detail = full.error.as_ref().unwrap().detail.clone().unwrap();
    assert!(detail.contains("64"), "{detail}");
}

#[test]
fn full_disclosure_explains_the_error_where_the_policy_says_so() {
    for c in cases() {
        let report = run(&c.contract, &c.source, &c.target, Disclosure::Full);
        let error = report.error.as_ref().unwrap();
        assert_eq!(error.code, c.code, "{}", c.name);
        let detail = error.detail.clone().unwrap_or_default();
        assert_eq!(
            detail.contains(MARKER),
            c.detail_has_marker,
            "{}: detail was {detail:?}",
            c.name
        );
        if c.detail_has_marker || c.code == ErrorCode::InvalidJson {
            assert!(
                !detail.is_empty(),
                "{}: full disclosure must explain",
                c.name
            );
        }
    }
}

#[test]
fn error_messages_are_distinct_enough_to_diagnose_without_values() {
    // Same code, different cause: the fixed messages must differ.
    let a = run(
        &contract_with(json!({"kind": "identity", "id": "r", "source": MARKER, "target": "/a"})),
        &ok_doc(),
        &ok_doc(),
        Disclosure::Redacted,
    );
    let b = run(
        &json!({
            "format": "meaningproof.semantic-contract", "version": "0.1.0", "id": "c",
            "rules": [
                {"kind": "identity", "id": "r", "source": "/a", "target": "/a"},
                {"kind": "identity", "id": "r", "source": "/a", "target": "/a"}
            ]
        })
        .to_string(),
        &ok_doc(),
        &ok_doc(),
        Disclosure::Redacted,
    );
    let (ma, mb) = (a.error.unwrap().message, b.error.unwrap().message);
    assert_ne!(ma, mb);
}

#[test]
fn input_invalid_utf8_is_reported_without_echoing_bytes() {
    let mut bad = b"{\"a\":\"".to_vec();
    bad.extend_from_slice(MARKER.as_bytes());
    bad.push(0xFF);
    bad.extend_from_slice(b"\"}");
    let report = verify(
        contract_with(identity()).as_bytes(),
        &bad,
        ok_doc().as_bytes(),
        Options::default(),
    );
    assert_eq!(
        report.error.as_ref().unwrap().code,
        ErrorCode::InvalidEncoding
    );
    assert!(!report.to_json().contains(MARKER));
}

mod properties {
    use super::*;
    use proptest::prelude::*;

    proptest! {
        // Whatever text a source or target holds, the default report never repeats it.
        #[test]
        fn source_and_target_text_never_appears_in_a_default_report(
            sv in "[ -~]{0,24}", tv in "[ -~]{0,24}", key in "[a-z]{1,8}"
        ) {
            let s = format!("{MARKER}{}", sv.replace(['"', '\\'], ""));
            let t = format!("{MARKER}{}", tv.replace(['"', '\\'], ""));
            let source = json!({ key.clone(): s }).to_string();
            let target = json!({ key.clone(): t }).to_string();
            let contract = contract_with(json!({"kind": "identity", "id": "r", "source": format!("/{key}"), "target": format!("/{key}")}));
            let report = run(&contract, &source, &target, Disclosure::Redacted);
            prop_assert!(!report.to_json().contains(MARKER));
        }
    }
}
