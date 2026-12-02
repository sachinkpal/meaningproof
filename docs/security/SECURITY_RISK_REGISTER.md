# Security and governance risk register

Status: authoritative register of open findings, 2026-12-02. Findings come from the [public repository audit](PUBLIC_REPOSITORY_FORENSIC_AUDIT.md) and the [CI/CD audit](CI_CD_FORENSIC_AUDIT.md); the steps S-nn refer to the implementation plan in the CI/CD audit. Nothing in this register has been remediated. The audit documents do not restate this list.

Priority scale (implementation order):

- **P0** immediate: exposed secrets or private data, unrestricted `main`, unsafe privileged workflows, untrusted pull request access to secrets, critical CI bypass.
- **P1** before accepting external contributions at scale: required checks, pull request governance, code owners, semantic regression gates, dependency security, workflow security.
- **P2** before a formal alpha release: contribution documentation, advanced security automation, release integrity, SBOM and provenance, architecture enforcement, accuracy of public statements.
- **P3** long-term maturity: fuzzing, cross-platform breadth, extended conformance, independent review, minor hygiene.

Evidence labels: [RAN] command executed in this audit; [API] GitHub API read in this audit; [FILE] repository file; [NV] not verified.

Exploitability today is stated separately because only one collaborator (the founder) has write access [API]; most P0 and P1 items are not exploitable by an outsider now and become so as soon as another collaborator is added or a ruleset is expected to protect `main`.

## Register

