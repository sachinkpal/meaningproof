# Pull request governance policy

Status: Designed. This policy describes the target process. It is enforced only to the extent that the repository settings in [the GitHub settings checklist](../governance/GITHUB_SETTINGS_CHECKLIST.md) are applied and verified; the checklist records which are in force (see also the [audit](../archive/CI_CD_FORENSIC_AUDIT.md)). Normative words (MUST, MUST NOT, SHOULD, MAY) are used as in RFC 2119 and RFC 8174. Contribution workflow and commit format stay in [CONTRIBUTING.md](../../CONTRIBUTING.md); decision rights stay in [GOVERNANCE.md](../../GOVERNANCE.md). This document adds the review and approval rules and does not repeat them.

## Principles

1. External contributors work only through forks and pull requests. Contributing never grants write, merge, bypass or release privileges.
2. The founder holds final authority over integration into `main`, normative behavior and releases ([GOVERNANCE.md](../../GOVERNANCE.md)). Until a maintainer group exists, "approval" below means approval by the founder.
3. A passing check is evidence, not authority. A green run MUST NOT replace review of the protected paths below.
4. Expected results in tests come from written rules or independent sources, never from copying the tool's output.

## Pull request classes and approval matrix

Every pull request MUST state one primary class in its description. A pull request that mixes a Class F or G change with other classes SHOULD be split.

| Class | Scope | Typical paths | Before merge | Approver |
|---|---|---|---|---|
| A. Documentation | Wording, links, examples in prose; no status or behavior claim changes | `docs/`, `README.md` (not `docs/security/`, `docs/governance/`) | Required checks green | Code owner |
| B. Tests and fixtures | New cases, adversarial inputs; no change to existing expected results | `crates/*/tests/`, `examples/` | Required checks green; expected results derived from written rules, with the rule cited; new fixtures synthetic | Code owner |
| C. Behavior-preserving change | Refactor, error text, performance, with all existing tests and fixtures unchanged | `crates/*/src/` | Required checks green; no edit to any existing test or fixture expectation; reviewer states why behavior is unchanged | Code owner |
| D. Semantic or protocol change | Any change to outcomes, aggregation, reason or error codes, report fields, contract format, rule semantics, exit codes, CLI flags, decimal or JSON handling, limits | `crates/meaningproof-core/src/`, `crates/meaningproof-cli/src/main.rs`, existing expectations in tests and `examples/`, `docs/design/MVP_CONTRACT_AND_REPORT.md` | Accepted issue or protocol proposal (open at least 14 days unless it fixes a defect); tests; updated format document, `NAMING_CONVENTIONS.md`, `CHANGELOG.md`, `VERSIONING.md`, README status table; migration note if breaking | Founder only |
| E. Dependency change | Add, remove or update a crate or action, including Dependabot | `Cargo.toml`, `Cargo.lock`, `deny.toml`, `.github/dependabot.yml`, `uses:` lines | Reason recorded in `TECHNOLOGY_STACK.md` (maintenance, advisories, license, transitive tree, alternatives); `Cargo.lock` change matches `Cargo.toml`; security jobs green; actions pinned to full SHA | Founder only |
| F. Automation and security | Workflows, scripts, rulesets as code, release | `.github/`, `scripts/` | Separate pull request; tested on a branch in the founder's repository, not only in the fork; no new secrets or permissions without a written reason | Founder only |
| G. Governance and policy | License, notice, security policy, governance, versioning, release policy, this directory | `LICENSE`, `NOTICE`, `SECURITY.md`, `GOVERNANCE.md`, `CODE_OF_CONDUCT.md`, `VERSIONING.md`, `docs/GOVERNANCE.md`, `docs/RELEASE_POLICY.md`, `docs/governance/`, `docs/security/` | Open at least 14 days for governance changes | Founder only |

An architecture change (new crate, new boundary, language or format change) additionally needs an ADR under `docs/architecture/decisions/` and is Class D regardless of paths.

## Required checks (target)

A pull request into `main` MUST have these green before merge:

- `CI success` (aggregates formatting, clippy, rustdoc, tests on Linux, minimum supported Rust version, DCO). The macOS test is not part of it; see decision D-06 in the [risk register](SECURITY_RISK_REGISTER.md).
- The security jobs (`cargo-audit`, `cargo-deny`) and `Dependency review`.
- `CodeQL`, once its behavior on fork pull requests is verified.

Check names MUST be copied from runs that have executed on GitHub. As of 2026-12-02 no run result was readable, so no name is confirmed. Skipped required checks MUST NOT count as success for pull requests.

## Branch and review rules (target)

The rules map to checklist items and are not enforced until those items are verified:

| Rule | Checklist item |
|---|---|
| Pull request required for `main`; direct push, force push and deletion blocked | 4 |
| One approval; code-owner review required; stale approvals dismissed; conversations resolved; branch up to date | 4 |
| Owner is the only bypass actor, pull-request-only mode, each use logged in an issue | 5 |
| Tag creation restricted to the owner | 6 |
| Workflows from fork pull requests need approval for all external contributors (done 2026-12-02) | 9 |
| Squash merge preferred; head branches deleted after merge | 16 |

Because GitHub does not let an author approve their own pull request, the founder's own pull requests use the bypass path (item 5), which covers the review requirement only; the required status checks have no bypass (ruleset `main-checks`) and must pass.

