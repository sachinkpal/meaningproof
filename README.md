# MeaningProof

Checks that meaning survives a data transformation.

MeaningProof compares a source record with a transformed record under a contract you write, and reports whether the things you declared as important (identifiers, quantities, units, required fields) were preserved. A schema check tells you the data is well formed. MeaningProof asks whether it still means the same thing.

**Status: experimental public alpha. Not production-ready.** There is no published protocol specification, no known users, and the need for this tool is an unvalidated hypothesis. Criticism and independent testing are welcome.

## What it catches

A product record moves from an ERP to a catalog. The weight was 2.5 kg and is now 2.5 g. The data is valid JSON and passes a schema check. MeaningProof reports the loss (condensed here from the JSON report):

```text
rule net-weight   FAIL   VALUE_MISMATCH
  source    2.5 kg
  expected  2500.0 g
  target    2.5 g
```

Other examples in this repository: a GTIN that lost its leading zero, an amount scaled by 100, a sign flip, a currency that changed, a required field that went missing.

## Try it

Requires Rust 1.88 or newer.

```sh
cargo build --release --locked
./target/release/meaningproof verify \
  --contract examples/supply-chain/contract.json \
  --source examples/supply-chain/source.json \
  --target examples/supply-chain/targets/fail-net-weight-unconverted.json \
  --include-values
echo "exit code: $?"
```

**Windows.** The commands above are for a POSIX shell (Linux, macOS, WSL, or Git Bash on Windows). Rust on Windows also needs a linker: the default MSVC toolchain needs the Visual Studio Build Tools with the C++ workload (without them the build stops at `link.exe` not found), or you can use the GNU toolchain (`rustup toolchain install stable-x86_64-pc-windows-gnu`, with a MinGW compiler). In PowerShell, write the command on one line, run `.\target\release\meaningproof.exe`, and print `$LASTEXITCODE` instead of `$?`; those PowerShell changes have not been run by the maintainer. Evidence so far: one external tester on Windows 11 built the project with the GNU toolchain, got the result above and passed all 125 tests, and the MSVC build failed for lack of a linker. That is a single self-reported run. Separately, an informational CI job (not yet required for merging) runs the default MSVC toolchain on a clean Windows runner with the Visual Studio tools preinstalled: it passed all 125 tests and this quick start in Git Bash once.

The tool runs locally, reads three JSON files, needs no network, and gives the same report for the same input. Exit codes: `0` PASS, `1` FAIL, `2` INDETERMINATE, `3` ERROR, `64` usage error, `66` unreadable input.

By default a report contains no input values, only rule ids, outcomes and reason codes. `--include-values` adds the values. Format details: [contract and report format](docs/design/MVP_CONTRACT_AND_REPORT.md).

Run the tests with `cargo test --locked`.

## What a result means

| Outcome | Meaning |
|---|---|
| PASS | Every rule in the contract held for this source and target. |
| FAIL | At least one rule was violated. |
| INDETERMINATE | A rule could not be decided, for example because its kind is not supported yet. This is never reported as PASS. |
| ERROR | The contract or an input is malformed, or a value cannot be used. |

A PASS does not mean the data is true, that the contract is complete, or that the data conforms to an industry standard. A hash, a signature or a blockchain anchor would not change that.

## Challenge it

The aim is independent scrutiny, not adoption. You can reproduce a result, dispute it, or write your own implementation, without asking anyone.

- **Reproduce and question results.** [`examples/challenges/cases.json`](examples/challenges/cases.json) lists 33 cases (quantity, unit and scale, identifiers, amounts, rounding, missing values, unsupported rules, malformed input), each with the files, the question and what the tool reports today. Those results are the author's and have not been independently reviewed. See the [verification challenges](docs/community/VERIFICATION_CHALLENGES.md).
- **Implement it yourself, in any language.** [Independent implementations](docs/community/INDEPENDENT_IMPLEMENTATIONS.md) explains how and how to compare. There is no conformance suite yet, so no implementation can be called conformant.
- **Questions and honest limits.** [FAQ](docs/community/FAQ.md).

What this project does **not** claim: that data is true, that it beats SQL or schema validation (on 22 cases, hand-written SQL gave the same results), that anyone needs it, that it is secure beyond what its [review](docs/security/PHASE_5_SECURITY_REVIEW.md) found, or that it is a standard.

## Status

