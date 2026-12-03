# Canonical verification case catalogue

This document catalogues every implemented and research-only verification case. Status labels match the use-case catalogue. All implemented cases have a supporting fixture file and test.

Evidence basis: `cargo test --locked` on 2026-12-02, 66 tests passed (0 failed). That count is historical; the local run of 2026-12-03 after the decimal, strictness, stage and nesting work passed 123 tests (not a CI result), and the catalogue has not been extended with the newer tests. Test names below were checked against the test sources on the same day. Expected outcomes for the supply-chain and finance fixtures were written from the contract rules before the tests ran; the author of the rules, code and expectations is the same person and no independent review has occurred.

Case IDs use their own prefixes (ID, QTY, MON, STR, SEM, AIR) and do not overlap the use-case IDs in `docs/research/USE_CASE_CATALOG.md`. Mapping of a case to an exact fixture row in table-driven tests (for example `supply_chain.rs`) is by fixture file name.

---

## IDENTITY family

| Case ID | Scenario | Expected outcome | Rule | Fixture | Test | Status |
|---|---|---|---|---|---|---|
| ID-001 | Same string identity in source and target | PASS | `identity` | `pass.json` | `supply_chain.rs` | IMPLEMENTED |
| ID-002 | Same integer identity | PASS | `identity` | `pass.json` (units_per_case = 12) | `supply_chain.rs` | IMPLEMENTED |
| ID-003 | String changed (different value) | FAIL / VALUE_MISMATCH | `identity` | `fail-sku-changed.json` | `supply_chain.rs` | IMPLEMENTED |
| ID-004 | String case changed (case-sensitive comparison) | FAIL / VALUE_MISMATCH | `identity` | `fail-sku-case-changed.json` | `supply_chain.rs` | IMPLEMENTED |
| ID-005 | GTIN leading zero lost (integer vs string type) | FAIL / VALUE_MISMATCH | `identity` | `fail-gtin-leading-zero-lost.json` | `supply_chain.rs` | IMPLEMENTED |
| ID-006 | Identifier digits transposed | FAIL / VALUE_MISMATCH | `identity` | `fail-gtin-digits-transposed.json` | `supply_chain.rs` | IMPLEMENTED |
| ID-007 | String changed to integer (type change) | FAIL / VALUE_MISMATCH | `identity` | `fail-pack-size-as-string.json` | `supply_chain.rs` | IMPLEMENTED |
| ID-008 | Required identifier absent in target | FAIL / TARGET_VALUE_ABSENT | `identity` | inline contract | `report_format.rs::identity_presence_follows_the_documented_table` (the shared presence logic is also tested through the monetary rule in `semantics.rs`) | IMPLEMENTED |
| ID-009 | Null in target where value expected | FAIL / NULL_MISMATCH | `identity` | inline contract | as ID-008 | IMPLEMENTED |
| ID-010 | Optional field absent in both | PASS | `identity` with `optional: true` | inline contract | as ID-008 and `semantics.rs::optional_and_nullable_flags_are_explicit` (monetary rule) | IMPLEMENTED |
| ID-011 | Explicitly permitted identity mapping (source pointer ≠ target pointer) | PASS (if values match) | `identity` | `pass.json` (sku→product_id) | `supply_chain.rs` | IMPLEMENTED |
| ID-012 | Null in source and target, rule not nullable | FAIL / NULL_NOT_ALLOWED | `identity` | inline contract | `report_format.rs::identity_presence_follows_the_documented_table` | IMPLEMENTED |
| ID-013 | Null in source and target, rule nullable | PASS | `identity` with `nullable: true` | inline contract | as ID-012 | IMPLEMENTED |
| ID-014 | Value in target with no counterpart in source | FAIL / TARGET_VALUE_UNEXPECTED | `identity` | inline contract | as ID-012 | IMPLEMENTED |

---

## QUANTITY family

