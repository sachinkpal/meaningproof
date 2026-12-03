//! Nesting depth (decision D-14, requirement MPR-JSN-010).
//!
//! Depth of a value: 0 for a string, number, `true`, `false` or `null`; for an
//! array or object, 1 plus the largest depth among its elements or member values,
//! and 1 if it is empty. An input of depth 128 or more is rejected with
//! `NESTING_TOO_DEEP`; the deepest accepted input has depth 127. The limit applies
//! to the contract, the source and the target. Expected results follow from that
//! definition, not from the engine.
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]
mod common;
use meaningproof_core::{verify, ErrorCode, Limits, Outcome, Report};

const CONTRACT: &str = r#"{"format":"meaningproof.semantic-contract","version":"0.1.0","id":"c","rules":[{"kind":"identity","id":"i","source":"/v","target":"/v"}]}"#;

fn arrays(depth: usize) -> String {
    format!("{}{}", "[".repeat(depth), "]".repeat(depth))
}
fn objects(depth: usize) -> String {
    format!("{}1{}", r#"{"a":"#.repeat(depth), "}".repeat(depth))
}

fn with_source(source: &str) -> Report {
    verify(
        CONTRACT.as_bytes(),
        source.as_bytes(),
        br#"{"v":"x"}"#,
        Limits::default(),
    )
}
fn with_target(target: &str) -> Report {
    verify(
        CONTRACT.as_bytes(),
        br#"{"v":"x"}"#,
        target.as_bytes(),
        Limits::default(),
    )
}

fn too_deep(r: &Report) -> bool {
    r.error
        .as_ref()
        .is_some_and(|e| e.code == ErrorCode::NestingTooDeep)
}

fn accepted(r: &Report) -> bool {
    r.error.is_none() && r.outcome != Outcome::Error
}

#[test]
fn the_boundary_is_127_accepted_and_128_rejected_for_arrays_objects_and_mixed() {
    let mixed = |depth: usize| {
        // alternating array and object containers, innermost value a scalar
        let mut open = String::new();
        let mut close = Vec::new();
        for i in 0..depth {
            if i % 2 == 0 {
                open.push('[');
                close.push(']');
            } else {
                open.push_str(r#"{"a":"#);
                close.push('}');
            }
        }
        format!("{open}1{}", close.iter().rev().collect::<String>())
    };
    for (label, build) in [
        ("arrays", arrays as fn(usize) -> String),
        ("objects", objects),
        ("mixed", mixed as fn(usize) -> String),
    ] {
        for depth in [1, 2, 100, 126, 127] {
            assert!(
                accepted(&with_source(&build(depth))),
                "{label} depth {depth}"
            );
            assert!(
                accepted(&with_target(&build(depth))),
                "{label} depth {depth}"
            );
        }
        for depth in [128, 129, 1000] {
            assert!(
                too_deep(&with_source(&build(depth))),
                "{label} depth {depth}"
            );
            assert!(
                too_deep(&with_target(&build(depth))),
                "{label} depth {depth}"
            );
        }
    }
}

#[test]
fn scalars_have_depth_zero() {
    for scalar in ["5", r#""x""#, "null", "true", "false", "-1"] {
        assert!(accepted(&with_source(scalar)), "{scalar}");
    }
    // A scalar adds nothing: 127 containers with a scalar innermost is depth 127,
    // and 128 containers around a scalar is depth 128.
    assert!(accepted(&with_source(&format!(
        "{}1{}",
        "[".repeat(127),
        "]".repeat(127)
    ))));
    assert!(too_deep(&with_source(&format!(
        "{}1{}",
        "[".repeat(128),
        "]".repeat(128)
    ))));
}

#[test]
fn empty_containers_have_depth_one() {
    assert!(accepted(&with_source("[]")));
    assert!(accepted(&with_source("{}")));
    // 126 arrays around an empty array: 127 containers.
    assert!(accepted(&with_source(&format!(
        "{}[]{}",
        "[".repeat(126),
        "]".repeat(126)
    ))));
    // 127 arrays around an empty object: 128 containers.
    assert!(too_deep(&with_source(&format!(
        "{}{{}}{}",
        "[".repeat(127),
        "]".repeat(127)
    ))));
}

#[test]
fn depth_is_the_maximum_over_all_paths() {
    // A root object holding a chain of 126 arrays has depth 127.
    assert!(accepted(&with_source(&format!(
        r#"{{"a":{}}}"#,
        arrays(126)
    ))));
    // A root object holding a chain of 127 arrays has depth 128.
    assert!(too_deep(&with_source(&format!(
        r#"{{"a":{}}}"#,
        arrays(127)
    ))));
    // A root array of many arrays, each 126 deep, has depth 127.
    let wide = format!("[{}]", vec![arrays(126); 20].join(","));
    assert!(accepted(&with_source(&wide)));
    // One branch of depth 127 among shallow ones makes the whole input depth 128.
    let one_deep = format!("[1,[2],{},{{}}]", arrays(127));
    assert!(too_deep(&with_source(&one_deep)));
}

#[test]
fn brackets_inside_strings_do_not_count() {
    let text = format!(r#"{{"v":"{}"}}"#, "[".repeat(1000));
    assert!(accepted(&with_source(&text)));
}

#[test]
fn the_contract_is_subject_to_the_same_limit_and_its_own_levels_count() {
    // Root object (1), `rules` array (2), a rule object (3). An extra member that
    // nests `n` arrays has depth 1 + n. The contract is invalid either way (unknown
    // member), so what matters is which error is reported: depth 127 reaches the
    // contract validation, depth 128 is stopped by the parser.
    let contract = |n: usize| {
        format!(
            r#"{{"format":"meaningproof.semantic-contract","version":"0.1.0","id":"c","rules":[],"z":{}}}"#,
            arrays(n)
        )
    };
    let code = |n: usize| {
        let r = verify(contract(n).as_bytes(), b"{}", b"{}", Limits::default());
        r.error.map(|e| e.code)
    };
    assert_eq!(code(126), Some(ErrorCode::InvalidContract)); // depth 127
    assert_eq!(code(127), Some(ErrorCode::NestingTooDeep)); // depth 128
                                                            // The rule object is at depth 3, so a member of a rule with a chain of 124
                                                            // arrays reaches depth 127 and one of 125 arrays reaches depth 128.
    let in_rule = |n: usize| {
        format!(
            r#"{{"format":"meaningproof.semantic-contract","version":"0.1.0","id":"c","rules":[{{"kind":"relationship","id":"r","z":{}}}]}}"#,
            arrays(n)
        )
    };
    let code_in_rule = |n: usize| {
        let r = verify(in_rule(n).as_bytes(), b"{}", b"{}", Limits::default());
        r.error.map(|e| e.code)
    };
    assert_eq!(code_in_rule(124), Some(ErrorCode::InvalidContract)); // depth 127
    assert_eq!(code_in_rule(125), Some(ErrorCode::NestingTooDeep)); // depth 128
}
