# Technology stack register

Status: documents the actual state of the repository as of engine 0.1.0. Future entries are proposals; none are authorized implementations.

This is the single authoritative record of every technology decision. Update it whenever a dependency is added, removed or changed.

## Core implementation

| Component | Technology | Version (Cargo.lock) | Purpose | Adoption rationale | Alternatives considered | Adoption trigger |
|---|---|---|---|---|---|---|
| Verification core | Rust | MSRV 1.88 (`rust-version` in Cargo.toml) | Pure, safe, deterministic verification without a runtime | Memory safety without a GC; `unsafe_code = "forbid"` as a workspace lint; no data races; strong type system makes incorrect state unrepresentable | Go (lacks exact decimal in stdlib), Python (GIL, packaging), TypeScript (harder to forbid unsafe arithmetic) | Decided at project start |
| CLI adapter | Rust | Same workspace | File I/O, argument parsing, exit codes | Same crate; keeping it in the workspace avoids a cross-language boundary for a thin adapter | Standalone binary in another language | Decided at project start |
| Exact decimal arithmetic | `rust_decimal` 1.43.0 | Locked (Cargo.lock) | Quantities, monetary amounts, conversion factors | 28-digit fixed-point Decimal; no floating-point rounding; `from_str_exact` preserves precision; well-maintained; pure Rust | `bigdecimal` (heavier), `f64` (rejected: not exact), custom BCD (custom crypto rule applies) | Decided at project start |
| JSON serialization | `serde` 1.0.229 + `serde_json` 1.0.154 | Locked | Contract deserialization, report serialization | De-facto Rust standard; `deny_unknown_fields` enforced; custom visitor detects duplicate keys and rejects floats | `simd-json` (not needed at current scale), `json5` (not standard) | Decided at project start |
| Property testing | `proptest` (requirement 1.8.0; 1.12.0 in Cargo.lock) | Dev-only | Randomized testing of parsers and aggregation | Shrinkable counterexamples; deterministic seeds; pure Rust | `quickcheck` (less ergonomic shrinking), manual fuzz corpus | Decided at project start |

## Dependency review (2026-12-03)

Facts read from `Cargo.lock`, `cargo metadata` and `cargo tree` on this checkout. "Not verified" marks what could not be checked offline.

| Direct dependency | Version (locked) | License | Used for | Alternative | Removal |
|---|---|---|---|---|---|
| `rust_decimal` | 1.43.0 | MIT | Exact decimal numbers; 3 source files | `bigdecimal` (arbitrary precision, heavier); custom code (not worth the risk) | Not recommended: it is the core of exactness. Its operators round silently, so the engine uses `decimal::exact_mul` instead |
| `serde` | 1.0.229 | MIT OR Apache-2.0 | Contract deserialization and report serialization; 12 source files | None sensible | Not recommended |
| `serde_json` | 1.0.154 | MIT OR Apache-2.0 | JSON parsing (behind a strict visitor) and report output; 9 source files | `simd-json` (not needed at this size) | Not recommended |
| `proptest` (dev only) | 1.12.0 | MIT OR Apache-2.0 | Property tests | `quickcheck` | Possible, with loss of shrinking |

- Runtime dependency packages of the core crate: 14 (`arrayvec`, `itoa`, `memchr`, `num-traits`, `proc-macro2`, `quote`, `rust_decimal`, `serde`, `serde_core`, `serde_derive`, `serde_json`, `syn`, `unicode-ident`, `zmij`; the three macro crates are compile-time only). The lockfile holds 77 external packages; the other 63 are in the `proptest` tree and are not shipped.
- The CLI crate depends only on the core crate. The core crate does not depend on the CLI (`cargo tree -p meaningproof-core -e normal` lists no `meaningproof-cli`).
- Advisories: no advisory for any of the 77 packages in the OSV database on 2026-12-03 (a different tool and data source from `cargo audit`). `cargo audit` and `cargo deny` pass in CI on `main`; they are not installed locally.
- Licenses: no package outside the `deny.toml` allowlist, by a local check of `cargo metadata`; `cargo deny` checks the same in CI.
- Maintenance status, release cadence and bus factor of each crate: Not verified.
- Removed on 2026-12-03: the duplicate `serde_json` entry in the core crate's `[dev-dependencies]` (it is already a normal dependency). `Cargo.lock` did not change. No dependency was added or updated.

