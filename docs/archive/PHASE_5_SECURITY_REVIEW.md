# Phase 5 security review of the local verifier

Date: 2026-12-03. Scope: the Rust reference verifier and its command-line adapter as they exist in the working tree on `main` at `fe00984` (uncommitted changes included), and the repository's build and workflow configuration. This is a review by the author of much of the code, not an independent security audit. Nothing here claims that vulnerabilities are absent. Evidence labels: **RAN** (a command executed in this review), **READ** (code or configuration read), **NOT CHECKED**.

## A. What is being protected, and what is out of scope

MeaningProof 0.1.0 is a local, offline command-line tool. It reads three JSON files, runs no network code, keeps no state, stores nothing, holds no secrets, and has no users, accounts or privileges of its own (READ: `crates/meaningproof-core` performs no I/O; `crates/meaningproof-cli/src/main.rs` reads three files, prints a report, exits). It is not a service. Encryption, authentication, access control, network security and database isolation have **no object** in this system and none is added; adding them would be speculative architecture. If the verifier is ever embedded in a service, a new threat model is required first.

| Asset | Property to protect |
|---|---|
| The verification result | Integrity: a violated, unusable or undecidable rule is never reported as PASS; the same inputs give the same result |
| Input values (business data in contract, source, target) | Confidentiality in reports and logs: the default report contains no input-derived text |
| The machine running the tool | Availability: bounded CPU and memory for untrusted input |
| The build and the dependency set | Integrity of what is built from the repository |

## B. Trust boundaries and attack surfaces

| Surface | Trust | Notes |
|---|---|---|
| Contract, source, target bytes | **Untrusted** | The main attack surface: parser, validation, decimal arithmetic, error text |
| Command-line arguments | Chosen by the operator | Paths, `--max-input-bytes`, `--include-values` |
| Files named on the command line | Chosen by the operator | Followed through symlinks; special files are possible |
| The report on standard output | Consumer-trusted | May contain business data in full disclosure |
| Standard error | Operator | File paths and usage text only (READ, `main.rs`) |
| Dependencies at build time | Third-party code | 15 crates in the normal build tree (RAN: `cargo tree --locked --workspace --edges normal`): `rust_decimal`, `serde`, `serde_json` and their transitive crates; 77 registry crates in the full locked graph including test-only crates |
| Workflows and release | Repository maintainers and GitHub | Four workflows; the release workflow has never run |

## C. Threats and controls

| # | Threat | Control | Evidence |
|---|---|---|---|
| T1 | A violated or undecidable rule reported as PASS | Exact decimal arithmetic; no floating point; fail closed for unsupported, unknown and malformed input; aggregation FAIL > ERROR > INDETERMINATE > PASS; PASS only if every rule passed | RAN: 123 tests, including the property test of the exact product against an independent oracle (no incorrect PASS found), the aggregation test over every combination of up to four rules, and the adversarial suite |
| T2 | Silent rounding or overflow in arithmetic | Products are computed in 256-bit integer arithmetic and refused, never rounded, when not representable; no `unsafe`; no panic path | READ: `decimal.rs`; RAN: boundary and property tests; see the argument in section D |
| T3 | Resource exhaustion by size | Per-input byte limit (default 8 MiB, parameter); the CLI reads at most limit + 1 bytes | RAN: `/dev/zero` as source with a 1000-byte limit gives `INPUT_TOO_LARGE`; READ: `read_bounded` |
| T4 | Resource exhaustion by nesting | Depth 128 or more rejected (parser recursion limit) | RAN: `nesting.rs` (127 accepted, 128 rejected, 100 000 levels rejected without crashing) |
| T5 | Resource exhaustion by shape | Rule count at most 1000; unique ids; strict objects | RAN: `adversarial.rs`; measurements in section E |
| T6 | Disclosure of input values in errors and reports | Fixed message text per cause; input-derived text only in `detail` and values only in full disclosure; default is redacted | RAN: `error_disclosure.rs`, `redaction.rs`, the sentinel tests in `strict_contract.rs` and `stages.rs` (the envelope paths) |
| T7 | A half-understood contract treated as valid | Strict objects at every level; version read before structure; reserved kinds INDETERMINATE | RAN: `strict_contract.rs`, `stages.rs` |
| T8 | Parser differentials between implementations (the same bytes read differently) | Strict profile: duplicate names, lone surrogates and a byte order mark rejected; integer tokens only | RAN for the reference; the profile is not final (D-15) and other languages are not verified |
| T9 | Nondeterministic output | No clock, randomness, locale or hash-order dependence; results compared in the property and determinism tests | RAN: `properties.rs::verification_is_deterministic`, `finance_examples.rs`, `redaction.rs` |
| T10 | Unsafe code | `unsafe_code = "forbid"` for the workspace; clippy denies `unwrap`, `expect`, `panic` | READ: `Cargo.toml`; RAN: clippy with `-D warnings` |
| T11 | Vulnerable or malicious dependency | Lockfile committed; `--locked` in CI; `cargo-deny` and `cargo-audit` jobs in CI; Dependabot configured | READ. Local `cargo-deny` and `cargo-audit`: **not executed** (not installed). RAN: a query of the OSV database for all 77 registry crates at their locked versions returned no advisory. That is not a `cargo-audit` result and the OSV data was not cross-checked with RustSec |
| T12 | Workflow compromise or token abuse | Top-level `permissions: contents: read`; every action pinned by commit SHA; `persist-credentials: false` on every checkout (RAN: 13 of 13); fork pull request approval is a repository setting that was not re-verified in this session; the release job alone has `contents: write` and `id-token: write` | READ: all four workflows (RAN: grep of `uses:` shows 40-character SHAs only) |
| T13 | Secrets in the repository | None expected: no credentials are used by the tool; secret scanning and push protection are enabled on the repository (from the earlier audit, not re-verified in this session) | RAN: pattern scan over every changed and new file (private keys, cloud and token prefixes, `password` and `secret` assignments, e-mail addresses): no match |

