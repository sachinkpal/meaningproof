#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]
//! Expected outcomes below are derived from the written rules in
//! docs/validation/SUPPLY_CHAIN_USE_CASE.md, not from engine output.
//! The same author wrote the rules, the engine and these expectations; no
//! external reviewer has examined them.
mod common;
use common::{example, run, scaled_to_string};
use meaningproof_core::{verify, ErrorCode, Limits, Outcome, ReasonCode, Report};
use proptest::prelude::*;

const RULES: [&str; 7] = [
    "sku-preserved",
    "gtin-preserved",
    "net-weight",
    "gross-weight",
    "width",
    "units-per-case",
    "category-code",
];

fn check(contract: &str, target: &str) -> Report {
    verify(
        &example(&format!("supply-chain/{contract}")),
        &example("supply-chain/source.json"),
        &example(&format!("supply-chain/targets/{target}")),
        Limits::default(),
    )
}

type Expected = (
    &'static str,
    &'static [(&'static str, Outcome, ReasonCode)],
    Outcome,
);

const CASES: &[Expected] = &[
    ("pass.json", &[], Outcome::Pass),
    ("pass-equivalent-formatting.json", &[], Outcome::Pass),
    (
        "fail-sku-changed.json",
        &[("sku-preserved", Outcome::Fail, ReasonCode::ValueMismatch)],
        Outcome::Fail,
    ),
    (
        "fail-sku-case-changed.json",
        &[("sku-preserved", Outcome::Fail, ReasonCode::ValueMismatch)],
        Outcome::Fail,
    ),
    (
        "fail-gtin-leading-zero-lost.json",
        &[("gtin-preserved", Outcome::Fail, ReasonCode::ValueMismatch)],
        Outcome::Fail,
    ),
    (
        "fail-numeric-suffix.json",
        &[("gtin-preserved", Outcome::Fail, ReasonCode::ValueMismatch)],
        Outcome::Fail,
    ),
    (
        "fail-gtin-digits-transposed.json",
        &[("gtin-preserved", Outcome::Fail, ReasonCode::ValueMismatch)],
        Outcome::Fail,
    ),
    (
        "fail-net-weight-unconverted.json",
        &[("net-weight", Outcome::Fail, ReasonCode::ValueMismatch)],
        Outcome::Fail,
    ),
    (
        "fail-net-weight-unit-label.json",
        &[("net-weight", Outcome::Fail, ReasonCode::UnitMismatch)],
        Outcome::Fail,
    ),
    (
        "fail-gross-weight-1000x.json",
        &[("gross-weight", Outcome::Fail, ReasonCode::ValueMismatch)],
        Outcome::Fail,
    ),
    (
        "fail-net-weight-drift.json",
        &[("net-weight", Outcome::Fail, ReasonCode::ValueMismatch)],
        Outcome::Fail,
    ),
    (
        "fail-pack-size-wrong.json",
        &[("units-per-case", Outcome::Fail, ReasonCode::ValueMismatch)],
        Outcome::Fail,
    ),
    (
        "fail-pack-size-as-string.json",
        &[("units-per-case", Outcome::Fail, ReasonCode::ValueMismatch)],
        Outcome::Fail,
    ),
    (
        "fail-width-unconverted.json",
        &[("width", Outcome::Fail, ReasonCode::ValueMismatch)],
        Outcome::Fail,
    ),
    (
        "fail-category-changed.json",
        &[("category-code", Outcome::Fail, ReasonCode::ValueMismatch)],
        Outcome::Fail,
    ),
    (
        "fail-missing-net-weight.json",
        &[("net-weight", Outcome::Fail, ReasonCode::TargetValueAbsent)],
        Outcome::Fail,
    ),
    (
        "fail-null-gross-weight.json",
        &[("gross-weight", Outcome::Fail, ReasonCode::NullMismatch)],
        Outcome::Fail,
    ),
    (
        "fail-multiple-defects.json",
        &[
            ("sku-preserved", Outcome::Fail, ReasonCode::ValueMismatch),
            ("net-weight", Outcome::Fail, ReasonCode::ValueMismatch),
        ],
        Outcome::Fail,
    ),
    (
        "error-weight-decimal-comma.json",
        &[("net-weight", Outcome::Error, ReasonCode::MalformedValue)],
        Outcome::Error,
    ),
    (
        "mixed-fail-and-error.json",
        &[
            ("sku-preserved", Outcome::Fail, ReasonCode::ValueMismatch),
            ("net-weight", Outcome::Error, ReasonCode::MalformedValue),
        ],
        Outcome::Fail,
    ),
];

