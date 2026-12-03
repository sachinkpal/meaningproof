# Community guide

The MeaningProof community is an open engineering community exploring semantic integrity and verifiable data transformations. The question it works on: how do we preserve and verify meaning when data moves across systems?

This guide describes how participation is organized. A community does not exist yet: on 2026-12-02 there is one maintainer and no outside contributors ([metrics](COMMUNITY_METRICS.md)). Supply-chain product data is the first application area. The ideas are not limited to it, and no other area is implemented.

## Who is welcome

Rust developers, backend and data engineers, software architects, researchers, supply-chain and enterprise-integration practitioners, students, and anyone who wants to write an independent implementation or challenge the rules. Experience with one of these is enough; you do not need all of them.

## Where to start

| If you want to | Read |
|---|---|
| Understand the problem | [FAQ](FAQ.md), [In 60 seconds](MEANINGPROOF_IN_60_SECONDS.md), [why and when not](WHY_MEANINGPROOF.md), [README](../../README.md), [supply-chain scope](../validation/SUPPLY_CHAIN_USE_CASE.md) |
| Build it and make a first change | [Contributor journey](CONTRIBUTOR_JOURNEY.md), then [good first issues](GOOD_FIRST_ISSUES.md) |
| Try to break the rules | [Verification challenges](VERIFICATION_CHALLENGES.md) (33 public cases), [independent implementations](INDEPENDENT_IMPLEMENTATIONS.md), [testing program](TESTING_PROGRAM.md) |
| Propose a change to rules or formats | [RFC process](RFC_PROCESS.md) |
| Understand how decisions are made | [Governance](../../GOVERNANCE.md), [pull request governance](../security/PR_GOVERNANCE_POLICY.md) |
| Know how contributions are credited | [Recognition](CONTRIBUTOR_RECOGNITION.md) |
| See what is planned for the community | [Community roadmap](COMMUNITY_ROADMAP.md) |

## What anyone can do, and what stays controlled

Anyone can read the repository, fork it, open issues and submit pull requests. Contributing does not give write access.

| Area | You can | Needs the stated process first |
|---|---|---|
| Core development | Fix defects, improve errors, add tests, measure performance | Changing outcomes, exit codes, reason codes or report fields: an accepted issue or [RFC](RFC_PROCESS.md) |
| Testing | Submit and review cases, propose adversarial inputs | Expected results must come from the written rules, not from the tool's output |
| Rules and format research | Write proposals and standards analyses | Normative changes: [RFC](RFC_PROCESS.md) and the founder's decision |
| Supply-chain research | Describe real mappings and failures, review use-case assumptions | No confidential data; no GS1 or UCUM conformance claims |
| AI verification research | Write notes, evaluation designs and critiques | No AI component is part of the verifier |
| Independent implementations | Build one and test it against the published cases | Interoperability is claimed only after shared test vectors exist and pass |

Contributors cannot merge, change repository settings, bypass required checks or publish releases. Security reports go through the private process in [SECURITY.md](../../SECURITY.md), never through issues.

## Where each kind of request goes

| Request | Route |
|---|---|
| Something is broken or wrong | Issue form: Bug report |
| An improvement to the tool or tests | Issue form: Feature proposal |
| A change to rule semantics, the contract or report format, or a research direction | Issue form: Protocol or research proposal; significant ones follow the [RFC process](RFC_PROCESS.md) |
| A transformation example that should PASS, FAIL or be INDETERMINATE | Issue form: Semantic verification case |
| An experimental implementation in another language | Issue form: Independent implementation submission ([guide](INDEPENDENT_IMPLEMENTATIONS.md)) |
| A rule that is ambiguous, missing or contradictory in the documents | Issue form: Protocol clarification |
| Documentation that is wrong, unclear or missing | Issue form: Documentation improvement |
| Connecting MeaningProof to another tool, format or language | Issue form: Integration proposal |
| A question or an idea that is not yet a proposal | GitHub Discussions, once the maintainer enables them. Until then, use the Documentation improvement form if the documentation did not answer it |
| A security vulnerability | Private advisory form in [SECURITY.md](../../SECURITY.md) |

## Labels

These are the repository's labels. Issue forms apply `type:` and `status:triage` automatically; the maintainer sets the rest.

| Group | Labels |
|---|---|
| Type | `type:bug`, `type:feature`, `type:documentation`, `type:research`, `type:security`, `type:refactor`, `type:testing` |
| Contribution | `good first issue`, `help wanted`, `community contribution` |
| Area | `area:core`, `area:cli`, `area:protocol`, `area:architecture`, `area:security`, `area:documentation`, `area:testing` |
| Priority | `priority:p0` immediate, `priority:p1` before external contributions at scale, `priority:p2` before an alpha release, `priority:p3` long term |
| Status | `status:triage`, `status:accepted`, `status:in-progress`, `status:blocked`, `status:needs-review` |

A `good first issue` is a small change with a clear expected outcome, a named file, and no effect on normative behavior. A change to outcomes, codes, formats or rule semantics is never a good first issue.

## Project board

A board with the columns Backlog, Ready, In Progress, In Review and Done is planned ([community roadmap](COMMUNITY_ROADMAP.md)). It will hold only public work. It does not exist yet.

## Review

The maintainer reviews pull requests when time allows; there is no response-time commitment. Verification logic, protocol definitions, security, CI and release configuration, and governance always need the founder's review through code owners. With one maintainer, no review is independent of the author of the rules, and the project says so in its documents.

## Independent challenge

Challenging a rule, a test expectation or a claim is a contribution. A documented, reproducible disagreement is welcome, including one that shows a documented behavior is wrong.
