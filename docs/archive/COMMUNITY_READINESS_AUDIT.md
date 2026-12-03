# Community readiness audit

Date: 2026-12-03. Scope: whether a stranger can find, understand, test, challenge and contribute to MeaningProof without talking to the maintainer. Method: the repository at `main` (`fe00984`, equal to `origin/main`) and the GitHub API were inspected on this date. Nothing in this document is taken from an earlier report unless a check is named. Evidence labels: **RAN** (command executed in this audit), **READ** (file or API response read), **NOT CHECKED**.

## Verified state

| Item | Finding | Evidence |
|---|---|---|
| Visibility, default branch | Public; `main` at `fe00984` | READ (`gh repo view`, `git rev-parse`) |
| Pull requests | 10 merged, 0 open | READ (`gh pr list --state all`) |
| Issues | 0 opened ever | READ (`gh issue list --state all`) |
| CI on `main` | CI, Security and CodeQL succeeded for `fe00984` | READ (`gh run list`) |
| Rulesets | `main-checks`, `main-protection` | READ (`gh api .../rulesets`) |
| Discussions | Disabled | READ (`hasDiscussionsEnabled: false`) |
| Repository description, topics, homepage | Description set; no topics; no homepage; no GitHub Pages | READ (`gh api repos/...`) |
| Labels | 31, including `good first issue`, `help wanted`, `type:*`, `area:*`, `priority:*`, `status:*` | READ |
| Issue forms | 6 forms plus a chooser configuration | READ (`.github/ISSUE_TEMPLATE/`) |
| Tags, releases, `release` environment | None | READ (`/tags` empty, `/environments` empty) |
| `CITATION.cff` | Absent | READ |
| Tests | 74 passed, 0 failed locally | RAN, see [Tests run in this audit](#tests-run-in-this-audit) |

## What already exists (do not recreate)

| Need | Existing document or artifact |
|---|---|
| Problem statement and first demonstration (2.5 kg became 2.5 g) | [README](../../README.md) |
| Contributor path from clone to pull request | [CONTRIBUTOR_JOURNEY.md](../community/CONTRIBUTOR_JOURNEY.md), [CONTRIBUTING.md](../../CONTRIBUTING.md) |
| Six verified good first issues | [GOOD_FIRST_ISSUES.md](../community/GOOD_FIRST_ISSUES.md); not yet published as issues |
| Three public challenges with fixtures and tests | [VERIFICATION_CHALLENGES.md](../community/VERIFICATION_CHALLENGES.md), `examples/challenges/`, `crates/meaningproof-core/tests/challenges.rs` |
| Comparison with hand-written SQL and dbt-audit-helper on 22 cases | [COMPETITIVE_MATRIX.md](../validation/COMPETITIVE_MATRIX.md), `docs/validation/comparison/` |
| Practitioner interview guide and kill criteria | [INTERVIEW_GUIDE.md](INTERVIEW_GUIDE.md), [MVP_ACCEPTANCE_AND_PILOT.md](../validation/MVP_ACCEPTANCE_AND_PILOT.md) |
| RFC process, recognition policy, community roadmap and metrics | [RFC_PROCESS.md](../community/RFC_PROCESS.md), [CONTRIBUTOR_RECOGNITION.md](../community/CONTRIBUTOR_RECOGNITION.md), [COMMUNITY_ROADMAP.md](../community/COMMUNITY_ROADMAP.md), [COMMUNITY_METRICS.md](../community/COMMUNITY_METRICS.md) |
| Release rules and security controls | [RELEASE_POLICY.md](../RELEASE_POLICY.md), [SECURITY_RISK_REGISTER.md](../security/SECURITY_RISK_REGISTER.md), [GITHUB_SETTINGS_CHECKLIST.md](../governance/GITHUB_SETTINGS_CHECKLIST.md) |
| Draft outreach text | Local only and untracked, in the maintainer's private notes; nothing has been posted |

## Gaps

1. **No outside signal.** No external issue or fork-based pull request exists. The need for the tool is an unvalidated hypothesis ([COMMUNITY_METRICS.md](../community/COMMUNITY_METRICS.md)).
2. **Good first issues and challenges are documents, not issues.** A visitor browsing the Issues tab sees nothing. Publishing them is a founder action.
3. **No place for questions.** Discussions are disabled; the issue tracker is for work items.
4. **Challenges require a Rust build.** [VERIFICATION_CHALLENGES.md](../community/VERIFICATION_CHALLENGES.md) gives commands for the reference tool but not a tool-independent statement of the problem, so a person without Rust cannot attempt one.
5. **The challenge set does not cover the two most common product-data defects directly.** Existing challenges are rounding policy, a look-alike character and an unsupported rule. The unit mix-up (kg to g), the lost GTIN leading zero and the scaled amount are fixtures in `examples/supply-chain/` and `examples/finance/` but are not packaged as challenges.
6. **No sixty-second explanation and no honest comparison page.** The comparison evidence exists in [COMPETITIVE_MATRIX.md](../validation/COMPETITIVE_MATRIX.md) but is written as an evidence log, not as guidance on when to use which tool.
7. **No `CITATION.cff`, no repository topics, no landing page.**
8. **Release path unverified.** No tag has been pushed, so `release.yml`, the tag filter and the `release` environment have never run.

## Duplication and mismatch risks

These matter because the project rule is one authoritative source per topic.

| Proposed location (from the execution brief) | Existing authoritative location | Recommendation |
|---|---|---|
| `docs/challenges/` | [VERIFICATION_CHALLENGES.md](../community/VERIFICATION_CHALLENGES.md) and `examples/challenges/` | Extend the existing document and fixtures. Do not create a second challenge tree. |
| `research/benchmark/` | `docs/validation/comparison/` and the results section of [COMPETITIVE_MATRIX.md](../validation/COMPETITIVE_MATRIX.md) | Extend the existing comparison. A top-level `research/` directory would be a third location next to `docs/research/`. |
| A new benchmark dataset | `examples/supply-chain/` (22 cases) and `examples/finance/` (11 targets) | Reuse. Add cases only where a gap is shown. |
| "SQL detected all 22 cases" as a finding to investigate | Already recorded: SQL and MeaningProof both matched 22 of 22 | Keep as stated. No claim of superiority is supported. |

## Misleading or outdated items found

None found in the user-facing documents read for this audit. One point needs care when new material is written:

- "Independent verification": no independent implementation or reviewer exists. The README status table says so.

## Risks

| Risk | Effect | Mitigation |
|---|---|---|
| Launch material overstates maturity | Loss of credibility with the exact audience that can review it | Every draft states experimental status, 0 users, 0 independent reviews, and links to the limits |
| Posting before practitioner input | The need may not exist; public posts are permanent | Interviews first ([INTERVIEW_GUIDE.md](INTERVIEW_GUIDE.md)); posts invite criticism, not adoption |
| Community-rule violations (self-promotion) | Removal or bans | Read each community's current rules on the day of posting |
| Enabling Discussions with nobody to answer | Visible neglect | Enable only when the maintainer commits to a check cadence (see D-02 in the risk register for the single-maintainer risk) |
| Publishing a challenge whose expected answer is wrong | An external reviewer finds it first | Expected results come from the written rules; challenges are run by tests in CI |
| Benchmark built to favor the tool | Invalid evidence | Existing comparison already records the fairness limits; new cases must be written before running any tool |

## Founder decisions required

| # | Decision | Notes |
|---|---|---|
| F-1 | Challenge packaging: extend `docs/community/` (recommended) or create `docs/challenges/` | The second option duplicates files |
| F-2 | Enable GitHub Discussions, and with which categories | Settings > General; categories are set in the web interface |
| F-3 | Publish the six good first issues | Needs the maintainer account; labels exist |
| F-4 | Whether to add `CITATION.cff` and whether it contains the ORCID iD | Publishes a personal identifier; not added without approval |
| F-5 | Repository topics and homepage | Settings > General |
| F-6 | Whether any launch draft is tracked in the repository or kept private | Drafts of posts are normally private until approved |
| F-7 | Any public post, dataset or notebook | Each needs separate approval |

## Safe to do without founder action

Documentation and fixtures that change no behavior and are not published until the next merge: this audit, a sixty-second introduction, a comparison page that links the existing evidence, tool-independent challenge specifications, and draft text. Each still needs a pull request and review before it appears on `main`.

## Tests run in this audit

| Command | Result |
|---|---|
| `cargo test --locked --workspace --all-features` (macOS x86_64, Rust stable) | Passed: 74 passed, 0 failed, summed from the `test result` lines |
| `cargo fmt`, `cargo clippy`, `cargo deny`, `cargo audit`, `scripts/test-scripts.sh` | Not executed in this audit; CI ran them for `fe00984` and succeeded (READ) |
| Release workflow, tag filter | Not executed; no tag exists |

## Phase 6 update (2026-12-03): baseline, public-readiness gaps and launch checklist

This section supersedes the audit above where they differ. The goal changed from preparing documents to making it possible for a stranger to run, question and reimplement the tool without the founder. Nothing below is published; everything is local and uncommitted.

### Baseline (verified in this session)

| Item | Result |
|---|---|
| Branch, HEAD, upstream | `main` at `fe00984`, equal to `origin/main` |
| Working tree | 19 modified and 31 new files (excluding the internal draft `docs/releases/`), all uncommitted; nothing pushed, tagged or merged |
| GitHub | Public; Discussions **disabled**; 0 issues ever opened; 0 open pull requests; 31 labels; no topics; description set |
| Local checks | `cargo fmt --check` passed; clippy `-D warnings` passed; `cargo test --locked --workspace --all-features`: 125 passed, 0 failed (2 of them added in this phase). MSRV 1.88 tests passed locally (123 at that time, before the two case-list tests). `cargo-deny`, `cargo-audit` not run (not installed); CI has not run on any of this |
| Disk | About 900 MiB free; builds are incremental, no clean rebuild was needed |

### The gap that matters most

An independent developer who opens the repository on GitHub today sees the previous README, no specification, no case list, no guide and no new issue forms: **none of the work since the last merge is public**. Everything else in this section is secondary to getting the six commits reviewed and merged (the commands are in [the commit readiness report](PHASE_5_COMMIT_READINESS.md)).

### Public-readiness gaps, and what was done about each

| Gap | State |
|---|---|
| A reader cannot see the whole picture and the honest limits quickly | Fixed: README has a "Challenge it" section with what the project does not claim; [FAQ](../community/FAQ.md) added |
| Challenges were prose; an implementer without Rust had nothing machine-readable | Fixed: [`examples/challenges/cases.json`](../../examples/challenges/cases.json), 33 cases in eight themes, kept in step with the reference by a test; labelled experimental and unreviewed |
| No path for a non-Rust implementation | Fixed: [independent implementations guide](../community/INDEPENDENT_IMPLEMENTATIONS.md) with levels, pitfalls drawn from the decimal and JSON evidence, a stdlib comparison script (run: 33 of 33 agree with the reference) and honest labelling rules; new issue form |
| No form for ambiguity in the written rules | Fixed: issue form **Protocol clarification** |
| Good first issues partly obsolete | Fixed: re-verified; issue 4 (exponents) was done in Phase 5 and replaced; issue 3 corrected; four technical issues T1 to T4 added (each tied to a stated evidence gap) |
| Questions have no place | Needs the founder: enable Discussions (below) |
| No issues are published | Needs the founder: commands below |
| Nothing has been tried on a clean machine | **Not verified.** The build instructions are exercised by CI on Ubuntu for every pull request, but nobody has followed the README on another machine |
| No practitioner has seen any of it | Not addressed here; it is a founder activity |

### GitHub community setup checklist (exact actions for the founder)

| # | Action | Where | Notes |
|---|---|---|---|
| 1 | Sign and push the six commits, open the pull request, wait for CI, merge | Terminal and GitHub | Commands in the commit readiness report. Nothing else is visible until this is done |
| 2 | Enable Discussions | Repository, Settings, General, Features, tick **Discussions** | Currently disabled (`hasDiscussionsEnabled: false`). Enable only if you will read it daily for the first week |
| 3 | Create the categories | Discussions tab, the pencil icon next to Categories | Suggested: **Announcements** (format Announcement), **Questions** (Question and answer), **Verification challenges** (open-ended), **Protocol clarification** (open-ended), **Independent implementations** (open-ended), **Ideas** (open-ended). Categories cannot be created through the API |
| 4 | Add the Discussions link to the issue chooser | `.github/ISSUE_TEMPLATE/config.yml`, in a pull request | Add under `contact_links`: `name: Ask a question or discuss`, `url: https://github.com/sachinkpal/meaningproof/discussions`, `about: Questions, ideas and challenge discussions`. Not applied now, because the link would be broken while Discussions is disabled |
| 5 | Add repository topics | Repository front page, About, gear icon | Suggested: `rust`, `data-quality`, `data-validation`, `decimal-arithmetic`, `json`, `supply-chain`. Topics are discoverability only |
| 6 | Publish the initial issues | Commands below | Ten issues; each has evidence and acceptance criteria |
| 7 | Post the welcome discussion | Discussions, Announcements | Draft in the private launch package |
| 8 | Confirm private vulnerability reporting is on | Settings, Code security | It was enabled earlier; not re-verified in this session |
| 9 | Approve and post announcements, one at a time | Outside GitHub | Drafts only in the private launch package; check each community's rules the same day |

Issue forms now present (9): bug report, feature proposal, protocol or research proposal, semantic verification case, documentation improvement, integration proposal, **independent implementation submission**, **protocol clarification**, and the contact link for private security reports. Both new forms parse as YAML; how GitHub renders them was not checked (it needs the files on the default branch).

### Initial issue set

Ten issues, each from [good first issues](../community/GOOD_FIRST_ISSUES.md): six first issues and four technical ones (T1 verify JavaScript and Go parser behavior, T2 an experimental implementation of levels 1 and 2, T3 re-derive the decimal boundary expectations, T4 run on Windows). Each states the evidence, scope, acceptance and files; none exists to look busy. After the merge, from the repository root:

```sh
section() { awk -v h="$1" '$0 ~ ("^##+ " h) {p=1; next} p && /^##/ {exit} p' docs/community/GOOD_FIRST_ISSUES.md \
  | sed -E 's#\]\(\.\./#](https://github.com/sachinkpal/meaningproof/blob/main/docs/#g; s#\]\(([A-Z_]+\.md)#](https://github.com/sachinkpal/meaningproof/blob/main/docs/community/\1#g'; }
FIRST="good first issue,status:accepted"
section '1\. Test that every finance'      | gh issue create --title "Test that every finance fixture is covered"              --label "$FIRST,type:testing,area:testing"       --body-file -
section '2\. Add `examples'                 | gh issue create --title "Add examples/README.md"                                  --label "$FIRST,type:documentation,area:documentation" --body-file -
section '3\. Test the input size limit'     | gh issue create --title "Test the input size limit at the exact boundary"         --label "$FIRST,type:testing,area:core"          --body-file -
section '4\. Test that exactly 1000'        | gh issue create --title "Test that exactly 1000 rules are accepted"               --label "$FIRST,type:testing,area:core"          --body-file -
section '5\. Test the README'               | gh issue create --title "Test the README example"                                 --label "$FIRST,type:testing,area:cli"           --body-file -
section '6\. Add a worked example'          | gh issue create --title "Add a worked example for each rule kind to the format document" --label "$FIRST,type:documentation,area:documentation" --body-file -
HELP="help wanted,status:accepted"
section 'T1\. Verify'    | gh issue create --title "Verify JavaScript and Go JSON parser behavior recorded in ADR-0007" --label "$HELP,type:research,area:protocol" --body-file -
section 'T2\. An experimental' | gh issue create --title "An experimental implementation of levels 1 and 2 in another language" --label "$HELP,type:testing,area:protocol" --body-file -
section 'T3\. Re-derive' | gh issue create --title "Re-derive the decimal boundary expectations"          --label "$HELP,type:testing,area:core"           --body-file -
section 'T4\. Run the build' | gh issue create --title "Run the build and tests on Windows"            --label "$HELP,type:testing"                      --body-file -
```

The awk and sed extraction was checked on three sections (the first lines print as expected); `gh issue create` was **not** run. Review the body of each before running.

### Founder decisions: which block what

No numbered decision has to be answered before the experimental public launch. D-13 and D-15 block final protocol conformance, not a clearly labelled experimental challenge programme.

| Category | Decisions (existing identifiers only) |
|---|---|
| Blocking protocol conformance | D-13 (observed behavior), D-15a and D-15b (JSON profile, noncharacters), D-6 (review levels), D-20 (the blind-review mechanism), D-9 (standards register entries) |
| Required before the first release | D-18 (the `half_up` name), D-19 (license, after a legal review), D-7 (fate of `examples/` when the first vector exists) |
| Non-blocking community participation | D-10 (a `cli` profile), D-11 (wording of conformance statements; the documents already follow it), D-12 (outreach to find reviewers; deferred), D-16 (location of the specification; keep as is) |
| Suitable for later research | D-15c (the integer range; needs evidence) |

Actions that are yours and have no identifier: the signed commits and the pull request; enabling Discussions; publishing the issues; approving each public post; following the README on a clean machine before any post.

### What remains unverified

The behavior of the GitHub forms and of Discussions; the README quick start on a machine other than the author's; `cargo-deny`, `cargo-audit` and macOS CI results for these changes; JavaScript and Go parser behavior; every rule, test expectation and case-list result by anyone other than their author; the demand for the tool; resource use beyond the measured cases.

