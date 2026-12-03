//! Stage model and precedence of input errors (decision D-4, requirements
//! MPR-PRC-002, MPR-PRC-003, MPR-CON-002 to MPR-CON-004, MPR-ERR-001 to MPR-ERR-004).
//!
//! Stages: S1 contract size, encoding and JSON parsing; S2 envelope (object,
//! `format`, `version` string, version supported); S3 structure and validation of
//! the supported version; S4 source; S5 target; S6 rule evaluation. The first
//! failing stage is reported. The order among several defects inside one stage's
//! parsing step is deliberately NOT asserted here (MPR-ERR-003).
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]
mod common;
use meaningproof_core::{verify, ErrorCode, Limits, Outcome, Report};

const FORMAT: &str = "meaningproof.semantic-contract";

fn contract(format: &str, version: &str, extra: &str, rules: &str) -> String {
    format!(r#"{{"format":"{format}","version":"{version}","id":"c"{extra},"rules":[{rules}]}}"#)
}

const IDENTITY: &str = r#"{"kind":"identity","id":"i","source":"/v","target":"/v"}"#;

fn valid() -> String {
    contract(FORMAT, "0.1.0", "", IDENTITY)
}

fn run_bytes(contract: &[u8], source: &[u8], target: &[u8]) -> Report {
    verify(contract, source, target, Limits::default())
}

/// Error code and the input it refers to.
fn error_of(r: &Report) -> (ErrorCode, String) {
    let e = r
        .error
        .as_ref()
        .unwrap_or_else(|| panic!("no error: {}", r.to_json()));
    assert_eq!(r.outcome, Outcome::Error);
    assert!(
        r.results.is_empty(),
        "no rule is evaluated after an input error"
    );
    (e.code, format!("{:?}", e.input))
}

fn contract_error(contract: &str) -> ErrorCode {
    let r = run_bytes(contract.as_bytes(), br#"{"v":"x"}"#, br#"{"v":"x"}"#);
    let (code, input) = error_of(&r);
    assert_eq!(input, "Contract", "{contract}");
    code
}

// ---- S1 before S2: a version cannot be read from text that is not valid JSON ----

#[test]
fn s1_precedes_the_version_check() {
    for bad in [
        r#"{"format":"meaningproof.semantic-contract","version":"9.9.9","#, // truncated
        r#"{"version":"9.9.9","version":"9.9.9"}"#,                         // duplicate key
        r#"{"version":9.9}"#,                                               // fraction
        "",
    ] {
        let code = contract_error(bad);
        assert_ne!(code, ErrorCode::UnsupportedContractVersion, "{bad}");
        assert_ne!(code, ErrorCode::InvalidContract, "{bad}");
    }
    assert_eq!(
        contract_error(r#"{"format":"meaningproof.semantic-contract","version":"9.9.9","#),
        ErrorCode::InvalidJson
    );
    assert_eq!(
        contract_error(r#"{"version":"9.9.9","version":"0.1.0"}"#),
        ErrorCode::DuplicateKey
    );
}

// ---- S2: the envelope ----

#[test]
fn s2_envelope_errors_are_invalid_contract() {
    for (label, text) in [
        ("array", "[]".to_string()),
        ("string", r#""x""#.to_string()),
        ("null", "null".to_string()),
        ("number", "1".to_string()),
        ("empty object", "{}".to_string()),
        (
            "no format",
            r#"{"version":"0.1.0","id":"c","rules":[]}"#.to_string(),
        ),
        (
            "format not a string",
            r#"{"format":1,"version":"0.1.0"}"#.to_string(),
        ),
        ("wrong format", contract("x", "0.1.0", "", IDENTITY)),
        (
            "no version",
            r#"{"format":"meaningproof.semantic-contract","id":"c","rules":[]}"#.to_string(),
        ),
        (
            "version not a string",
            r#"{"format":"meaningproof.semantic-contract","version":1}"#.to_string(),
        ),
        (
            "version null",
            r#"{"format":"meaningproof.semantic-contract","version":null}"#.to_string(),
        ),
    ] {
        assert_eq!(contract_error(&text), ErrorCode::InvalidContract, "{label}");
    }
}

#[test]
fn s2_unsupported_versions() {
    for version in [
        "0.2.0",
        "9.9.9",
        "0.1",
        "0.1.0 ",
        "00.1.0",
        "1.0.0",
        "",
        "0.1.0-alpha",
    ] {
        assert_eq!(
            contract_error(&contract(FORMAT, version, "", IDENTITY)),
            ErrorCode::UnsupportedContractVersion,
            "version {version:?}"
        );
    }
}

// ---- S2 before S3: the supported version identifies the structure ----

#[test]
fn an_unsupported_version_with_unknown_members_is_unsupported_version() {
    // Unknown members are defined relative to a version's structure; for an
    // unsupported version there is no structure to compare with.
    for (label, text) in [
        ("unknown root member", contract(FORMAT, "9.9.9", r#","bogus":1"#, IDENTITY)),
        (
            "unknown rule member",
            contract(
                FORMAT,
                "9.9.9",
                "",
                r#"{"kind":"identity","id":"i","source":"/v","target":"/v","new_member":true}"#,
            ),
        ),
        (
            "unknown rule kind",
            contract(FORMAT, "0.2.0", "", r#"{"kind":"a_new_kind","id":"n"}"#),
        ),
        ("empty rules", contract(FORMAT, "9.9.9", "", "")),
        ("duplicate rule ids", contract(FORMAT, "9.9.9", "", &format!("{IDENTITY},{IDENTITY}"))),
        (
            "member of another version's shape",
            r#"{"format":"meaningproof.semantic-contract","version":"2.0.0","id":"c","rules":{"not":"an array"},"extensions":[]}"#.to_string(),
        ),
        ("no id", r#"{"format":"meaningproof.semantic-contract","version":"9.9.9","rules":[]}"#.to_string()),
    ] {
        assert_eq!(
            contract_error(&text),
            ErrorCode::UnsupportedContractVersion,
            "{label}"
        );
    }
}

#[test]
fn a_supported_version_with_unknown_members_is_invalid_contract() {
    for (label, text) in [
        ("root", contract(FORMAT, "0.1.0", r#","bogus":1"#, IDENTITY)),
        (
            "rule",
            contract(
                FORMAT,
                "0.1.0",
                "",
                r#"{"kind":"identity","id":"i","source":"/v","target":"/v","bogus":1}"#,
            ),
        ),
        (
            "reserved rule",
            contract(
                FORMAT,
                "0.1.0",
                "",
                r#"{"kind":"relationship","id":"r","bogus":1}"#,
            ),
        ),
    ] {
        assert_eq!(contract_error(&text), ErrorCode::InvalidContract, "{label}");
    }
}

#[test]
fn a_wrong_format_wins_over_an_unsupported_version() {
    // The envelope checks `format` before `version`: a document that is not a
    // MeaningProof contract is not reported as an unsupported version of one.
    assert_eq!(
        contract_error(&contract("x", "9.9.9", "", IDENTITY)),
        ErrorCode::InvalidContract
    );
}

// ---- S3 before S4 and S5 ----

#[test]
fn s3_precedes_the_source_and_the_target() {
    let bad_contract = contract(FORMAT, "0.1.0", "", ""); // empty rules
    let r = run_bytes(bad_contract.as_bytes(), b"{", br#"{"a":1,"a":2}"#);
    assert_eq!(
        error_of(&r),
        (ErrorCode::InvalidContract, "Contract".into())
    );
}

#[test]
fn s1_and_s2_precede_the_source_and_the_target() {
    let r = run_bytes(br#"{"format":"x","version":"#, b"{", b"{");
    assert_eq!(error_of(&r), (ErrorCode::InvalidJson, "Contract".into()));
    let r = run_bytes(contract("x", "9.9.9", "", "").as_bytes(), b"{", b"{");
    assert_eq!(
        error_of(&r),
        (ErrorCode::InvalidContract, "Contract".into())
    );
}

// ---- S4 before S5 and S5 before S6 ----

#[test]
fn s4_precedes_s5() {
    let v = valid();
    let r = run_bytes(v.as_bytes(), b"{", br#"{"a":1,"a":2}"#);
    assert_eq!(error_of(&r), (ErrorCode::InvalidJson, "Source".into()));
    // An oversized target is not examined once the source has failed.
    let limits = Limits {
        max_input_bytes: v.len(),
    };
    let oversized = vec![b' '; v.len() + 1];
    let r = verify(v.as_bytes(), b"{", &oversized, limits);
    assert_eq!(error_of(&r), (ErrorCode::InvalidJson, "Source".into()));
}

#[test]
fn s5_reports_the_target_when_only_the_target_is_defective() {
    let v = valid();
    let r = run_bytes(v.as_bytes(), br#"{"v":"x"}"#, br#"{"v":"x","v":"y"}"#);
    assert_eq!(error_of(&r), (ErrorCode::DuplicateKey, "Target".into()));
}

#[test]
fn s6_only_runs_when_all_inputs_are_accepted() {
    let v = valid();
    // The rule would PASS, but the target is malformed: no result is reported.
    let r = run_bytes(v.as_bytes(), br#"{"v":"x"}"#, b"{");
    assert_eq!(error_of(&r), (ErrorCode::InvalidJson, "Target".into()));
    assert_eq!(
        r.summary.pass + r.summary.fail + r.summary.indeterminate + r.summary.error,
        0
    );
    // With all three accepted the rule is evaluated.
    let r = run_bytes(v.as_bytes(), br#"{"v":"x"}"#, br#"{"v":"x"}"#);
    assert_eq!(r.outcome, Outcome::Pass);
    assert_eq!(r.results.len(), 1);
}

// ---- within one input (MPR-ERR-002) and the deliberately unspecified order ----

#[test]
fn size_is_checked_before_encoding() {
    let v = valid();
    let limits = Limits {
        max_input_bytes: v.len(),
    };
    let r = verify(v.as_bytes(), &vec![0xFF; v.len() + 1], b"{}", limits);
    assert_eq!(error_of(&r), (ErrorCode::InputTooLarge, "Source".into()));
}

#[test]
fn several_parse_level_defects_in_one_input_report_one_applicable_code() {
    // A duplicate key and a syntax error in the same source. The specification
    // does not say which is reported (MPR-ERR-003); this test accepts either, so
    // that no ordering is invented.
    let v = valid();
    let r = run_bytes(v.as_bytes(), br#"{"a":1,"a":2,"#, br#"{"v":"x"}"#);
    let (code, input) = error_of(&r);
    assert_eq!(input, "Source");
    assert!(
        matches!(code, ErrorCode::DuplicateKey | ErrorCode::InvalidJson),
        "{code:?}"
    );
}

// ---- the contract member of the report (specification section 13) ----

#[test]
fn the_report_names_the_contract_only_once_it_was_accepted() {
    let v = valid();
    for contract_text in [
        "{".to_string(),
        contract("x", "0.1.0", "", IDENTITY),
        contract(FORMAT, "9.9.9", "", IDENTITY),
        contract(FORMAT, "0.1.0", "", ""),
    ] {
        let r = run_bytes(contract_text.as_bytes(), b"{}", b"{}");
        assert!(r.contract.is_none(), "{contract_text}");
    }
    for (source, target) in [(&b"{"[..], &b"{}"[..]), (&b"{}"[..], &b"{"[..])] {
        let r = run_bytes(v.as_bytes(), source, target);
        assert!(r.error.is_some());
        assert_eq!(r.contract.as_ref().map(|c| c.id.as_str()), Some("c"));
    }
}

// ---- the default report never echoes contract text (envelope paths) ----

#[test]
fn envelope_errors_do_not_echo_contract_text_in_the_default_report() {
    for text in [
        r#"{"format":"SENTINEL_FORMAT_7312","version":"0.1.0","id":"c","rules":[]}"#,
        r#"{"format":"meaningproof.semantic-contract","version":"SENTINEL_VERSION_7312","id":"c","rules":[]}"#,
        r#"{"format":"meaningproof.semantic-contract","version":"0.1.0","SENTINEL_MEMBER_7312":1}"#,
    ] {
        let json = run_bytes(text.as_bytes(), b"{}", b"{}").to_json();
        assert!(!json.contains("SENTINEL"), "{json}");
    }
    // In full disclosure the version is quoted, as the disclosure policy allows.
    let full = verify(
        r#"{"format":"meaningproof.semantic-contract","version":"SENTINEL_VERSION_7312","id":"c","rules":[]}"#.as_bytes(),
        b"{}",
        b"{}",
        meaningproof_core::Options {
            limits: Limits::default(),
            disclosure: meaningproof_core::Disclosure::Full,
        },
    );
    assert!(full.to_json().contains("SENTINEL_VERSION_7312"));
}