## Branch and commit conventions

Branches in forks SHOULD be named `<type>/<short-subject>` with type one of `fix`, `feat`, `docs`, `test`, `ci`, `deps`. `main` is the only long-lived branch. Commit messages follow [CONTRIBUTING.md](../../CONTRIBUTING.md) and carry a `Signed-off-by` line (Developer Certificate of Origin). The sign-off is a statement by the contributor, not an identity check.

## Reviewer duties

The reviewer of a fork pull request MUST apply the [reviewer checklist](CONTRIBUTION_SECURITY_STANDARD.md#reviewer-checklist) before approving, MUST NOT run unreviewed pull request code outside a disposable environment, and MUST NOT approve a Class D to G change that lacks the evidence in the matrix.

## Handling speed and automation

Pull requests are handled in three lanes. The lanes group the classes above and do not replace them.

| Lane | Classes | What happens |
|---|---|---|
| 1. Automatic | All | The required checks, the sign-off check and the request to the code owner run on every pull request without a person. |
| 2. Short review | A, B | The reviewer reads the diff, runs the commands the pull request claims to have run, and confirms that the required checks are green. The founder approves. |
| 3. Full review | C, D, E, F, G | Review as set out in the matrix above. Never merged automatically. |

What is deliberately not automated:

- **Approval of workflow runs from forks.** A fork can change workflows and scripts, so the approval step is the control that stops untrusted code from running on the repository's runners. No workflow in this repository uses `pull_request_target`, and none should be added to run code from a fork. The sign-off check runs the script from the base commit, not from the pull request.
- **Detection of bots or malware by account properties** such as age or followers. These are weak signals and have wrongly pointed at good contributors. The control is that CI runs with read-only permissions and no secrets for pull requests.
- **The decision that a change is correct.** A green run shows that the code builds and the tests pass. It does not show that an expected result, a claim in a document or the scope of a change is right (principle 3).

Status: the lanes are Designed. Automatic merge is not enabled in the repository settings.

## Exceptions and emergencies

An emergency change to `main` (for example a broken required check) uses the owner bypass, is recorded in an issue within 24 hours, and is followed by a normal pull request correcting any bypassed requirement. This policy is changed only by a Class G pull request.

## Review roles and the single-maintainer limit

| Change area | Required review (role) | Holder today | Matching `CODEOWNERS` paths |
|---|---|---|---|
| Semantic verification rules; PASS, FAIL, INDETERMINATE, ERROR logic; exact decimal handling; identity and quantity semantics; aggregation precedence; reason codes | Core maintainer | Founder | `/crates/meaningproof-core/src/` |
| Existing test expectations and fixtures | Core maintainer | Founder | `/crates/*/tests/`, `/examples/` |
| Protocol specification, contract and report formats, public API compatibility | Protocol owner | Founder | `/docs/design/`, future `/protocol/` and `/conformance/` |
| Dependency changes | Maintainer | Founder | `/Cargo.toml`, `/Cargo.lock`, `/deny.toml` |
| CI/CD workflows and scripts | Security maintainer | Founder | `/.github/`, `/scripts/` |
| Release workflow and release settings | Authorized release maintainer | Founder | `/.github/workflows/release.yml`, `/docs/RELEASE_POLICY.md`, `/docs/security/` |
| Security policy and governance | Authorized maintainer | Founder | `/SECURITY.md`, `/GOVERNANCE.md`, `/docs/governance/` |

Limitation, stated plainly: the project has one authorized maintainer. Every role above is held by the same person, so no review is independent of the author of the rules, tests and code, and GitHub does not allow that person to approve their own pull request. `CODEOWNERS` can name only GitHub users and teams; no teams exist and none are invented here. If a second maintainer is appointed (decision D-02 in the [risk register](SECURITY_RISK_REGISTER.md)), the role column maps to their username in `CODEOWNERS` and the approval count for Class D to G changes MAY rise to two. Until then, approvals from contributors do not satisfy the code-owner requirement and MUST NOT be presented as independent review.

The current `CODEOWNERS` already lists these paths with a `*` catch-all. The only proposed edit (after approval, Class F) is to add comments naming the role for each block so the mapping above is visible in the file.

## Title and commit convention (decision D-01)

The project's commit format is `<Action> <specific subject>` without a trailing period ([CONTRIBUTING.md](../../CONTRIBUTING.md)). With squash merge the pull request title becomes the commit message, so pull request titles follow the same format. The change category (`feat`, `fix`, `docs`, `test`, `refactor`, `perf`, `security`, `build`, `ci`, `chore`) is recorded as a checkbox in the template and as a label, not as a title prefix. Adopting Conventional Commit prefixes instead is a Class G decision; if chosen, `CONTRIBUTING.md` and the template change together. Documentation-only pull requests (Class A) need only the short form of the template and the required checks.

## Pull request template

The template is `.github/PULL_REQUEST_TEMPLATE.md` and is the only copy. It asks for: the problem and reason; class and category; affected files and components; declarations on protocol, semantic, security and architecture impact, dependencies and compatibility; tests, regression risk and where expected results come from; documentation; verification performed; and the sign-off, data and licensing declarations. Documentation-only pull requests (Class A) skip the impact and test sections. Changing the template is a Class F change.
