# RFC process

An RFC (request for comments) is how a significant change to MeaningProof is proposed, discussed and decided in the open. Anyone can write one. Writing one does not give anyone implementation or merge authority: the founder decides, as set out in [GOVERNANCE.md](../../GOVERNANCE.md). This document adds the format and the steps; it does not change who decides.

## When an RFC is required

Write an RFC before a pull request when the change:

- adds, removes or changes the meaning of a rule kind, an outcome, an exit code, a reason or error code, or a report or contract field;
- changes the contract or report format, or introduces a schema, a specification or a conformance profile;
- changes how input is parsed or limited, or how decimals are handled;
- adds a crate, a boundary between components, or a dependency to the core;
- introduces fingerprints, signatures, proofs, anchoring or any cryptographic layer;
- adds a supported input format, or an adapter or SDK that other code would depend on.

An RFC is not needed for bug fixes that keep documented behavior, new tests and fixtures, documentation, and refactors that change no behavior. Those follow [CONTRIBUTING.md](../../CONTRIBUTING.md). When in doubt, open an issue and ask. Changes to governance itself use the process in GOVERNANCE.md.

## Steps

1. **Discuss.** Open an issue with the "Protocol or research proposal" form to check that the problem is real and not already covered. Search existing issues and RFCs first.
2. **Draft.** Copy the template below into `docs/rfcs/NNNN-short-title.md` (`NNNN` is the next free number) and open a pull request with status `Draft`. The `docs/rfcs/` directory is created by the first RFC.
3. **Review period.** The pull request stays open for at least 14 days for comment, unless the RFC only fixes a defect. Anyone may comment. The author answers and revises; the history of changes stays visible in the pull request.
4. **Decision.** The founder records one of Accepted, Rejected or Withdrawn, with the reasons, in the RFC and in the pull request. A decision is not a vote. No count of comments or reactions decides it.
5. **After acceptance.** Implementation is a separate pull request that references the RFC and follows the usual rules: tests whose expected results come from the RFC, updated documentation and format registry, a changelog entry, and an [ADR](../architecture/decisions/) if the RFC changes the architecture. The RFC being accepted does not accept any particular implementation.

## Statuses

| Status | Meaning |
|---|---|
| Draft | Open for comment; nothing is decided |
| Accepted | The direction is approved. It is not implemented until a pull request is merged |
| Rejected | Not adopted; the reasons stay in the file |
| Withdrawn | The author stopped; it can be taken up again by anyone |
| Superseded | Replaced by a later RFC, which is linked |

Rejected and withdrawn RFCs are kept, because the reasoning is useful to the next person.

## Template

```markdown
# RFC NNNN: Short title

Status: Draft
Author: <name or GitHub handle>
Created: <date>

## Summary
Two or three sentences.

## Motivation and evidence
The problem, with a concrete example. Mark each statement as fact, assumption
or hypothesis. Say who has the problem and how it is handled today.

## Proposal
Inputs, outputs, validation rules, error behavior, and the effect on existing
outcomes, exit codes, reason codes and report fields. Precise enough that an
independent implementer could build it.

## Alternatives considered
Including doing nothing, and existing standards or tools (for example RFC 8785,
RFC 8949, UCUM, ISO 4217, in-toto, SCITT). Do not claim conformance.

## Compatibility
What changes for existing contracts, reports, fixtures and users. Whether it is
a breaking change, and the migration if so.

## Security and privacy
New inputs, new trust boundaries, resource limits, what a report would
disclose, and how unsupported or ambiguous cases fail (never as PASS).

## Tests
Valid, violating, unsupported and malformed cases with expected results
derived from this proposal, not from an implementation.

## Costs and unresolved questions
Maintenance cost, dependencies added, and what is still open.
```

## Boundaries

- An RFC cannot override the rule that unsupported or ambiguous semantics never produce PASS.
- An RFC cannot grant repository permissions or change release authority.
- Claims about standards, adoption or performance in an RFC need evidence that a reader can check.
