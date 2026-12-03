# Phase 5 commit readiness

Date: 2026-12-03, updated in Phase 6 for the new community files and the public case list. Nothing was committed, signed, pushed or merged, and no pull request was opened. This report prepares the signed commits and the pull request that **you** will make. It also contains the change inventory, the conformance roadmap and the classification of future requirements.

## 1. Review of the complete working tree

| Check | Result |
|---|---|
| Changed or new files (excluding the internal draft) | 50 (19 modified, 31 new), grouped in section 3 |
| Unrelated changes | None found: every changed file belongs to one of the six groups |
| Generated files | None committed. `target/` is ignored. The only generated artifact in the tree is the proptest seed file (policy below) |
| Temporary files | None in the tree. Probe scripts, measurement inputs and a scratch Rust project were written outside the repository (`/tmp`, `/var/folders`) and are not part of any commit |
| Ignored founder-private files | Local private files and `.DS_Store` are ignored by `.gitignore`; none is staged by the commands below, and no tracked file refers to them (searched) |
| Secrets, keys, tokens, e-mail addresses | None (pattern scan, 2026-12-03) |
| Release artifacts | None: no tag, no release build is tracked (`target/release` is ignored) |
| Untracked internal draft | `docs/releases/DRAFT-public-alpha.md`: **leave untracked**; the commands below do not stage it |
| Regression seed file | `crates/meaningproof-core/tests/decimal_boundaries.proptest-regressions`: **track it** (recommendation, decision pending in the packet): small, deterministic, replayed on each run; its case is also an explicit test, so the regression survives if the file is removed later |
| Local checks | `cargo fmt --check` passed; clippy `-D warnings` passed; 125 tests passed; `cargo doc` passed; `scripts/test-scripts.sh` 52 checks passed (details in the forensic audit). MSRV 1.88: `cargo +1.88.0 test --locked --workspace --all-features` passed, 123 tests (local, run before the two case-list tests were added). `cargo-deny` and `cargo-audit`: not run here |

## 2. Before you commit

```sh
git status --short                      # expect the 50 files below plus docs/releases/
cargo fmt --all -- --check
cargo clippy --locked --workspace --all-targets --all-features -- -D warnings
cargo test --locked --workspace --all-features   # expect 125 passed, 0 failed
RUSTDOCFLAGS="-D warnings" cargo doc --locked --no-deps
sh scripts/test-scripts.sh                        # expect 52 checks, 0 failed
```

Rules from the project (`CONTRIBUTING.md`): the message is `<Action> <specific subject>`, simple English, no trailing period; each commit carries a `Signed-off-by` line (`-s`); you sign with your key (`-S`). **Do not add a co-author or generated-by line**: the project rules forbid tool identity in commits.

## 3. Recommended sequence: one branch, six signed commits

One pull request keeps the code, the tests and the documents that describe them consistent; the repository allows squash merges only, so the six commits are for review and the squashed commit is what lands. If you prefer smaller reviews, groups 1 to 3 can go first as one pull request and groups 4 to 6 as a second; group 3 and the README edit then need `git add -p` for the README (its limits line belongs to group 3, its documentation row to group 6).

```sh
git switch -c fix/exact-products-and-strict-contracts
```

### Commit 1: Semantic corrections (code)

Files (4):

- `crates/meaningproof-core/src/contract.rs` (modified)
- `crates/meaningproof-core/src/decimal.rs` (modified)
- `crates/meaningproof-core/src/evaluate/monetary.rs` (modified)
- `crates/meaningproof-core/src/verify.rs` (modified)

```sh
git add crates/meaningproof-core/src/contract.rs \
  crates/meaningproof-core/src/decimal.rs \
  crates/meaningproof-core/src/evaluate/monetary.rs \
  crates/meaningproof-core/src/verify.rs
git commit -S -s \
  -m "Fix exact products, strict contract objects and the contract stage order" \
  -m "Decisions D-3, D-4, D-17, D-21 and D-22." \
  -m "exact_mul multiplies in 256-bit arithmetic and refuses a product only when it is not representable; rounding and representation reject unknown members; reserved rules accept exactly kind and id; the envelope (format, then version) is read before the contract structure."
```

### Commit 2: Regression tests and the public case list

Files (8):

