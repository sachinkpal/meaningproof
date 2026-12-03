# Specification to implementation traceability matrix

Status: draft, 2026-12-03, updated after the implementation of decisions D-3, D-4, D-14, D-17, D-21 and D-22 and the Phase 5 test additions. Maps every requirement of the [specification draft](PROTOCOL_SPECIFICATION.md) to the place in the Rust reference implementation that implements it and to the existing tests that exercise it. It is generated from the requirement table by a one-off script (not kept in the repository) and then checked by hand; the basis column is copied from the specification.

**Reading it.** The reference implementation is evidence of existing behavior and does not define the protocol. A requirement marked X or P in the specification is not necessarily implemented. "Existing tests" were matched by name and, for the suites listed in the gap register, by reading the assertions; a test named here was not necessarily re-read line by line. The expectations in the existing tests were written by the same author as the implementation and have had no independent review. No requirement has a conformance vector yet, and no mandatory vector may be published until its requirement is settled and independently reviewable (RFC 0002).

**Status vocabulary.** *Implemented and verified*: implemented, and a test in the repository asserts the behavior. *Implemented but partially verified*: implemented; some of it is asserted, the rest only by probe, by construction or not at all (the last column says what). *Documentation only*: a rule on documentation, consumers or future versions that no code can show. *Implementation only*: behavior with no requirement (none remains: every observed behavior is either a requirement or listed as an implementation detail in the classification). *Proposed*: written in the draft, not implemented. *Unresolved*: needs a decision. *Not applicable*: deliberately left unspecified. The status is **not code coverage**; no coverage was measured. All expectations in the tests were written by the author of the implementation and have had no independent review.

**Coverage terms (last column).** *Covered*: a test in the repository asserts the behavior. *Partly*: some of it is asserted; the note says what is not. *Probe only*: the behavior was observed with the probes recorded in the [gap register](GAP_RESOLUTION_REGISTER.md) and no test asserts it. *By construction*: guaranteed by the design (no code exists that could violate it), not tested. *Not covered*: no test, or the reference differs from the requirement.

Source paths are relative to `crates/meaningproof-core/src/`; tests to `crates/meaningproof-core/tests/` unless marked.

