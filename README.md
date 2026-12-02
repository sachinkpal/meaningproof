# MeaningProof

**Experimental, public alpha. Not production-ready.**

MeaningProof is an open protocol initiative for verifying semantic integrity across data transformations and AI-mediated workflows. Structural validation shows that data is well-formed; MeaningProof asks whether declared meaning (identity, quantities, units, precision, required information) was preserved when data moved from a source to a target, and explains the answer.

This repository contains the first implementation: a local, deterministic Rust verifier and command-line tool. There is no published protocol specification yet, there are no users or customers, and the market need is an unvalidated hypothesis. Criticism and independent testing are what the project is asking for.

## Status at a glance

| Area | Status |
|---|---|
| Rust verification core and CLI (identity, monetary and quantity rules, exact decimals, deterministic reports) | Implemented, experimental |
| Report redaction by default, `--include-values` for full disclosure | Implemented, experimental |
| Supply-chain examples (synthetic) and finance examples (synthetic) | Implemented |
| Public testing program and community processes | Designed; no submissions yet |
| Written protocol specification, schemas, conformance suite | Planned |
| Cryptographic fingerprints, signatures, portable proofs | Planned (boundary designed only) |
| GTIN or GS1 validation, UCUM unit registry, ISO 4217 registry | Not supported |
| Currency conversion, relationship rules | Reserved; always INDETERMINATE |
| Batch execution, record matching, non-JSON input | Not supported |
| AI semantic verification | Future research only; see [docs/research/AI_SEMANTIC_VERIFICATION.md](docs/research/AI_SEMANTIC_VERIFICATION.md) |
| Demand in supply chain, finance or AI | Unvalidated hypothesis |
| Independent implementation, interoperability | Not started |

## Try it

Requires Rust 1.88 or newer.

```sh
cargo build --release --locked
./target/release/meaningproof verify \
  --contract examples/supply-chain/contract.json \
  --source examples/supply-chain/source.json \
  --target examples/supply-chain/targets/fail-net-weight-unconverted.json
echo "exit code: $?"
```

Exit codes: 0 PASS, 1 FAIL, 2 INDETERMINATE, 3 ERROR, 64 usage error, 66 unreadable input. Reports omit input values by default; add `--include-values` to see them. Details: [docs/design/MVP_CONTRACT_AND_REPORT.md](docs/design/MVP_CONTRACT_AND_REPORT.md).

Run the tests: `cargo test --locked`.

## What it can and cannot tell you

A PASS means every rule in the contract held for this one source and target pair. It does not mean the data is true, that the contract is complete or correct, or that the data conforms to any industry standard. A hash, signature or blockchain anchor would not change that. Unsupported checks return INDETERMINATE, never PASS.

Current limits include: one record pair per run, JSON input only, contract-declared conversion factors with no unit registry, 28 significant decimal digits, and testing on synthetic data only. The GitHub Actions workflow runs the tests on Linux and with the declared minimum Rust version for every pull request, and on macOS for every push to `main` and weekly; Windows is not tested.

## Where to read more

- [Architecture overview](docs/design/ARCHITECTURE_OVERVIEW.md), [diagrams](docs/architecture/ARCHITECTURE_DIAGRAMS.md), [decision records](docs/architecture/decisions/), [technology stack](docs/architecture/TECHNOLOGY_STACK.md), [naming conventions](docs/architecture/NAMING_CONVENTIONS.md) and [contract and report format](docs/design/MVP_CONTRACT_AND_REPORT.md)
- [Use-case catalogue](docs/research/USE_CASE_CATALOG.md), [verification case catalogue](docs/architecture/VERIFICATION_CASE_CATALOG.md) and [source-of-truth map](docs/architecture/SOURCE_OF_TRUTH_MAP.md)
- [Supply-chain use case and research scope](docs/validation/SUPPLY_CHAIN_USE_CASE.md)
- [Comparison with hand-written SQL and dbt-audit-helper](docs/validation/COMPETITIVE_MATRIX.md)
- [Acceptance, test integrity, pilot and decision criteria](docs/validation/MVP_ACCEPTANCE_AND_PILOT.md)
- [Roadmap](docs/ROADMAP.md) and [changelog](CHANGELOG.md)
- [Public testing program](docs/community/TESTING_PROGRAM.md) and [community guide](docs/community/COMMUNITY_GUIDE.md)
- [Contributing](CONTRIBUTING.md), [governance](GOVERNANCE.md), [code of conduct](CODE_OF_CONDUCT.md), [security policy](SECURITY.md)
- Security audit and pull request controls: [public repository audit](docs/security/PUBLIC_REPOSITORY_FORENSIC_AUDIT.md), [CI/CD audit](docs/security/CI_CD_FORENSIC_AUDIT.md), [risk register](docs/security/SECURITY_RISK_REGISTER.md), [PR governance](docs/security/PR_GOVERNANCE_POLICY.md), [contribution security](docs/security/CONTRIBUTION_SECURITY_STANDARD.md), [release security](docs/security/RELEASE_SECURITY_POLICY.md)
- [Versioning](VERSIONING.md) and [release policy](docs/RELEASE_POLICY.md)

## Project principles

Protocol first (a specification independent of any implementation, once it exists); deterministic and explainable results; independent verification; vendor independence (no mandatory cloud, database, blockchain or token); no unsupported claims.

## People and authority

MeaningProof was started by Sachin Kumar Pal (GitHub `sachinkpal`), who is the founder, original author and sole maintainer, and who holds final authority over governance, normative behavior and releases. Contributors are recorded in the Git history. There are no other maintainers. See [GOVERNANCE.md](GOVERNANCE.md).

## License

Source code is licensed under the [Apache License 2.0](LICENSE). Copyright 2026 Sachin Kumar Pal (see [NOTICE](NOTICE)); contributors keep the copyright in their own contributions. The license for the protocol specification and documentation has not been decided; until it is, treat documentation as Apache-2.0 as well, as stated in CONTRIBUTING.md.