| Case ID | Scenario | Expected outcome | Rule | Fixture | Test | Status |
|---|---|---|---|---|---|---|
| QTY-001 | Correct conversion (kg to g, factor 1000) | PASS | `quantity` | `pass.json` | `supply_chain.rs` | IMPLEMENTED |
| QTY-002 | Equivalent formatting (trailing zeros) | PASS | `quantity` | `pass-equivalent-formatting.json` | `supply_chain.rs` | IMPLEMENTED |
| QTY-003 | Value not converted (kg left in g field) | FAIL / VALUE_MISMATCH | `quantity` | `fail-net-weight-unconverted.json` | `supply_chain.rs` | IMPLEMENTED |
| QTY-004 | 1000x scaling error | FAIL / VALUE_MISMATCH | `quantity` | `fail-gross-weight-1000x.json` | `supply_chain.rs` | IMPLEMENTED |
| QTY-005 | Small drift (rounding off by 0.01) | FAIL / VALUE_MISMATCH | `quantity` | `fail-net-weight-drift.json` | `supply_chain.rs` | IMPLEMENTED |
| QTY-006 | Wrong unit label in data (not matching contract) | FAIL / UNIT_MISMATCH | `quantity` | `fail-net-weight-unit-label.json` | `supply_chain.rs` | IMPLEMENTED |
| QTY-007 | Missing quantity in target | FAIL / TARGET_VALUE_ABSENT | `quantity` | `fail-missing-net-weight.json` | `supply_chain.rs` | IMPLEMENTED |
| QTY-008 | Null quantity in target | FAIL / NULL_MISMATCH | `quantity` | `fail-null-gross-weight.json` | `supply_chain.rs` | IMPLEMENTED |
| QTY-009 | Dimension conversion (mm to cm, factor 0.1) | PASS | `quantity` | `pass.json` | `supply_chain.rs` | IMPLEMENTED |
| QTY-010 | Dimension not converted | FAIL / VALUE_MISMATCH | `quantity` | `fail-width-unconverted.json` | `supply_chain.rs` | IMPLEMENTED |
| QTY-011 | Sign inversion | FAIL / SIGN_CHANGE | `quantity` | inline contract | `report_format.rs::quantity_sign_change_is_reported_as_such` | IMPLEMENTED |
| QTY-012 | Numeric overflow in conversion | ERROR / NUMERIC_OVERFLOW | `quantity` | inline contract | `semantics.rs::quantity_overflow_is_an_error` | IMPLEMENTED |
| QTY-013 | Malformed decimal string in source | ERROR / MALFORMED_VALUE | `quantity` | `error-weight-decimal-comma.json` | `supply_chain.rs` | IMPLEMENTED |
| QTY-015 | Exact product needs more than 28 decimal places (`1.5 x 1e-28`), target equals the silently rounded value | ERROR / NUMERIC_OVERFLOW (never PASS) | `quantity` | inline contract | `semantics.rs::a_product_that_cannot_be_represented_exactly_is_an_error_not_a_rounded_pass` | IMPLEMENTED |
| QTY-016 | Exact products inside the range, including operands with trailing zeros | PASS or FAIL as the exact arithmetic says | `quantity` | inline contract | `semantics.rs::exact_products_inside_the_range_are_unchanged` | IMPLEMENTED |
| QTY-014 | JSON float in source | ERROR | (parse-level) | `error-weight-json-float.json` | `supply_chain.rs` | IMPLEMENTED |

---

## MONETARY family

| Case ID | Scenario | Expected outcome | Rule | Fixture | Test | Status |
|---|---|---|---|---|---|---|
| MON-001 | Minor-unit to decimal (cents to dollars) | PASS | `monetary` | `pass.json` | `finance_examples.rs` | IMPLEMENTED |
| MON-002 | Trailing zero omitted (1.50 → 1.5) | PASS | `monetary` | `pass-trailing-zero-omitted.json` | `finance_examples.rs` | IMPLEMENTED |
| MON-003 | Scaling error (factor off by 10) | FAIL / VALUE_MISMATCH | `monetary` | `fail-scaling.json` | `finance_examples.rs` | IMPLEMENTED |
| MON-004 | Sign inversion | FAIL / SIGN_CHANGE | `monetary` | `fail-sign.json` | `finance_examples.rs` | IMPLEMENTED |
| MON-005 | Currency changed | FAIL / CURRENCY_MISMATCH | `monetary` | `fail-currency.json` | `finance_examples.rs` | IMPLEMENTED |
| MON-006 | Currency missing in target | FAIL / CURRENCY_MISSING | `monetary` | `fail-missing-currency.json` | `finance_examples.rs` | IMPLEMENTED |
| MON-007 | Amount missing in target | FAIL / TARGET_VALUE_ABSENT | `monetary` | `fail-missing-amount.json` | `finance_examples.rs` | IMPLEMENTED |
| MON-008 | Rounding drift (exceeds declared scale) | FAIL / VALUE_MISMATCH | `monetary` | `fail-rounding.json` | `finance_examples.rs` | IMPLEMENTED |
| MON-009 | JSON float in amount field | ERROR | (parse-level) | `error-float-amount.json` | `finance_examples.rs` | IMPLEMENTED |
| MON-010 | Identity preserved alongside monetary | PASS | `identity` + `monetary` | `pass.json` | `finance_examples.rs` | IMPLEMENTED |