### Toolchain and reproducibility

- Declared minimum supported Rust version: 1.88 (`rust-version` in `Cargo.toml`). The CI job `Test (minimum supported Rust)` runs the tests with it; that is the evidence, and it was not repeated locally.
- Toolchain used for the local checks recorded in this repository on 2026-12-03: stable `cargo 1.100.1`, `rustc 1.100.1`, `clippy 0.1.100`, `rustfmt 1.11.0` on macOS x86_64.
- `Cargo.lock` is committed and every CI command uses `--locked`. There is no `rust-toolchain.toml`, so CI and release builds use the `stable` channel as it is on the day (decision D-05 in the [risk register](../security/SECURITY_RISK_REGISTER.md)). Build reproducibility has not been tested and is not claimed.

## Build and developer tooling

| Tool | Purpose | Enforcement | Notes |
|---|---|---|---|
| `rustfmt` (workspace edition 2021) | Formatting | `cargo fmt --all --check` in CI | No custom config; default style |
| `clippy` | Lints | `cargo clippy --locked --all-targets -- -D warnings` in CI | `unwrap_used`, `expect_used`, `panic` denied at workspace level in `Cargo.toml` |
| `unsafe_code = "forbid"` | No unsafe | Workspace lint; caught at compile time | Encoded in `[workspace.lints.rust]` |
| `Cargo.lock` | Dependency pinning | Committed; `--locked` in all CI commands | Ensures reproducible builds |
| `cargo-deny` 0.22.2 | License and advisory checking | `security.yml` workflow | `deny.toml` encodes the license allowlist; not yet run in CI |
| `cargo-audit` 0.23.0 | Known-vulnerability scanning | `security.yml` workflow | Not yet run in CI |
| CodeQL | Static analysis (SAST) | `codeql.yml` workflow | Build mode `none` (interpreted scan); not yet run |
| Dependabot | Automated dependency PRs | `.github/dependabot.yml` | Weekly cadence for Cargo and GitHub Actions |

## CI and automation

| Workflow | Trigger | Jobs | Status |
|---|---|---|---|
| `ci.yml` | Pull request, push to `main`, weekly schedule, manual | fmt, clippy, rustdoc, workflow script tests (`scripts/test-scripts.sh`), test (ubuntu), test (macos: push, schedule and manual only), msrv, dco (pull requests; validator taken from the base branch), ci-success (decided by `scripts/ci-aggregate.sh`; does not include macos) | Run on GitHub (pull request 9 and `main` run 24): script tests, aggregation script and the base-branch checkout in the DCO job. The fail-closed DCO validator judged pull request 10 |
| `security.yml` | Push, PR, weekly schedule, manual | cargo-audit, cargo-deny, dependency-review (pull requests) | Run on GitHub |
| `codeql.yml` | Push, PR, weekly | CodeQL rust | Run on GitHub; fork pull request behavior unverified |
| `release.yml` | Tag `v*` (coarse glob) | tag validation (`scripts/check-release-tag.sh`), test, build (linux, macos), attest, draft-release | Written; never run |

Workflow token permissions and other repository settings: see [the settings checklist](../governance/GITHUB_SETTINGS_CHECKLIST.md) and the [CI/CD audit](../security/CI_CD_FORENSIC_AUDIT.md).

## Data and wire formats

