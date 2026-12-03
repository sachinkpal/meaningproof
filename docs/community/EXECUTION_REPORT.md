# Community readiness: execution report

Date: 2026-12-03. Base: `main` at `fe00984`. Nothing in this report is committed, pushed or published. It records what was done under the founder's decisions of this date (extend existing documents, no new challenge tree, no `CITATION.cff`, no public posting).

## Inspected

Repository state, pull requests, issues, labels, rulesets, Discussions setting, tags, environments, existing community, validation and security documents, the challenge fixtures and tests, and the comparison evidence. Details: [COMMUNITY_READINESS_AUDIT.md](COMMUNITY_READINESS_AUDIT.md).

## Changed

| File | Change |
|---|---|
| `docs/community/COMMUNITY_READINESS_AUDIT.md` | New. Verified state, gaps, decisions |
| `docs/community/MEANINGPROOF_IN_60_SECONDS.md` | New. Short introduction; the command in it was run |
| `docs/community/WHY_MEANINGPROOF.md` | New. Comparison with JSON Schema, SQL, application code, dbt-audit-helper; keeps the 22 of 22 finding |
| `docs/community/VERIFICATION_CHALLENGES.md` | Extended with C-004 to C-006, tool-independent specifications that reuse existing fixtures |
| `README.md`, `docs/community/COMMUNITY_GUIDE.md` | One link row each |
| `docs/community/EXECUTION_REPORT.md` | New. This report |

No fixture, test, source, workflow, dependency or setting was changed. A private launch-draft file kept outside version control (Show HN questions, community notes, Kaggle concept, distribution matrix, 30-day plan, release readiness, automation proposal).

## Verification

| Check | Result |
|---|---|
| `cargo test --locked --workspace --all-features` | Passed: 74 passed, 0 failed |
| Reference tool on `fail-net-weight-unconverted`, `fail-gtin-leading-zero-lost` (supply chain) and `fail-scaling` (finance) with `--include-values` | Passed as documented: exit 1, `VALUE_MISMATCH`, values as quoted in the challenges |
| Same on both `pass.json` targets | Exit 0, PASS |
| Python sketch in the challenge document, `python3 -I` from the repository root | Printed True for the three correct targets and False for the three defective ones |
| Relative links in the three new or extended documents | Passed (script check, no broken link) |
| Six good first issues re-checked against code | Gap still exists for each (no finance coverage test, no `examples/README.md`, no exact-boundary test, no exponent 0 or 18 test, no README test; format document shows no per-kind worked example by earlier check) |
| `cargo fmt`, `clippy`, `deny`, `audit`, the shell-script tests | Not executed; no Rust or script change was made |
| Markdown link check of README after edit | Not executed separately; the added links point to existing files |

## Not done, and why

- Benchmark improvements: no new cases. The existing 22 cases and 11 finance targets are enough to state the finding; a new case needs an identified gap and a blind author, which needs a person other than the one who wrote the tool.
- Landing page, Kaggle assets, automation: proposals only, in the private file. Each needs a decision or a setting.
- Challenge announcement, Discussions, issues, posts: need founder action.

## Remaining risks

No external user, reviewer or second implementation exists. The comparison is not blind and its expected results come from the tool's own rules. The release workflow has never run. One maintainer.

## Founder actions

| Action | Where | Reversible |
|---|---|---|
| Review and merge these documents through a pull request | GitHub | Yes |
| Decide whether to enable Discussions | Settings, General | Yes |
| Publish the six good first issues from [GOOD_FIRST_ISSUES.md](GOOD_FIRST_ISSUES.md) | Issues | Issues can be closed; closing is visible |
| Approve or reject any public post | Not applicable | No: public posts persist |
| Add topics to the repository | Settings, General | Yes |
| Create the `release` environment and tag ruleset before any tag | Settings | Yes |

## Recommended next step

Merge the documents, then spend the next two weeks on practitioner conversations using [INTERVIEW_GUIDE.md](../validation/INTERVIEW_GUIDE.md). A post is more useful after at least one reader has tried the challenges.