#[test]
fn every_supply_chain_scenario_has_the_outcome_derived_from_the_written_rules() {
    for (file, deviations, headline) in CASES {
        let report = check("contract.json", file);
        assert_eq!(report.outcome, *headline, "{file}: {}", report.to_json());
        assert_eq!(report.results.len(), RULES.len(), "{file}");
        for (result, rule) in report.results.iter().zip(RULES) {
            assert_eq!(result.rule_id, rule);
            match deviations.iter().find(|d| d.0 == rule) {
                Some((_, outcome, code)) => {
                    assert_eq!(
                        (result.outcome, result.code),
                        (*outcome, *code),
                        "{file} {rule}"
                    );
                }
                None => assert_eq!(result.outcome, Outcome::Pass, "{file} {rule}"),
            }
        }
    }
}

#[test]
fn input_level_errors_stop_verification() {
    for (file, code) in [
        ("error-weight-json-float.json", ErrorCode::UnsupportedNumber),
        ("error-duplicate-key.json", ErrorCode::DuplicateKey),
        ("error-truncated.json", ErrorCode::InvalidJson),
    ] {
        let report = check("contract.json", file);
        assert_eq!(report.outcome, Outcome::Error, "{file}");
        assert_eq!(report.error.as_ref().unwrap().code, code, "{file}");
        assert!(report.results.is_empty());
    }
}

#[test]
fn every_fixture_is_covered_by_a_test() {
    let dir = format!(
        "{}/../../examples/supply-chain/targets",
        env!("CARGO_MANIFEST_DIR")
    );
    let mut names: Vec<String> = std::fs::read_dir(dir)
        .unwrap()
        .map(|e| e.unwrap().file_name().into_string().unwrap())
        .collect();
    names.sort();
    let mut covered: Vec<String> = CASES.iter().map(|c| c.0.to_owned()).collect();
    covered.extend(
        [
            "error-weight-json-float.json",
            "error-duplicate-key.json",
            "error-truncated.json",
        ]
        .map(String::from),
    );
    covered.sort();
    assert_eq!(names, covered);
}

#[test]
fn unsupported_semantics_are_indeterminate_and_do_not_mask_failures() {
    let pass = check("contract-unsupported.json", "pass.json");
    assert_eq!(pass.outcome, Outcome::Indeterminate);
    assert_eq!(pass.summary.indeterminate, 1);
    assert_eq!(pass.summary.pass, 7);
    assert_eq!(
        check("contract-unsupported.json", "fail-sku-changed.json").outcome,
        Outcome::Fail
    );
}

/// Contract used by the boundary tests below: single quantity rule mm -> cm.
fn width_contract(rounding: &str) -> String {
    format!(
        r#"{{"format":"meaningproof.semantic-contract","version":"0.1.0","id":"b","rules":[{{
        "kind":"quantity","id":"w","factor":"0.1"{rounding},
        "source":{{"value":"/w","unit":"/u","expected_unit":"mm"}},
        "target":{{"value":"/w","unit":"/u","expected_unit":"cm"}}}}]}}"#
    )
}