- `crates/meaningproof-core/tests/challenges.rs` (modified)
- `crates/meaningproof-core/tests/decimal_boundaries.proptest-regressions`
- `crates/meaningproof-core/tests/decimal_boundaries.rs`
- `crates/meaningproof-core/tests/nesting.rs`
- `crates/meaningproof-core/tests/rounding_and_exponent.rs`
- `crates/meaningproof-core/tests/stages.rs`
- `crates/meaningproof-core/tests/strict_contract.rs`
- `examples/challenges/cases.json`

```sh
git add crates/meaningproof-core/tests/challenges.rs \
  crates/meaningproof-core/tests/decimal_boundaries.proptest-regressions \
  crates/meaningproof-core/tests/decimal_boundaries.rs \
  crates/meaningproof-core/tests/nesting.rs \
  crates/meaningproof-core/tests/rounding_and_exponent.rs \
  crates/meaningproof-core/tests/stages.rs \
  crates/meaningproof-core/tests/strict_contract.rs \
  examples/challenges/cases.json
git commit -S -s \
  -m "Add regression tests for decimals, strict objects, stages, nesting and rounding, and the public case list" \
  -m "Tests for decimal boundaries and exact products (with a property test against independent arithmetic), strict contract objects, the stage order, nesting depth, rounding ties and the minor-unit exponent range." \
  -m "Adds examples/challenges/cases.json, the public list of 33 challenge cases, and tests that keep it in step with the reference. Includes the proptest seed file written when the property test failed against the previous implementation."
```

### Commit 3: Corrections to existing documents

Files (9):

- `CHANGELOG.md` (modified)
- `README.md` (modified)
- `docs/architecture/ARCHITECTURE_DIAGRAMS.md` (modified)
- `docs/architecture/TECHNOLOGY_STACK.md` (modified)
- `docs/architecture/VERIFICATION_CASE_CATALOG.md` (modified)
- `docs/architecture/decisions/ADR-0002-exact-decimal-no-float.md` (modified)
- `docs/architecture/decisions/ADR-0005-json-strict-parsing.md` (modified)
- `docs/design/MVP_CONTRACT_AND_REPORT.md` (modified)
- `docs/architecture/decisions/ADR-0006-decimal-semantics.md`

```sh
git add CHANGELOG.md \
  README.md \
  docs/architecture/ARCHITECTURE_DIAGRAMS.md \
  docs/architecture/TECHNOLOGY_STACK.md \
  docs/architecture/VERIFICATION_CASE_CATALOG.md \
  docs/architecture/decisions/ADR-0002-exact-decimal-no-float.md \
  docs/architecture/decisions/ADR-0005-json-strict-parsing.md \
  docs/design/MVP_CONTRACT_AND_REPORT.md \
  docs/architecture/decisions/ADR-0006-decimal-semantics.md
git commit -S -s \
  -m "Correct decimal, depth and unknown member statements in the documents" \
  -m "Decimals are limited by a scale of 28 and a coefficient of 2^96 - 1, not by 28 significant digits; the deepest accepted nesting is 127; every contract object is strict." \
  -m "Adds the changelog entries, including the incompatible changes."
```

### Commit 4: Protocol specification draft, decision records and standards register

Files (10):

- `docs/rfcs/0001-contract-and-report-compatibility.md` (modified)
- `docs/architecture/decisions/ADR-0007-json-input-profile.md`
- `docs/design/CONFORMANCE_READINESS.md`
- `docs/rfcs/0002-conformance-framework.md`
- `docs/specification/CONTRACT_STRICTNESS_REVIEW.md`
- `docs/specification/GAP_RESOLUTION_REGISTER.md`
- `docs/specification/OBSERVED_BEHAVIOR_CLASSIFICATION.md`
- `docs/specification/PROTOCOL_SPECIFICATION.md`
- `docs/specification/TRACEABILITY_MATRIX.md`
- `docs/standards/STANDARDS_REGISTER.md`

