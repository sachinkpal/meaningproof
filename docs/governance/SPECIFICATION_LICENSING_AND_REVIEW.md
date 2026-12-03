# Specification licensing and independent review: proposal

Status: proposal, 2026-12-03, updated after the founder's decisions of that date. **The license is not selected and is not finalized by this document**, and nothing is published. Independent review is approved as a required principle; the mechanism below is a proposal (D-20). This document is not legal advice; license choice for a specification and a patent policy should be reviewed by a lawyer before the first public release of the specification. License summaries below are from general knowledge of the licenses and were not re-verified against the license texts in this session.

## 1. Where things stand

| Artifact | License today | Source |
|---|---|---|
| Source code | Apache-2.0 | `LICENSE`, `NOTICE` |
| Documentation | Not decided. "Treat the documentation as Apache-2.0 too until decided" | README, `CONTRIBUTING.md` |
| Specification text | Not decided | Project rules: "Specification license and patent policy are undecided; do not assume one" |
| Conformance vectors | Not decided | |
| Contributions | Under the Developer Certificate of Origin and licensed under Apache-2.0 as stated in `CONTRIBUTING.md`; contributors keep their copyright; no contributor license agreement. Whether that statement covers specification text and vectors is part of D-19 | `CONTRIBUTING.md`, `GOVERNANCE.md` |

Consequence: until a license is set for the specification and the vectors, a third party cannot be sure what they may copy. Vectors are intended to be copied into other repositories, and a specification is intended to be implemented by others. The longer text and vectors are accepted from outside contributors without a decision, the harder a later change becomes: with the DCO and no assignment, relicensing needs the consent of each contributor.

## 2. What the licenses do (summary)

| License | Permits | Conditions | Patents | Notes |
|---|---|---|---|---|
| Apache-2.0 | Use, copy, modify, distribute, including in implementations | Keep the license and notices; state changes | Contributors grant a patent license for their contributions; the license ends for a party that sues over patents in the work | Already the license of the code. Designed for software, used also for documents and specifications |
| CC BY 4.0 | Copy, adapt, redistribute | Attribution; indicate changes | Does not license patents or trademarks | Common for text. Not designed for software |
| CC0 1.0 | Dedicates the work to the public domain as far as law allows, with a fallback license | None | Does not grant patent rights | Common for test data. No attribution is required, so provenance is not preserved by the license |
| Licenses with a patent-policy framework (for example those of standards bodies) | Implementation of the specification under stated commitments | Participation rules | Commitments from participants | Needs a body or a policy; heavy for a one-maintainer project. Not evaluated in detail |

## 3. Options

| Option | Specification text | Vectors | Strengths | Weaknesses |
|---|---|---|---|---|
| A | Apache-2.0 | Apache-2.0 | One license for the repository; consistent with the present documentation statement; includes a patent grant from contributors; implementers may embed vectors in their test suites with a notice | Not designed for prose; derivative specifications must carry the license and notices |
| B | CC BY 4.0 | CC0 1.0 | Familiar for text; vectors with no conditions | Two more licenses; no patent grant for the text; no attribution trail for the vectors |
| C | CC BY 4.0 | Apache-2.0 | Text under a text license; vectors with a patent grant | Mixed licenses to explain |
| D | A policy-backed model under a foundation or standards body | Same | A patent policy others can rely on | Needs a body; a decision about governance well beyond the current scope |

## 4. Recommendation and legal-review checklist

Recommend **A** as a draft position only, to confirm after a legal review:

1. It adds no new license to the repository and matches what the documents already say.
2. It carries a patent grant, which matters for a specification that others will implement, and which CC licenses do not provide.
3. The DCO already gives inbound equals outbound licensing for contributions under it.
4. A move to D, if ever needed, would involve all contributors anyway.

The founder has not selected a license, and this document does not. Decision **D-19** stays open and is not to be taken before a legal review.

**Checklist for the legal review.** Questions to put to a lawyer qualified in the founder's jurisdiction and, for patents, in software standards. The list is not complete and is not advice.

| # | Question |
|---|---|
| 1 | Is Apache-2.0 appropriate for the text of a specification and for test data, or does a document license (for example CC BY 4.0) or a data license (for example CC0) fit better? Are mixed licenses within one repository a problem for downstream users? |
| 2 | Does the DCO sign-off and the sentence in `CONTRIBUTING.md` ("Contributions are licensed under the Apache License 2.0") reach specification text and vectors submitted by outside contributors? What must be added, if anything, to make that clear? |
| 3 | The patent position: what does the founder's contribution grant, and what would a contributor's patent grant under Apache-2.0 cover for a specification (as opposed to code)? Is a separate patent policy statement needed before others implement the specification? |
| 4 | Can an implementer legally copy vectors and requirement text into another repository and under what notice? What attribution is required? |
| 5 | Trademark and name: is "MeaningProof" used in a way that needs a policy for conformance statements (so that a statement cannot imply endorsement)? No certification mark is proposed. |
| 6 | Relicensing: what would be needed to change the license later, given contributors keep their copyright and no assignment exists? |
| 7 | Third-party text: the specification quotes or refers to IETF RFCs. What limits apply to quoting them, and should quotations be kept to the minimum? |
| 8 | Reviewers' submissions: under which terms are review records and reasoning, contributed through issues, licensed and retained? Is a consent to being named needed? |
| 9 | Jurisdiction: does the founder's location or an employer have a claim on this work? (A founder question as much as a legal one.) |
| 10 | Data: vectors are synthetic. Is a statement to that effect, and a prohibition on adding real data, sufficient? |

