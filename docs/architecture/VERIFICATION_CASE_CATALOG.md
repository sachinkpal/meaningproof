# Canonical verification case catalogue

This document catalogues every implemented and research-only verification case. Status labels match the use-case catalogue. All implemented cases have a supporting fixture file and test.

Evidence basis: `cargo test --locked` on 2026-12-02, 62 tests passed (0 failed). Test names below were checked against the test sources on the same day. Expected outcomes for the supply-chain and finance fixtures were written from the contract rules before the tests ran; the author of the rules, code and expectations is the same person and no independent review has occurred.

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
| SEM-004 | Decimal value above 28 significant digits | ERROR / MALFORMED_VALUE | `monetary` | inline input | `semantics.rs::more_than_28_digits_is_an_error_not_a_rounded_pass` (asserts ERROR; the reason code comes from `decimal.rs`, not asserted) | IMPLEMENTED |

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

## FORMAT family (externally visible shape)

| Case ID | Scenario | Expected result | Test | Status |
|---|---|---|---|---|
| FMT-001 | Format identifiers and versions: `meaningproof.semantic-contract` 0.1.0, `meaningproof.verification-report` 0.1.0 | Constants equal the documented values | `report_format.rs::format_identifiers_and_versions_are_pinned` | IMPLEMENTED |
| FMT-002 | Spelling of every outcome, reason code and error code | Equal to the registry in `MVP_CONTRACT_AND_REPORT.md`; adding a variant without updating the test does not compile | `report_format.rs::outcome_and_code_spellings_are_stable` | IMPLEMENTED |
| FMT-003 | Field order of the report and of a result, redacted and full | As listed in `MVP_CONTRACT_AND_REPORT.md`; omitted fields absent in redacted mode | `report_format.rs::field_order_is_fixed_in_both_disclosure_modes` | IMPLEMENTED |
| FMT-004 | Shape of a PASS, FAIL, INDETERMINATE, rule-level ERROR and input-level ERROR report | Documented fields and codes | `report_format.rs::each_headline_outcome_has_the_documented_shape` | IMPLEMENTED |

## Aggregation

The aggregation policy (`FAIL > ERROR > INDETERMINATE > PASS`) is tested exhaustively in `crates/meaningproof-core/tests/aggregation.rs` across 340 outcome sequences with an independent oracle. See ADR-0003.

---

## Conformance status

No conformance suite exists. The cases above are internal tests only. An independent implementation has not been developed or tested against these cases. Claiming conformance without a second independent implementation passing shared test vectors is prohibited.
