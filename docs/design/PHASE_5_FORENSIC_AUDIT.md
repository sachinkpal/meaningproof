# Phase 5 forensic audit of the working tree

Date: 2026-12-03. Method: every statement below was checked by a command or by reading the file named, on this machine (macOS x86_64, Rust stable 1.100.1), against the working tree of branch `main`. Statements that were not verified say so. Nothing was committed, pushed, merged or tagged.

## 1. Verified repository state

| Item | Result | Evidence |
|---|---|---|
| Branch, HEAD, upstream | `main` at `fe00984`, equal to `origin/main` | `git branch -vv`, `git rev-parse HEAD origin/main` |
| Commits made in the previous phases | None. No tag (0), no stash (0) | `git tag`, `git stash list` |
| Remote | `origin` on GitHub, fetch and push the same URL | `git remote -v` |
| Tracked files modified | 16: `CHANGELOG.md`, `README.md`, four Rust sources, `docs/architecture/` (5 files), `docs/community/` (2 files), `docs/design/MVP_CONTRACT_AND_REPORT.md`, `docs/rfcs/0001-...`, `docs/security/SECURITY_RISK_REGISTER.md` (a log row for this review) | `git status --short` |
| Untracked files (not ignored) | 26 new files after this phase's additions, listed in the [commit readiness report](PHASE_5_COMMIT_READINESS.md), plus `docs/releases/` (one internal draft, kept untracked on purpose) | `git status --short` |
| Ignored files of relevance | Founder-private local files, `.DS_Store` and `target/` (all matched by `.gitignore`; their contents were not read into any tracked file) | `git status --ignored --short` |
| `Cargo.lock` | Unchanged since `fe00984`; no dependency was added | `git diff --quiet Cargo.lock` |
| Secrets, keys, tokens, e-mail addresses in changed and new files | None found | pattern scan over every changed and new file (38 at the time of the scan; re-run on the final 42 before commit) |
| Absolute local paths in tracked documentation | One was found (the repository path in the Phase 4 report) and removed | `grep` |

## 2. The reported status, verified

| Reported statement | Verified | Notes |
|---|---|---|
| Four approved semantic correction areas implemented | **Yes** (six decisions: D-3, D-4, D-14, D-17, D-21, D-22) | Diff of four source files: 173 insertions, 34 deletions at the time of the report |
| Decimal model M2 adopted in the implementation | **Yes**; it needed no code change. The reference already implements it | 3391 literals tested against the M2 predicate, 0 disagreements (probe, 2026-12-03) |
| Exact multiplication corrected | **Yes**: `exact_mul` multiplies in 256-bit arithmetic with a value-based test | 4058 operand pairs agree with the value-based rule; both counterexamples are permanent tests |
| Strict contract validation | **Yes** | `strict_contract.rs` (9 tests): all 14 object levels |
| Reserved rules reject unknown members | **Yes** | same file |
| Version validation precedes version-specific structure | **Yes** | `stages.rs` (15 tests) |
| Nesting depth 127 | **Yes** | `nesting.rs` (6 tests) |
| 40 new regression tests | **Yes at the time**; now 49 new tests (9 added in this phase) | per-file counts below |
| 114 tests passed, 0 failed | **Was true; now outdated.** Today: 123 passed, 0 failed | `cargo test --locked --workspace --all-features`, exit 0 |
| `cargo fmt --check` passed | **Re-verified today**, passed | |
| Clippy with `-D warnings` passed | **Re-verified today**, passed (with and without `--locked`) | |
| Duplicate error-report construction consolidated | **Yes**: `verify.rs::invalid_contract` is used by the envelope and the validation paths | `grep` |
| No commits, pushes, merges, tags or releases | **Yes** | see section 1 |

Per-file test counts, today (123): `cli` 5, `adversarial` 12, `aggregation` 4, `challenges` 4, `decimal_boundaries` 12, `error_disclosure` 6, `finance_examples` 6, `nesting` 6, `properties` 5, `redaction` 5, `report_format` 6, `rounding_and_exponent` 7, `semantics` 12, `stages` 15, `strict_contract` 9, `supply_chain` 9. The unit-test targets contain none.