## D. Review of the new arithmetic (`exact_mul`)

The product of two decimals is computed from two coefficients, each below 2^96, so the product is below 2^192; it is stored in four 64-bit limbs.

- `wide_mul`: each limb is below 2^64; in the inner loop a cell is `out + x*y + carry` and is at most (2^64 - 1) + (2^64 - 1)^2 + (2^64 - 1) = 2^128 - 1, so it fits in `u128`; the carry written to the next limb is below 2^64. No overflow is possible. (READ; the 400-case property test and the boundary tests agree with an independent digit-string oracle: RAN.)
- `wide_div10`: the remainder is below 10 and the quotient limb below 2^64. No overflow.
- The scale subtraction in the reduction loop is guarded by `scale == 0`; the scale sum is at most 56.
- The conversion to `Decimal` goes through `i128::try_from` and `try_from_i128_with_scale`, which fail instead of wrapping.
- Release builds do not check integer overflow; the above shows that none can occur in this code. This is a reasoning, not a proof checked by a tool.
- Not done: fuzzing. A fuzz target for `exact_mul` and for the parser would be the natural next control; it is not added because no fuzzing infrastructure exists and the property test covers the arithmetic.

## E. Resource measurements

Release build (`cargo build --release --locked`), macOS x86_64, one run each, 2026-12-03. Inputs of 8 MiB (the default limit), built by a script outside the repository. "User CPU" is the process's CPU time; wall time is not reported because the machine was busy with another build and the wall times were not representative.

| Input (8 MiB) | User CPU | Peak resident memory |
|---|---|---|
| Array of 4 million small integers (source only) | 0.78 s | 144 MB |
| Object with about 700 000 unique keys (source only) | 2.92 s | 94 MB |
| One 8 MiB string | 0.08 s | 35 MB |
| 127 nested arrays holding 4 million integers | 0.76 s | 149 MB |
| Wide array in both source and target | 1.76 s | 297 MB |
| Many-key object in both source and target | 6.94 s | 191 MB |

The memory is roughly 18 times the input size per input; two such inputs need about 300 MB. A debug build is much slower (the same many-key input took 15.8 s of CPU). These are acceptable for a local tool run by its operator and would not be acceptable as an unauthenticated service endpoint.

## F. Findings

| ID | Finding | Severity | Remediation | Status |
|---|---|---|---|---|
| S-1 | Memory about 18 times the input size and up to several seconds of CPU on adversarial inputs at the default 8 MiB limit | Low for a local tool; would be Medium in a service | Document it; optionally lower the default limit; a service would set its own limit. **Needs your approval to change the default** | Open |
| S-2 | No fuzzing of the parser, the contract validator or the arithmetic | Low (information) | Add `cargo-fuzz` targets when the specification is accepted; not before | Open, not started |
| S-3 | `cargo-deny` and `cargo-audit` were not run locally (the MSRV tests were, and passed) | Information | Exact commands in section G; CI runs both on every pull request | Open until CI runs on these changes |
| S-4 | The contract id and rule ids appear in redacted reports (by design: "contract content is treated as non-sensitive") | Information | Documented in the format document; revisit if contract ids can be sensitive | Accepted |
| S-5 | The JSON input profile is not final; behavior across other languages is not verified | Medium for interoperability, none for the reference | D-15; a conformance suite and a second implementation | Open |
| S-6 | Reproducible builds were not verified (no bit-for-bit comparison of two builds) | Information | Compare two clean builds in CI before a release; use `--locked` | Not checked |
| S-7 | The release workflow has never run; the `release` environment and a tag ruleset do not exist | Medium for release security, none today (no release) | Already recorded in the risk register (R-series); configure before the first tag | Open |
| S-8 | The CLI follows symlinks and opens whatever path it is given; a FIFO would block | Information | Operator-chosen paths; the read is bounded; nothing to fix | Accepted |
| S-9 | Parser and validator are the same author's work; no independent code review | Information | Independent review (D-20) | Open |

No finding of High or Critical severity was identified. That statement is limited to what was reviewed here and is not a claim that none exists.

## G. Checks not executed here, and how to run them

| Check | Why not run | Exact command | How CI covers it |
|---|---|---|---|
| `cargo deny check` | Tool not installed on this machine; installing it needs the network and build time and disk space this machine lacked | `cargo install --locked cargo-deny && cargo deny check` | The `Licenses, sources and bans (cargo-deny)` job in `security.yml` |
| `cargo audit` | Tool not installed | `cargo install --locked cargo-audit && cargo audit` | The `Dependency advisories (cargo-audit)` job |
| MSRV 1.88 build and tests | **Executed after the first version of this review**: `cargo +1.88.0 test --locked --workspace --all-features` gave 123 passed, 0 failed (local, not CI). Clippy and rustfmt were not run under 1.88 | `rustup toolchain install 1.88.0 --profile minimal && cargo +1.88.0 test --locked --workspace --all-features` | The minimum-Rust job in `ci.yml` |
| Windows | No Windows host | | Not covered by CI |
| Reproducible build comparison | Not attempted | Build twice in clean checkouts and compare the binary hashes | Not covered |

## H. Not applicable by design

Encryption at rest or in transit, authentication, authorization, session handling, network hardening, database isolation, key management: the tool has no data store, no network function, no accounts and no keys. Fingerprints, signatures and anchoring are planned and not implemented; they will need their own threat model (including canonicalization, which RFC 8785 would only partly address given the current input profile).
