# Public repository forensic audit

> **Historical finding.** This document is a snapshot taken on 2026-12-02 at the audited head. Present-tense statements about settings, workflows and tests describe that moment and are not edited. The current state of each control is in [Current control verification](../security/SECURITY_RISK_REGISTER.md#current-control-verification) in the risk register.

**PUBLIC REPOSITORY: SECURITY GAPS FOUND**

Audit date 2026-12-02, repository `sachinkpal/meaningproof` (public since 2026-12-02), audited head `7b6c3be`. This is the entry point to the audit set. It is a snapshot taken at the audited head: the current state of each finding is in the remediation log of the [risk register](../security/SECURITY_RISK_REGISTER.md). Detailed CI/CD findings are in the [CI/CD audit](CI_CD_FORENSIC_AUDIT.md); open findings with priorities are in the [risk register](../security/SECURITY_RISK_REGISTER.md); policies are in the [PR governance policy](../security/PR_GOVERNANCE_POLICY.md), [contribution security standard](../security/CONTRIBUTION_SECURITY_STANDARD.md) and [release security policy](../security/RELEASE_SECURITY_POLICY.md). Settings stay in [the settings checklist](../governance/GITHUB_SETTINGS_CHECKLIST.md).

Evidence labels: [RAN] command executed in this audit; [API] GitHub API read; [FILE] repository file; [NV] not verified; MANUAL = requires the founder to verify in the GitHub web interface. Recommendations are proposals; nothing was implemented, committed or pushed for this audit.

## Why this status

No secret, credential, private key or private document was found in the current tree or in any of the 9 commits, so the status is not "critical action required". Gaps were found: `main` is unrestricted by configuration (P0 in the register's scale), no required checks or reviews exist, and several public statements and templates do not match reality. The P0 item cannot be exploited by an outsider today because the founder is the only collaborator [API]; it MUST be fixed before another collaborator is added or before external pull requests are relied upon.

## Executive summary

- **Exposure:** clean for the patterns tested. Limits are stated below.
- **Governance:** nothing is enforced by GitHub on `main` yet; all rules are documented intent.
- **CI:** the CI workflow ran green on `7b6c3be` after two earlier failed attempts; the Security and CodeQL runs were not readable at the end of the audit, and CodeQL was not listed as a registered workflow.
- **Semantic protection:** strong for aggregation, decimals and parsing; no pin of format versions or report bytes.
- **Public accuracy:** repository description and issue template configuration overstate or misstate the current state; operational founder plans are public.
- **Independence:** every rule, expectation and review comes from one person.

## 1. Repository exposure audit

Scope: all 9 commits on all refs (4 branch refs including remote-tracking, 0 tags, 0 stashes), 145 distinct paths ever committed, and the current tree of 134 tracked files [RAN].

| Check | Result | Evidence |
|---|---|---|
| Private key blocks, GitHub tokens (`ghp_`, `github_pat_`, `gho_`), AWS key ids (`AKIA`, `ASIA`), Google API keys, Slack tokens, `sk-` style keys, JWT-shaped strings, connection URLs with credentials, Azure key markers, assignments of `password`, `secret`, `api_key`, `token` to literals | 0 matches in the full history diff (428 KB) | [RAN] regex scan; values never printed |
| File names ever committed matching `.env`, keys, certificates, databases, archives, spreadsheets, documents, logs, images, credential files, local tooling or editor configuration files | 0 | [RAN] over the 145 paths |
| Binary or very large blobs | None; largest blob 23 KB (a Markdown file); 0 binary-looking tracked files | [RAN] |
| Email addresses in tracked files | 0 | [RAN] |
| Email in commit metadata | `founder@dhuniworldwide.com`, author and committer of every commit | [RAN]; kept by founder decision (R-30) |
| IP addresses, phone-number-shaped strings | 0 IPs; 39 digit-pattern hits, all synthetic GTIN `09506000134352` and 64-bit boundary numbers in tests | [RAN] |
| Local tooling files and agent instructions | Not tracked and never committed; ignored by `.gitignore`, which covers case variants | [RAN], [FILE] |
| Secret scanning alerts | 0 | [API] |
| Dedicated scanner (gitleaks, trufflehog) | Not run; not installed | R-31 |

Limits: regex patterns cannot detect every secret format, and entropy-based detection was not run. GitHub secret scanning is enabled and has 0 alerts [API]; its coverage of history was not verified. No suspected credential exposure exists, so no rotation is recommended and no history rewrite is proposed. The `/tmp` path in `docs/validation/comparison/dbt_project/profiles.yml` is the only local path in the tree and exposes nothing private.

## 2. Public surface audit

| Item | State | Finding |
|---|---|---|
| `.gitignore` | Present; covers `target/`, env files, keys, local analysis artifacts, local tooling | Adequate [FILE] |
| `.gitattributes` | Absent | R-28 |
| License | Apache-2.0 text unmodified; `NOTICE` carries "Copyright 2026 Sachin Kumar Pal"; GitHub detects Apache-2.0 | OK [API] |
| Code of conduct | Reporting route is the GitHub profile; no email | OK, single-maintainer limit stated in the file |
| `SECURITY.md` | Private vulnerability reporting; enabled in settings | OK [API]; supported-versions table pending a release |
| Repository metadata | Description "Open protocol and reference implementation for verifying semantic preservation across data transformations"; no topics, no homepage | R-27: no protocol specification exists |
| Issue template configuration | Links Discussions (disabled) and says it is enabled; labels `needs-triage`, `protocol`, `test-case` do not exist | R-24 |
| Pull request template | Present; lacks required declarations | R-23 |
| Public roadmap | Lists interview and pilot plans | R-25 |
| `docs/validation/MVP_ACCEPTANCE_AND_PILOT.md` | Public go/no-go thresholds | R-25, decision D-03 |
| `docs/validation/COMPETITIVE_MATRIX.md` | Names third-party projects; several read only in part; evidence labels and fairness caveats are present | R-26 |
| Examples and fixtures | Synthetic; the GTIN is an example string; no customer or personal data | OK [FILE] |
| Untracked local file `docs/releases/DRAFT-public-alpha.md` | On the founder's machine only; not in history | OK; classified internal |
| Community profile | The API reported 100% health but no detectable files; not relied upon | [NV] |

Maturity language in README is precise (Experimental, public alpha; planned, designed and unsupported items are labelled). The repository description is the one visible overstatement.

## 3. Branch and access governance

Details and evidence: [CI/CD audit section 4](CI_CD_FORENSIC_AUDIT.md). Summary against the founder-governance rules:

| Rule | State |
|---|---|
| Anyone may inspect and fork | Yes (public; forking allowed) [API] |
| Anyone may open issues and pull requests | Issues enabled [API]; pull requests possible |
| Contributors receive no write permission automatically | True today: 1 collaborator [API] |
| Direct push by contributors disabled | True only because no one else has write; not a configured rule |
| Pull request required for `main` | NOT configured |
| Force push and deletion blocked | NOT configured |
| Required checks, approvals, stale-approval dismissal, conversation resolution, code-owner review | NOT configured |
| Administrative bypass restricted | Not applicable until a ruleset exists |
| External contributors cannot publish releases | True today (no write access, no tag ruleset) |
| 2FA, recovery codes, key backup | MANUAL VERIFICATION REQUIRED |
| Billing and Actions minutes | MANUAL VERIFICATION REQUIRED (founder reports resolved) |
| Webhooks, deploy keys | 0 deploy keys [API]; webhooks not readable (token lacks `admin:repo_hook`) |

`CODEOWNERS` has no syntax errors [API] and assigns every path to the founder. It requests review only; it is not mandatory until a ruleset requires it.

## 4. Documentation-to-reality check

| Statement | Verdict |
|---|---|
| README "CI has not run yet" | Out of date: the CI workflow completed successfully on `7b6c3be` [API]. Corrected on 2026-12-02 in a later pull request |
| README status table and limits | Consistent with code [FILE, RAN] |
| Settings checklist "not verified" for most items | Consistent: verified items are listed with date |
| Release policy "workflow has not been run" | Correct [API: no tag, no release run] |

## 5. What is already secure, missing, misconfigured

See the verdict section of the [CI/CD audit](CI_CD_FORENSIC_AUDIT.md#1-verdict). The exposure audit adds only: nothing sensitive found, nothing to rotate.

## 6. Manual GitHub actions required (MANUAL VERIFICATION REQUIRED)

Apply and then verify in the web interface, recording date and result in the settings checklist: two-factor authentication and recovery codes; signing key upload and backup; billing status; Actions run history for Security and CodeQL; a ruleset for `main` and for tags; the `release` environment; allowed-actions list and SHA-pinning requirement; label creation (`needs-triage`, `protocol`, `test-case`) or template change; Discussions decision; repository description and topics. Each item is listed with its recommended value in the checklist.

## 7. Recommended implementation sequence

1. **P0:** S-02, the `main` ruleset (after S-01 gives real check names; until then a ruleset without required checks, with pull-request-only and no force push, is still an improvement and is proposed as the first step).
2. **P1:** S-01 baseline of Security and CodeQL; S-04 semantic guards; S-05 trusted DCO script; S-11 pull request template; required checks in the ruleset.
3. **P2:** S-03, S-06 to S-09, S-12; release controls before any tag.
4. **P3:** S-13, fuzzing and independent review.

Exact files, acceptance criteria and risks of leaving each item open are in the [CI/CD audit plan](CI_CD_FORENSIC_AUDIT.md#10-implementation-plan-requires-founder-approval-nothing-below-is-done) and the [risk register](../security/SECURITY_RISK_REGISTER.md).

## 8. Prohibited without founder approval

No implementation was performed for this audit: no source, workflow, setting, branch, tag, release, visibility or history change. Implementation waits for explicit approval of the findings and plan.
