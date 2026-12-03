//! Keeps the community verification challenges in `examples/challenges/`
//! reproducible. Expected outcomes follow from the written rules in
//! `docs/design/MVP_CONTRACT_AND_REPORT.md`, not from tool output:
//!
//! - C-001: `0.1 * 12.25 = 1.225`; half-even rounds to `1.22`, half-up to `1.23`.
//! - C-002: identity is byte-exact, and U+2011 is not U+002D.
//! - C-003: a reserved rule kind is INDETERMINATE and never PASS, whatever the data says.
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]
mod common;
use common::example;
use meaningproof_core::{verify, Limits, Outcome, ReasonCode, Report};
use std::collections::BTreeSet;
use std::fs;

fn run(dir: &str, contract: &str, target: &str) -> Report {
    verify(
        &example(&format!("challenges/{dir}/{contract}")),
        &example(&format!("challenges/{dir}/source.json")),
        &example(&format!("challenges/{dir}/{target}")),
        Limits::default(),
    )
}

fn only_rule(report: &Report) -> (Outcome, ReasonCode) {
    assert_eq!(report.results.len(), 1);
    (report.results[0].outcome, report.results[0].code)
}

#[test]
fn c001_the_rounding_policy_is_part_of_the_contract() {
    let dir = "c001-rounding-policy";
    let even = run(dir, "contract-half-even.json", "target.json");
    assert_eq!(even.outcome, Outcome::Fail);
    assert_eq!(only_rule(&even), (Outcome::Fail, ReasonCode::ValueMismatch));

    let up = run(dir, "contract-half-up.json", "target.json");
    assert_eq!(up.outcome, Outcome::Pass);
    assert_eq!(only_rule(&up), (Outcome::Pass, ReasonCode::Ok));
}

#[test]
fn c002_a_look_alike_character_is_a_different_identifier() {
    let dir = "c002-lookalike-hyphen";
    let report = run(dir, "contract.json", "target.json");
    assert_eq!(report.outcome, Outcome::Fail);
    assert_eq!(
        only_rule(&report),
        (Outcome::Fail, ReasonCode::ValueMismatch)
    );
    let target = String::from_utf8(example(&format!("challenges/{dir}/target.json"))).unwrap();
    assert!(
        target.contains("\\u2011"),
        "the target must carry the look-alike as a visible escape"
    );
}

#[test]
fn c003_an_unsupported_rule_is_never_a_pass() {
    let dir = "c003-unsupported-relationship";
    for target in ["target-consistent.json", "target-net-above-gross.json"] {
        let report = run(dir, "contract.json", target);
        assert_eq!(report.outcome, Outcome::Indeterminate, "{target}");
        assert_eq!(report.summary.pass, 1, "{target}");
        assert_eq!(report.summary.indeterminate, 1, "{target}");
        assert_eq!(
            (report.results[1].outcome, report.results[1].code),
            (Outcome::Indeterminate, ReasonCode::UnsupportedRule),
            "{target}"
        );
    }
}

#[test]
fn every_challenge_file_is_covered_by_a_test() {
    let covered: BTreeSet<&str> = [
        "c001-rounding-policy/contract-half-even.json",
        "c001-rounding-policy/contract-half-up.json",
        "c001-rounding-policy/source.json",
        "c001-rounding-policy/target.json",
        "c002-lookalike-hyphen/contract.json",
        "c002-lookalike-hyphen/source.json",
        "c002-lookalike-hyphen/target.json",
        "c003-unsupported-relationship/contract.json",
        "c003-unsupported-relationship/source.json",
        "c003-unsupported-relationship/target-consistent.json",
        "c003-unsupported-relationship/target-net-above-gross.json",
    ]
    .into_iter()
    .collect();
    let root = format!("{}/../../examples/challenges", env!("CARGO_MANIFEST_DIR"));
    let mut found = BTreeSet::new();
    for dir in fs::read_dir(&root).unwrap() {
        let dir = dir.unwrap();
        for file in fs::read_dir(dir.path()).unwrap() {
            let file = file.unwrap();
            found.insert(format!(
                "{}/{}",
                dir.file_name().to_string_lossy(),
                file.file_name().to_string_lossy()
            ));
        }
    }
    let found: BTreeSet<&str> = found.iter().map(String::as_str).collect();
    assert_eq!(
        found, covered,
        "a challenge file is not referenced by a test"
    );
}