| ID | Pri | Finding | Evidence | Risk if left unresolved | Plan |
|---|---|---|---|---|---|
| R-01 | P0 | `main` had no branch protection and no ruleset. Remediated 2026-12-02, see the remediation log; required status checks are still missing (R-02) | [API] `protected: false`, rulesets `[]` at audit time | Owner mistake or account compromise can rewrite or delete history and release source without review. No outsider can exploit it today. | S-02 |
| R-02 | P1 | No required status checks at audit time. Remediated 2026-12-02: CI, Security and CodeQL are green on `main` (`5223f03`) and four checks are required, see the remediation log | [API] | Required check names cannot be fixed safely until Security and CodeQL runs are confirmed | S-01, S-02 |
| R-03 | P1 | A pull request runs the workflow files, `deny.toml` and `scripts/check-dco.sh` from its own merge commit and can weaken its own checks | [FILE] | A passing check proves little for a pull request that edits the checks; relies on code-owner review that is not yet enforced | S-02, S-05 |
| R-07 | P1 | `cargo-audit` and `cargo-deny` had never run to a verified result at audit time; both now pass in CI on `main` (`5223f03`). `actionlint` has still never run; none of the three is installed locally | [RAN] | Known-vulnerable or disallowed dependencies, or a workflow error, could go unnoticed | S-01 |
| R-08 | P1 | Code scanning had no analysis at audit time; CodeQL now passes on `main` and on pull requests from branches of this repository; default setup stays `not-configured`; behavior on fork pull requests is unverified (R-14) | [API] | No static analysis result; unexplained workflow registration state | S-06 |
| R-09 | P1 | Remediated by the change recorded in the remediation log. At audit time no test pinned the format constants (`CONTRACT_FORMAT`, `CONTRACT_VERSION`, `REPORT_FORMAT`, `REPORT_VERSION`) or exact report bytes; `NULL_NOT_ALLOWED` is never asserted | [FILE], [RAN] grep | A silent change to a format version, field order or reason code would pass CI | S-04 |
| R-23 | P1 | Remediated by the change recorded in the remediation log. At audit time the pull request template lacked required declarations: affected components, protocol and semantic impact, dependencies, regression risks, security and architecture impact, backward compatibility | [FILE] | Reviewers receive no structured evidence for risky changes | S-11 |
| R-04 | P2 | `environment: release` is referenced but the environment does not exist, so the approval pause would not occur | [API] 0 environments | A release job could run without a reviewer gate | S-07 |
| R-05 | P2 | No tag ruleset; only the founder can push tags because no one else has write access | [API] | Adding a collaborator later would silently grant release triggering | S-07 |
| R-06 | P2 | Release builds use floating `stable`; no SBOM; no reproducibility test | [FILE] | Release binaries cannot be reproduced or inventoried | S-08 |
| R-10 | P2 | `CI success` treats `skipped` as success on pull requests | [FILE] | A skipped required job would not fail the aggregate | S-03 |
| R-11 | P2 | DCO script is judged by the pull request's own copy | [FILE] | DCO check can be altered by the pull request it checks | S-05 |
| R-12 | P2 | Allowed actions "all"; SHA pinning not enforced by settings | [API] | A new unpinned or unreviewed action could be added in a pull request and run | S-09 |
| R-13 | P2 | One maintainer holds every role; self-approval impossible; no continuity | [API] 1 collaborator | Review cannot be independent; founder unavailability stops integration | S-02, decision D-02 |
| R-14 | P2 | CodeQL job requests `security-events: write` on fork pull requests; behavior unverified | [FILE], [NV] | A required check could fail for fork contributors for permission reasons | S-06 |
| R-15 | P2 | Identity presence and quantity sign handling are tested only indirectly; no coverage measurement | [FILE] | Regressions in those paths may go undetected; no coverage figure exists | S-04 |
| R-16 | P2 | Documentation-to-code consistency is manual (reason codes documented in one place only) | [RAN] one-off script | Documents and code can diverge unnoticed | S-04 |
| R-24 | P2 | Remediated by the change recorded in the remediation log. At audit time the issue template config linked to Discussions (disabled) and templates applied labels `needs-triage`, `protocol`, `test-case` that did not exist | [FILE], [API] | Broken contact route; triage labels silently missing | S-11 |
| R-25 | P2 | Public roadmap and validation documents expose founder operational plans: interview targets, pilot search, and stop/pivot thresholds | [FILE] `docs/ROADMAP.md`, `docs/validation/MVP_ACCEPTANCE_AND_PILOT.md` | Internal go/no-go criteria are public and can be misread as commitments; earlier policy asked for a separate internal plan | S-12, decision D-03 |
| R-26 | P2 | `COMPETITIVE_MATRIX.md` names third-party projects, several assessed by partial documentation reading | [FILE] | Possible mischaracterization of other projects | S-12 |
| R-27 | P2 | Repository description says "Open protocol and reference implementation"; no protocol specification exists; no topics | [API] | Overstates maturity relative to README and policy | S-12 |
| R-32 | P2 | macOS runner capacity: the required check `CI success` depends on the macOS test job, and GitHub-hosted macOS arm64 runners were short on capacity on 2026-12-02. Observed [API]: the macOS job of pull request #4 and of pull request #5 each waited about 15 minutes with no runner and was cancelled by GitHub (annotation "The job was not acquired by Runner of type hosted even after multiple attempts"; no step ran); a rerun of the failed job passed in both cases, one of them after about nine minutes in the queue; an earlier job waited about eight minutes before passing | [API] annotations and job timestamps | A correct change can show a red required check; merging is delayed until a rerun; no incorrect result is accepted | D-06 (accepted) |
| R-17 | P3 | Merge commits allowed; branches not deleted after merge | [API] | Non-linear history, stale branches | S-02 |
| R-18 | P3 | Audit tools are compiled with `cargo install` on every run | [FILE] | Slow runs; extra crates.io fetch per run | S-03 |
| R-19 | P3 | CI clippy omits `--all-features` (no features exist) | [FILE] | Becomes a gap when a feature is added | S-03 |
| R-20 | P3 | Tag glob `v1.2.3*` also matches `v1.2.3abc` | [FILE] | Odd tags start the release workflow (owner-only) | S-07 |
| R-21 | P3 | `*-latest` runner labels change over time | [FILE] | Build environment drift | S-03 |
| R-22 | P3 | No fuzzing, no extended conformance suite, no independent review of rule semantics or security | [RAN], [FILE] | Parser and semantic defects may remain; all expected results share one author | later |
| R-28 | P3 | No `.gitattributes` | [FILE] | Line-ending and diff-attribute drift; none present today (0 CRLF files) | S-13 |
| R-29 | P3 | `serde_json` listed in both `[dependencies]` and `[dev-dependencies]` of the core crate | [FILE] | Redundant entry | S-13 |
| R-30 | P3 | Commit metadata publishes `founder@dhuniworldwide.com` permanently in history | [RAN] | Accepted by the founder on 2026-12-02; spam or contact exposure | none |
| R-31 | P3 | History scan used patterns, not a dedicated scanner (no gitleaks or trufflehog installed); GitHub secret scanning is enabled with 0 alerts | [RAN], [API] | A secret format not covered by the patterns could be missed | S-01 |

## Founder decisions required