| Requirement | Basis | Implementation location | Existing tests | Status | Evidence and remaining gap |
|---|---|---|---|---|---|
| MPR-PRC-001 | E | `verify.rs::verify` | all suites | Implemented and verified | Covered |
| MPR-PRC-002 | O (order of inputs); A (S2 before structural validation: decision D-4, implemented in the working tree on 2026-12-03) | `verify.rs::verify_inner, contract.rs::check_envelope` | `stages.rs` (all stage transitions); `adversarial.rs::invalid_contracts_are_errors` | Implemented and verified | Covered (D-4, implemented) |
| MPR-PRC-003 | E | `verify.rs::verify_inner` | `supply_chain.rs::input_level_errors_stop_verification`; `aggregation.rs::empty_contract_and_input_level_errors_are_error_with_no_results` | Implemented and verified | Covered |
| MPR-PRC-004 | O (proposed class adopt) | `verify.rs::verify_inner` | `challenges.rs` (results[1] is the second rule); `supply_chain.rs` scenario table | Implemented but partially verified | Partly: order of results is used by tests but not asserted as a rule |
| MPR-PRC-005 | E | `core crate has no I/O or clock code` | none | Implemented but partially verified | By construction; not tested |
| MPR-JSN-001 | E (default, per-input limit); O (order, inclusive boundary) | `json.rs::parse_strict` | `adversarial.rs::oversized_inputs_are_rejected`; `cli.rs (CLI crate)::size_limit_flag_is_enforced` | Implemented but partially verified | Partly: the exact boundary and the order before the encoding check are not tested (good first issue 3). Probes: G-07 |
| MPR-JSN-002 | O (proposed class adopt) | `json.rs::parse_strict` | `adversarial.rs::invalid_utf8_is_rejected`; `error_disclosure.rs::input_invalid_utf8_is_reported_without_echoing_bytes` | Implemented but partially verified | Partly: overlong and UTF-16 inputs only by probe |
| MPR-JSN-003 | O (proposed class adopt) | `json.rs::parse_strict` | `adversarial.rs::malformed_json_in_each_input` (a BOM input expects `INVALID_JSON`) | Implemented and verified | Covered |
| MPR-JSN-004 | E (trailing content); O (proposed class adopt) | `json.rs::parse_strict` | `adversarial.rs::malformed_json_in_each_input`, `trailing_content_is_rejected` | Implemented and verified | Covered for empty input, truncation, trailing comma, trailing content. Comments, `NaN`, `01`, single quotes by probe only |
| MPR-JSN-005 | O (proposed class adopt) | `evaluate/presence.rs::slot` | `adversarial.rs::pointers_cannot_escape_the_document` (object root only) | Implemented but partially verified | Probe only for scalar roots |
| MPR-JSN-006 | E | `json.rs::StrictVisitor::visit_map` | `adversarial.rs::duplicate_keys_including_escaped_forms_are_rejected`; `supply_chain.rs` (error-duplicate-key) | Implemented and verified | Covered (source); contract duplicate by probe |
| MPR-JSN-007 | O (proposed class adopt) | `json.rs::parse_strict (library behavior)` | `adversarial.rs::lone_surrogate_escape_is_rejected` | Implemented and verified | Covered for a high surrogate; a lone low surrogate and a surrogate pair by probe only |
| MPR-JSN-008 | E (fractions, exponents, `-0`, out of range); O (the range is the union of signed and unsigned 64-bit) [range open: D-15] | `json.rs::StrictVisitor::visit_f64, visit_i64, visit_u64` | `adversarial.rs::non_integer_numbers_are_rejected` (includes `-0` and `0.0`); `supply_chain.rs` (error-weight-json-float) | Implemented but partially verified | Partly: the range boundaries only by probe. Range is unresolved (D-15c) |
| MPR-JSN-009 | P | `json.rs (integers kept as `i64`/`u64`)` | none | Documentation only | Not tested for exact preservation of values above 2^53; Rust is exact by construction |
| MPR-JSN-010 | A (D-14, approved 2026-12-03: maximum accepted depth 127 with this counting; the MVP document, which said "128", was corrected; tested in `nesting.rs`) | `json.rs::classify (library recursion limit)` | `nesting.rs` (arrays, objects, mixed, scalars, empty containers, all paths, contract levels); `adversarial.rs::deep_nesting_is_rejected_without_crashing` | Implemented and verified | Covered (D-14) |
| MPR-JSN-011 | E | `evaluate/identity.rs (`==` on decoded values)` | `supply_chain.rs::identity_boundaries`, `different_identifiers_never_pass`; `challenges.rs::c002_a_look_alike_character_is_a_different_identifier` | Implemented and verified | Covered (case, trailing space, no normalization in `identity_boundaries`); equality of escaped and literal forms by probe |
| MPR-JSN-012 | X (the reference accepts noncharacters; aligns with RFC 7493 section 2.1) [D-15] | `json.rs (no check)` | none | Proposed | Not covered: the reference accepts noncharacters (X, D-15) |
| MPR-JSN-013 | P [D-15] | `json.rs::StrictVisitor (callbacks deliver integer or float, not text)` | `adversarial.rs::non_integer_numbers_are_rejected` | Implemented but partially verified | Partly: satisfied by construction in the reference; a requirement on other implementations |
| MPR-CON-002 | O (proposed class adopt for format); A (the envelope is checked before the version and before structural validation: D-4, implemented) | `contract.rs::check_envelope, Contract::validate` | `stages.rs::s2_envelope_errors_are_invalid_contract`, `a_wrong_format_wins_over_an_unsupported_version`; `adversarial.rs::invalid_contracts_are_errors` | Implemented and verified | Covered (D-4, implemented) |
| MPR-CON-003 | E | `contract.rs::check_envelope` | `stages.rs::s2_unsupported_versions`; `adversarial.rs::invalid_contracts_are_errors`; `error_disclosure.rs` | Implemented and verified | Covered |
| MPR-CON-004 | A (D-4, implemented: before, the reference checked structure first and reported `INVALID_CONTRACT`) | `verify.rs::verify_inner, contract.rs::check_envelope` | `stages.rs::an_unsupported_version_with_unknown_members_is_unsupported_version`, `a_supported_version_with_unknown_members_is_invalid_contract` | Implemented and verified | Covered (D-4, implemented) |
| MPR-CON-001 | E (unknown members rejected); O (names and types) | `contract.rs::Contract (serde)` | `adversarial.rs::invalid_contracts_are_errors` (extra member) | Implemented but partially verified | Partly: missing members and wrong types by probe |
| MPR-CON-005 | O (proposed class adopt non-empty); content constraints unresolved [D-13, G-20] | `contract.rs::Contract::validate` | none | Implemented but partially verified | Probe only (empty id rejected, other content accepted) |
| MPR-CON-006 | E | `contract.rs::Contract::validate` | `adversarial.rs::contract_with_too_many_rules_is_rejected` (1001); `aggregation.rs::empty_contract_and_input_level_errors_are_error_with_no_results` | Implemented but partially verified | Partly: exactly 1000 by probe |
| MPR-CON-007 | E (unique ids); O (proposed class adopt non-empty, case-sensitive); content constraints unresolved [D-13, G-20] | `contract.rs::Contract::validate` | `adversarial.rs::invalid_contracts_are_errors` (duplicate id, unknown kind) | Implemented but partially verified | Partly: empty rule id and case-sensitivity by probe |
| MPR-CON-008 | E | `contract.rs::Rule (serde tag)` | `adversarial.rs::invalid_contracts_are_errors` (`nope`) | Implemented and verified | Covered |
| MPR-CON-009 | E | `contract.rs::pointer` | `adversarial.rs::invalid_contracts_are_errors` (`a`, `/a~2`) | Implemented but partially verified | Partly: `~`, `/a~`, `a/b` by probe |
| MPR-CON-010 | E (defaults); O (proposed class adopt strict types) | `contract.rs (serde defaults)` | `semantics.rs::optional_and_nullable_flags_are_explicit` | Implemented but partially verified | Partly: non-Boolean values by probe |
| MPR-CON-011 | E | `contract.rs::Contract::validate` | `adversarial.rs::invalid_contracts_are_errors` | Implemented and verified | Covered |
| MPR-CON-012 | E (limit 18); O (shape); A (D-17, implemented: an extra member with `decimal` was accepted and ignored, gap G-25) | `contract.rs::Representation (`Decimal {}`), validate_rule` | `strict_contract.rs::decimal_representation_rejects_unknown_members`; `rounding_and_exponent.rs::exponent_zero_and_eighteen_work_and_are_exact`, `exponent_nineteen_is_an_invalid_contract`; `adversarial.rs` | Implemented and verified | Covered (D-17, implemented) |
| MPR-CON-013 | E (limit 28, default); O (shape); A (D-17, implemented: an extra member with `none` was accepted and ignored, gap G-25) | `contract.rs::Rounding (`None {}`), rounding()` | `strict_contract.rs::rounding_none_rejects_unknown_members`, `strict_shapes_are_still_accepted`; `rounding_and_exponent.rs::the_rounding_scale_is_valid_from_0_to_28_and_invalid_above`; `adversarial.rs` | Implemented and verified | Covered (D-17, implemented) |
| MPR-CON-014 | O (proposed class adopt) | `contract.rs::validate_rule (factor)` | `semantics.rs::quantity_conversion_uses_the_declared_factor` | Implemented but partially verified | Partly: zero, negative and number-typed factors by probe |
| MPR-CON-015 | O (proposed class adopt; may be relaxed by a later version) | `contract.rs::validate_rule (expected_unit)` | none | Implemented but partially verified | Probe only |
| MPR-CON-016 | A (D-21, implemented: the reference read only `id` and silently ignored other members; no example, fixture or test had other members) | `contract.rs::ReservedRule (deny_unknown_fields)` | `strict_contract.rs::reserved_rules_reject_unknown_members_of_every_kind_of_value`, `reserved_rules_with_only_kind_and_id_are_still_indeterminate`, `reserved_rules_still_need_a_unique_non_empty_id` | Implemented and verified | Covered (D-21, implemented) |
| MPR-CON-017 | E (root, rules, side objects, `minor_units`, `half_even`, `half_up`); A (`decimal`, `none`, reserved rules: D-17 and D-21, implemented) | `contract.rs (deny_unknown_fields on every object)` | `strict_contract.rs` (all 14 object levels); `adversarial.rs` | Implemented and verified | Covered (D-17, D-21, implemented) |
| MPR-CON-018 | P [D-17] | `n/a (a rule about future versions)` | none | Documentation only | Not testable in the reference |
| MPR-DEC-001 | E | `decimal.rs::is_valid_literal, parse_value` | `semantics.rs::decimal_literals_outside_the_grammar_are_errors` | Implemented and verified | Covered |
| MPR-DEC-002 | A (D-3, approved 2026-12-03: model M2, which matches the reference; no code change). The MVP document and ADR-0002 said "28 significant digits" and were corrected | `decimal.rs::parse_literal (library range)` | `decimal_boundaries.rs::literal_capacity_is_a_coefficient_bound_and_a_scale_bound`; `semantics.rs::more_than_28_digits_is_an_error_not_a_rounded_pass` | Implemented and verified | Covered at the boundaries (D-3; no code change) |
| MPR-DEC-003 | E (negative zero); O (proposed class adopt for trailing zeros) | `decimal.rs; evaluate/*.rs (`==` on `Decimal`)` | `supply_chain.rs` (pass-equivalent-formatting); `finance_examples.rs` (pass-trailing-zero-omitted) | Implemented and verified | Covered |
| MPR-DEC-004 | E (no silent rounding, `NUMERIC_OVERFLOW`); A (D-22, implemented: the representability test is value-based; the reference refused some representable products) | `decimal.rs::exact_mul (256-bit)` | `decimal_boundaries.rs` (both counterexamples, coefficient and scale boundaries, normalization, no rounding, property test against independent arithmetic); `semantics.rs` (existing three) | Implemented and verified | Covered (D-22, implemented) |
| MPR-DEC-005 | E (modes; challenge C-001); O (proposed class adopt: away from zero for negatives, applied to the expected value only); the name `half_up` is misleading [D-18] | `decimal.rs::apply_rounding` | `rounding_and_exponent.rs` (12 tie cases, positive and negative, both modes; non-ties; the target is never rounded); `semantics.rs::rounding_policy_half_even_and_half_up_differ_on_midpoints`; `challenges.rs` C-001 | Implemented and verified | Covered. The name `half_up` is undecided (D-18) |
| MPR-DEC-006 | E (integer required); O (proposed class adopt: `1250.0` accepted) | `decimal.rs::minor_to_major` | `semantics.rs::minor_units_must_be_integers`; `rounding_and_exponent.rs` (exponents 0, 1, 2, 18 with the largest coefficient); `finance_examples.rs` | Implemented and verified | Covered; `1250.0` accepted by probe |
| MPR-DEC-007 | E | `evaluate/monetary.rs, quantity.rs` | `semantics.rs::no_tolerance_one_minor_unit_off_fails`; `properties.rs::any_one_minor_unit_drift_never_passes` | Implemented and verified | Covered |
| MPR-DEC-008 | E | `json.rs::StrictVisitor::visit_f64; decimal.rs::is_valid_literal` | `adversarial.rs::non_integer_numbers_are_rejected` (`1e3`); `semantics.rs::decimal_literals_outside_the_grammar_are_errors` (`1e2`) | Implemented and verified | Covered |
| MPR-PRS-001 | O (proposed class adopt: RFC 6901 behavior confirmed by probes, G-12) | `evaluate/presence.rs::slot` | `adversarial.rs::pointers_cannot_escape_the_document` | Implemented but partially verified | Probe only for arrays, escapes and indices (G-12) |
| MPR-PRS-002 | E (outcomes); O (proposed class adopt the codes, which the reason-code registry describes with null counted as a present state) | `evaluate/presence.rs::gate` | `report_format.rs::identity_presence_follows_the_documented_table`; `semantics.rs::null_is_not_absent_and_not_a_value` | Implemented but partially verified | Partly: the codes of the null/absent mixed rows are probed; the test name says it follows the table |
| MPR-PRS-003 | O (proposed class adopt) | `evaluate/presence.rs::gate` | `semantics.rs::optional_and_nullable_flags_are_explicit` | Implemented but partially verified | Partly: monetary only |
| MPR-IDN-001 | E | `evaluate/identity.rs` | `supply_chain.rs` | Implemented and verified | Covered |
| MPR-IDN-002 | O (proposed class adopt) | `evaluate/identity.rs::is_identifier` | `supply_chain.rs::identity_boundaries` (boolean, array, object give ERROR) | Implemented and verified | Covered |
| MPR-IDN-003 | E | `evaluate/identity.rs` | `supply_chain.rs::different_identifiers_never_pass`, `identity_boundaries` | Implemented and verified | Covered |
| MPR-IDN-004 | E | `evaluate/identity.rs` | `supply_chain.rs` | Implemented and verified | Covered |
| MPR-QTY-001 | E | `evaluate/quantity.rs` | `supply_chain.rs`; `semantics.rs` | Implemented and verified | Covered |
| MPR-QTY-002 | E (mismatch and missing); O (proposed class adopt: non-string) | `evaluate/quantity.rs` | `supply_chain.rs` (unit label case); `semantics.rs` | Implemented but partially verified | Partly: non-string unit by probe |
| MPR-QTY-003 | E | `evaluate/quantity.rs` | `supply_chain.rs::exact_kg_to_g_conversion_passes_and_any_deviation_does_not`; `semantics.rs::quantity_conversion_uses_the_declared_factor` | Implemented and verified | Covered |
| MPR-QTY-004 | E | `evaluate/quantity.rs` | `report_format.rs::quantity_sign_change_is_reported_as_such`; `supply_chain.rs` | Implemented and verified | Covered |
| MPR-QTY-005 | E | `evaluate/quantity.rs` | none (negative requirement) | Implemented but partially verified | By construction |
| MPR-QTY-006 | P | `evaluate/quantity.rs (order of checks)` | none | Not applicable (deliberately unspecified) | Unspecified by design; probes recorded in G-04 |
| MPR-MON-001 | E | `evaluate/monetary.rs::major` | `finance_examples.rs`; `semantics.rs::minor_units_must_be_integers` | Implemented and verified | Covered |
| MPR-MON-002 | E | `evaluate/monetary.rs::currency` | `semantics.rs::currency_is_compared_exactly_and_must_be_well_formed`; `finance_examples.rs` (missing currency) | Implemented and verified | Covered |
| MPR-MON-003 | E | `evaluate/monetary.rs` | `finance_examples.rs` (fail-currency); `properties.rs::a_different_currency_never_passes` | Implemented and verified | Covered |
| MPR-MON-004 | E | `evaluate/monetary.rs` | `finance_examples.rs`; `report_format.rs` | Implemented and verified | Covered |
| MPR-MON-005 | E | `evaluate/monetary.rs` | none (negative requirement) | Implemented but partially verified | By construction |
| MPR-MON-006 | P | `evaluate/monetary.rs (order of checks)` | none | Not applicable (deliberately unspecified) | Unspecified by design; probes recorded in G-04 |
| MPR-OUT-001 | E | `outcome.rs::Outcome` | `report_format.rs::each_headline_outcome_has_the_documented_shape` | Implemented and verified | Covered |
| MPR-OUT-002 | E | `outcome.rs::aggregate` | `aggregation.rs::every_combination_up_to_four_rules_follows_the_policy`, `an_unevaluable_rule_never_hides_a_confirmed_failure` | Implemented and verified | Covered |
| MPR-OUT-003 | E | `verify.rs; report.rs::Report::failed` | `aggregation.rs::empty_contract_and_input_level_errors_are_error_with_no_results` | Implemented and verified | Covered |
| MPR-OUT-004 | E (counts); O (proposed class adopt: zeros for an input error) | `report.rs::Summary::of` | `report_format.rs::each_headline_outcome_has_the_documented_shape` | Implemented and verified | Covered |
| MPR-OUT-005 | E | `outcome.rs::aggregate` | `aggregation.rs`; `properties.rs::arbitrary_bytes_never_panic_and_never_pass_without_a_valid_contract` | Implemented and verified | Covered |
| MPR-ERR-001 | O (proposed class adopt; confirmed by probes) | `verify.rs::verify_inner` | `stages.rs::s3_precedes_the_source_and_the_target`, `s1_and_s2_precede_the_source_and_the_target`, `s4_precedes_s5`, `s6_only_runs_when_all_inputs_are_accepted` | Implemented and verified | Covered |
| MPR-ERR-002 | O (proposed class adopt) | `json.rs::parse_strict` | `stages.rs::size_is_checked_before_encoding` | Implemented and verified | Covered |
| MPR-ERR-003 | P [D-4] | `json.rs::classify` | `stages.rs::several_parse_level_defects_in_one_input_report_one_applicable_code` (accepts either code) | Not applicable (deliberately unspecified) | Unspecified by design; the test asserts no order |
| MPR-ERR-004 | A (D-4, implemented) | `verify.rs::verify_inner, contract.rs::check_envelope` | `stages.rs::an_unsupported_version_with_unknown_members_is_unsupported_version` | Implemented and verified | Covered (D-4, implemented) |
| MPR-ERR-005 | E | `report.rs::Report::failed` | `aggregation.rs::empty_contract_and_input_level_errors_are_error_with_no_results`; `error_disclosure.rs` | Implemented and verified | Covered |
| MPR-ERR-007 | P | `contract.rs::Contract::validate` | none | Not applicable (deliberately unspecified) | Unspecified by design |
| MPR-ERR-006 | P [D-4] | `evaluate/quantity.rs, monetary.rs` | none | Not applicable (deliberately unspecified) | Unspecified by design (G-04) |
| MPR-UNS-001 | E | `evaluate/mod.rs::evaluate_rule` | `challenges.rs::c003_an_unsupported_rule_is_never_a_pass`; `finance_examples.rs::unsupported_semantics_are_indeterminate_never_pass` | Implemented and verified | Covered; "without reading the documents" by probe |
| MPR-UNS-002 | E | `outcome.rs::aggregate` | `finance_examples.rs::indeterminate_does_not_mask_a_failure`; `supply_chain.rs::unsupported_semantics_are_indeterminate_and_do_not_mask_failures` | Implemented and verified | Covered |
| MPR-UNS-003 | P | `n/a (future rule)` | none | Documentation only | Not testable now |
| MPR-UNS-004 | E | `contract.rs (deny_unknown_fields, rule enum)` | `adversarial.rs::invalid_contracts_are_errors` | Implemented but partially verified | Partly: gap G-25 (two objects accept extra members) and reserved rule bodies (G-11) |
| MPR-RPT-001 | E | `report.rs::Report` | `report_format.rs::field_order_is_fixed_in_both_disclosure_modes`; `stages.rs::the_report_names_the_contract_only_once_it_was_accepted` | Implemented but partially verified | Partly: full member-by-member shape is not asserted |
| MPR-RPT-002 | O (proposed class adopt) | `verify.rs::verify_inner` | none | Implemented but partially verified | Probe only (results order) |
| MPR-RPT-003 | E | `report.rs::with_disclosure` | `redaction.rs`; `error_disclosure.rs` | Implemented and verified | Covered |
| MPR-RPT-004 | P (from RFC 0001, Draft) | `n/a (consumer rule)` | none | Documentation only | Not testable in the reference |
| MPR-RPT-005 | E | n/a | none | Documentation only | Not a testable behavior |
| MPR-RPT-006 | E | `report.rs::Disclosure default` | `redaction.rs::default_reports_contain_no_input_values_for_any_fixture`; `cli.rs (CLI crate)::values_are_redacted_by_default_and_disclosed_on_request` | Implemented and verified | Covered |
| MPR-DET-001 | E | `whole core` | `properties.rs::verification_is_deterministic`; `finance_examples.rs::reports_are_byte_for_byte_deterministic`; `redaction.rs::both_disclosure_modes_are_deterministic` | Implemented and verified | Covered for one implementation |
| MPR-DET-002 | E (the reference does) | `report.rs::to_json` | `finance_examples.rs::reports_are_byte_for_byte_deterministic` | Implemented and verified | Covered for one implementation |
| MPR-DET-003 | P | n/a | none | Documentation only | A rule for the conformance runner |
| MPR-CMP-001 | E | `VERSIONING.md` | none | Documentation only | Not testable |
| MPR-CMP-002 | E | `verify.rs` | `adversarial.rs::invalid_contracts_are_errors` | Implemented but partially verified | Partly |
| MPR-CMP-003 | P | `n/a (future)` | none | Documentation only | Not testable now |
| MPR-CMP-004 | E (registry rule in the MVP document); P | `report.rs, error.rs enums` | `report_format.rs::outcome_and_code_spellings_are_stable` | Implemented and verified | Covered for spellings; removal is guarded by the pinned spellings |
| MPR-CMP-005 | P | n/a | none | Documentation only | Depends on RFC 0001 |

