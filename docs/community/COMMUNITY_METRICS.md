# Community metrics

How community health is measured. The measures count participation and evidence of use, not attention. Stars, forks and followers are recorded for reference and are not used to judge health.

No number in this document is an estimate. A value is shown only when it was read from GitHub, with the date. "None known" means the maintainer has no evidence of one, not that none exists.

## Baseline, 2026-12-02 (17:59 UTC)

Read from the GitHub API on the day the repository became public.

| Measure | Value | Source |
|---|---|---|
| First-time outside contributors | 0 | Contributors API lists one account, the maintainer |
| Repeat outside contributors | 0 | Same |
| Outside pull requests | 0 of 8 | Every pull request so far was opened by the maintainer |
| Issues opened | 0 | Issues API |
| Independent test cases accepted | 0 | No submissions |
| Independent implementations | None known | |
| Documentation contributions from outside | 0 | |
| Integration experiments | None known | |
| Stars, forks, watchers (reference only) | 0, 0, 0 | Repository API |

Note that GitHub's `open_issues_count` also counts open pull requests, so it is not used.

## The measures

| Measure | What counts | How to read it |
|---|---|---|
| First-time contributors | Accounts with a first merged pull request in the period | Commits and pull request authors from the GitHub API |
| Repeat contributors | Accounts with merged pull requests in at least two different calendar months | Same |
| Retention | Of the first-time contributors in one quarter, the share with another merged pull request in the next quarter | Same |
| Outside pull requests | Pull requests opened by accounts other than the maintainer, opened and merged | `gh pr list --state all --json author,createdAt,mergedAt` |
| Review time | Time from a pull request being ready to the first review or comment from the maintainer; reported as the median and the longest | Pull request timeline |
| Issue response time | Time from an issue being opened to the first maintainer comment or label change | Issue timeline |
| Independent test cases | Cases accepted through the [testing program](TESTING_PROGRAM.md) or the [challenges](VERIFICATION_CHALLENGES.md) that were written by someone other than the maintainer | Files under `examples/` with an outside author |
| Independent implementations | Implementations written by someone else, and whether they pass the shared test vectors (which do not exist yet) | Listed documentation; each entry says what was tested |
| Documentation contributions | Merged pull requests that change documentation, by outside authors | Pull requests labelled `type:documentation` |
| Integration experiments | Published adapters, converters or pipelines that call MeaningProof, with a public repository or write-up | Integration proposals and links |

## How it is used

- Reviewed quarterly by the maintainer and summarized in the [community roadmap](COMMUNITY_ROADMAP.md). The summary says which numbers are measured and which are unknown.
- The six-week experiment in the [community discovery plan](COMMUNITY_DISCOVERY.md) uses these measures and separates traffic, interest, contribution, independent validation and actual usage.
- Small numbers are reported as counts, never as percentages or trends. With a handful of contributors a percentage means nothing.
- A measure that cannot be read from public data is not reported. Private messages and personal impressions are not metrics.
- Metrics are not targets. No pull request, issue or review is encouraged or discouraged to move a number.

## Not measured

Stars, forks, followers, download counts and social media reactions: they say little about whether anyone is contributing or using the tool. Package downloads do not exist, because nothing is published. Performance and adoption in production are not claimed and not measured.
