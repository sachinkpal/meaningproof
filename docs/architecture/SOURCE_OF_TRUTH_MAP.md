# Source-of-truth documentation map

One authoritative document per topic. Link to it; do not duplicate its content. When a document changes, update this map and all documents that link to it.

| Topic | Authoritative document | Do not duplicate in |
|---|---|---|
| Project overview and status | `README.md` | All other files; link to README |
| Architecture and module responsibilities | `docs/design/ARCHITECTURE_OVERVIEW.md` | README (summary only); link to this |
| Architecture diagrams (Mermaid) | `docs/architecture/ARCHITECTURE_DIAGRAMS.md` | Link from ARCHITECTURE_OVERVIEW |
| Technology stack and dependency register | `docs/architecture/TECHNOLOGY_STACK.md` | Anywhere else; always link here |
| Naming conventions | `docs/architecture/NAMING_CONVENTIONS.md` | CONTRIBUTING (reference only); link here |
| Architecture decision records | `docs/architecture/decisions/ADR-*.md` | Summarized in ARCHITECTURE_OVERVIEW; never duplicated |
| Contract and report format specification, including the registry of reason and error codes | `docs/design/MVP_CONTRACT_AND_REPORT.md` | README (summary); naming conventions only define the spelling rule and link here |
| Use-case taxonomy | `docs/research/USE_CASE_CATALOG.md` | SUPPLY_CHAIN_USE_CASE covers only SC domain in depth |
| Supply-chain domain detail | `docs/validation/SUPPLY_CHAIN_USE_CASE.md` | Extends USE_CASE_CATALOG for SC domain |
| Verification case catalogue | `docs/architecture/VERIFICATION_CASE_CATALOG.md` | Tests are the executable versions; this is the human-readable catalogue |
| Competitive capability matrix | `docs/validation/COMPETITIVE_MATRIX.md` | Referenced from README |
| Pilot design and decision criteria | `docs/validation/MVP_ACCEPTANCE_AND_PILOT.md` | Referenced from ROADMAP |
| AI research scope | `docs/research/AI_SEMANTIC_VERIFICATION.md` | CONTRIBUTING (reference only) |
| Public roadmap | `docs/ROADMAP.md` | README (summary only) |
| Versioning policy and registry | `VERSIONING.md` | Referenced by CHANGELOG, RELEASE_POLICY |
| Changelog | `CHANGELOG.md` | Each crate does not have its own (workspace CHANGELOG used) |
| Release policy and process | `docs/RELEASE_POLICY.md` | Linked from VERSIONING |
| Governance and authority | `GOVERNANCE.md` | README (summary); `docs/GOVERNANCE.md` covers internal rules |
| Repository-level rules, including current visibility and release authorization | `docs/GOVERNANCE.md` | Other documents link to it; none restate the visibility |
| Contributing workflow | `CONTRIBUTING.md` | COMMUNITY_GUIDE (reference only) |
| Community overview, routes for requests and the label taxonomy | `docs/community/COMMUNITY_GUIDE.md` | CONTRIBUTING (reference) |
| New-contributor path: setup, tests, first change, review | `docs/community/CONTRIBUTOR_JOURNEY.md` | CONTRIBUTING links to it; it does not restate the rules |
| RFC format, steps and statuses | `docs/community/RFC_PROCESS.md` | GOVERNANCE.md keeps the decision rights |
| Individual RFCs (proposals; status is inside each file) | `docs/rfcs/NNNN-title.md` | RFC 0001 (contract and report compatibility) is a Draft; the current behavior it describes is in the contract and report format document |
| Release tag policy and what the release workflow verifies | `docs/RELEASE_POLICY.md`, enforced by `scripts/check-release-tag.sh` | Naming conventions only point to it |
| Current verified state of security controls (status vocabulary, evidence) | `docs/security/SECURITY_RISK_REGISTER.md`, section Current control verification | The two audits are historical snapshots and link here |
| Open first tasks | GitHub issues with the label `good first issue`; `docs/community/GOOD_FIRST_ISSUES.md` explains how to choose one | The guide links to the label filter and holds no copy of the issues |
| Verification challenges | `docs/community/VERIFICATION_CHALLENGES.md` | Fixtures are in `examples/challenges/`, tested by `challenges.rs` |
| Contributor credit | `docs/community/CONTRIBUTOR_RECOGNITION.md` | |
| Community plan and automation decisions | `docs/community/COMMUNITY_ROADMAP.md` | |
| Community metrics and baseline | `docs/community/COMMUNITY_METRICS.md` | |
| Public testing program | `docs/community/TESTING_PROGRAM.md` | CONTRIBUTING (reference) |
| Security policy (vulnerability reporting) | `SECURITY.md` | Linked from README, CONTRIBUTING |
| Public repository audit: exposure, public surface, overall status | `docs/archive/PUBLIC_REPOSITORY_FORENSIC_AUDIT.md` | Other documents link to it; none restate findings |
| CI/CD audit, workflow findings, recommended CI design, implementation plan | `docs/archive/CI_CD_FORENSIC_AUDIT.md` | Other documents link to it; none restate findings |
| Open security and governance risks with priorities and founder decisions | `docs/security/SECURITY_RISK_REGISTER.md` | The audits link to it and do not repeat the list |
| Pull request classes, approval matrix, required checks | `docs/security/PR_GOVERNANCE_POLICY.md` | CONTRIBUTING covers workflow and sign-off only |
| Contributor and reviewer security requirements | `docs/security/CONTRIBUTION_SECURITY_STANDARD.md` | CONTRIBUTING links to it |
| Release security controls and incident response | `docs/security/RELEASE_SECURITY_POLICY.md` | `docs/RELEASE_POLICY.md` keeps the checklist and consumer verification |
| Code of conduct | `CODE_OF_CONDUCT.md` | Linked from CONTRIBUTING, GOVERNANCE |
| License | `LICENSE` | Linked from README |
| GitHub settings and their verification status | `docs/governance/GITHUB_SETTINGS_CHECKLIST.md` | GOVERNANCE.md references it; other documents do not restate which settings are enabled |
| Draft release notes | `docs/releases/DRAFT-public-alpha.md` | Internal only until publication |