---

## STRUCTURAL / ERROR family

| Case ID | Scenario | Expected outcome | Error code | Fixture | Test | Status |
|---|---|---|---|---|---|---|
| STR-001 | Duplicate JSON key in source | ERROR | DUPLICATE_KEY | `error-duplicate-key.json` (supply-chain) | `supply_chain.rs` | IMPLEMENTED |
| STR-002 | Duplicate JSON key in finance target | ERROR | DUPLICATE_KEY | `error-duplicate-key.json` (finance) | `finance_examples.rs` | IMPLEMENTED |
| STR-003 | Truncated JSON (invalid JSON) | ERROR | INVALID_JSON | `error-truncated.json` | `supply_chain.rs` | IMPLEMENTED |
| STR-004 | Nesting depth exceeded | ERROR | NESTING_TOO_DEEP | inline input | `adversarial.rs::deep_nesting_is_rejected_without_crashing` | IMPLEMENTED |
| STR-005 | Input exceeds size limit | ERROR | INPUT_TOO_LARGE | inline input | `adversarial.rs::oversized_inputs_are_rejected` | IMPLEMENTED |
| STR-006 | Invalid UTF-8 | ERROR | INVALID_ENCODING | inline input | `adversarial.rs::invalid_utf8_is_rejected` | IMPLEMENTED |
| STR-007 | Multiple defects in one record (two rule FAILs) | FAIL | n/a | `fail-multiple-defects.json` | `supply_chain.rs` | IMPLEMENTED |
| STR-008 | Mixed FAIL and malformed value (FAIL + ERROR) | FAIL (headline) | n/a | `mixed-fail-and-error.json` | `supply_chain.rs` | IMPLEMENTED |

---

## SEMANTIC / UNSUPPORTED family

| Case ID | Scenario | Expected outcome | Rule | Fixture | Test | Status |
|---|---|---|---|---|---|---|
| SEM-001 | Reserved rule kind (relationship) with otherwise passing rules | INDETERMINATE | `relationship` | `contract-unsupported.json` with `pass.json` | `supply_chain.rs` | IMPLEMENTED |
| SEM-002 | Reserved rule kind (currency_conversion) | INDETERMINATE | `currency_conversion` | finance `contract-unsupported.json` | `finance_examples.rs::unsupported_semantics_are_indeterminate_never_pass` | IMPLEMENTED |
| SEM-003 | Reserved rule does not mask a FAIL | FAIL | `currency_conversion` | finance `contract-unsupported.json` with `fail-identity.json` | `finance_examples.rs::indeterminate_does_not_mask_a_failure` | IMPLEMENTED |
| SEM-004 | Decimal value beyond the limits (scale above 28 or coefficient above 2^96 - 1) | ERROR / MALFORMED_VALUE | `monetary` | inline input | `semantics.rs::more_than_28_digits_is_an_error_not_a_rounded_pass` (asserts ERROR; the reason code comes from `decimal.rs`, not asserted) | IMPLEMENTED |

---

## AI RESEARCH family (not implemented)

The following cases are hypotheses. No fixture or test exists. Expected outcomes are proposals only and may change once the research questions in `docs/research/AI_SEMANTIC_VERIFICATION.md` are answered.

| Case ID | Scenario | Proposed outcome | Status |
|---|---|---|---|
| AIR-001 | Summary omits a critical quantity from the source | FAIL (if contract declares it) | RESEARCH |
| AIR-002 | Summary states a value not in the source | FAIL or INDETERMINATE | RESEARCH |
| AIR-003 | Summary preserves all declared-critical elements | PASS (deterministic only if structured) | RESEARCH |
| AIR-004 | Entity substitution (wrong person named) | FAIL (if identity rule covers it) | RESEARCH |

AI cases must not be presented as implemented. The deterministic core cannot evaluate unstructured natural-language outputs without a structured contract.

---

