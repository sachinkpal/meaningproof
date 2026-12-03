# Frequently asked questions

Written for a developer who has never heard of MeaningProof. Status: experimental public alpha, one maintainer, no known users, no independent review of any rule, test or document.

## Why does MeaningProof exist?

Data moves between systems through mappings: an ERP to a product catalog, a cents field to a decimal field, a kilogram column to a gram column. A mapping can keep the data perfectly well formed and still change what it means: a weight of 2.5 kg becomes 2.5 g, a GTIN stored as text becomes a number and loses its leading zero, an amount in cents is copied as if it were dollars. MeaningProof is a small local tool that checks, under a contract you write, that the things you declared important survived the transformation, and that explains each result.

Whether this problem is common enough to need a dedicated tool is **unproven**. No practitioner has been interviewed and nobody uses the tool. Evidence that it is not needed is as welcome as evidence that it is.

## Why is ordinary validation not always enough?

A check of one document, such as a schema, asks "is this record well formed?". Both 2.5 kg and 2.5 g are well formed. The defect appears only when you compare the source with the target, under a statement of how one should map to the other. That comparison can be written in many ways (see the next two questions). MeaningProof is one way, with exact decimals and explicit rules.

## How is it different from schema validation?

A schema (JSON Schema and similar) describes one document. It cannot say that a value in one document must equal a converted value in another. In the repository's comparison, a schema-level contract tool caught a missing and a changed currency but accepted a 100 times scaling error, a sign flip and a changed identifier. See [Why MeaningProof](WHY_MEANINGPROOF.md).

## How does it relate to SQL and existing validation tools?

On 22 synthetic cases, hand-written SQL reached the same result as MeaningProof on all 22. **That is not evidence that MeaningProof is better**, and this project makes no such claim. The comparison was written by the person who wrote the tool, with the scenarios known in advance, so it favors SQL and says nothing about effort, maintainability or demand. The open question is whether a declarative, reusable contract with explicit outcomes is easier to write, review and share than SQL, which nobody has measured. You are welcome to try the same cases in your tool of choice and report the result.

## Why does it not establish real-world truth?

A PASS means that the rules in a contract held for these two documents. It does not mean either document is true, that the contract is complete, or that the data meets any industry standard. If the source is wrong, a faithful copy is still wrong.

## Why is it not a blockchain product?

It needs none. It runs offline on local files, deterministically, with no network, database or token. A signed or anchored proof is a possible future layer for people who want to show a result to a third party; it is not implemented, and a hash or an anchor would not make the data true. The verification stands on its own.

## What is implemented today?

A Rust command-line tool and library that checks three rule kinds (identity, quantity with a declared conversion factor, monetary amounts including minor units), with exact decimals, strict JSON parsing, explicit outcomes (PASS, FAIL, INDETERMINATE, ERROR) with reason codes, and reports that contain no input values unless asked. 125 tests pass locally (the project's CI has not yet run on the latest changes). Details: [README](../../README.md).

## What remains experimental?

Everything. In particular: the protocol specification is a draft that nobody has reviewed; the contract and report schemas do not exist; there is no conformance suite; the JSON input rules are not final; the rule semantics come from one author. Not supported: GTIN or GS1 validation, a units registry (UCUM), a currency list (ISO 4217), currency conversion, relationships between attributes (reported as INDETERMINATE), batches, record matching, formats other than JSON, and any claim of scale or production readiness.

## How can I challenge it?

1. Build it and run a case: [verification challenges](VERIFICATION_CHALLENGES.md). There are 33 public cases in [`examples/challenges/cases.json`](../../examples/challenges/cases.json), each with a question, the files and what the reference reports.
2. If you think a result is wrong, open a **Semantic verification case** issue with your reasoning. A documented disagreement is a contribution.
3. Write your own implementation in any language and compare ([independent implementations](INDEPENDENT_IMPLEMENTATIONS.md)). Where the written rules left you guessing, tell us.
4. Find a transformation defect that the tool cannot see: that is the most valuable report.

## Is it secure?

It is a local tool with no network function, no stored data and no secrets, with size, depth and rule-count limits, and no unsafe code. It has not been audited, it has no fuzzing yet, and its security review was done by its own author. See the [security review](../security/PHASE_5_SECURITY_REVIEW.md). Report vulnerabilities privately as described in [SECURITY.md](../../SECURITY.md).

## Can I use it in production?

No. It is an alpha with no stable protocol and no compatibility promise between versions.