## 3. Changes made in this phase

| File | Change | Reason |
|---|---|---|
| `crates/meaningproof-core/tests/rounding_and_exponent.rs` (new, 7 tests) | Ties for `half_even` and `half_up`, positive and negative; non-ties; the target is never rounded; scale 0 to 28 valid and 29 invalid; minor-unit exponent 0, 1, 2 and 18 with the largest coefficient, and 19 invalid | The Phase 3 numeric audit listed rounding and exponent boundaries as untested (good first issues 4 and part of D-18's evidence). Expectations from Python `decimal` and by hand |
| `crates/meaningproof-core/tests/decimal_boundaries.rs` | One test added: the case proptest shrank to when the property test first failed (`111263585747922.65639451587375 x 40960000`) | The regression is now preserved by an explicit test, independent of the seed file |
| `crates/meaningproof-core/tests/stages.rs` | One test added: envelope errors never echo contract text in a default report (format, version and member sentinels) | The envelope paths are new code that builds error text from contract content |
| `docs/specification/TRACEABILITY_MATRIX.md` | Regenerated with a status column in the vocabulary of this phase | Traceability |
| `docs/rfcs/0001-contract-and-report-compatibility.md`, `docs/design/CONFORMANCE_READINESS.md`, `docs/architecture/VERIFICATION_CASE_CATALOG.md`, `CHANGELOG.md`, `docs/architecture/decisions/ADR-0007-json-input-profile.md` | Statements that the implementation changes made outdated were updated or annotated | See section 5 |
| New: `docs/governance/FOUNDER_DECISION_PACKET.md`, `docs/security/PHASE_5_SECURITY_REVIEW.md`, `docs/design/PHASE_5_COMMIT_READINESS.md`, this report | Deliverables | |

No production code was changed in this phase. The code changes are those of Phase 4 plus the helper `invalid_contract` in `verify.rs` (a consolidation of two copies of one block).

## 4. Current architecture (as built)

Two crates in one Cargo workspace, 1701 lines of Rust source in total; the largest file is `contract.rs` (about 370 lines), so no file is a god file.

| Component | Responsibility |
|---|---|
| `meaningproof-core` | `verify(contract, source, target, options) -> Report`: strict JSON parsing (`json.rs`), contract model, envelope check and validation (`contract.rs`), exact decimals (`decimal.rs`), rule evaluation by kind (`evaluate/identity.rs`, `monetary.rs`, `quantity.rs`, `presence.rs`), outcomes and aggregation (`outcome.rs`), report and errors (`report.rs`, `error.rs`), the driver (`verify.rs`). No I/O, no clock, no randomness, no global state |
| `meaningproof-cli` | Reads three files with a bounded read, calls the core, prints the report, maps the outcome to the exit code |

Dependencies (normal build): `rust_decimal`, `serde`, `serde_json` and their transitive crates, 15 in all. `unsafe_code` is forbidden. Dependency direction: the CLI depends on the core; the core depends on no adapter. The decimal limits, the depth limit and the rule-count limit are named constants or parser limits, documented in the specification.

## 5. Documentation inconsistencies and outdated claims

Found by searching the documents for statements about behavior, test counts and limits; corrected only where the current evidence supports the correction.

| Statement | Where | Action |
|---|---|---|
| Reserved kinds "ignore other members"; unknown members rejected in three rule kinds only | `docs/rfcs/0001-contract-and-report-compatibility.md` (a draft table of "behavior today") | Annotated with the 2026-12-03 update (D-17, D-21, D-4) |
| `G-11` "only `id` is read" | `docs/design/CONFORMANCE_READINESS.md` (a dated analysis) | Header note that the analysis predates the resolutions |
| "66 tests passed" | `docs/architecture/VERIFICATION_CASE_CATALOG.md` | Historical; annotated with the 2026-12-03 local count and the fact that the catalogue was not extended |
| "66 tests" (2026-12-02), "55 tests" (MSRV, 2026-12-02), "74 tests ... on GitHub" (CI run) | `USE_CASE_CATALOG.md`, `MVP_CONTRACT_AND_REPORT.md`, `MVP_ACCEPTANCE_AND_PILOT.md`, `SECURITY_RISK_REGISTER.md` | **Left unchanged**: they are dated evidence of earlier runs and are labeled with their dates, not current claims. The CI-verified result (74 tests on the merge of 2026-12-03) must not be replaced by a local number |
| "28 significant digits", "depth 128", "unknown members rejected" without exceptions | MVP document, ADR-0002, ADR-0005, technology stack, diagrams, README | Corrected in Phase 4 (verified again today by search: no remaining current-state occurrence) |
| 74 tests, "28 significant" | A private launch-draft file kept outside version control | Not a tracked document; not touched |
| Spec text "the reference implementation checks structure first" | `GAP_RESOLUTION_REGISTER.md` (G-05, as the finding at the time) | Retained as historical; the entry carries a status line after implementation |

**Evidence classes used in documents** (and not to be mixed): *historical* results (dated, earlier runs), *current local* results (this machine, 2026-12-03, uncommitted tree), *CI-verified* results (GitHub, merged commits only; the latest is the run on `fe00984`, which does not include these changes), *proposed* capabilities, *implemented* capabilities, *independently reviewed* capabilities (**none**).

No document claims conformance with GS1, UCUM, I-JSON, RFC 8785 or any other standard; the standards register says so for each. No document uses the prohibited marketing terms (search over tracked files, 2026-12-03: no match).

## 6. Security observations

See the [security review](../security/PHASE_5_SECURITY_REVIEW.md). In short: no High or Critical finding in what was reviewed; one low-severity resource finding (memory about 18 times input size), no fuzzing, `cargo-deny` and `cargo-audit` not run locally (the MSRV 1.88 tests did pass locally; an OSV query of all 77 locked crates found no advisory), release workflow never run.

## 7. Build and test evidence

| Command (repository root) | Result |
|---|---|
| `cargo fmt --all -- --check` | Passed |
| `cargo clippy --locked --workspace --all-targets --all-features -- -D warnings` | Passed, no warnings |
| `cargo test --locked --workspace --all-features` | 123 passed, 0 failed, 0 ignored |
| `cargo build --locked --workspace --all-features` | Passed |
| `cargo build --release --locked -p meaningproof-cli` | Passed (used for the resource measurements) |
| `RUSTDOCFLAGS="-D warnings" cargo doc --locked --no-deps` (a CI step) | Passed |
| `sh scripts/test-scripts.sh` | 52 checks, 0 failed |
| `cargo deny check`, `cargo audit` | **Not executed**: not installed here |
| `cargo +1.88.0 test --locked --workspace --all-features` (the declared MSRV; toolchain 1.88.0 installed with `rustup toolchain install 1.88.0 --profile minimal`, separate target directory) | **Passed**: 123 passed, 0 failed, exit 0. Local result, not CI. Formatting and clippy were not run under 1.88 |
| Windows | Not tested |

These are local results, not CI results.

## 8. Remaining technical risks

1. No independent review of any rule, test expectation or document; all expectations were written by the author of the implementation.
2. The specification is a draft with open decisions (D-13, D-15, D-16, D-18, D-19, D-20).
3. The JSON profile is not final; parser behavior in other languages is unverified (JavaScript and Go tools absent here).
4. The contract and report JSON Schemas do not exist.
5. CI has not run on these changes: `cargo-deny`, `cargo-audit` and macOS results are pending (the MSRV 1.88 tests passed locally; CI will repeat them).
6. The release path is untested (no tag, no `release` environment).
7. Resource use is bounded but high relative to input size (security review S-1).

## 9. Actions requiring founder approval

All are in the [decision packet](../governance/FOUNDER_DECISION_PACKET.md): D-13, D-15, D-16, D-18, D-19, D-20, D-10 to D-12, D-6 and the examples question of D-7; and the unnumbered items (commit grouping and signed commits, the proptest regression file, the resource finding, the internal draft in `docs/releases/`). Nothing was done that needs approval.