## DISCLOSURE family (error reports)

| Case ID | Scenario | Expected result | Test | Status |
|---|---|---|---|---|
| DIS-001 | A marker inside the contract (unknown member, unknown rule kind, wrong type, version, duplicate rule id, pointer, factor, format) | Default report has a fixed `message` and no marker; full disclosure shows it in `detail`; the error code is unchanged | `error_disclosure.rs::default_error_reports_contain_no_input_derived_text`, `full_disclosure_explains_the_error_where_the_policy_says_so` | IMPLEMENTED |
| DIS-002 | A marker in source or target (syntax error, truncated string, duplicate key, float, bad escape, deep nesting) | Marker never in a default report | same tests | IMPLEMENTED |
| DIS-003 | Oversized input | Fixed message without sizes; sizes in `detail` only | `error_disclosure.rs::oversized_input_reports_fixed_text_and_the_sizes_only_in_detail` | IMPLEMENTED |
| DIS-004 | Invalid UTF-8 containing a marker | Marker not echoed | `error_disclosure.rs::input_invalid_utf8_is_reported_without_echoing_bytes` | IMPLEMENTED |
| DIS-005 | Arbitrary source and target text | Never in a default report, whatever the outcome | `error_disclosure.rs::properties::source_and_target_text_never_appears_in_a_default_report` | IMPLEMENTED |

Contract content is not hidden in an evaluated report: `contract.id`, `contract.version` and rule ids are shown, because the contract is treated as non-sensitive ([ADR-0004](decisions/ADR-0004-report-redaction-default.md)).

## FORMAT family (externally visible shape)

| Case ID | Scenario | Expected result | Test | Status |
|---|---|---|---|---|
| FMT-001 | Format identifiers and versions: `meaningproof.semantic-contract` 0.1.0, `meaningproof.verification-report` 0.1.0 | Constants equal the documented values | `report_format.rs::format_identifiers_and_versions_are_pinned` | IMPLEMENTED |
| FMT-002 | Spelling of every outcome, reason code and error code | Equal to the registry in `MVP_CONTRACT_AND_REPORT.md`; adding a variant without updating the test does not compile | `report_format.rs::outcome_and_code_spellings_are_stable` | IMPLEMENTED |
| FMT-003 | Field order of the report and of a result, redacted and full | As listed in `MVP_CONTRACT_AND_REPORT.md`; omitted fields absent in redacted mode | `report_format.rs::field_order_is_fixed_in_both_disclosure_modes` | IMPLEMENTED |
| FMT-004 | Shape of a PASS, FAIL, INDETERMINATE, rule-level ERROR and input-level ERROR report | Documented fields and codes | `report_format.rs::each_headline_outcome_has_the_documented_shape` | IMPLEMENTED |

## CHALLENGE family (community verification challenges)

Defined in [VERIFICATION_CHALLENGES.md](../community/VERIFICATION_CHALLENGES.md); fixtures in `examples/challenges/`. Expected results were written from the rules before the tool was run.

| Case ID | Scenario | Expected result | Test | Status |
|---|---|---|---|---|
| CH-001 | `12.25 mm` converted with factor `0.1`, target `1.23 cm`, rounding half-even to two decimals | FAIL / VALUE_MISMATCH (expected `1.22`) | `challenges.rs::c001_the_rounding_policy_is_part_of_the_contract` | IMPLEMENTED |
| CH-001b | Same data, rounding half-up | PASS | same test | IMPLEMENTED |
| CH-002 | Identifier differs by U+2011 instead of U+002D | FAIL / VALUE_MISMATCH | `challenges.rs::c002_a_look_alike_character_is_a_different_identifier` | IMPLEMENTED |
| CH-003 | Reserved `relationship` rule, data consistent and data with net above gross | INDETERMINATE / UNSUPPORTED_RULE in both | `challenges.rs::c003_an_unsupported_rule_is_never_a_pass` | IMPLEMENTED |

## Aggregation

The aggregation policy (`FAIL > ERROR > INDETERMINATE > PASS`) is tested exhaustively in `crates/meaningproof-core/tests/aggregation.rs` across 340 outcome sequences with an independent oracle. See ADR-0003.

---

## Invariant coverage map

Every invariant below maps to at least one test that can be run. Tests are in `crates/meaningproof-core/tests/` unless stated. The expected results in these tests were written by the same author as the engine; none has had independent review.

