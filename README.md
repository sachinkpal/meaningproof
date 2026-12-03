# MeaningProof

Checks that meaning survives a data transformation.

You write a small contract that says what must not change when data moves from one system to another: identifiers, quantities, units, amounts, required fields. MeaningProof compares the original record with the transformed one and tells you whether each rule still holds. A schema check tells you the data is well formed. MeaningProof asks whether it still means the same thing.

**Status: experimental alpha. Not production-ready.** The need for this tool is an unproven idea, and nobody outside the project has reviewed it yet. Criticism and independent testing are welcome.

## What it catches

A product moves from an ERP to a catalog. The weight was 2.5 kg and is now 2.5 g. The data is valid JSON and passes a schema check. MeaningProof reports the loss (shortened from the JSON report):

```text
rule net-weight   FAIL   VALUE_MISMATCH
  source    2.5 kg
  expected  2500.0 g
  target    2.5 g
```

Other examples in this repository: a barcode that lost its leading zero, an amount scaled by 100, a sign flip, a changed currency, a missing required field.

## Try it

Needs Rust 1.88 or newer.

```sh
cargo build --release --locked
./target/release/meaningproof verify \
  --contract examples/supply-chain/contract.json \
  --source examples/supply-chain/source.json \
  --target examples/supply-chain/targets/fail-net-weight-unconverted.json \
  --include-values
echo "exit code: $?"
```

The tool runs on your machine, reads three JSON files, uses no network, and gives the same report for the same input. Exit codes: `0` PASS, `1` FAIL, `2` INDETERMINATE, `3` ERROR, `64` usage error, `66` unreadable input.

By default a report contains no input values, only rule ids, outcomes and reason codes. `--include-values` adds them. Details: [contract and report format](docs/design/MVP_CONTRACT_AND_REPORT.md). Run the tests with `cargo test --locked`.

**Windows.** The commands above are for a POSIX shell (Linux, macOS, WSL, or Git Bash). Rust on Windows also needs a linker: install the Visual Studio Build Tools with the C++ workload, or use the GNU toolchain (`rustup toolchain install stable-x86_64-pc-windows-gnu`). In PowerShell, run `.\target\release\meaningproof.exe` and read the exit code from `$LASTEXITCODE`; the maintainer has not run those PowerShell steps. Windows is tested only by an informational check in CI and by one self-reported outside run.

## What a result means

| Outcome | Meaning |
|---|---|
| PASS | Every rule in the contract held for this source and target. |
| FAIL | At least one rule was violated. |
| INDETERMINATE | A rule could not be decided, for example because its kind is not supported yet. This is never reported as PASS. |
| ERROR | The contract or an input is malformed, or a value cannot be used. |

A PASS does not mean the data is true, that the contract is complete, or that the data meets an industry standard.

## Challenge it

The aim is independent scrutiny, not adoption. You can reproduce a result, dispute it, or write your own implementation without asking anyone.

