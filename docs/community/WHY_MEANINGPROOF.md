# Why MeaningProof, and when not to use it

This page is an honest comparison, not a claim of superiority. Evidence is cited; where none exists, the text says so. The tool is an experimental alpha used on synthetic data only.

## The question

Does a declared, reusable, per-rule check of source versus target add something over what teams already do? It is a hypothesis under test, not a result.

## What each approach is good at

| Approach | Helps with | Does not help with |
|---|---|---|
| **JSON Schema** (or an equivalent schema) | Shape and type of one document: required fields, types, patterns, ranges | Comparing two documents. A weight of `2.5` and a weight of `2500` are both valid. In the repository's comparison, a schema-level data contract tool caught a missing and a changed currency but accepted a 100x scaling error, a sign flip, a one-cent drift and a changed identifier, because each is a well-formed value ([evidence](../validation/COMPETITIVE_MATRIX.md), observation 1) |
| **SQL** | Anything you can write as a query over both datasets, at scale, inside the warehouse, with existing skills and tooling | Nothing in principle. Hand-written SQL reached the same per-rule outcome as MeaningProof on all 22 synthetic scenarios (see below) |
| **Application-specific validation code** | Full flexibility; can use any domain knowledge | Reuse and review: rules live in code, differ per project, and are hard to compare across systems |
| **dbt-audit-helper style comparison** | Showing which columns or rows differ between two relations | Stating why. It has no notion of a rule or an expected unit; in the comparison it missed three of 22 scenarios until extra columns were added by the SQL author |
| **MeaningProof** | A contract that states, per attribute, what must be preserved (identity, converted quantity, minor-unit amount); exact decimals; a distinct result for malformed input and for undecidable rules; per-rule reason codes; offline and deterministic | Everything outside the three implemented rule kinds, scale, batch runs, record matching, and any claim of correctness beyond the contract |

## What the 22-case comparison shows

On 22 synthetic ERP-to-PIM scenarios, written down before any tool was run, MeaningProof matched all 22 expected outcomes and so did hand-written SQL. A dbt-audit-helper setup matched 19 without extra columns and 21 with them ([COMPETITIVE_MATRIX.md](../validation/COMPETITIVE_MATRIX.md), results and fairness assessment).

What that means:

- **Detection is not the differentiator.** For these defects, a competent SQL author reaches the same answers. No claim that MeaningProof detects something SQL cannot is supported.
- **The comparison favors SQL.** The SQL author knew the scenarios in advance and copied MeaningProof's reason-code vocabulary after seeing its output. Expected outcomes were written from MeaningProof's own rules, so they are not an independent oracle.
- **What is not measured.** Authoring effort for a contract, maintainability, performance, volume, nested data, a blind author, a second set of attributes. The SQL file was 76 non-comment lines for 7 rules; the contract is 7 rules in 26 lines of JSON. That is a line count, not evidence that one is easier.

## Where a declarative contract might add value (hypotheses)

1. **Reuse and review without SQL skills.** Someone who does not write SQL can read a rule such as "net weight in grams equals net weight in kilograms times 1000".
2. **Distinct outcomes.** FAIL (rule violated), ERROR (input unusable) and INDETERMINATE (cannot decide) are different results with different reasons. Hand-written SQL can do this, but nothing forces it to.
3. **Portability.** The contract does not depend on a database. It can in principle be applied between systems that share no engine. Only one implementation exists, so portability across implementations is untested.
4. **Same input, same report.** Determinism and the reason-code registry are tested; they are also achievable in SQL.

None of these has been validated with practitioners. The [interview guide](../validation/INTERVIEW_GUIDE.md) and the [acceptance criteria](../validation/MVP_ACCEPTANCE_AND_PILOT.md) define how to test them and what result would show the idea is not worth continuing.

## When not to use it

- You already have a working SQL or dbt check and your team is comfortable maintaining it.
- You need to compare millions of rows, match records or run in a warehouse. The tool compares one record pair per run.
- You need GTIN check digits, unit registries, currency conversion or relationship rules. None is implemented; relationship rules report INDETERMINATE.
- You need a signed proof or an audit trail. Not implemented.

## What would change this assessment

A practitioner who describes a real mapping defect that existing checks missed; an independent reviewer who finds the rules wrong; a blind SQL author who finds the SQL harder than the contract, or easier; a second implementation that disagrees with the first. Any of these is welcome through the [testing program](TESTING_PROGRAM.md) or an issue.