## Summary of status

| Status | Requirements |
|---|---|
| Implemented and verified | 53 |
| Implemented but partially verified | 25 |
| Documentation only | 9 |
| Not applicable (deliberately unspecified) | 5 |
| Proposed | 1 |
| Total | 93 |

## Summary of coverage notes

| Coverage | Requirements |
|---|---|
| Covered | 53 |
| Partly | 17 |
| Not testable in the reference | 9 |
| Probe only | 5 |
| Unspecified by design | 5 |
| By construction | 3 |
| Not covered | 1 |
| Total | 93 |

Each requirement is counted once under the first words of its coverage note; a requirement noted "Covered" may still have caveats in its note. The counts are not a code coverage figure; none was measured.

## Requirements with no existing test or with a reference difference

These need new, independently derived vectors, a decision, or both, before they can be tested:

- Reference differs from the proposal: noncharacters MPR-JSN-012 and the integer range of MPR-JSN-008 (D-15, open). All other differences recorded in earlier drafts (G-02 to G-05, G-11, G-25) were resolved by the decisions implemented on 2026-12-03 (D-3, D-4, D-14, D-17, D-21, D-22) and are covered by the new tests.
- Probe only: MPR-JSN-005, MPR-CON-005, MPR-CON-015, MPR-PRS-001, MPR-RPT-002. These describe observed behavior that no test pins.
- Unspecified by design (no vector may rely on the order): MPR-QTY-006, MPR-MON-006, MPR-ERR-003, MPR-ERR-006, MPR-ERR-007.

Existing tests that are not usable as conformance vectors without change, because they contain more than one defect in a contract or input: the first and third cases of `adversarial.rs::invalid_contracts_are_errors` (a wrong format together with empty rules; a wrong version together with empty rules). The test is valid for the reference; as a vector it would need single-defect inputs (RFC 0002, G-04 and G-05).