| ID | Decision | Options |
|---|---|---|
| D-01 | Commit and pull request title convention. Decided 2026-12-02 by the founder: keep `<Action> <subject>`; the change category is recorded in the pull request template | Keep `<Action> <subject>` from `CONTRIBUTING.md` and record the change category as a label or checklist item (recommended: squash merge makes the pull request title the commit message), or adopt Conventional Commit prefixes (`feat`, `fix`, `docs`, `test`, `refactor`, `perf`, `security`, `build`, `ci`, `chore`) by a Class G change |
| D-02 | Single-maintainer model | Accept and document (current), or appoint a second maintainer for independent review |
| D-03 | Public operational content | Keep `MVP_ACCEPTANCE_AND_PILOT.md` and the roadmap validation list public, or move founder-operational parts to a private location and keep a technical roadmap |
| D-04 | CodeQL mode | Advanced workflow (current file) or GitHub default setup, not both |
| D-05 | Toolchain pinning for releases | `rust-toolchain.toml` or explicit version in `release.yml` |
| D-06 | macOS runner capacity (R-32) | Decided 2026-12-02: keep the macOS test inside the required `CI success` check and rerun failed jobs when GitHub cancels them for capacity. Rejected: removing macOS from the required aggregate (the public claim of Linux and macOS testing would no longer be enforced); treating a cancelled macOS job as success (cannot distinguish a capacity cancellation from a manual or concurrency cancellation, and would weaken a gate); adding a retry wrapper (queue time is not controlled by job timeouts). Revisit if a macOS job is cancelled for capacity on more than a third of pull requests in a calendar month, if GitHub documents a different supported label, or if the number of contributors makes manual reruns a bottleneck |

## Remediation log

| Date | Finding | Action | Verification |
|---|---|---|---|
| 2026-12-02 | R-01 | Ruleset `main-protection` created on the default branch: blocks deletion and non-fast-forward updates; pull request required with 1 approval, code-owner review, stale-approval dismissal, resolved conversations, squash merge; admin role bypass in pull-request-only mode. Approved by the founder in the same conversation as the audit | Ruleset readback; `GET /rules/branches/main` lists the three rules; a direct push to `main` was rejected by GitHub. Required status checks are not included (R-02) |
| 2026-12-02 | R-02, R-07 (partly), R-08 (partly) | `cargo-deny` failed on a path dependency (cause: `publish` not set, so cargo-deny treated the crates as public); fixed in pull request #2 by marking the workspace crates `publish = false` and allowing workspace path dependencies in `deny.toml`. After the fix CI, Security and CodeQL passed on `main` (`5223f03`). Required status checks `CI success`, `Dependency advisories (cargo-audit)`, `Licenses, sources and bans (cargo-deny)` and `Dependency review` were then added to `main-protection`, approved by the founder | Check results read through the API for run numbers 8 on `5223f03`; ruleset rules read back through `GET /rules/branches/main`. `actionlint` and fork pull request behavior are not verified |
| 2026-12-02 | R-09, R-15 (partly) | Added `crates/meaningproof-core/tests/report_format.rs` (6 tests): pins format identifiers and versions, the spelling of every outcome, reason and error code (exhaustive `match`, so a new variant fails to compile until the test and the naming document are updated), the field order of the report, the shape of each headline outcome, identity presence semantics including `NULL_NOT_ALLOWED`, and quantity `SIGN_CHANGE`. Expected values were written from `MVP_CONTRACT_AND_REPORT.md` and `NAMING_CONVENTIONS.md`. Approved by the founder | Local: 62 passed, 0 failed (was 56). Four deliberate faults were each caught by the new tests and reverted: a changed `REPORT_VERSION`, a reordered report field, `NULL_NOT_ALLOWED` replaced by `NULL_MISMATCH`, and a changed reason-code spelling rule. Not done: automatic check that the documents list the same codes as the enums (script, plan step S-04 remainder); coverage not measured |
| 2026-12-02 | R-23, R-24 | Pull request template rewritten to ask the questions in the governance policy (reason, class, affected components, protocol, semantic, security, architecture, dependency and compatibility impact, tests and regression risk, documentation, verification, declarations). Discussions contact link removed from the issue template configuration. Labels `needs-triage`, `protocol`, `test-case` created. Approved by the founder | Labels read back through the API (all labels used by the templates exist); YAML of the issue configuration parsed. The behavior of the new template in the GitHub interface is verified by this change's own pull request |
| 2026-12-02 | R-32 | Recorded the macOS capacity finding and decision D-06 (accepted by the CTO role under the founder's delegation). No workflow or setting changed | Annotations and timestamps read through the API for the runs named in R-32. The revisit thresholds are proposals, not measurements |
