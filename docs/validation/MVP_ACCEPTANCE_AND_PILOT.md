# MVP acceptance, test integrity, pilot and decision criteria

Wedge: supply-chain product data transformation (founder decision, 2026-12-02). Use case: [SUPPLY_CHAIN_USE_CASE.md](SUPPLY_CHAIN_USE_CASE.md). Nothing below is customer validation.

## 1. Acceptance criteria for engine 0.1.0

| # | Criterion | Evidence | Status 2026-12-02 |
|---|---|---|---|
| A1 | Permitted transformations return PASS | `finance_examples`, `supply_chain` suites | Passed |
| A2 | Seeded defects return FAIL with the expected rule and reason code | `supply_chain::every_supply_chain_scenario...`, `finance_examples` | Passed |
| A3 | Unsupported rule kinds return INDETERMINATE and do not mask a FAIL | `supply_chain::unsupported_semantics...` | Passed |
| A4 | Malformed input returns ERROR without panic | `adversarial` (12), `properties` | Passed |
| A5 | Identical inputs give byte-identical reports in both disclosure modes | `redaction::both_disclosure_modes_are_deterministic`, `properties` | Passed |
| A6 | Headline follows the documented aggregation policy for every combination of up to four rule outcomes (340 sequences) | `aggregation` suite | Passed |
| A7 | Default reports contain no input-derived values for any fixture | `redaction` suite | Passed |
| A8 | Exit codes map to outcomes; usage and I/O errors are distinct | `meaningproof-cli` tests (5) | Passed |
| A9 | No unwrap, expect or panic in non-test code; no unsafe; clippy and rustfmt clean | `cargo clippy --all-targets -- -D warnings`, `cargo fmt --check` | Passed |
| A10 | Declared MSRV builds and passes tests | `cargo +1.88.0 test --locked` | Passed (55 tests when run on 2026-12-02; the CI job for the minimum supported version runs the current suite) |

Not covered: fuzzing (property tests only), performance, real data, other operating systems, batch execution, record matching, non-JSON input.

## 2. Test integrity

Risk: one author wrote the rules, the engine and the expected results, so a shared misunderstanding could pass every test.

Measures taken (facts):

- Expected outcomes were derived from the written rules in the use-case document and encoded as tables in the tests (`supply_chain.rs`, `aggregation.rs`), not copied from engine output. The aggregation oracle is a separate function written from the policy text.
- Numeric oracles in property tests use integer arithmetic, not the decimal library used by the engine.
- A test checks that every fixture file is referenced by an expectation (`every_fixture_is_covered_by_a_test`).
- Two deliberate faults were introduced and reverted to confirm the tests detect them: precedence of ERROR above FAIL (2 of 4 aggregation tests failed) and disabling redaction (3 of 5 redaction tests failed).
- An independent implementation (hand-written SQL, written separately for the comparison) produced the same per-rule outcomes on the 22 scenarios; see [COMPETITIVE_MATRIX.md](COMPETITIVE_MATRIX.md). The SQL author knew the scenarios and MeaningProof's output vocabulary, so this is a cross-check, not independent verification.

Not done (facts): no human other than the maintainer has reviewed the rule semantics or the expectations. Independent review is still required for:

1. Whether string versus integer typing of GTIN, SKU and case quantity should be a defect.
2. Case-sensitive, normalization-free identity comparison.
3. The exactness of the kg-to-g and mm-to-cm factors and the absence of tolerance.
4. The aggregation precedence and the redaction policy.
5. The expected outcomes of every row in the use-case table.

## 3. Pilot design (supply chain)

Scenarios compared (assessment, not evidence):

| Scenario | Parties | Data access | Ownership clarity | Format complexity | Assessment |
|---|---|---|---|---|---|
| ERP to PIM | One organization | Single team can share sanitized exports | Clear (product data or integration team) | Moderate | Most practical first pilot (hypothesis) |
| Manufacturer to distributor | Two | Needs two parties to agree | Split | Moderate to high | Later |
| Supplier catalog to retailer catalog | Two | Needs agreement; often files such as CSV or XML | Split | High | Later |
| Product master to marketplace feed | Two | Feed schema is externally defined | Split | High | Later |

Pilot design (proposal; sizes flexible to partner capacity):

- **Participant:** a team that moves product master data between two systems, has a named owner, and can provide sanitized record pairs and run the tool locally.
- **Data:** record pairs for one product group, each pair exported to JSON by the partner or by a converter agreed in advance (the tool reads only JSON; no converter exists). Keep the data on the partner's machine; share only the redacted report by default, and full-disclosure reports only if the partner chooses.
- **Case classes, each recorded separately:** A = real historical incident, B = partner-confirmed defect found in current data, C = synthetic seeded defect. Report precision and recall per class; never merge class C into customer evidence.
- **Content:** valid pairs; wrong product identity (SKU, GTIN); quantity and unit errors; missing critical attributes; wrong pack-size conversion; unsupported semantic cases (reserved rule kinds); malformed inputs.
- **Baseline:** the partner's current process (SQL, dbt tests, spreadsheet, manual review) run on the same pairs. Record its detections, time to build, run time and maintenance.
- **Treatment:** write the contract with the partner, run `meaningproof verify` per pair (a driver script is needed; none exists), compare with the partner's labels.
- **Metrics:** true positives, false positives, false negatives per case class; authoring time for the contract; run time and peak memory with input size and hardware stated; integration effort in hours (record format conversion and driver script separately); partner rating of report explainability; partner's stated adoption decision. Establish baselines before setting targets; no target values are proposed here.
- **Pilot success (proposal, to be confirmed with the partner before starting):** the partner confirms at least one true defect that their baseline had not caught or took longer to catch; the partner judges the false-alarm share and contract-authoring time acceptable for ongoing use; the partner names an owner and states whether they would continue after the pilot. If the baseline already catches everything at lower effort, record that as a negative result.

## 4. Decision framework (supply chain)

Evidence ladder: L0 opinion or praise; L1 specific past incident described; L2 incident with quantified impact that existing checks missed; L3 sanitized real example shared; L4 pilot commitment (named owner, time, data); L5 adoption or budget commitment.

Interview counts are qualitative signals, not statistically representative market proof. The thresholds below are proposals to be confirmed by the founder before interviews begin, not industry standards.

| Decision | Condition |
|---|---|
| Continue | Within 8 weeks of outreach: at least 3 distinct organizations at L2 or higher, at least 1 at L4, and a completed pilot in which the partner's baseline missed or was slower on at least one real defect and the partner would continue. |
| Refine the wedge | Incidents are real (L2) but concentrate in a different attribute class, data format or domain (for example only identifiers, or only retail feeds), or the pilot needs batch processing or non-JSON input before value can be judged. |
| Pivot | Incidents exist but the baseline (SQL or dbt) is judged adequate, or the repeated request is for something else (for example GTIN or GS1 validation, signed evidence, record matching, or catalog governance). |
| Stop | After 10 interviews no organization is above L1, or no pilot partner within 8 weeks, or the pilot shows the contract takes longer to write and maintain than the partner's existing check with no detection advantage. |

Record, for every decision input, whether it is a fact (observed), an assumption or a hypothesis. A positive opinion without an incident, data or commitment does not move a decision above Refine.
