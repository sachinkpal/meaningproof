# CI/CD and pull request forensic audit

> **Historical finding.** This document is a snapshot taken on 2026-12-02 at the audited head. Present-tense statements about settings, workflows and tests describe that moment and are not edited. The current state of each control is in [Current control verification](../security/SECURITY_RISK_REGISTER.md#current-control-verification) in the risk register.

Status: audit report. First audited at commit `27e2640`, updated the same day after commit `7b6c3be` was pushed and the first workflow runs became readable. Findings describe the state at that time. The overall verdict and exposure results are in the [public repository audit](PUBLIC_REPOSITORY_FORENSIC_AUDIT.md); open findings and their priorities are in the [risk register](../security/SECURITY_RISK_REGISTER.md), which is the only place the register is kept. Recommendations are proposals (Designed); none is implemented. Companion documents: [PR governance policy](../security/PR_GOVERNANCE_POLICY.md), [contribution security standard](../security/CONTRIBUTION_SECURITY_STANDARD.md), [release security policy](../security/RELEASE_SECURITY_POLICY.md). Settings are tracked in [the GitHub settings checklist](../governance/GITHUB_SETTINGS_CHECKLIST.md), which stays the single source for settings and their verification status.

Evidence labels: **[RAN]** a command executed during this audit; **[API]** read from the GitHub API during this audit; **[FILE]** read from a file in the repository; **[NV]** not verified.

## 1. Verdict

The repository is not ready to accept external pull requests as a controlled process, and not ready to publish official releases. Nothing found is an active compromise. The gaps are missing enforcement: the files describe a controlled process that GitHub is not yet configured to enforce.

### Already secure

- Workflow token is read-only by default, at file level in every workflow [FILE] and at repository level [API]. Actions cannot approve pull requests [API].
- No `pull_request_target`, `workflow_run` or comment-triggered workflow exists [FILE]. Triggers are `pull_request`, `push` to `main`, version tags, schedules and one `workflow_dispatch` [FILE].
- All 7 distinct third-party action references are pinned to full commit SHAs, and each SHA exists in its repository [API]. Whether each SHA matches the version named in its comment is [NV].
- All checkouts set `persist-credentials: false` [FILE]. No `${{ }}` expression appears inside a `run:` script; values pass through `env:` [FILE, grep].
- The repository has 0 secrets, 0 variables and 0 environments [API]. A fork pull request therefore has nothing to steal.
- Approval is required before workflows run for every external contributor [API].
- Secret scanning, push protection, Dependabot security updates and private vulnerability reporting are enabled [API].
- One collaborator exists (the founder); no external write access [API].
- Rust: `cargo fmt --check`, `cargo clippy --locked --workspace --all-targets --all-features -- -D warnings`, `cargo build --locked --workspace --all-targets --all-features`, `cargo doc` with warnings denied, and `cargo test --locked --workspace --all-features` all exited 0; 56 tests passed, 0 failed [RAN]. The lockfile is in sync (`cargo metadata --locked`) [RAN].
- `unsafe_code = "forbid"`; `unwrap`, `expect` and `panic` are denied by lint; none appear in non-test source [FILE, grep]. Three direct dependencies in the core crate [RAN].

### Missing

- No branch protection and no ruleset on `main`; the branch reports `protected: false` [API]. No tag ruleset; no tags exist [API].
- No required status checks, no required reviews, no code-owner enforcement. A direct push, force push or deletion of `main` by the owner is technically possible [API: no protection].
- No `release` environment exists [API].
- One CI run is verified green: workflow `CI` on `7b6c3be`, attempt 3 (lint, Ubuntu and macOS tests, minimum-supported-Rust test and `CI success` succeeded; `dco` skipped by design on a push) [API]. Attempts 1 and 2 of that run did not succeed; their cause was not read. Runs on `ec46235` ended in `startup_failure`, and runs on `27e2640` carried the annotation "account is locked due to a billing issue" [API, earlier reads]. The CI workflow has run only on `push`; it has never run for a pull request, so the `dco` and `Dependency review` jobs have never executed. `Security` and `CodeQL` runs for `7b6c3be` were reported as failed (jobs ended without executing steps, which matches the billing annotation seen earlier) and then disappeared from the API listing; their current state is [NV]. The workflow list showed `CI`, `Release` and `Security`; `codeql.yml` is on `main` but was not listed at the last read, cause unknown.
- `cargo-audit`, `cargo-deny` and `actionlint` are not installed and were not run [RAN: not installed]. Free disk space was 2.4 GiB, so they were not installed.
- Code scanning has no analysis; default setup is `not-configured` [API].
- No SBOM, no signed-tag verification, no pinned toolchain for release builds.
- No test pins the exact report bytes or the format version constants (section 5).

### Incorrectly or weakly configured

- `release.yml` references `environment: release`, which does not exist. GitHub creates a missing environment without reviewers on first use, so the intended approval pause would not occur.
- The `CI success` aggregator treats `skipped` as success for every job, including on pull requests.
- The DCO check runs `scripts/check-dco.sh` from the pull request's own contents, so a pull request can change the check that judges it.
- Allowed actions are "all" and SHA pinning is not enforced [API].
- Merge commits are allowed; head branches are not deleted on merge [API].

### Must be fixed before accepting external pull requests

R-01, R-02, R-03, R-07, R-08, R-09 and R-23 in the [risk register](../security/SECURITY_RISK_REGISTER.md): enforce a ruleset with required checks and code-owner review, confirm Security and CodeQL runs so the required check names are real, add semantic guards and the structured pull request template, and keep workflow, script, policy and dependency files behind code-owner review.

### Must be fixed before publishing official releases

R-04, R-05, R-06 and the P1 items above: the `release` environment with reviewers, a tag ruleset, a pinned toolchain and SBOM decision, executed advisory and license scans, a working code-scanning configuration, and a golden report and format-version test.

## 2. Method and limits

Read every workflow, `dependabot.yml`, `deny.toml`, `CODEOWNERS` and `scripts/check-dco.sh`. Read repository settings through the GitHub API as the repository owner. Ran the Rust commands locally on macOS x86_64 with the stable toolchain. Queried the OSV vulnerability database for all 77 external crates in `Cargo.lock`: 77 queried, 0 with advisories [RAN, 2026-12-02]. This is not `cargo audit`; it uses a different tool and database aggregation. An approximate license check over `cargo metadata` found no license outside the `deny.toml` allowlist [RAN]; this is not `cargo deny`.

Not inspectable with the available token: webhooks (missing scope `admin:repo_hook`), billing, two-factor status, the web interface's Actions history. Not run by this audit: coverage measurement, fuzzing. Workflow results were read from the API, not reproduced locally; the Linux build and the minimum-supported-Rust job are verified only through the CI run named above. No coverage figure is claimed.

## 3. Workflow inventory [FILE]

| Workflow | Triggers | Token permissions | Secrets used | Third-party actions |
|---|---|---|---|---|
| `ci.yml` | `pull_request` (any branch), `push` to `main` | `contents: read` | none | `actions/checkout` |
| `security.yml` | `pull_request`, `push` to `main`, weekly schedule, `workflow_dispatch` | `contents: read` | none | `actions/checkout`, `actions/dependency-review-action` |
| `codeql.yml` | `pull_request` to `main`, `push` to `main`, weekly schedule | `contents: read`; job adds `security-events: write` | none | `actions/checkout`, `github/codeql-action/init`, `.../analyze` |
| `release.yml` | `push` of tags `v[0-9]+.[0-9]+.[0-9]+*` | `contents: read`; publish job adds `contents: write`, `id-token: write`, `attestations: write` | `github.token` only | checkout, upload and download artifact, `actions/attest-build-provenance` |

Observations:

- `pull_request` from a fork receives a read-only token and no secrets regardless of the file's permissions. Write permissions in `codeql.yml` and `release.yml` are job-level and necessary for their purpose.
- Code from a pull request runs on GitHub-hosted runners (`cargo build`, `cargo test`, build scripts, procedural macros). The blast radius is an ephemeral runner with a read-only token and no secrets. Self-hosted runners MUST NOT be attached to this public repository.
- A pull request runs the workflow files from its own merge commit. A pull request can therefore modify `ci.yml`, `security.yml`, `deny.toml` or `scripts/check-dco.sh` to weaken its own checks. Required status check names alone do not prevent this; code-owner review of those paths does. This is risk R-03.
- `release.yml` can only be triggered by someone able to push a tag. Today that is the owner alone because no one else has write access; no tag ruleset enforces it.

### 3.1 Workflow-by-workflow findings [FILE]

| Workflow | Purpose | Runner and installs | Commands | Artifacts | Failure behavior | Mandatory today | Risks (register ID) |
|---|---|---|---|---|---|---|---|
| `ci.yml` | Format, lint, docs, tests on Linux and macOS, minimum supported Rust, DCO | `ubuntu-latest`, `macos-latest`; `rustup toolchain install stable` or the declared minimum; no cache | `cargo fmt --all --check`; `cargo clippy --locked --all-targets -- -D warnings`; `cargo doc --locked --no-deps` with `RUSTDOCFLAGS=-D warnings`; `cargo build --locked --all-targets`; `cargo test --locked`; `scripts/check-dco.sh` | None | Job red; `CI success` fails unless every needed job is `success` or `skipped` | No (no ruleset) | R-03, R-10, R-11, R-19, R-21 |
| `security.yml` | Advisory scan, license, source and ban policy, dependency review | `ubuntu-latest`; `cargo install --locked` of `cargo-audit` 0.23.0 and `cargo-deny` 0.22.2 compiled on every run | `cargo audit --deny warnings`; `cargo deny --locked check`; review action on pull requests | None | Job red | No | R-03, R-07, R-18; whether `cargo deny --locked` is an accepted flag is [NV] |
| `codeql.yml` | Static analysis of Rust | `ubuntu-latest`; CodeQL `build-mode: none` | init and analyze | SARIF uploaded to GitHub code scanning | Job red | No | R-08, R-14 |
| `release.yml` | Build, checksum, attest and draft a release for a version tag | `ubuntu-latest`, `macos-latest`; floating `stable` toolchain | tag and version check, `cargo test --locked`, `cargo build --release --locked`, `tar`, `shasum`, attestation, `gh release create --draft` | Per-OS archives (workflow artifacts), `SHA256SUMS`, attestations, draft release | No release is created | Not applicable | R-04, R-05, R-06, R-20 |
| `dependabot.yml` (not a workflow) | Weekly Cargo and Actions update pull requests, limit 5, minor and patch grouped | GitHub-managed | n/a | Pull requests | n/a | n/a | Its pull requests are Class E changes |

Checked across all four workflows: no `pull_request_target`; no `workflow_run`; no use of `github.event.*.title`, `body`, branch names or other contributor-controlled text inside `run:`; contributor-influenced values (`github.ref_name`, `needs.*.result`, step outputs) reach scripts only through `env:`; no secrets referenced (the repository has none); no `actions/cache` or other cache, so cache poisoning has no surface today; artifacts exist only in `release.yml`, are produced and consumed inside the same tag-triggered run, and are downloaded with a fixed name pattern. Credentials for publishing do not exist in the repository; the publishing job uses the job token and job-level write permissions only.

## 4. Governance findings [API unless stated]

| Control | State | Inspectable? |
|---|---|---|
| Branch protection on `main` | None (404 "Branch not protected") | Yes |
| Rulesets | `[]` | Yes |
| Direct push, force push, deletion of `main` | Not restricted | Yes |
| Required pull request reviews, code-owner review, stale approval dismissal, conversation resolution | Not configured | Yes |
| Required status checks | None | Yes |
| Administrative bypass | Not applicable until a ruleset exists; the owner is admin | Yes |
| Tag and release protection | None; 0 tags | Yes |
| Environments | None | Yes |
| Allowed actions / SHA pinning requirement | all / not required | Yes |
| Fork pull request approval | All external contributors | Yes |
| Merge methods | merge, squash and rebase all allowed; auto-merge off; branch auto-delete off | Yes |
| Collaborators | 1 (owner, admin) | Yes |
| Commit signature of `main` head | `27e2640` reported `verified: true, reason: valid` by GitHub | Yes |
| Two-factor authentication, recovery codes, signing key backup | Unknown | Manual only |
| Billing and Actions minutes | Founder reports resolved | Manual only |

`CODEOWNERS` assigns every path to the founder (`*` and explicit entries) [FILE]. It requests review automatically; it becomes mandatory only when a ruleset requires code-owner review. With a single owner, GitHub does not let an author approve their own pull request, so the founder's own pull requests cannot satisfy a required approval without a bypass entry. The checklist (item 5) already records this.

## 5. Rust quality and semantic integrity

### Commands [RAN 2026-12-02]

| Check | Result | Notes |
|---|---|---|
| `cargo fmt --all --check` | Passed | |
| `cargo clippy --locked --workspace --all-targets --all-features -- -D warnings` | Passed | The workspace declares no features, so `--all-features` equals the default. CI omits `--all-features`; equivalent today. |
| `cargo build --locked --workspace --all-targets --all-features` | Passed | |
| `cargo doc --locked --workspace --no-deps --all-features` with `RUSTDOCFLAGS=-D warnings` | Passed | |
| `cargo test --locked --workspace --all-features` | Passed | 56 passed, 0 failed, 0 ignored |
| `cargo metadata --locked` | Passed | Lockfile in sync |
| OSV query, 77 crates | 0 advisories | Not `cargo audit` |
| License allowlist approximation | 0 violations | Not `cargo deny` |
| `cargo audit`, `cargo deny`, `actionlint` | Not executed | Tools not installed |
| GitHub CI workflow on `7b6c3be` | Passed (attempt 3) | Push event only; Linux, macOS and MSRV jobs succeeded [API]. Never run for a pull request |
| GitHub Security and CodeQL workflows on `7b6c3be` | Not verified | Reported failed without executed steps, then not listed |
| Coverage, fuzzing, mutation testing | Not executed | No tool installed; no figure claimed |
| Linux build, MSRV 1.88 job | Passed in the GitHub CI run above | Not reproduced locally by this audit |

### Does a pull request check protect the semantics?

| Property | Protecting tests [FILE] | Gap |
|---|---|---|
| Deterministic verification | `redaction::both_disclosure_modes_are_deterministic`, `properties::verification_is_deterministic`, finance `reports_are_byte_for_byte_deterministic` | Determinism is tested by comparing two runs; no test pins expected report bytes |
| Exact decimal semantics | `semantics` (28-digit limit, literal grammar, rounding, minor units, overflow), `properties` | None identified |
| Identity preservation | `supply_chain::identity_boundaries`, `different_identifiers_never_pass`, fixtures | Absent, null and optional handling is tested only through the monetary rule; no identity-specific test |
| Quantity and measurement | `supply_chain::quantity_and_precision_boundaries`, `exact_kg_to_g_conversion_...`, `semantics::quantity_overflow_is_an_error` | No test asserts `SIGN_CHANGE` for a quantity rule |
| Aggregation precedence | `aggregation` suite: every sequence of up to four outcomes against an independent oracle | None identified |
| Explicit outcomes and exit codes | `aggregation::exit_codes_are_unchanged`, 5 CLI tests | None identified |
| Reason-code consistency | Every code except `NULL_NOT_ALLOWED` and `OK` is asserted by at least one test [RAN grep] | `NULL_NOT_ALLOWED` is emitted (`evaluate/presence.rs`) and never asserted; no automated check that documented codes equal code enum (a one-off script found 14 reason and 8 error codes all present in `NAMING_CONVENTIONS.md`) |
| Fail-safe unsupported semantics | `supply_chain` and `finance_examples` unsupported-rule tests; `aggregation::an_unevaluable_rule_never_hides_a_confirmed_failure` | None identified |
| Backward compatibility | None | Only format version 0.1.0 exists. No test asserts `CONTRACT_VERSION`, `REPORT_VERSION` or `REPORT_FORMAT`, so a silent change would pass CI |
| Regression fixtures | `supply_chain::every_fixture_is_covered_by_a_test` | No such check for `examples/finance/` |
| Documentation-to-code consistency | None automated | Reason codes are listed in `NAMING_CONVENTIONS.md`, not in `MVP_CONTRACT_AND_REPORT.md`; two documents must otherwise be kept aligned by review |

Expected results in the tests were written by the same author as the rules and the engine; no independent review has occurred. A green CI run therefore shows consistency with the author's expectations, not correctness.

### Changes that MUST require Code Owner approval

Any change to: `crates/meaningproof-core/src/` (every file); `crates/meaningproof-cli/src/main.rs` (exit codes, flags); `crates/**/tests/` and `examples/` (expected results); `docs/design/MVP_CONTRACT_AND_REPORT.md`; `Cargo.toml`, `Cargo.lock`, `deny.toml`; `.github/`; `scripts/`; `LICENSE`, `NOTICE`, `SECURITY.md`, `GOVERNANCE.md`, `VERSIONING.md`, `docs/GOVERNANCE.md`, `docs/RELEASE_POLICY.md`, `docs/governance/`, `docs/security/`; and any new `.cargo/`, `rust-toolchain.toml`, `clippy.toml`, `rustfmt.toml`, `build.rs`. Today `CODEOWNERS` already assigns all of these to the founder through `*`. The approval matrix is in the [PR governance policy](../security/PR_GOVERNANCE_POLICY.md).

## 6. Architecture and structure check

Compared with `docs/architecture/` and `docs/design/ARCHITECTURE_OVERVIEW.md` [FILE, RAN]:

- Two crates exist, `meaningproof-core` and `meaningproof-cli`; both are registered in `VERSIONING.md`. No unauthorized crate. The core depends only on `serde`, `serde_json`, `rust_decimal`; the CLI depends only on the core.
- No duplicate sources of truth identified beyond the one noted above (reason codes documented in one place, not in the format specification).
- `getrandom` (three versions) appears only in the dev-dependency chain through `proptest`; `cargo tree --edges normal` for each version prints nothing on the host target (x86_64 macOS). Other targets were not checked [RAN]. The verification code itself uses no randomness, clock or I/O (see `lib.rs` and ADR-0001).
- No naming violation was found in Rust identifiers by `clippy`; documents follow `NAMING_CONVENTIONS.md`. File and directory naming has no automated check.
- No unapproved protocol change: the contract and report formats are unchanged since the format registration in `VERSIONING.md`.

## 7. Recommended CI design (Designed, not implemented)

Keep the current four workflows and their trigger model. Changes, in order of value:

1. **One aggregate required check.** Require only `CI success` (the existing aggregator) plus `Security` jobs and `CodeQL` once each has a verified green run. Do not use path filters on required checks, because a required check that is skipped blocks the merge.
2. **Event-aware aggregator.** On `pull_request`, `dco` must be `success`; on `push`, `dco` may be `skipped`. Today `skipped` passes everywhere.
3. **Trusted DCO script.** Run the base branch's copy of `scripts/check-dco.sh`, not the pull request's copy: check out the base SHA into a separate directory and execute that script against the pull request's range.
4. **Documentation consistency job** in `ci.yml`: Markdown relative-link check and a check that every `ReasonCode` and `ErrorCode` in the Rust enums appears in the registry in `docs/design/MVP_CONTRACT_AND_REPORT.md`. A small script under `scripts/`, reviewed by the owner. No new dependency.
5. **Golden report and format-version test** in `crates/meaningproof-core/tests/` (a test, not application code) that pins `CONTRACT_FORMAT`, `CONTRACT_VERSION`, `REPORT_FORMAT`, `REPORT_VERSION` and the exact JSON of one report per outcome. Expected bytes written from the specification, reviewed by the owner.
6. **`workflow_dispatch`** on `ci.yml` and `codeql.yml` so runs can be started without a commit.
7. **Pinned toolchain for release builds** (decision: `rust-toolchain.toml` or an explicit version in `release.yml`), so a release build does not change with the `stable` channel.
8. **SBOM and provenance in `release.yml`** after the environment and tag ruleset exist (see the release policy).
9. **CodeQL:** either keep the advanced workflow and keep default setup off, or switch to default setup and delete the file; do not run both. Confirm the behavior of the pull request job for forks before making it required.
10. **Repository settings:** `allowed_actions` set to selected (GitHub-owned and the named actions) and SHA pinning required, after confirming the current pins satisfy it.

Not recommended: `pull_request_target`, self-hosted runners, secrets in pull request workflows, auto-merge, third-party merge bots.

### 7.1 Additional quality gates evaluated

| Gate | Threat or purpose | Recommendation | Mandatory? | False-positive risk |
|---|---|---|---|---|
| Markdown relative-link check | Broken links in public documents | A small script in `scripts/` run in CI (a one-off Python check found 0 broken links on 2026-12-02) | Yes | Low; relative links only, external URLs excluded |
| Reason-code and error-code registry check | Documentation diverging from `ReasonCode` and `ErrorCode` | Script comparing enum names to the registry in `MVP_CONTRACT_AND_REPORT.md` (a one-off check passed: 14 reason and 8 error codes) | Yes | Low |
| Regression fixture coverage | An unreferenced or altered fixture | Extend the existing `every_fixture_is_covered_by_a_test` idea to `examples/finance/` and any new example directory | Yes | Low |
| Example validation | README commands rot | CI step running the README example and asserting exit code 1 | Advisory first | Low |
| Architecture boundary check | Core depending on the CLI, I/O, network, clock or randomness crates | `cargo tree -p meaningproof-core -e normal` must not list `meaningproof-cli`; `cargo-deny` `[bans] deny` entries for network, async runtime and time crates | Yes for the CLI-to-core direction; the deny list is advisory until reviewed | Low if the list stays short |
| Duplicate dependency detection | Version duplication | `cargo-deny` `multiple-versions = "warn"` already set; today duplicates are `getrandom` versions in the dev-dependency chain | Advisory | Medium for transitive duplicates |
| Unused dependency detection | Dead dependencies | `cargo-machete` or `cargo-udeps`: not installed, not evaluated here; the three core dependencies are all used by inspection | Advisory, optional | Medium (macro and feature usage) |
| Naming convention checks | Naming drift | `rustc` and `clippy` already enforce Rust naming; directory and file names by review. A script is optional | Advisory | Medium |

### 7.2 Security tooling evaluated

| Tool | Threat addressed | Value here | Maintenance cost | False-positive risk | Recommendation |
|---|---|---|---|---|---|
| `cargo-audit` | Known vulnerable crates (RustSec) | High; small dependency set | Low; scheduled and on pull requests | Low | Mandatory |
| `cargo-deny` | Licenses, banned crates, unknown sources, advisories | High; encodes the license allowlist | Low; allowlist updates | Low to medium | Mandatory |
| Dependabot | Stale dependencies and actions | Medium; every update is a Class E review | Medium (pull request volume, limit 5) | Low | Advisory; already configured |
| Dependency review action | New vulnerable or disallowed dependency in a pull request | Medium | Low | Low | Mandatory once verified on a pull request |
| GitHub dependency graph | Prerequisite for the review action and alerts | Medium | None | None | Enable; state not verified |
| Secret scanning and push protection | Credential commits | High | None | Low | Mandatory; enabled [API] |
| CodeQL | Static defects | Low to medium for a small Rust core | Medium | Medium | Advisory until verified on `main` and on a fork pull request |
| SBOM generation | Dependency inventory for consumers | Medium for releases | Low to medium | None | Advisory for alpha, recommended for official releases |
| Artifact checksums | Download integrity | High | Low | None | Mandatory for releases |
| Signed release tags | Tag authenticity | Medium | Low | None | Recommended; keys and revocation certificate first |
| Build provenance attestation | Which workflow built a file | Medium | Low | None | Mandatory for releases; no SLSA claim |
| Fuzzing (`cargo-fuzz`) | Parser defects | High for `json.rs` and `decimal.rs` | Medium | Low | P3; not installed |
| Reproducible build test | Build integrity | Medium | Medium | Low | P3; no claim until run |

No SLSA level is claimed or evaluated.

## 8. Current versus recommended posture

| Area | Current | Recommended |
|---|---|---|
| `main` changes | Owner can push, force push, delete | Pull request only; no force push or deletion; owner bypass limited to recovery and logged |
| Required checks | None | `CI success`, security jobs, CodeQL (after verified runs) |
| Review | None enforced | Code-owner review on every pull request |
| Workflow edits by pull requests | Run with the pull request's own version | Same, plus mandatory code-owner review of `.github/`, `scripts/`, `deny.toml` |
| DCO check | Script from pull request code | Script from base branch |
| Tags and releases | No protection | Tag ruleset, `release` environment with the owner as reviewer |
| Actions allow-list | All | Selected, SHA pinning required |
| Scans | Defined, not verified | Verified green on `main`, then required |
| SBOM | None | Generated and attached to each release |
| Semantic regression guard | 56 tests, no format pin | Plus golden report and version test |

## 9. Risk register

The register lives in [SECURITY_RISK_REGISTER.md](../security/SECURITY_RISK_REGISTER.md) with IDs R-01 to R-31 and decisions D-01 to D-05. It is not repeated here. Priorities use the implementation scale defined there (P0 immediate, P1 before external contributions at scale, P2 before an alpha release, P3 long-term).

## 10. Implementation plan (requires founder approval; nothing below is done)

| Step | Action | Exact paths or location | Acceptance criteria |
|---|---|---|---|
| S-01 | Obtain a baseline: confirm runs start, record every job result, run `cargo audit`, `cargo deny`, `actionlint` where installable | GitHub Actions tab; local tools | A run for CI, Security and CodeQL on `main` has a recorded conclusion; each failure has a recorded cause; unrun tools stay listed as not executed |
| S-02 | Create the `main` ruleset | GitHub Settings > Rules; checklist items 4, 5, 16 | Direct push by a non-bypass actor is rejected; force push and deletion blocked; pull request, one approval and code-owner review required; required checks are the names observed in S-01; stale approvals dismissed; conversations resolved; only the owner in the bypass list, pull-request-only mode |
| S-03 | Fix workflow weaknesses | `.github/workflows/ci.yml`, `security.yml`, `codeql.yml` | `CI success` fails when `dco` is skipped on a pull request; `workflow_dispatch` present; a deliberately failing branch makes the aggregate red |
| S-04 | Add semantic guards | `crates/meaningproof-core/tests/report_format.rs` (new), `scripts/check-docs.sh` (new), CI step in `ci.yml` | Changing a format constant or a reason-code spelling fails a test; adding a reason code without documenting it fails the docs check; `NULL_NOT_ALLOWED` is asserted |
| S-05 | Trusted DCO script | `.github/workflows/ci.yml` (`dco` job) | A pull request that edits `scripts/check-dco.sh` is still judged by the base branch's version |
| S-06 | Decide CodeQL mode and verify fork behavior | `.github/workflows/codeql.yml` or repository default setup | One analysis visible in Security > Code scanning; a test pull request from a fork does not fail for permission reasons |
| S-07 | Release controls | Settings > Environments (`release`), Settings > Rules (tag ruleset); `.github/workflows/release.yml` tag filter | Environment lists the owner as the only reviewer; non-owner tag push is rejected; a pre-release dry run pauses at the environment |
| S-08 | Release reproducibility and SBOM | `rust-toolchain.toml` or `release.yml`; SBOM step in `release.yml` | Toolchain version recorded in the release; SBOM attached; checksums and attestation verify as described in the release policy |
| S-09 | Actions allow-list | Settings > Actions > General (checklist item 7) | Only named actions run; an unpinned action in a test branch is rejected |
| S-10 | Update documents | `docs/governance/GITHUB_SETTINGS_CHECKLIST.md`, `docs/architecture/SOURCE_OF_TRUTH_MAP.md`, `CHANGELOG.md` | Each completed step is recorded with the verification command and date; no setting is described as enabled without verification |
| S-11 | Pull request and issue templates | `.github/PULL_REQUEST_TEMPLATE.md`, `.github/ISSUE_TEMPLATE/config.yml`, `.github/ISSUE_TEMPLATE/*.yml`; labels in Settings > Labels | Template asks every question listed in the [PR governance policy](../security/PR_GOVERNANCE_POLICY.md#pull-request-template); Discussions link removed or Discussions enabled; labels used by templates exist |
| S-12 | Public accuracy | `README.md` (CI statement), repository description and topics (Settings), `docs/ROADMAP.md`, `docs/validation/MVP_ACCEPTANCE_AND_PILOT.md`, `docs/validation/COMPETITIVE_MATRIX.md` | README matches the verified CI state; description does not claim a published protocol; founder-operational content handled per decision D-03; third-party statements reviewed for accuracy |
| S-13 | Hygiene | `.gitattributes` (new), `crates/meaningproof-core/Cargo.toml` | Line endings normalized; duplicate `serde_json` entry removed with tests and `Cargo.lock` unchanged |

Founder decisions needed: D-01 to D-05 in the [risk register](../security/SECURITY_RISK_REGISTER.md).