```sh
git add docs/rfcs/0001-contract-and-report-compatibility.md \
  docs/architecture/decisions/ADR-0007-json-input-profile.md \
  docs/design/CONFORMANCE_READINESS.md \
  docs/rfcs/0002-conformance-framework.md \
  docs/specification/CONTRACT_STRICTNESS_REVIEW.md \
  docs/specification/GAP_RESOLUTION_REGISTER.md \
  docs/specification/OBSERVED_BEHAVIOR_CLASSIFICATION.md \
  docs/specification/PROTOCOL_SPECIFICATION.md \
  docs/specification/TRACEABILITY_MATRIX.md \
  docs/standards/STANDARDS_REGISTER.md
git commit -S -s \
  -m "Add the protocol specification draft, decision records and standards register" \
  -m "Draft specification with numbered requirements, gap resolution register, classification of observed behavior, strictness review, traceability matrix, ADR-0006 and ADR-0007, standards register, RFC 0002, an annotation of RFC 0001, and the conformance readiness analysis." \
  -m "Drafts only; nothing is normative until accepted."
```

### Commit 5: Decision packet, security review and phase reports

Files (7):

- `docs/security/SECURITY_RISK_REGISTER.md` (modified)
- `docs/design/PHASE_4_IMPLEMENTATION_REPORT.md`
- `docs/design/PHASE_5_COMMIT_READINESS.md`
- `docs/design/PHASE_5_FORENSIC_AUDIT.md`
- `docs/governance/FOUNDER_DECISION_PACKET.md`
- `docs/governance/SPECIFICATION_LICENSING_AND_REVIEW.md`
- `docs/security/PHASE_5_SECURITY_REVIEW.md`

```sh
git add docs/security/SECURITY_RISK_REGISTER.md \
  docs/design/PHASE_4_IMPLEMENTATION_REPORT.md \
  docs/design/PHASE_5_COMMIT_READINESS.md \
  docs/design/PHASE_5_FORENSIC_AUDIT.md \
  docs/governance/FOUNDER_DECISION_PACKET.md \
  docs/governance/SPECIFICATION_LICENSING_AND_REVIEW.md \
  docs/security/PHASE_5_SECURITY_REVIEW.md
git commit -S -s \
  -m "Add the decision packet, security review and phase reports" \
  -m "The founder decision packet, the licensing and review proposal (no license selected), the security review, and the reports of phases 4 and 5."
```

### Commit 6: Community pages, challenges, issue forms and contributor documents

Files (12):

- `CONTRIBUTING.md` (modified)
- `docs/community/COMMUNITY_GUIDE.md` (modified)
- `docs/community/GOOD_FIRST_ISSUES.md` (modified)
- `docs/community/VERIFICATION_CHALLENGES.md` (modified)
- `.github/ISSUE_TEMPLATE/independent_implementation.yml`
- `.github/ISSUE_TEMPLATE/protocol_clarification.yml`
- `docs/community/COMMUNITY_READINESS_AUDIT.md`
- `docs/community/EXECUTION_REPORT.md`
- `docs/community/FAQ.md`
- `docs/community/INDEPENDENT_IMPLEMENTATIONS.md`
- `docs/community/MEANINGPROOF_IN_60_SECONDS.md`
- `docs/community/WHY_MEANINGPROOF.md`

```sh
git add CONTRIBUTING.md \
  docs/community/COMMUNITY_GUIDE.md \
  docs/community/GOOD_FIRST_ISSUES.md \
  docs/community/VERIFICATION_CHALLENGES.md \
  .github/ISSUE_TEMPLATE/independent_implementation.yml \
  .github/ISSUE_TEMPLATE/protocol_clarification.yml \
  docs/community/COMMUNITY_READINESS_AUDIT.md \
  docs/community/EXECUTION_REPORT.md \
  docs/community/FAQ.md \
  docs/community/INDEPENDENT_IMPLEMENTATIONS.md \
  docs/community/MEANINGPROOF_IN_60_SECONDS.md \
  docs/community/WHY_MEANINGPROOF.md
git commit -S -s \
  -m "Add community pages, challenge cases, issue forms and the independent implementation guide" \
  -m "Introduction pages, the FAQ, the independent implementation guide, the readiness audit and execution report, updated good first issues, two new issue forms and three tool-independent challenges; no announcement is made."
```

After the last commit: `git status --short` should list only `docs/releases/`.

## 4. Expected checks and the pull request

```sh
git push -u origin fix/exact-products-and-strict-contracts
gh pr create --base main --title "Fix exact products, strict contract objects and the contract stage order" \
  --body-file <your description>
```