## Documents classified by publication category

### PUBLIC (suitable for publication as-is or after conduct contact is set)

| File | Notes |
|---|---|
| `README.md` | Accurate; conduct contact placeholder in CODE_OF_CONDUCT blocks publication |
| `CONTRIBUTING.md` | Accurate |
| `GOVERNANCE.md` | Accurate |
| `CODE_OF_CONDUCT.md` | Requires conduct contact before publication |
| `SECURITY.md` | Accurate |
| `VERSIONING.md` | Accurate |
| `CHANGELOG.md` | Accurate |
| `LICENSE` | Requires copyright holder decision before publication |
| `docs/ROADMAP.md` | Accurate |
| `docs/RELEASE_POLICY.md` | Accurate |
| `docs/GOVERNANCE.md` | Accurate |
| `docs/design/ARCHITECTURE_OVERVIEW.md` | Accurate |
| `docs/design/MVP_CONTRACT_AND_REPORT.md` | Accurate |
| `docs/validation/SUPPLY_CHAIN_USE_CASE.md` | Accurate; clearly labels all data as synthetic |
| `docs/validation/COMPETITIVE_MATRIX.md` | Accurate; evidence labels present; fairness caveats present |
| `docs/community/COMMUNITY_GUIDE.md` | Accurate |
| `docs/community/TESTING_PROGRAM.md` | Accurate |
| `docs/research/AI_SEMANTIC_VERIFICATION.md` | Accurate; clearly labeled research only |
| `docs/architecture/TECHNOLOGY_STACK.md` | New; accurate |
| `docs/architecture/NAMING_CONVENTIONS.md` | New; accurate |
| `docs/architecture/ARCHITECTURE_DIAGRAMS.md` | New; accurate |
| `docs/architecture/SOURCE_OF_TRUTH_MAP.md` | New; this file |
| `docs/architecture/VERIFICATION_CASE_CATALOG.md` | New; accurate |
| `docs/architecture/decisions/ADR-*.md` | New; accurate |
| `docs/research/USE_CASE_CATALOG.md` | New; accurate |
| `examples/supply-chain/` | Synthetic data; accurate |
| `examples/finance/` | Synthetic data; accurate |
| `Cargo.toml`, `Cargo.lock`, `crates/` | Source code; accurate |
| `deny.toml` | Build tool config; public |
| `scripts/check-dco.sh` | CI script; public |
| `.github/` (all files) | CI and community files; public |

### PUBLIC, founder-operational (contain no secrets or findings; linked from the README or roadmap; the founder decides whether to publish)

| File | Notes |
|---|---|
| `docs/validation/MVP_ACCEPTANCE_AND_PILOT.md` | Test integrity, pilot design, decision thresholds; linked from README |
| `docs/archive/INTERVIEW_GUIDE.md`, `docs/archive/INTERVIEW_FINDINGS_TEMPLATE.md` | Templates only; no interviews exist. Completed findings must never be committed |
| `docs/governance/GITHUB_SETTINGS_CHECKLIST.md` | Settings checklist; no secrets |

### INTERNAL (operational / founder-private; must not be published)

| File | Reason |
|---|---|
| `docs/releases/DRAFT-public-alpha.md` | Pre-release draft; publish only when release is authorized |

### PRIVATE / RESTRICTED (never publish)

Local, git-ignored tooling files are excluded by `.gitignore` and are not listed here (see docs/GOVERNANCE.md).

| File | Reason |
|---|---|
| Any completed `INTERVIEW_FINDINGS_TEMPLATE.md` copies | Participant data; store outside the repository |

No secrets, keys, tokens or personal data were found in any tracked file.
