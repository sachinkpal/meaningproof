# Contributor journey

From first read to a merged pull request. Every command below was run against this repository on 2026-12-02 on macOS with Rust stable. Windows is covered only by an informational CI job; one external tester reported success with the GNU toolchain and a failed MSVC build for lack of a linker (see the README, Try it).

## 1. Understand the problem

Read the [README](../../README.md) first: it shows one defect (a weight of 2.5 kg that became 2.5 g) that a schema check does not catch. For the first application area read the [supply-chain scope](../validation/SUPPLY_CHAIN_USE_CASE.md). A PASS means the rules in a contract held; it does not mean the data is true.

## 2. Understand the architecture

Two crates in one Cargo workspace.

| Crate | Role |
|---|---|
| `meaningproof-core` | The verification engine. A pure function: three byte inputs (contract, source, target) in, a deterministic report out. No file, network or clock access. |
| `meaningproof-cli` | A thin adapter: reads files, calls the core, prints the report, maps the outcome to an exit code. |

The core never depends on the CLI. Where things live:

| You want to change | Look in |
|---|---|
| How JSON is parsed, limits, duplicate keys | `crates/meaningproof-core/src/json.rs` |
| Decimal handling and rounding | `crates/meaningproof-core/src/decimal.rs` |
| The contract structure and its validation | `crates/meaningproof-core/src/contract.rs` |
| A rule kind (identity, monetary, quantity) | `crates/meaningproof-core/src/evaluate/` |
| Outcomes and their aggregation | `crates/meaningproof-core/src/outcome.rs` |
| Report fields and redaction | `crates/meaningproof-core/src/report.rs` |
| Command-line flags and exit codes | `crates/meaningproof-cli/src/main.rs` |

More: [architecture overview](../design/ARCHITECTURE_OVERVIEW.md), [diagrams](../architecture/ARCHITECTURE_DIAGRAMS.md), [decision records](../architecture/decisions), and the [contract and report format](../design/MVP_CONTRACT_AND_REPORT.md), which is also the registry of reason and error codes.

## 3. Set up

You need git and Rust 1.88 or newer (`rustup` is the usual way).

```sh
git clone https://github.com/<your-account>/meaningproof.git   # your fork
cd meaningproof
cargo build --locked
```

Run the tool on an example that is expected to FAIL:

```sh
./target/debug/meaningproof verify \
  --contract examples/supply-chain/contract.json \
  --source examples/supply-chain/source.json \
  --target examples/supply-chain/targets/fail-net-weight-unconverted.json \
  --include-values
echo "exit code: $?"
```

You should see a JSON report with the headline `FAIL`, the rule `net-weight` with the reason `VALUE_MISMATCH`, and exit code `1`. The report field `engine_version` tells you which version produced it; include it when you report a problem.

## 4. Run the tests

```sh
cargo test --locked --workspace --all-features
```

One suite at a time, for example:

```sh
cargo test --locked -p meaningproof-core --test report_format
```

| Suite (in `crates/meaningproof-core/tests/`) | What it protects |
|---|---|
| `semantics` | Presence, rounding, decimal and quantity rules |
| `supply_chain`, `finance_examples` | The example fixtures and their expected outcomes |
| `aggregation` | The precedence FAIL > ERROR > INDETERMINATE > PASS for every combination of up to four rules |
| `adversarial`, `properties` | Malformed, oversized and random input; determinism |
| `redaction` | No input values in default reports |
| `report_format` | Format identifiers, code spellings, field order |
| `challenges` | The [verification challenges](VERIFICATION_CHALLENGES.md) |
| `meaningproof-cli/tests/cli.rs` | Exit codes and CLI behavior |

## 5. Find something to do

[Good first issues](GOOD_FIRST_ISSUES.md) explains how to choose a task. On GitHub, look for the labels `good first issue` and `help wanted`; each issue lists its files and acceptance criteria. If you are unsure whether a change is wanted, open an issue first.

## 6. Make a change

Example: add a case to the supply-chain fixtures.

1. Decide the expected outcome **from the written rules** in [SUPPLY_CHAIN_USE_CASE.md](../validation/SUPPLY_CHAIN_USE_CASE.md), before you run the tool.
2. Add a target file under `examples/supply-chain/targets/`, named `pass-...`, `fail-...` or `error-...`.
3. Add its expectation to the `CASES` table in `crates/meaningproof-core/tests/supply_chain.rs`. The test `every_fixture_is_covered_by_a_test` fails if a fixture is not listed.
4. Run `cargo test --locked -p meaningproof-core --test supply_chain`.

If the tool disagrees with your expectation, do not change the expectation to match. Open an issue: either the written rule, the expectation or the engine is wrong, and that has to be decided in the open.

## 7. Check your work

```sh
cargo fmt --all --check
cargo clippy --locked --workspace --all-targets --all-features -- -D warnings
cargo test --locked --workspace --all-features
```

## 8. Open a pull request

1. Branch from `main` in your fork: `<type>/<short-subject>`, for example `test/finance-fixture-coverage`.
2. Commit with a sign-off: `git commit -s -m "Add finance fixture coverage test"`. Messages use `<Action> <subject>` ([CONTRIBUTING.md](../../CONTRIBUTING.md)).
3. Push to your fork and open a pull request against `main`. Fill in the template; documentation-only changes can skip the impact sections.
4. Automated checks run. The first pull request from a new contributor needs the maintainer to approve the workflow run.

## 9. What happens in review

- The maintainer reviews when time allows. There is no response-time promise.
- Pull requests are classified (A to G) by risk; the class decides the evidence and approval needed. See [pull request governance](../security/PR_GOVERNANCE_POLICY.md).
- A change to outcomes, codes, formats or rule semantics needs an accepted issue or [RFC](RFC_PROCESS.md) first, tests, and updated documentation.
- Tests are not weakened or deleted to make a change pass.
- Contributors do not merge their own pull requests. The required checks must pass before a merge.
- Reviewers use the [contribution security standard](../security/CONTRIBUTION_SECURITY_STANDARD.md).

## 10. Reporting a problem well

Pick the matching issue form. Include the command you ran, the `engine_version` from the report, your operating system, and a minimal contract, source and target made of synthetic data. Never include real customer data, personal data or secrets. Vulnerabilities go through the private process in [SECURITY.md](../../SECURITY.md).
