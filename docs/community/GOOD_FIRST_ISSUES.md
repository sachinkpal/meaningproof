# Good first issues

Prepared tasks for new contributors. Each was checked against the code on 2026-12-02: the gap exists, and the expected behavior was observed by running the tool. They are **not yet published as GitHub issues**; the maintainer publishes them with the labels `good first issue`, `status:accepted` and the matching `type:` and `area:` labels. Until then, comment on an issue or open one that links to the task you want.

Six tasks is the honest count. Several ideas that looked like gaps (a UTF-8 byte-order mark, a duplicate key inside a nested object, empty input) are already tested in `adversarial.rs` and are not listed. Nothing here changes outcomes, codes, formats or rule semantics.

Setup and workflow: [contributor journey](CONTRIBUTOR_JOURNEY.md).

## 1. Test that every finance fixture is covered

- **Problem.** `supply_chain.rs` has a test, `every_fixture_is_covered_by_a_test`, that fails when a fixture file is not referenced by any case. `examples/finance/targets/` has no equivalent, so an unused or forgotten fixture would go unnoticed.
- **Why it matters.** Fixtures that no test reads give false confidence.
- **Scope.** Add one test to `finance_examples.rs` that lists the files in `examples/finance/targets/` and compares them with the files the tests use.
- **Files.** `crates/meaningproof-core/tests/finance_examples.rs`, `examples/finance/targets/` (11 files today); pattern to follow: `supply_chain.rs`.
- **Acceptance.** The test passes now. Adding a stray file to `examples/finance/targets/` makes it fail. Remove the stray file afterwards.
- **Testing.** `cargo test --locked -p meaningproof-core --test finance_examples`; fmt and clippy clean.
- **Difficulty.** Easy. **Needs.** Basic Rust, reading a directory.
- **Labels.** `type:testing`, `area:testing`.

## 2. Add `examples/README.md`

- **Problem.** The `examples/` directory has no explanation. A newcomer has to infer what `pass-`, `fail-` and `error-` mean and which contract goes with which target.
- **Why it matters.** Examples are the fastest way to learn what the tool checks.
- **Scope.** Describe each directory (`finance`, `supply-chain`, `challenges`), the file naming (`pass-`, `fail-`, `error-` targets, `contract-unsupported.json`), and how to run one case.
- **Files.** New `examples/README.md`; sources of truth: [supply-chain scope](../validation/SUPPLY_CHAIN_USE_CASE.md), the [verification case catalogue](../architecture/VERIFICATION_CASE_CATALOG.md).
- **Acceptance.** Every directory and file-name pattern is described. Every command in it was run and works. It links to the documents above instead of copying their tables. All fixtures stay marked synthetic.
- **Testing.** Run each command; check relative links.
- **Difficulty.** Easy. **Needs.** Reading JSON, writing clearly.
- **Labels.** `type:documentation`, `area:documentation`.

## 3. Test the input size limit at the exact boundary

- **Problem.** `adversarial.rs` checks that an input larger than the limit is rejected. No test checks the boundary: an input exactly `max_input_bytes` long must be accepted, and one byte more rejected. Observed with the CLI: a limit equal to the largest file's size gives PASS, one byte less gives `INPUT_TOO_LARGE`.
- **Why it matters.** Off-by-one errors in limits are a classic defect, and the limit is part of the trust boundary.
- **Scope.** For each of the three inputs (contract, source, target) build a valid document padded with trailing spaces to the exact length and check both sides of the limit.
- **Files.** `crates/meaningproof-core/tests/adversarial.rs`; limit defined in `crates/meaningproof-core/src/verify.rs` and applied in `json.rs`.
- **Acceptance.** At the limit: no `INPUT_TOO_LARGE`. At limit plus one: `INPUT_TOO_LARGE` naming the right input. The expectation comes from the documented limit, not from the code.
- **Testing.** `cargo test --locked -p meaningproof-core --test adversarial`.
- **Difficulty.** Easy to medium. **Needs.** Rust, reading the format document.
- **Labels.** `type:testing`, `area:core`.