| Invariant | Tests |
|---|---|
| Equal inputs give equal report bytes | `redaction::both_disclosure_modes_are_deterministic`, `properties::verification_is_deterministic`, `finance_examples::reports_are_byte_for_byte_deterministic` |
| Unsupported or reserved rules are never PASS | `supply_chain::unsupported_semantics_are_indeterminate_and_do_not_mask_failures`, `finance_examples::unsupported_semantics_are_indeterminate_never_pass`, `challenges::c003_an_unsupported_rule_is_never_a_pass` |
| Headline outcome follows FAIL > ERROR > INDETERMINATE > PASS | `aggregation::every_combination_up_to_four_rules_follows_the_policy`, `aggregation::an_unevaluable_rule_never_hides_a_confirmed_failure` |
| Malformed input is an ERROR, never PASS, never a panic | `adversarial::malformed_json_in_each_input`, `adversarial::invalid_utf8_is_rejected`, `properties::arbitrary_bytes_never_panic_and_never_pass_without_a_valid_contract` |
| Duplicate keys are rejected, at any depth and in escaped form | `adversarial::duplicate_keys_including_escaped_forms_are_rejected` |
| Floats and numbers outside the 64-bit range are rejected | `adversarial::non_integer_numbers_are_rejected` |
| Size, nesting and rule-count limits hold | `adversarial::oversized_inputs_are_rejected`, `adversarial::deep_nesting_is_rejected_without_crashing`, `adversarial::contract_with_too_many_rules_is_rejected` (the exact boundary of the size limit is a [prepared task](../community/GOOD_FIRST_ISSUES.md), not yet a test) |
| Decimals are exact; more than 28 digits is an error; products are exact or an error | `semantics::more_than_28_digits_is_an_error_not_a_rounded_pass`, `semantics::decimal_literals_outside_the_grammar_are_errors`, `semantics::a_product_that_cannot_be_represented_exactly_is_an_error_not_a_rounded_pass` |
| Identity is byte-exact, with no normalization | `supply_chain::identity_boundaries`, `challenges::c002_a_look_alike_character_is_a_different_identifier` |
| Monetary amounts, currency and sign are preserved | `semantics::currency_is_compared_exactly_and_must_be_well_formed`, `properties::minor_units_and_matching_decimal_always_pass`, `properties::any_one_minor_unit_drift_never_passes`, `properties::a_different_currency_never_passes` |
| Quantity conversion and unit labels | `semantics::quantity_conversion_uses_the_declared_factor`, `supply_chain::quantity_and_precision_boundaries` |
| Absent, null, optional and nullable semantics | `report_format::identity_presence_follows_the_documented_table`, `semantics::null_is_not_absent_and_not_a_value`, `semantics::optional_and_nullable_flags_are_explicit` |
| Rounding comes only from the contract | `semantics::rounding_policy_half_even_and_half_up_differ_on_midpoints`, `challenges::c001_the_rounding_policy_is_part_of_the_contract` |
| Default reports hold no input-derived text | `redaction` suite, `error_disclosure` suite |
| Code spellings, field order, format versions | `report_format` suite |
| Exit codes follow the outcome | `aggregation::exit_codes_are_unchanged`, `meaningproof-cli/tests/cli.rs::exit_codes_follow_the_outcome` |
| DCO, release-tag and CI-aggregation scripts | `scripts/test-scripts.sh` (52 checks; run by the lint job, not by `cargo test`) |

Not covered, stated plainly:

- Independent oracle: expected results share one author. Property tests use integer arithmetic as an independent numeric oracle for decimals; semantic expectations have no independent oracle.
- Fuzzing: none. A fuzz target needs `cargo-fuzz` and a nightly toolchain, neither installed here. Proptest already feeds arbitrary bytes to `verify` and checks that it never panics and never returns PASS without a valid contract. A fuzz target would add coverage-guided exploration of `json.rs` and `decimal.rs`. Adoption trigger: a scheduled CI job that can run it reliably, or a change to the parser. Until then this is deferred, not done.
- Coverage percentage: not measured (no tool installed); none is claimed.
- Platforms: Linux and macOS in CI, and the minimum supported Rust version on Linux. Windows is untested.

## Conformance status

No conformance suite exists. The cases above are internal tests only. An independent implementation has not been developed or tested against these cases. Claiming conformance without a second independent implementation passing shared test vectors is prohibited.