Before any publication of the specification or the vectors: the legal review above; a decision on a patent policy statement; a statement of the license in a README or header for each directory. Specification text and vectors are licensed as a whole and not file by file.

## 5. Proposal for independent review without meetings or direct outreach

**Goal.** Obtain at least one reviewer who re-derives expected results independently (independence level O2 in RFC 0002), through channels that work without the founder contacting anyone.

### 5.1 Process: blind expected-result review

The process is precise so that the result can be read by a third party. It is the same procedure as RFC 0002 section 8.

1. **Pack.** A review pack is a public document set that contains, for a family of requirements: the requirement text of the specification, and for each case the three inputs, and nothing else: no expected result, no reference output, no justification.
2. **Independent derivation.** The reviewer receives the specification and the inputs and derives the expected semantic outcome by themselves: the overall outcome, the per-rule outcome and reason code, and, for an input error, the code and the input. They record how (any arithmetic, and the method).
3. **Reasoning first.** The reviewer writes the reasoning down and submits it **before seeing the author's expected answer, any implementation output, or the reference implementation's behavior**. The reviewer states whether they ran the reference implementation. A review submitted after seeing any of these is not counted as independent.
4. **Submission.** As an issue (a dedicated form, planned under `.github/ISSUE_TEMPLATE/`; not created) or as a pull request adding a review file. A submission is data, not code.
5. **Comparison.** Only after submission, the maintainer compares it with the author's expected results.
6. **Documented differences and adjudication.** Each difference is recorded in the open with its cause: requirement ambiguous, vector wrong, or reviewer error. The maintainer adjudicates in public and gives the reason; a finding that changes the text or the vector goes through a pull request. A difference is never resolved by editing the expected result to match an implementation.
7. **Provenance retained.** For every vector the repository keeps: reviewer handle, date, the declaration of independence, whether the reference was run, the reasoning, the agreement or differences, the adjudication and the level reached (O2 or O3 in RFC 0002). The record is kept in the vector's `review` block and in the history, and is never rewritten. A reviewer may ask not to be named; the review is then recorded without the name (the recognition policy applies).
8. **Internal review is labeled internal.** A check by the maintainer or by an automated tool is an internal review. It is recorded as such and never presented as an external independent review, and it does not raise a vector above O1.

Cases use synthetic data only. Submissions contain no secrets.

### 5.2 Channels (all asynchronous and already supported by GitHub)

| Channel | Use | Needs approval |
|---|---|---|
| A tracking issue "Independent review wanted" with the `help wanted` label | Discoverable by anyone browsing the repository | Yes, publishing an issue |
| The README line and the [good first issues](../community/GOOD_FIRST_ISSUES.md) "Help wanted" entry (already present: "review the rule semantics and expected results") | Visible to visitors | Already published |
| The RFC process comment period (14 days minimum) on each normative change | Reviewers of the text | Yes, when the RFC is opened |
| GitHub Discussions, if enabled | Questions from reviewers | Founder decision on enabling it |
| A short note in the announcement posts that the project is looking for reviewers | Passive visibility | Yes, any post |

The project does not message individuals, does not ask a named person to review, and does not offer payment, titles or any compensation (see [recognition](../community/CONTRIBUTOR_RECOGNITION.md)).

### 5.3 Independence

A reviewer is independent for a vector if they did not write it, did not see the author's result or any implementation output before submitting, and declare any relationship with the maintainer or an implementation. The declaration is by the reviewer and cannot be verified by the project; this is a stated limit. The maintainer decides whether to count a review and says why in the record. Reviews by automated tools do not count as independent (point 8 above).

### 5.4 Reporting

Publish the number of reviewers, the number of cases reviewed, and the agreement rate with all disagreements, including the result "no reviewer came forward". Do not claim review that did not happen.

### 5.5 Cost and risks

| Risk | Handling |
|---|---|
| No reviewer comes forward | Report it. The suite stays a draft (RFC 0002). The founder may decide to approach a research group or a standards community, which involves outreach and is a separate decision (D-12) |
| A reviewer misreads the text | That is useful: the text is ambiguous. Fix the text |
| Collusion or fake identities | Cannot be excluded for a one-maintainer project. Weight reviews by the quality of the derivation, not by identity |
| Maintainer load | No response-time promise; the review pack is generated once per family |
| A reviewer's license to the submission | Contributions follow the DCO; the license decision D-19 should come first |

### 5.6 What this proposal does not do

It does not create a certification, a registry of reviewers or implementations, or an accreditation. It does not set up a body.

## 6. Decisions

| ID | Decision | Recommendation |
|---|---|---|
| D-19 | License for specification text and vectors, patent position, and legal review. The license is **not** selected | Option A as a draft position, subject to the legal review in section 4, decided before any outside contribution to the specification is accepted |
| D-20 | Approve the blind-review mechanism and the channels above (independent review as a required principle is already approved) | Approve the mechanism now; publish the tracking issue only with the first review pack |
