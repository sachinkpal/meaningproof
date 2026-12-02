# Pull request governance policy

Status: Designed. This policy describes the target process. It is enforced only to the extent that the repository settings in [the GitHub settings checklist](../governance/GITHUB_SETTINGS_CHECKLIST.md) are applied and verified; the checklist records which are in force (see also the [audit](CI_CD_FORENSIC_AUDIT.md)). Normative words (MUST, MUST NOT, SHOULD, MAY) are used as in RFC 2119 and RFC 8174. Contribution workflow and commit format stay in [CONTRIBUTING.md](../../CONTRIBUTING.md); decision rights stay in [GOVERNANCE.md](../../GOVERNANCE.md). This document adds the review and approval rules and does not repeat them.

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

- `CI success` (aggregates formatting, clippy, rustdoc, tests on Linux and macOS, minimum supported Rust version, DCO).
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

Because GitHub does not let an author approve their own pull request, the founder's own pull requests use the bypass path (item 5) and SHOULD still wait for all required checks.

## Branch and commit conventions

Branches in forks SHOULD be named `<type>/<short-subject>` with type one of `fix`, `feat`, `docs`, `test`, `ci`, `deps`. `main` is the only long-lived branch. Commit messages follow [CONTRIBUTING.md](../../CONTRIBUTING.md) and carry a `Signed-off-by` line (Developer Certificate of Origin). The sign-off is a statement by the contributor, not an identity check.

## Reviewer duties

The reviewer of a fork pull request MUST apply the [reviewer checklist](CONTRIBUTION_SECURITY_STANDARD.md#reviewer-checklist) before approving, MUST NOT run unreviewed pull request code outside a disposable environment, and MUST NOT approve a Class D to G change that lacks the evidence in the matrix.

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

## Proposed pull request template

Proposal for `.github/PULL_REQUEST_TEMPLATE.md` after approval (Class F). It extends the current template with the questions every pull request must answer; sections marked "Class A: skip" can be left out for documentation-only changes.

```markdown
## Problem and reason
What problem does this solve, and why is the change necessary? Link the issue.

## Class and category
Class (A to G, see docs/security/PR_GOVERNANCE_POLICY.md): 
Category: feat / fix / docs / test / refactor / perf / security / build / ci / chore

## Affected files and components

## Impact declarations (Class A: skip)
- Protocol or format behavior affected? yes / no
- Semantic verification affected (outcomes, aggregation, reason or error codes, exit codes, decimal or JSON handling)? yes / no
- Security impact (inputs, limits, disclosure, workflows, permissions)? none / describe
- Architecture impact (new crate, boundary, dependency direction)? none / describe
- New or changed dependency or action? no / yes, with reason, license, advisories
- Backward compatibility or breaking change? none / describe and add a CHANGELOG entry

## Tests and regression risk (Class A: skip)
Tests added or changed; where expected results come from (rule or document cited); regression risks.

## Documentation
Documents updated, or why none is needed.

## Verification performed
Commands run and results. State what you did not run.

## Declarations
- [ ] Every commit has `Signed-off-by` (DCO)
- [ ] No secrets, personal data, customer data or confidential material
- [ ] No existing test or fixture expectation was weakened or changed without a written justification
- [ ] I have the right to contribute this under Apache-2.0
```