#[test]
fn quantity_and_precision_boundaries() {
    let c = width_contract("");
    let ok = |s: &str, t: &str| {
        run(
            &c,
            &format!(r#"{{"w":"{s}","u":"mm"}}"#),
            &format!(r#"{{"w":"{t}","u":"cm"}}"#),
        )
        .outcome
    };
    assert_eq!(ok("125", "12.5"), Outcome::Pass);
    assert_eq!(ok("125", "12.50"), Outcome::Pass);
    assert_eq!(ok("125", "13"), Outcome::Fail, "rounding is never implicit");
    assert_eq!(ok("125", "12.4"), Outcome::Fail);
    assert_eq!(ok("0", "0"), Outcome::Pass);
    assert_eq!(ok("0", "0.0"), Outcome::Pass);
    assert_eq!(ok("1", "0.1"), Outcome::Pass);
    assert_eq!(ok("1", "0.10000000000000000001"), Outcome::Fail);
    assert_eq!(ok("-125", "-12.5"), Outcome::Pass);
    assert_eq!(ok("125", "-12.5"), Outcome::Fail);
    let rounded = width_contract(r#","rounding":{"mode":"half_even","scale":0}"#);
    let r = |t: &str| {
        run(
            &rounded,
            r#"{"w":"125","u":"mm"}"#,
            &format!(r#"{{"w":"{t}","u":"cm"}}"#),
        )
        .outcome
    };
    assert_eq!(
        r("12"),
        Outcome::Pass,
        "12.5 rounds half-even to 12 only when the contract says so"
    );
    assert_eq!(r("13"), Outcome::Fail);
}

#[test]
fn identity_boundaries() {
    let c = r#"{"format":"meaningproof.semantic-contract","version":"0.1.0","id":"b","rules":[
        {"kind":"identity","id":"i","source":"/v","target":"/v"}]}"#;
    let out =
        |s: &str, t: &str| run(c, &format!(r#"{{"v":{s}}}"#), &format!(r#"{{"v":{t}}}"#)).outcome;
    assert_eq!(out(r#""0123""#, r#""0123""#), Outcome::Pass);
    assert_eq!(
        out(r#""0123""#, "123"),
        Outcome::Fail,
        "leading zero lost by integer typing"
    );
    assert_eq!(
        out(r#""123""#, "123"),
        Outcome::Fail,
        "string versus integer is a change"
    );
    assert_eq!(out(r#""A""#, r#""a""#), Outcome::Fail);
    assert_eq!(out(r#""A ""#, r#""A""#), Outcome::Fail, "trailing space");
    assert_eq!(
        out(r#""é""#, r#""é""#),
        Outcome::Fail,
        "no Unicode normalization"
    );
    assert_eq!(
        out(r#""""#, r#""""#),
        Outcome::Pass,
        "empty identifiers are preserved as-is"
    );
    assert_eq!(
        out("true", "true"),
        Outcome::Error,
        "booleans are not identifiers"
    );
    assert_eq!(out("[1]", "[1]"), Outcome::Error);
    assert_eq!(out("{}", "{}"), Outcome::Error);
}

#[test]
fn preserved_but_invalid_gtin_is_not_detected_by_design() {
    // Field-level preservation only: no GS1 check-digit validation is implemented.
    let c = r#"{"format":"meaningproof.semantic-contract","version":"0.1.0","id":"b","rules":[
        {"kind":"identity","id":"gtin","source":"/g","target":"/g"}]}"#;
    let report = run(c, r#"{"g":"09506000134350"}"#, r#"{"g":"09506000134350"}"#);
    assert_eq!(report.outcome, Outcome::Pass);
}

proptest! {
    #[test]
    fn different_identifiers_never_pass(a in "[A-Za-z0-9-]{1,12}", b in "[A-Za-z0-9-]{1,12}") {
        prop_assume!(a != b);
        let c = r#"{"format":"meaningproof.semantic-contract","version":"0.1.0","id":"p","rules":[
            {"kind":"identity","id":"i","source":"/v","target":"/v"}]}"#;
        let report = run(c, &format!(r#"{{"v":"{a}"}}"#), &format!(r#"{{"v":"{b}"}}"#));
        prop_assert_eq!(report.outcome, Outcome::Fail);
    }

    #[test]
    fn exact_kg_to_g_conversion_passes_and_any_deviation_does_not(
        mantissa in 0_i64..1_000_000_000, scale in 0_u32..=6, delta in prop::sample::select(vec![-1_i128, 1])
    ) {
        let kg = scaled_to_string(i128::from(mantissa), scale);
        let g = scaled_to_string(i128::from(mantissa) * 1000, scale);
        let wrong = scaled_to_string(i128::from(mantissa) * 1000 + delta, scale);
        let c = r#"{"format":"meaningproof.semantic-contract","version":"0.1.0","id":"p","rules":[{
            "kind":"quantity","id":"w","factor":"1000",
            "source":{"value":"/w","unit":"/u","expected_unit":"kg"},
            "target":{"value":"/w","unit":"/u","expected_unit":"g"}}]}"#;
        let src = format!(r#"{{"w":"{kg}","u":"kg"}}"#);
        prop_assert_eq!(run(c, &src, &format!(r#"{{"w":"{g}","u":"g"}}"#)).outcome, Outcome::Pass);
        prop_assert_eq!(run(c, &src, &format!(r#"{{"w":"{wrong}","u":"g"}}"#)).outcome, Outcome::Fail);
        // wrong unit label never passes even when the number is right
        prop_assert_eq!(run(c, &src, &format!(r#"{{"w":"{g}","u":"kg"}}"#)).outcome, Outcome::Fail);
        // an unconverted value passes only when conversion changes nothing (zero)
        let unconverted = run(c, &src, &format!(r#"{{"w":"{kg}","u":"g"}}"#)).outcome;
        prop_assert_eq!(unconverted == Outcome::Pass, mantissa == 0);
    }
}