| Area | Status |
|---|---|
| Rust verifier and CLI: identity, monetary and quantity rules, exact decimals, deterministic reports | Implemented, experimental |
| Reports without input values by default | Implemented, experimental |
| Synthetic supply-chain and finance examples | Implemented |
| Public challenge list (33 cases) and testing program | Prepared; no submissions yet |
| Written protocol specification, schemas, conformance suite | Planned |
| Fingerprints, signatures, portable proofs | Planned |
| GTIN or GS1 validation, UCUM unit registry, ISO 4217 registry | Not supported |
| Currency conversion, relationship rules | Reserved; always INDETERMINATE |
| Batch runs, record matching, input other than JSON | Not supported |
| AI semantic verification | Research only: [notes](docs/research/AI_SEMANTIC_VERIFICATION.md) |
| Independent implementation | Invited, experimental; none exists; no conformance suite |

Current limits: one record pair per run, JSON only, conversion factors come from the contract and are not checked against a unit registry, decimals with a scale of at most 28 and a coefficient of at most 2^96 - 1, tested on synthetic data only. CI runs the tests on Linux and with the minimum Rust version for every pull request, and on macOS for every push to `main` and weekly. Windows is covered only by an informational CI job (see the Windows note under Try it).

## Contribute

Contributions, bug reports, test cases and challenges to the rules are welcome. Start with [CONTRIBUTING.md](CONTRIBUTING.md). Changes enter through pull requests from forks; `main` accepts only pull requests that pass the required checks. Report vulnerabilities privately as described in [SECURITY.md](SECURITY.md).

## Documentation

| Topic | Where |
|---|---|
| How it is built | [Architecture overview](docs/design/ARCHITECTURE_OVERVIEW.md), [diagrams](docs/architecture/ARCHITECTURE_DIAGRAMS.md), [decision records](docs/architecture/decisions/), [technology stack](docs/architecture/TECHNOLOGY_STACK.md), [naming conventions](docs/architecture/NAMING_CONVENTIONS.md) |
| Contract and report format | [MVP_CONTRACT_AND_REPORT.md](docs/design/MVP_CONTRACT_AND_REPORT.md) |
| What is covered | [Use cases](docs/research/USE_CASE_CATALOG.md), [verification cases](docs/architecture/VERIFICATION_CASE_CATALOG.md), [supply-chain scope](docs/validation/SUPPLY_CHAIN_USE_CASE.md) |
| Evidence and comparisons | [Against hand-written SQL and dbt-audit-helper](docs/validation/COMPETITIVE_MATRIX.md), [acceptance and test integrity](docs/validation/MVP_ACCEPTANCE_AND_PILOT.md) |
| Direction | [Roadmap](docs/ROADMAP.md), [changelog](CHANGELOG.md) |
| Taking part | [MeaningProof in 60 seconds](docs/community/MEANINGPROOF_IN_60_SECONDS.md), [why and when not](docs/community/WHY_MEANINGPROOF.md), [Contributing](CONTRIBUTING.md), [contributor journey](docs/community/CONTRIBUTOR_JOURNEY.md), [good first issues](docs/community/GOOD_FIRST_ISSUES.md), [FAQ](docs/community/FAQ.md), [independent implementations](docs/community/INDEPENDENT_IMPLEMENTATIONS.md), [verification challenges](docs/community/VERIFICATION_CHALLENGES.md), [community discovery plan](docs/community/COMMUNITY_DISCOVERY.md), [practitioner evidence](docs/community/PRACTITIONER_EVIDENCE.md), [project research](docs/community/PROJECT_RESEARCH.md), [testing program](docs/community/TESTING_PROGRAM.md), [RFC process](docs/community/RFC_PROCESS.md), [community guide](docs/community/COMMUNITY_GUIDE.md), [code of conduct](CODE_OF_CONDUCT.md) |
| Governance and security | [Governance](GOVERNANCE.md), [security policy](SECURITY.md), [pull request governance](docs/security/PR_GOVERNANCE_POLICY.md), [risk register](docs/security/SECURITY_RISK_REGISTER.md), [audits](docs/security/PUBLIC_REPOSITORY_FORENSIC_AUDIT.md) |
| Releases | [Versioning](VERSIONING.md), [release policy](docs/RELEASE_POLICY.md) |

## Principles

A specification independent of any implementation, once one exists. Deterministic, explainable results. Independent verification. No mandatory cloud, database, blockchain or token. No claim without evidence.

## Who decides

MeaningProof was started by Sachin Kumar Pal (GitHub `sachinkpal`), who is the founder and the only maintainer and holds final authority over governance, normative behavior and releases. See [GOVERNANCE.md](GOVERNANCE.md).

## License

Source code: [Apache License 2.0](LICENSE). Copyright 2026 Sachin Kumar Pal ([NOTICE](NOTICE)); contributors keep the copyright in their own contributions. The license for a future specification and for the documentation is not decided; until it is, treat the documentation as Apache-2.0 too, as stated in [CONTRIBUTING.md](CONTRIBUTING.md).
