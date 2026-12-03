# Phase 4 implementation report: approved semantic corrections

Date: 2026-12-03. Scope: local implementation and verification of the decisions the founder approved on 2026-12-03 (D-3, D-4, D-14, D-17, D-21, D-22), with the JSON profile (D-15) and the classification of observed behavior (D-13) kept under design. **Nothing was committed, pushed, merged, tagged, released or published, and no GitHub setting was changed.** All changes are in the working tree of `main` at `fe00984`. No review described here is an independent review: the code, the tests and the oracles were written by the same author, and no external reviewer has repeated any check.

## 1. Approved decisions implemented

| Decision | What was done | Requirement | Gap | Code changed |
|---|---|---|---|---|
| D-3, decimal literals: model M2 | Confirmed that the reference already implements M2. Documents corrected: MVP format document, ADR-0002 (update note), technology stack, case catalogue, README. ADR-0006 adopted | MPR-DEC-002 | G-02 | No |
| D-22, exact multiplication | `exact_mul` rewritten: exact product in 256-bit arithmetic, value-based representability test, no rounding, no new dependency | MPR-DEC-004 | G-03 | Yes, `decimal.rs` |
| D-17, strict contract objects | `Rounding::None {}` and `Representation::Decimal {}` are empty struct variants so that `deny_unknown_fields` applies | MPR-CON-012, -013, -017 | G-25 | Yes, `contract.rs`, `evaluate/monetary.rs` |
| D-21, reserved rules | `ReservedRule` has `deny_unknown_fields` | MPR-CON-016, -017 | G-11 | Yes, `contract.rs` |
| D-4, stages and precedence | New stage S2: `check_envelope` reads `format`, then `version`, before the structure is deserialized | MPR-PRC-002, MPR-CON-002, -003, -004, MPR-ERR-001 to -004 | G-05 | Yes, `contract.rs`, `verify.rs` |
| D-14, nesting depth | Counting defined and documented; boundary tests added; documents corrected (128 to 127) | MPR-JSN-010 | G-06 | No |
| D-15, JSON profile | Not changed. ADR-0007 extended: differences from I-JSON, integer range options, large integer guidance, JavaScript interoperability | MPR-JSN-008, -012, -013 | G-08, G-09 | No |
| D-13, observed behavior | Not changed. The individual classification stands; nothing was made normative automatically | | | No |

## 2. Exact files changed

Code (4 files, 173 insertions and 34 deletions):
- `crates/meaningproof-core/src/contract.rs`: `ReservedRule` strict; `Representation::Decimal {}`; `Rounding::None {}` with a hand-written `Default`; `check_envelope` and `EnvelopeError`; `Contract::version_supported` removed (its check moved into the envelope).
- `crates/meaningproof-core/src/decimal.rs`: `exact_mul` and its helpers `wide_mul`, `wide_div10`, `wide_as_coefficient`.
- `crates/meaningproof-core/src/evaluate/monetary.rs`: one match arm (`Representation::Decimal {}`).
- `crates/meaningproof-core/src/verify.rs`: S2 envelope before the structural deserialization.

Not changed: `Cargo.toml`, `Cargo.lock` (no dependency was added), the CLI crate, workflows, scripts, examples, fixtures.

Tests (new, 4 files): `crates/meaningproof-core/tests/decimal_boundaries.rs`, `strict_contract.rs`, `stages.rs`, `nesting.rs`; and `decimal_boundaries.proptest-regressions` (a seed file that proptest wrote when the property test failed against the old implementation; it is kept as a permanent regression seed; delete it if you prefer not to track it).

Documentation corrected: `CHANGELOG.md`, `README.md`, `docs/design/MVP_CONTRACT_AND_REPORT.md`, `docs/architecture/decisions/ADR-0002-exact-decimal-no-float.md` (update note), `ADR-0005-json-strict-parsing.md`, `docs/architecture/TECHNOLOGY_STACK.md`, `ARCHITECTURE_DIAGRAMS.md`, `VERIFICATION_CASE_CATALOG.md`.