- **Reproduce and question results.** [`examples/challenges/cases.json`](examples/challenges/cases.json) lists cases with the files, the question and what the tool reports today. Those results come from the author and have not been independently reviewed. See the [verification challenges](docs/community/VERIFICATION_CHALLENGES.md).
- **Implement it yourself, in any language.** [Independent implementations](docs/community/INDEPENDENT_IMPLEMENTATIONS.md) explains how. There is no conformance suite yet, so no implementation can be called conformant.
- **Tried it on your own data?** Send a [field report](https://github.com/sachinkpal/meaningproof/issues/new?template=field-report.yml). "It found nothing" and "I could not make it run" are useful answers.
- **Questions and honest limits.** [FAQ](docs/community/FAQ.md).

What this project does **not** claim: that data is true; that it beats SQL or schema validation (in our comparison, hand-written SQL gave the same results: [matrix](docs/validation/COMPETITIVE_MATRIX.md)); that anyone needs it; that it is secure beyond what its [review](docs/archive/PHASE_5_SECURITY_REVIEW.md) found; or that it is a standard.

## What works today

| Area | Status |
|---|---|
| Rust verifier and command line: identity, monetary and quantity rules, exact decimals, repeatable reports | Implemented, experimental |
| Reports without input values by default | Implemented, experimental |
| Synthetic supply-chain and finance examples, public challenge list | Implemented |
| Written protocol specification | Draft, not reviewed by anyone else ([specification](docs/specification/PROTOCOL_SPECIFICATION.md)) |
| Machine-readable schemas, conformance suite | Planned |
| Fingerprints, signatures, portable proofs | Planned |
| Barcode (GTIN) validation, a unit registry (UCUM), a currency registry (ISO 4217) | Not supported |
| Currency conversion, relationship rules | Reserved: always INDETERMINATE |
| Batch runs, record matching, input other than JSON | Not supported |
| AI-based checking | Research notes only: [notes](docs/research/AI_SEMANTIC_VERIFICATION.md) |
| Independent implementation | Invited; none exists |

Limits: one record pair per run, JSON only, conversion factors come from the contract and are not checked against a unit registry, decimals with at most 28 decimal places and a coefficient below 2^96, tested on synthetic data only. Which operating systems and Rust versions are tested is defined in [the CI workflow](.github/workflows/ci.yml).

## Contribute

Contributions, bug reports, test cases and challenges to the rules are welcome. Start with [CONTRIBUTING.md](CONTRIBUTING.md). Changes arrive as pull requests from forks, and `main` accepts only pull requests that pass the required checks. Report security problems privately as described in [SECURITY.md](SECURITY.md).

## Documentation

| If you want to | Read |
|---|---|
| Understand what it is | [MeaningProof in 60 seconds](docs/community/MEANINGPROOF_IN_60_SECONDS.md), [why, and when not to use it](docs/community/WHY_MEANINGPROOF.md), [FAQ](docs/community/FAQ.md), [use cases](docs/research/USE_CASE_CATALOG.md) |
| See how it is built | [Architecture overview](docs/design/ARCHITECTURE_OVERVIEW.md), [decision records](docs/architecture/decisions), [specification draft](docs/specification/PROTOCOL_SPECIFICATION.md) |
| Write a contract | [Contract and report format](docs/design/MVP_CONTRACT_AND_REPORT.md), [guide to the examples](examples/README.md) |
| Take part | [Contributing](CONTRIBUTING.md), [contributor journey](docs/community/CONTRIBUTOR_JOURNEY.md), [good first issues](docs/community/GOOD_FIRST_ISSUES.md), [community guide](docs/community/COMMUNITY_GUIDE.md), [code of conduct](CODE_OF_CONDUCT.md) |
| Test or challenge it | [Verification challenges](docs/community/VERIFICATION_CHALLENGES.md), [testing program](docs/community/TESTING_PROGRAM.md), [independent implementations](docs/community/INDEPENDENT_IMPLEMENTATIONS.md) |
| Check the evidence | [Practitioner evidence](docs/community/PRACTITIONER_EVIDENCE.md), [project research](docs/community/PROJECT_RESEARCH.md), [risk register](docs/security/SECURITY_RISK_REGISTER.md), [older audits](docs/archive/README.md) |
| Follow direction and releases | [Roadmap](docs/ROADMAP.md), [changelog](CHANGELOG.md), [versioning](VERSIONING.md), [release policy](docs/RELEASE_POLICY.md) |
| Understand governance and security | [Governance](GOVERNANCE.md), [security policy](SECURITY.md), [pull request governance](docs/security/PR_GOVERNANCE_POLICY.md) |

## Principles

A specification independent of any implementation. Results that are repeatable and explainable. Independent verification. No required cloud service, database, blockchain or token. No claim without evidence.

## Who decides

MeaningProof was started by Sachin Kumar Pal (GitHub `sachinkpal`), who is the founder and the only maintainer and holds final authority over governance, normative behavior and releases. See [GOVERNANCE.md](GOVERNANCE.md).

## License

Source code: [Apache License 2.0](LICENSE). Copyright 2026 Sachin Kumar Pal ([NOTICE](NOTICE)); contributors keep the copyright in their own contributions. The license for a future specification and for the documentation is not decided; until it is, treat the documentation as Apache-2.0 too, as stated in [CONTRIBUTING.md](CONTRIBUTING.md).