Content of the description (the pull request template asks for it): the six approved decisions (D-3, D-4, D-14, D-17, D-21, D-22) and where each is recorded; the incompatible changes (they are in `CHANGELOG.md`, section "Fixed"); the evidence (125 local tests; the new tests failed against the previous implementation before the change, 13 of 40); the checks not run locally; the statement that the specification and decision records are drafts and that no document is independently reviewed; the classification of the change under `docs/security/PR_GOVERNANCE_POLICY.md` (it changes semantic behavior and protocol documents).

Required checks on the pull request (rulesets `main-checks` and `main-protection`): `CI success`, `Dependency advisories (cargo-audit)`, `Licenses, sources and bans (cargo-deny)`, `Dependency review`. CodeQL and the DCO job also run. The checks this machine could not run are `cargo-deny`, `cargo-audit` and the macOS job (which runs on pushes to `main`, not on pull requests); the minimum-Rust (1.88) tests did pass locally and the CI job will repeat them. The review requirement is yours to satisfy under your ruleset; this report does not suggest bypassing anything.

## 5. Change inventory

| File | Status | Group |
|---|---|---|
| `crates/meaningproof-core/src/contract.rs` | modified | 1 |
| `crates/meaningproof-core/src/decimal.rs` | modified | 1 |
| `crates/meaningproof-core/src/evaluate/monetary.rs` | modified | 1 |
| `crates/meaningproof-core/src/verify.rs` | modified | 1 |
| `crates/meaningproof-core/tests/challenges.rs` | modified | 2 |
| `crates/meaningproof-core/tests/decimal_boundaries.proptest-regressions` | new | 2 |
| `crates/meaningproof-core/tests/decimal_boundaries.rs` | new | 2 |
| `crates/meaningproof-core/tests/nesting.rs` | new | 2 |
| `crates/meaningproof-core/tests/rounding_and_exponent.rs` | new | 2 |
| `crates/meaningproof-core/tests/stages.rs` | new | 2 |
| `crates/meaningproof-core/tests/strict_contract.rs` | new | 2 |
| `examples/challenges/cases.json` | new | 2 |
| `CHANGELOG.md` | modified | 3 |
| `README.md` | modified | 3 |
| `docs/architecture/ARCHITECTURE_DIAGRAMS.md` | modified | 3 |
| `docs/architecture/TECHNOLOGY_STACK.md` | modified | 3 |
| `docs/architecture/VERIFICATION_CASE_CATALOG.md` | modified | 3 |
| `docs/architecture/decisions/ADR-0002-exact-decimal-no-float.md` | modified | 3 |
| `docs/architecture/decisions/ADR-0005-json-strict-parsing.md` | modified | 3 |
| `docs/design/MVP_CONTRACT_AND_REPORT.md` | modified | 3 |
| `docs/architecture/decisions/ADR-0006-decimal-semantics.md` | new | 3 |
| `docs/rfcs/0001-contract-and-report-compatibility.md` | modified | 4 |
| `docs/architecture/decisions/ADR-0007-json-input-profile.md` | new | 4 |
| `docs/design/CONFORMANCE_READINESS.md` | new | 4 |
| `docs/rfcs/0002-conformance-framework.md` | new | 4 |
| `docs/specification/CONTRACT_STRICTNESS_REVIEW.md` | new | 4 |
| `docs/specification/GAP_RESOLUTION_REGISTER.md` | new | 4 |
| `docs/specification/OBSERVED_BEHAVIOR_CLASSIFICATION.md` | new | 4 |
| `docs/specification/PROTOCOL_SPECIFICATION.md` | new | 4 |
| `docs/specification/TRACEABILITY_MATRIX.md` | new | 4 |
| `docs/standards/STANDARDS_REGISTER.md` | new | 4 |
| `docs/security/SECURITY_RISK_REGISTER.md` | modified | 5 |
| `docs/design/PHASE_4_IMPLEMENTATION_REPORT.md` | new | 5 |
| `docs/design/PHASE_5_COMMIT_READINESS.md` | new | 5 |
| `docs/design/PHASE_5_FORENSIC_AUDIT.md` | new | 5 |
| `docs/governance/FOUNDER_DECISION_PACKET.md` | new | 5 |
| `docs/governance/SPECIFICATION_LICENSING_AND_REVIEW.md` | new | 5 |
| `docs/security/PHASE_5_SECURITY_REVIEW.md` | new | 5 |
| `CONTRIBUTING.md` | modified | 6 |
| `docs/community/COMMUNITY_GUIDE.md` | modified | 6 |
| `docs/community/GOOD_FIRST_ISSUES.md` | modified | 6 |
| `docs/community/VERIFICATION_CHALLENGES.md` | modified | 6 |
| `.github/ISSUE_TEMPLATE/independent_implementation.yml` | new | 6 |
| `.github/ISSUE_TEMPLATE/protocol_clarification.yml` | new | 6 |
| `docs/community/COMMUNITY_READINESS_AUDIT.md` | new | 6 |
| `docs/community/EXECUTION_REPORT.md` | new | 6 |
| `docs/community/FAQ.md` | new | 6 |
| `docs/community/INDEPENDENT_IMPLEMENTATIONS.md` | new | 6 |
| `docs/community/MEANINGPROOF_IN_60_SECONDS.md` | new | 6 |
| `docs/community/WHY_MEANINGPROOF.md` | new | 6 |