## 4. Test that minor-unit exponents 0 and 18 are accepted

- **Problem.** The contract allows a minor-unit exponent up to 18, and `adversarial.rs` checks that 19 is rejected. Nothing checks that the valid ends, 0 and 18, work. Observed: both give PASS with matching data (for example `amount_cents` 1999 and `"amount": "0.000000000000001999"` at exponent 18).
- **Why it matters.** The documented limit should hold from both sides.
- **Scope.** Add tests with exponent 0 and 18 using the existing monetary helper in `tests/common.rs`.
- **Files.** `crates/meaningproof-core/tests/semantics.rs` or `adversarial.rs`; `common.rs`; limit in `contract.rs` (`MAX_MINOR_EXPONENT`).
- **Acceptance.** Exponent 0 and 18 PASS for correct data and FAIL for a wrong amount. 19 stays rejected with `INVALID_CONTRACT`. Expected values are computed by hand, not by the engine.
- **Testing.** `cargo test --locked -p meaningproof-core`.
- **Difficulty.** Easy to medium. **Needs.** Rust, decimal arithmetic.
- **Labels.** `type:testing`, `area:core`.

## 5. Test the README example

- **Problem.** The README tells readers to run one command and expect a failure. No test runs that command, so the README could stop being true without CI noticing.
- **Why it matters.** Documentation that the first-time user copies must work.
- **Scope.** Add a CLI test that runs the same contract, source and target as the README with `--include-values`, expects exit code 1, and checks that the report contains the rule `net-weight` with the code `VALUE_MISMATCH`.
- **Files.** `crates/meaningproof-cli/tests/cli.rs` (it already has a `run` helper), `README.md`.
- **Acceptance.** The test fails if the README's fixture file names or the outcome change. No new dependency.
- **Testing.** `cargo test --locked -p meaningproof-cli`.
- **Difficulty.** Easy. **Needs.** Basic Rust, running a process.
- **Labels.** `type:testing`, `area:cli`.

## 6. Add a worked example for each rule kind to the format document

- **Problem.** `docs/design/MVP_CONTRACT_AND_REPORT.md` describes the rule kinds in a table but shows no complete contract for `identity`, `monetary` or `quantity`.
- **Why it matters.** The format document is where someone learns to write a contract.
- **Scope.** One short contract per kind, taken from the existing example contracts, with the command and the relevant lines of the report.
- **Files.** `docs/design/MVP_CONTRACT_AND_REPORT.md`; sources: `examples/supply-chain/contract.json`, `examples/finance/contract.json`.
- **Acceptance.** Every snippet and command was run and the shown output is real. Nothing in the document is claimed that the code does not do. Links work.
- **Testing.** Run each command; compare with the document.
- **Difficulty.** Easy to medium. **Needs.** Reading JSON, careful checking.
- **Labels.** `type:documentation`, `area:documentation`.

## Help wanted (not first issues)

- **Try it on Windows and report.** Windows is not tested. A report with the exact commands, the results and the Rust version is useful even if everything fails.
- **Review the rule semantics and expected results.** The largest gap: every rule, test and expectation comes from one author. Reviewers with product-data or financial-data experience are most needed. See [acceptance and test integrity](../validation/MVP_ACCEPTANCE_AND_PILOT.md).
- **Check the supply-chain terminology.** If you work with product data, tell us where the [use-case document](../validation/SUPPLY_CHAIN_USE_CASE.md) uses a term differently from practice.

## Not first issues: they need an accepted proposal

- `--help` and `--version` for the CLI. Today any unknown or missing subcommand prints a usage line and exits with 64. A new flag changes the public command-line interface, so it needs an accepted issue first.
- A check that the code registry in the format document matches the Rust enums. It touches CI, so it is a workflow change reviewed by the maintainer.
- Anything that changes outcomes, codes, formats or rule semantics: the [RFC process](RFC_PROCESS.md).
