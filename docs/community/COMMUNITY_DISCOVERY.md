# Community discovery plan

Status: draft, 2026-12-03. A plan for finding independent contributors, reviewers and practitioners through public, asynchronous channels. Nothing in this document has been carried out; no message, post or issue has been sent or created as a result of it. Supporting research: [Practitioner evidence](PRACTITIONER_EVIDENCE.md) and [Project research](PROJECT_RESEARCH.md).

The aim is to learn whether a recurring problem exists and whether MeaningProof helps with it, not to maximize attention. The maintainer does not hold calls or send direct messages, so every step below works through public repositories, public discussions and written submissions that others can read and check.

## 1. Where things stand (read 2026-12-03)

| Item | State | Source |
|---|---|---|
| Repository | Public, 0 stars, 1 fork, no topics set | GitHub API |
| Open issues | 9 (#14 to #22), all opened by the maintainer; labels `good first issue`, `help wanted`, `status:accepted` | Issues API |
| Pull requests from outside | 3 (#25, #26, #27), from one account; none merged. #25 and #27 fail the formatting check; #26 has merge-conflict markers | Pulls API |
| Discussions | Enabled; one discussion (#23, opened by the maintainer), 0 comments | GraphQL API |
| Challenge cases | 33 in `examples/challenges/cases.json`, `independent_review` is `none` | Repository |
| Page views | 242 views, 8 unique visitors on 2026-12-02, the only day with data | Traffic API |
| Clones | 225 clones, 42 unique cloners on the same day. Clones include automated traffic and are not a measure of interest | Traffic API |

External participation to date: one contributor opened three pull requests. There are no outside issues, no discussion replies, no independent reproduction reports and no independent implementation. Work by the maintainer is not counted as participation.

GitHub keeps traffic data for only 14 days, so the figures must be recorded weekly or they are lost (section 7).

## 2. What the research found

Detail and limits are in the two research documents. In short:

- 30 public reports were collected; 15 are class A (an observed defect), 12 of which are data-pipeline cases. They concern identifier loss (GTIN leading zeros), payment amounts scaled by 100 for zero-decimal currencies, floating-point prices, and unit-of-measure mismatches in published health data.
- No report was found of a schema-valid file that carried wrong meaning, and none on pack-size changes in PIM or ERP integration. The central claim of MeaningProof is therefore not yet supported by outside evidence. This is a gap in a small search, not proof that such cases are absent.
- 25 repositories show issue-level evidence of nearby defect classes; the closest in kind are decimal libraries, JSON Schema validators and their shared test suite, type-mapping tools and unit libraries.

## 3. Where independent implementers and reviewers may be found

No SDK is proposed. The invitation is to experimental implementations of levels 1 and 2 of the [specification](../specification/PROTOCOL_SPECIFICATION.md), described in [Independent implementations](INDEPENDENT_IMPLEMENTATIONS.md), and to challenges that find defects.

| Audience | Where such people are active in public (from the research) | Existing entry point |
|---|---|---|
| Rust engineers | rust-decimal, polars | Issues #16, #17, #21; the pull requests already open |
| Python engineers | pydantic, pint, dlt, frictionless-py, pandera | Issue #20 (an implementation in another language) |
| TypeScript and JavaScript engineers | ajv, decimal.js, dinero.js | Issues #19 (parser behavior), #20 |
| Go engineers | Not researched. No Go repository was examined, so no channel is claimed | Issue #19 asks for Go parser behavior |
| Data infrastructure engineers | dlt, datacontract-cli, airbyte, dbt | The [challenge list](VERIFICATION_CHALLENGES.md) |
| Protocol and standards reviewers | JSON-Schema-Test-Suite, ucum-org/ucum | The decision register (D-15, D-18, D-20); issue #21 |

Participating in those projects means helping them: answering questions, adding reproductions. Reviewers and implementers come to MeaningProof by finding the repository, not by being told about it in someone else's tracker.

## 4. Issue pipeline

Existing open issues (#14 to #22) already cover size and rule-count boundaries, a Windows run, independent re-derivation of decimal boundaries, JavaScript and Go parser behavior, and an implementation in another language. The three below (published on 2026-12-03 as #30, #31 and #32) were added only because the research supports them. All three are test additions, not defect hunts: the behavior was probed on 2026-12-03 against the debug build at commit `7c27bb2` and was as expected, so each is a coverage gap. No issue exposing a defect in the current implementation is proposed from this research; the existing issues #19, #20 and #21 are the ones most likely to find one.

### Issue #30: zero-decimal and three-decimal currency cases

- **Evidence:** [PRACTITIONER_EVIDENCE](PRACTITIONER_EVIDENCE.md) rows 11 and 12 (class A, charges 100 times too high for JPY), rows 13 and 14 (class B, KWD checked at two decimals).
- **Observed behavior:** the financial cases in the list (CH-012 to CH-015) use two-decimal amounts. With a `minor_units` source of exponent 0, source 80 JPY: target `"80"` gives PASS; target `"8000"` gives FAIL `VALUE_MISMATCH`. With exponent 3, source 12345 KWD: target `"12.345"` gives PASS; target `"12.35"` gives FAIL `VALUE_MISMATCH`.
- **Reproduction:** run `meaningproof verify` with a monetary rule whose source representation is `{"type":"minor_units","exponent":0}` (or `3`) and a decimal target.
- **Expected:** exponents come from ISO 4217 (JPY 0, KWD 3), not from the engine.
- **Scope:** add cases to the case list and the matching test. No change to the engine, no currency table in the tool.
- **Acceptance:** cases added with an independent reviewer recorded; the case-list tests pass.
- **Skills:** JSON, ISO 4217. **Effort:** about one hour. **Spec section:** monetary rule, [specification section 5](../specification/PROTOCOL_SPECIFICATION.md).

### Issue #31: identifier with a numeric suffix

- **Evidence:** row 1 (class A: GTIN export gains `.0` and loses the leading zero), row 3 (class A).
- **Observed behavior:** CH-008 covers a lost leading zero. An identity rule on `"084878490002"` against `"084878490002.0"` gives FAIL `VALUE_MISMATCH`; against `"84878490002"` also FAIL `VALUE_MISMATCH`.
- **Expected:** both FAIL (identity is exact text equality).
- **Scope:** add the `.0` case. No engine change.
- **Acceptance, skills, effort:** as candidate A; about 30 minutes.

### Issue #32: unit-of-measure mapping with a fixed factor

- **Evidence:** row 25 (class A: mismatched units in published NHS data, mg versus g and others).
- **Observed behavior:** with factor `0.001`, source `500 mg` and target `0.5 g` give PASS; target `0.5` labeled `mg` gives FAIL `UNIT_MISMATCH`.
- **Unresolved question, to be stated in the issue:** some mappings in that report (international units to mg) have no fixed factor; they depend on the substance. The contract carries the factor, so the tool cannot detect a wrong factor chosen by the author. Whether to document this limit in the [FAQ](FAQ.md) is for the contributor and maintainer to settle.
- **Scope:** add the mg and g case and, if agreed, a documentation note. **Effort:** about one hour.

Each issue would use the structure of the existing issues (problem, observed behavior, reproduction, expected result, scope, acceptance, skills, effort, specification section, evidence). The numerical target of the research brief (5 to 10 issues) is not met on purpose.

## 5. Channels and their published rules

Rules were read on 2026-12-03. Where a page could not be read, that is stated and nothing is assumed.

| Channel | Official rules read | What the rules say | Ready now? |
|---|---|---|---|
| Hacker News, Show HN | https://news.ycombinator.com/showhn.html, https://news.ycombinator.com/newsguidelines.html | Something people can run; the author must be around to discuss; no friends asked to vote; generated text in posts is not allowed ("Write your text yourself") | The tool is runnable. The author must be online for the thread |
| This Week in Rust | https://github.com/rust-lang/this-week-in-rust (README) | The "CFP - Projects" section was removed as of issue 680 (2 December 2026) and project and tooling updates by pull request are no longer accepted. Articles written by LLMs are not accepted. There is no channel for a contributor call | No channel. A human-written article about the Rust design is the only route |
| Up For Grabs | https://github.com/up-for-grabs/up-for-grabs.net (list-a-project guide, contributing guide) | A pull request adds a project file. Requires maintainers who guide newcomers and a curated list of small tasks | Plausibly. The labeled issues exist; list after the three outside pull requests are handled |
| Stack Overflow | https://stackoverflow.com/help/promotion, https://stackoverflow.com/help/behavior | Avoid overt self-promotion; disclose affiliation when mentioning your own product; a large share of posts mentioning it is a warning sign | Only by answering existing questions completely without the tool |
| r/rust, r/dataengineering | Not retrievable (automated access blocked, HTTP 403) | Unknown | Not until the rules are read in a browser |
| dbt, JSON Schema, data-contract communities | Rules pages returned 403 or 404 | Unknown | Not until verified |

The text of any announcement, and every reply in any thread, has to be written by the maintainer. Tailored drafts and the exact action required for each channel are kept with the maintainer's private working notes and are not published here.

## 6. Six-week experiment

The experiment tests two things: whether outsiders can reproduce and challenge the tool without help, and whether practitioners recognize the problem. It promises no number of users or contributors. Week 1 starts when the maintainer decides to begin.

| Week | Objective | Output |
|---|---|---|
| 1 | Make participation possible: handle the open outside pull requests, answer Discussions, the three research issues (#30 to #32) are published; set repository topics | Open outside pull requests merged or closed with reasons; 0 unanswered threads |
| 2 | Run one clean-machine reproduction by a person who did not write the tool; ask for a short written report | One reproduction report with machine and steps, or a recorded failure to obtain one |
| 3 | Publish one human-written post in a channel whose rules were read (for example Show HN), with the author present | The post, its date, and the questions it raised |
| 4 | Answer every technical question publicly; fix or record each defect found | Issues opened by outsiders, answered |
| 5 | Contribute to other projects only where there is a useful reproduction (section 3, last paragraph) | Contributions made, with links |
| 6 | Review: fill in the table below, decide what to continue | A dated report, committed to the repository |

### What is counted, and what each count means

| Level | Examples | Does not mean |
|---|---|---|
| Traffic | Views, unique visitors, clones (clones include bots and CI) | That anyone read or tried anything |
| Interest | Stars, watchers, discussion replies, outsider issue comments | Adoption. Stars are never used as a success measure |
| Contribution | Merged outside pull requests; accepted outside test cases | That the contribution reflects real use |
| Independent validation | A reproduction report with machine and steps; an independent implementation and the cases it passes; a written review that checks the specification | Conformance. No conformance claim exists until a second implementation passes shared vectors |
| Actual usage | A public statement by someone that they used the tool on their own data, with enough detail to check | The tool sends no telemetry and none is planned, so use cannot be measured; only reports can be counted |
| Practitioner problem reports | A public report of a semantic defect in real data, outside this repository's tracker | A request for this tool |

### Decision rule at week 6

The result is reported as counts with dates, never as percentages. If there are no independent reproductions, no outside issues and no practitioner reports, that is recorded as an absence of evidence of demand in this period, and the scope and the way of reaching people are reconsidered. It is not read as proof that the problem does not exist, and a short period with a small audience is a weak test.

The generic measures in [Community metrics](COMMUNITY_METRICS.md) apply unchanged.

## 7. Automation

Recommended, because it costs little and the first item prevents data loss:

1. **Weekly record of the traffic and activity figures.** GitHub keeps 14 days of traffic. A short list of read-only `gh api` commands, run by the maintainer each week and pasted into the dated report, is enough. No service is needed.
2. **Weekly open-issue health check:** a list of issues and pull requests with no maintainer response (one `gh` command). Do by hand while there are fewer than 20 open items.

Not recommended now: a stale-issue bot (nine issues do not need it, and closing an invitation to contribute is the wrong default); a welcome bot (the pull request template and the [contributor journey](CONTRIBUTOR_JOURNEY.md) already say what a newcomer needs); any hosted service. Reconsider a scheduled workflow only if the manual routine becomes a burden, and then with the existing least-privilege rules for workflows.

## 8. Risks and limits

- **No outside evidence for the central claim.** Section 2. The first real test is whether any practitioner reports a schema-valid, wrongly meant file.
- **Small and biased sample.** The research is one day's search; relevance was judged from titles; GitHub issue search favors projects with active trackers.
- **Maintainer availability.** The channels with the best reach (Show HN) require presence in the thread. Without it, a post harms more than it helps.
- **Review lag.** The only outside contributor has waited; slow handling of the first pull requests costs more than any post gains.
- **Promotion.** Placing MeaningProof in other projects' trackers is not proposed, and a contributor-recruiting post in any channel that bans it is not proposed.
- **Unverified.** Reddit and community-Slack rules, Go-language channels, ERP and PIM vendor forums, and whether the issue forms render as intended.
- **Not measurable.** Real usage, because the tool has no telemetry.

## 9. Recommendation

1. Settle the open outside pull requests first; they are the only evidence of an outside contributor, and how they are handled is visible to every later visitor.
2. Set repository topics. The three research issues (#30 to #32) are published.
3. Run the clean-machine reproduction (week 2) before any post. A reproduction report is a stronger first public artifact than an announcement.
4. Post once, in a channel whose rules have been read, only on a day the maintainer can stay for the thread.
5. Treat week 6 as an experiment result, including a null result.