Documentation drafts updated: `docs/specification/PROTOCOL_SPECIFICATION.md` (basis column: new class A, "approved and implemented"), `GAP_RESOLUTION_REGISTER.md` (status after implementation for G-02, G-03, G-05, G-06, G-11, G-25), `TRACEABILITY_MATRIX.md` (regenerated), `docs/architecture/decisions/ADR-0006-decimal-semantics.md` (adopted, with implementation and evidence), `ADR-0007-json-input-profile.md`, `docs/rfcs/0002-conformance-framework.md` (decision register and summary), and this report. Drafts created in earlier phases that remain untracked are listed by `git status`.

## 3. Regression tests added

40 tests, in four files. Expected results come from the written rules in the specification and ADR-0006, computed with Python's `decimal` module (traps for `Inexact` and `Rounded` on) or with the digit-string arithmetic in the test file, not with the engine.

| File | Tests | Covers |
|---|---|---|
| `decimal_boundaries.rs` | 11 | Both reported counterexamples; a third coefficient-before-stripping case; coefficient boundary (2^96 - 1 accepted, 2^96 refused, largest operands refused without panic); scale boundary (1e-28 accepted, 1e-29 and 1.5e-28 refused, never rounded); trailing zeros removed to fit (6e-28); operands written with trailing zeros; zero and negative products; products that worked before; the literal capacity of model M2 at 25 boundary literals; the oracle's own examples; a property test (400 cases) of the engine against independent exact arithmetic, which also checks that a different target never passes |
| `strict_contract.rs` | 9 | `decimal` and `none` with unknown members of every kind of value; strict shapes still accepted; the other 11 object levels stay strict; case sensitivity; both reserved kinds with eight kinds of extra member; reserved rules with only `kind` and `id` still INDETERMINATE; reserved ids still required and unique; the error is deterministic and the default report names no member |
| `stages.rs` | 14 | S1 before S2; every envelope failure; unsupported versions; unsupported version with unknown members and with other defects; supported version with unknown members; wrong format with an unsupported version; S2 before S3; S3 before S4 and S5; S4 before S5; S5; S6 only when all inputs are accepted; size before encoding; two parse-level defects in one input where **either** applicable code is accepted (no order is asserted); the `contract` member of the report |
| `nesting.rs` | 6 | The boundary at 127 and 128 for arrays, objects and mixed containers in the source and the target; scalars have depth 0; empty containers have depth 1; depth is the maximum over all paths; brackets in strings do not count; the contract's own levels count (root 1, `rules` 2, a rule 3) |

### Tests written first, shown to fail against the previous implementation

Before any code change, the new tests were run against `fe00984`'s implementation:

| File | Before the change (new tests only) | After |
|---|---|---|
| `decimal_boundaries.rs` | 7 passed, **4 failed** (counterexample one, counterexample two, the 2 x 7.92... case, the property test; the property test found `111263585747922.65639451587375 x 40960000`) | 11 passed |
| `strict_contract.rs` | 5 passed, **4 failed** (`decimal` extra members, `none` extra members, reserved rules with members, the deterministic-error test) | 9 passed |
| `stages.rs` | 10 passed, **4 failed** (unsupported version with unknown members, wrong format with an unsupported version, S1 and S2 before the source and target, supported version with a reserved-rule member) | 14 passed |
| `nesting.rs` | 5 passed, **1 failed** (the contract-level test failed because a reserved rule accepted an extra member) | 6 passed |
| Total | 27 passed, **13 failed** | 40 passed |

The boundary tests that already passed on the old code (nesting, literal capacity, identity of existing products, S3 to S6 order) are the "add or update boundary tests if missing" part of D-14 and the guard that the change did not alter existing behavior.

Two of my own test-writing mistakes were corrected during this work, and are recorded here so nothing is hidden. (1) The first version of `strict_contract.rs` used the wrong source documents for the monetary contract helper and one rounding case that could not pass; the sources and the case were corrected before the "before" run was recorded. (2) The last assertion of the first counterexample test expected the literal `79228162514264337593543950335.0` to be accepted; that literal has coefficient 792281625142643375935439503350 and is rejected under model M2 (trailing zeros count), which is exactly the lexical rule of D-3. The assertion was corrected to expect `MALFORMED_VALUE` and documented in the test. No assertion was weakened to make an implementation pass.

## 4. Before and after behavior

Probes against the rebuilt debug binary (2026-12-03; contract and inputs as in the strictness review and the gap register).