## 6. Conformance roadmap (next milestones; none implemented)

The Rust tests are **not** a conformance suite: their expectations come from the implementation's author and they are written in Rust. Conformance needs a specification that stands alone, vectors that stand alone, and a reviewer who is not the author. The sequence, with the exit condition of each step, is also in [RFC 0002](../rfcs/0002-conformance-framework.md):

| Step | Work | Exit condition | Depends on |
|---|---|---|---|
| 1 | Commit and run CI on the current changes | CI green on the pull request, including `cargo-deny`, `cargo-audit`, MSRV, macOS | Your signed commits |
| 2 | Decide D-13, D-15, D-16, D-18, D-19, D-20 | Decisions recorded in a reviewed change | The decision packet |
| 3 | Finalize the normative specification | No requirement marked X or P without a decision; no open gap that blocks a family of vectors | Step 2 |
| 4 | Resolve the JSON profile | D-15 decided; if approved, noncharacters rejected with a test | Step 2 |
| 5 | Write the contract and report JSON Schemas (2020-12) | The schemas validate every shipped example and agree with the requirements | Step 3 |
| 6 | Independent review of the normative requirements | At least one blind review of a family (RFC 0002, section 8); disagreements adjudicated in the open | D-20 |
| 7 | Derive the first conformance vectors in `conformance/` | Each vector cites a settled requirement, one defect per rule, a recorded derivation; none mandatory before step 6 reaches it | Steps 3 to 6 |
| 8 | Implement the Python standard-library runner | The runner passes against the reference and reports a deliberately broken implementation as non-conformant | Step 7 |
| 9 | Validate the Rust reference against the vectors | A report with the suite version and profile; any disagreement triaged (specification, vector or implementation) | Step 8 |
| 10 | A second, independent implementation | Written from the specification without reading the Rust code | Steps 3 and 7 |
| 11 | Cross-implementation interoperability | Both pass the shared vectors; the statement carries scope and versions | Step 10 |

No certification, no "fully conformant" claim and no registry exist or are proposed.

## 7. Future requirements, classified

| Requirement | Class | Reason |
|---|---|---|
| Resource governance (limits as parameters, documented memory and CPU cost) | **Required now**, partly done | Limits exist; the cost is measured (security review, section E); the default limit decision is open |
| Version compatibility rules (RFC 0001) | Required before a stable protocol release | A stable release needs a rule for newer and older contracts |
| Contract and report JSON Schemas | Required before a stable protocol release | An independent implementation cannot validate the report otherwise |
| Multi-language implementations | Required before a stable protocol release | An interoperability claim needs a second implementation |
| Operational integration (stable exit codes, report schema, CI usage) | Required before a stable protocol release for the report schema; integrations such as plugins are not justified | Exit codes and the report are already stable in 0.x; plugins have no demand |
| Portable evidence (fingerprints, signatures, anchoring) | Future research | Needs a canonicalization decision (RFC 8785 requires I-JSON input, which the profile does not guarantee) and a threat model |
| Streaming inputs | Future research | The profile needs the whole document (duplicate names at any depth, number tokens, depth); streaming needs its own design |
| Batch verification | Future research | Needs evidence of demand (practitioner interviews); the tool compares one record pair |
| High-volume verification | Not currently justified | No benchmark and no demand evidence; no claim of scale is made |
| Parallel execution | Not currently justified | Rules are independent, so it is possible, but nothing shows a need |
| Record matching | Not currently justified | A separate problem, explicitly outside the tool |