| Format | Standard | Use | Rationale | Limitations |
|---|---|---|---|---|
| JSON | ECMA-404, RFC 8259 | Contract, source, target, report | Universal; human-readable; sufficient for the current scope | No schema file yet; maximum accepted nesting depth 127 (`serde_json` recursion limit) |
| JSON Pointer | RFC 6901 | Field locations in contracts | Standard; unambiguous path syntax | No query language; locates one value at a time |
| Decimal string | `-?(0|[1-9][0-9]*)(\.[0-9]+)?` | Quantities in data | Exact representation; no float ambiguity | Custom format; not a named standard |
| Semantic contract | `meaningproof.semantic-contract` v0.1.0 | Rule declarations | Defined in `docs/design/MVP_CONTRACT_AND_REPORT.md` | No JSON Schema file; Rust types are the only machine-readable definition |
| Verification report | `meaningproof.verification-report` v0.1.0 | Verification results | Deterministic serialization; fixed field order | No JSON Schema file |

**Canonicalization note.** The report is serialized with `serde_json::to_string_pretty` with field order determined by struct definition order. This is deterministic within a single build but is not a named canonicalization standard. RFC 8785 (JCS) is a candidate for a future proof layer but has not been adopted. CBOR (RFC 8949) is not used.

**Numeric precision.** Decimal quantities use `rust_decimal`'s 96-bit fixed-point representation: a scale of at most 28 and a coefficient of at most 2^96 - 1. Values outside this range are rejected, never rounded; products are computed exactly in 256-bit integer arithmetic (ADR-0006). This is not a claim of UCUM compliance.

**Currency codes.** Currency fields must be three uppercase ASCII letters. ISO 4217 membership is not checked. Minor-unit exponents are declared in the contract, not derived from a registry.

## Standards evaluated

Recorded status: Adopted, Evaluated (informed a decision), Deferred (candidate for a future phase), Rejected. The Adopted and Deferred assignments below are the maintainer's current position, newly recorded on 2026-12-02; no formal evaluation per standard has been written.

| Standard | Status | Decision |
|---|---|---|
| RFC 8259 JSON | Adopted | Baseline input format (the parser is stricter than RFC 8259: it rejects duplicate keys and non-integer numbers) |
| RFC 6901 JSON Pointer | Adopted | Field addressing in contracts |
| RFC 8785 JCS | Deferred | Candidate for canonicalization in a future proof layer |
| RFC 8949 CBOR | Deferred | May replace JSON in a proof envelope; not needed now |
| UCUM | Deferred | Unit registry; deferred pending practitioner validation of whether declared factors suffice |
| ISO 4217 | Deferred | Currency registry; format check only today |
| ISO 8601 | Not applicable | No timestamps in the verification core |
| RFC 3161 | Deferred | Trusted timestamp for a future proof layer |
| W3C PROV-O | Deferred | Provenance vocabulary; relevant to a future evidence layer |
| IETF SCITT (RFC 9943) | Deferred | Signed statement container; relevant to proof layer |
| in-toto | Deferred | Supply-chain provenance attestation; overlaps proof layer |
| GS1 | Evaluated | GTIN and GPC code-list validation not implemented; not claimed |
| JSON Schema 2020-12 | Deferred | Contract and report schemas; baseline chosen, file not yet written |
| NIST ML-DSA / SLH-DSA | Deferred | Post-quantum signatures; not in scope until a signing layer is designed |

## Future technology policy

The following technologies are under evaluation for future phases. None is authorized. Each requires an ADR before implementation.

| Candidate | Purpose | Adoption trigger |
|---|---|---|
| TypeScript | First independent verifier for interoperability testing | After the protocol specification is published and test vectors are available |
| Python SDK | Practitioner tooling (data engineers) | After practitioner validation confirms demand |
| Go SDK | Systems tooling | After TypeScript SDK is stable |
| PostgreSQL adapter | Hosted verification service | Only if a measured persistence requirement exists |
| SQLite embedded store | Audit-trail storage | Only if a measured persistence requirement exists |
| HTTP API | Remote verification endpoint | Only if network access is a confirmed requirement |
| UCUM implementation | Unit dimension checking | Pending ADR on declared-factor versus registry strategy |
| Signing library (ring or RustCrypto) | Cryptographic evidence layer | Only after the proof format is specified and reviewed |

Adding a framework, database, broker, cache or cloud service without a documented and measured need is prohibited by the architecture rules.