| Input | Before | After |
|---|---|---|
| `representation {"type":"decimal","exponent":2}` | accepted, extra member ignored | `INVALID_CONTRACT` |
| `rounding {"mode":"none","scale":1}`; `{"mode":"none","x":null}` | accepted | `INVALID_CONTRACT` |
| Reserved rule (`relationship`, `currency_conversion`) with any other member | `INDETERMINATE` `UNSUPPORTED_RULE` | `INVALID_CONTRACT` |
| Reserved rule with only `kind` and `id` | `INDETERMINATE` | unchanged |
| Version `9.9.9` with an unknown root member | `INVALID_CONTRACT` | `UNSUPPORTED_CONTRACT_VERSION` |
| Version `9.9.9`, valid rules, a member of another version | `INVALID_CONTRACT` | `UNSUPPORTED_CONTRACT_VERSION` |
| Version `0.1.0` with an unknown root member | `INVALID_CONTRACT` | unchanged |
| `format` wrong and version `9.9.9` | `UNSUPPORTED_CONTRACT_VERSION` | `INVALID_CONTRACT` |
| `7922816251426433759354395033.5 x 10` | `NUMERIC_OVERFLOW` | exact `79228162514264337593543950335` |
| `0.0001208925819614629174706176 x 0.0002910383045673370361328125` | `NUMERIC_OVERFLOW` | exact `0.000000035184372088832` |
| `2 x 7.9228162514264337593543950335` | `NUMERIC_OVERFLOW` | exact `15.845632502852867518708790067` |
| `1e-13 x 1e-16`; `1.5 x 1e-28`; `2^95 x 2`; `(2^96 - 1)^2` | `NUMERIC_OVERFLOW` | unchanged |
| Supply-chain example, expected value of the unconverted net weight | `2500.0 g` | `2500.0 g` (written form of accepted products is unchanged) |
| Depth 127 and 128 | accepted / `NESTING_TOO_DEEP` | unchanged (now tested) |
| Literals accepted (3391 tested) | M2 predicts all | unchanged, 0 disagreements |

## 5. Test and lint results

All commands run in the repository root on macOS x86_64 with Rust stable 1.100.1, 2026-12-03.

| Command | Result |
|---|---|
| `cargo fmt --check` | **Passed** (exit 0) after `cargo fmt --all` formatted the new files |
| `cargo clippy --locked --workspace --all-targets --all-features -- -D warnings` | **Passed**: finished with no warnings. A first run failed on one `clone_on_copy` in `nesting.rs`; fixed |
| `cargo clippy --workspace --all-targets --all-features -- -D warnings` (without `--locked`, as requested) | **Passed** |
| `cargo test --locked --workspace --all-features` | **Passed**: 114 passed, 0 failed, 0 ignored (74 existing, all still passing, plus 40 new) |
| `sh scripts/test-scripts.sh` | **Passed**: 52 checks, 0 failed |
| `cargo-deny` | **Not executed**: not installed on this machine. No dependency was added and `Cargo.lock` is unchanged, so the CI run on the last merge remains the latest evidence |
| `cargo-audit` | **Not executed**: not installed on this machine; same note |
| MSRV 1.88 (`cargo +1.88.0 test`) | **Not executed**: the toolchain is not installed. The new code uses `let ... else`, `is_some_and`, `bool::then_some` and `u128`/`i128` conversions, which are all older than 1.88; the CI job for the minimum version will confirm |
| Windows | Not tested (as before) |

One earlier attempt to run the full suite in the background produced an empty result file, because the machine's disk was almost full (a few hundred MiB free) and the command's output was lost. After removing the probe scratch directories and the incremental build cache, the suite ran to completion with the result above. No test was skipped or retried to obtain it.

## 6. Decimal arithmetic boundary evidence

From ADR-0006 and the test files:

| Case | Exact product (independent) | Result |
|---|---|---|
| `7922816251426433759354395033.5 x 10` | 79228162514264337593543950335 (2^96 - 1) | PASS against that value; a changed last digit fails |
| `3 x 26409387504754779197847983445` | 79228162514264337593543950335 (2^96 - 1) | PASS |
| `39614081257132168796771975168 x 2` (2^95 x 2) | 79228162514264337593543950336 (2^96) | `NUMERIC_OVERFLOW`, for every target tried |
| `1e-14 x 1e-14` | 1e-28 (scale 28) | PASS |
| `1e-13 x 1e-16` | 1e-29 (scale 29, no zero to remove) | `NUMERIC_OVERFLOW`, targets `0`, `1e-28` and `0.0000000000000000000000000000` all give ERROR, never PASS |
| `1.5e-14 x 4e-14` | 6e-28 (60 at scale 29, one zero removed) | PASS |
| `0.0001208925819614629174706176 x 0.0002910383045673370361328125` | 3.5184372088832e-8 | PASS (the 128-bit class) |
| `2 x 7.9228162514264337593543950335` | 15.845632502852867518708790067 | PASS (the coefficient-before-stripping class) |
| `(2^96 - 1) x (2^96 - 1)` and the 28-digit-scale version | 6.277e57 and 62.77... | `NUMERIC_OVERFLOW`, no panic |

Differential results: 4058 operand pairs, engine against the value-based rule: 454 disagreements before, **0 after**. 3391 literals against the M2 predicate: 0 disagreements before and after. Property test: 400 random cases per run, against a digit-string oracle that shares no code with the engine. **No incorrect PASS was found**: in every accepted case a different target fails; in every refused case several different targets all give `NUMERIC_OVERFLOW`.

## 7. Remaining specification gaps

Open or unresolved after this phase (details in the gap register and the classification):

- The contract schema and the report schema are not written (G-01, G-19).
- D-15 (JSON profile, noncharacters, integer range) is under design; JavaScript and Go behavior is not verified.
- Content constraints for contract and rule ids (G-20), and the `half_up` name (D-18), are unresolved.
- The classification of observed behavior (D-13) still needs the founder's decisions item by item; the requirements marked O remain proposals.
- Order inside one rule (G-04) and among simultaneous parse-level defects (MPR-ERR-003) is unspecified by design and not tested.
- The specification is a draft: it has had no independent review and has not been accepted.
- The exponent 0 and 18 and the rounding scale 28 and 29 boundaries are still untested (good first issue 4 and part of the strictness review; closed in Phase 5 by `tests/rounding_and_exponent.rs`).

## 8. Compatibility risks

All changes are incompatible only for inputs with one of the following. The project has no known users, no release and no tag, and no example, fixture or test used any of them.

- A contract whose `rounding {"mode":"none"}` or `representation {"type":"decimal"}` carried an extra member: valid before, `INVALID_CONTRACT` now.
- A contract with a reserved rule carrying members besides `kind` and `id`: valid before (INDETERMINATE), `INVALID_CONTRACT` now.
- A contract with an unsupported `version` and other defects: the reported code changes from `INVALID_CONTRACT` to `UNSUPPORTED_CONTRACT_VERSION`; a wrong `format` with an unsupported version changes the other way.
- Products that were refused with `NUMERIC_OVERFLOW` and are representable are now evaluated. A consumer that treated those as ERROR will see PASS or FAIL for exotic operands of about 20 or more significant digits.
- Report format, exit codes, reason codes, error codes and the written form of previously accepted products are unchanged.
- A downstream implementation written from the old document text ("28 significant digits", "depth 128") would differ; no such implementation is known.

Each item is in the changelog.

## 9. Decisions still required from the founder

- **Commit and review.** Whether and how to commit these changes (nothing was committed). The project's commit rules require a commit message of the form `<Action> <subject>` and a signature by the maintainer.
- **D-13.** Accept, amend or reject each row of the observed behavior classification.
- **D-15.** The JSON profile (Option C), noncharacter rejection, and the integer range (needs evidence).
- **D-16, D-18, D-19, D-20.** Location of the specification, the `half_up` name, the license (after a legal review), the blind-review mechanism.
- **D-6, D-7, D-10, D-11, D-12.** Review levels, the fate of `examples/`, the `cli` profile, the statement wording, outreach.
- **The proptest regression file.** Keep it tracked or remove it.
- **Document acceptance.** Whether the corrected statements in the MVP document and ADR-0002 are what you want published.

## 10. Restrictions kept

No Python runner, no conformance vector, no SDK, no database, blockchain, AI or cloud service, no unrelated refactoring, no repository setting changed, no commit, push, merge, release or tag, no publication or announcement, and no claim of independent review or certification.
