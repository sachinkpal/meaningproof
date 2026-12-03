# RFC 0002: Specification and conformance framework for independent verifiers

Status: Draft. Nothing in this document is decided or implemented, apart from the founder's approvals recorded in the decision summary. Revised twice on 2026-12-03: for specification-first development, and after the founder's decisions on decimals, unknown members, error precedence, the JSON profile, observed behavior, nesting, licensing and review. No part of the proposal below has been reviewed by anyone other than its drafter; no review described here is an external independent review.
Author: drafted for the maintainer's review
Created: 2026-12-03

## Summary

MeaningProof will be independently implementable and testable only if its behavior is written down independently of the Rust code. This RFC proposes the order of work and the framework: first a normative specification and a gap resolution, then a requirement registry, a versioned test-vector format, a process-based adapter interface so that no Rust is needed, a standard-library Python runner, a procedure that keeps expected results independent of the reference implementation, four conformance statuses and versioning rules. It creates no certification, no registry of implementations and no second implementation, and it publishes no mandatory vector until the semantics a vector tests are settled and independently reviewable.

Companion documents: [specification draft](../specification/PROTOCOL_SPECIFICATION.md), [gap resolution register](../specification/GAP_RESOLUTION_REGISTER.md), [observed behavior classification](../specification/OBSERVED_BEHAVIOR_CLASSIFICATION.md), [contract strictness review](../specification/CONTRACT_STRICTNESS_REVIEW.md), [traceability matrix](../specification/TRACEABILITY_MATRIX.md), [decimal semantics record](../architecture/decisions/ADR-0006-decimal-semantics.md), [JSON profile record](../architecture/decisions/ADR-0007-json-input-profile.md), [standards register](../standards/STANDARDS_REGISTER.md), [licensing and review proposal](../governance/SPECIFICATION_LICENSING_AND_REVIEW.md), [conformance readiness](../archive/CONFORMANCE_READINESS.md).

## Motivation and evidence

Facts, checked on 2026-12-03:

- Before this work the only description of the behavior was [MVP_CONTRACT_AND_REPORT.md](../design/MVP_CONTRACT_AND_REPORT.md), which states it is not a specification, and the Rust types (`contract.rs`).
- A specification draft now exists with 93 numbered requirements. Of these, the basis of each is recorded: established in the documents and observed, observed only, proposed, or a proposed change to the reference. The reference implementation matches the documents on most points. Recorded differences: the documents say "28 significant digits" while the reference accepts a 96-bit coefficient (G-02; under the preferred model M2 the documents are what change); the reference refuses some exactly representable products (G-03); it checks structure before version (G-05); it ignores extra members in two nested objects and in reserved rules (G-25, G-11); it accepts Unicode noncharacters (G-08); and the documents say nesting depth 128 where 127 is the limit (G-06).
- 21 gaps were recorded in the readiness analysis; each has a proposal in the gap register. A 22nd (G-25) was found while resolving them.
- The 74 existing tests have expectations written by the same author as the implementation. They cannot be called independent.
- No independent implementation and no independent reviewer exist.

Hypothesis (not evidence): the discrepancies that matter most to a second implementer are at boundaries (limits, error precedence, rounding direction, codes), not in the main rule semantics. The reconciliation so far supports this: the three reference differences are all at boundaries.

## Proposal

### 1. Principles

1. Authority order: specification, schemas, requirements, vectors, reference implementation, SDKs. A vector never takes its expected result from running an implementation.
2. The specification describes a protocol that can be implemented without reading Rust. The Rust code is evidence of existing behavior and may be wrong.
3. Where the specification is silent or the documents and the code differ, the difference is recorded as a gap, resolved by an explicit decision, and no vector is written for the point until it is resolved.
4. Conformance needs no network, cloud, blockchain, database or key.
5. The runner treats vectors and implementation output as untrusted and never executes their content.
6. Uncertainty is never PASS, in the protocol and in the evaluation.

### 2. Order of work: specification first

| Stage | Work | Exit criterion |
|---|---|---|
| 0a. Draft and reconcile | The specification draft, the gap register, the decimal record, the standards register, the traceability matrix. **Done as drafts on 2026-12-03** | Drafts exist and cite evidence for each proposed rule |
| 0b. Decide | The founder decides D-3, D-4, D-13 to D-15, D-17, D-18, D-21 and D-22 (see the decision summary). Where a decision changes the reference behavior, the change is made in a separate step with an ADR, regression tests and a changelog entry | Every gap is marked resolved, excluded or deferred; the specification text has no pending X item |
| 0c. Schemas | JSON Schema 2020-12 for the contract and the report. They belong to the specification | Schemas validate the shipped examples; the schemas disagree with no requirement |
| 0d. Accept | Open the specification for comment for at least 14 days and record the founder's decision under the RFC process | Specification version 0.1.0 accepted as the basis for vectors |
| 1. Requirement registry and vector schema | Requirement IDs come from the specification; a registry file maps them to vectors | The registry check runs |
| 2. First vectors | Vectors for requirements with basis E, or O and P after confirmation. No vector for a requirement marked "unspecified by design" or pending a decision | Each vector has a derivation; none is mandatory |
| 3. Runner | The Python runner and the reference's adapter manifest | The runner runs the reference and a deliberately broken implementation, and reports the broken one non-conformant |
| 4. Independent review | At least one reviewer re-derives expected results blind | Review records exist; disagreements are resolved in the open |
| 5. Remaining families | Vectors for gaps as they are resolved | The registry shows every active requirement covered |
| 6. Second implementation | A TypeScript implementation written from the specification | Both pass the shared vectors; discrepancies recorded. Only then may interoperability be stated, with scope |
| 7. Profiles and claims | The wording of statements | Founder approval |

A mandatory vector may not be published before stage 4 for its requirement. Stages 1 to 3 may start for the families whose requirements have basis E and no open decision (for example outcomes and aggregation, presence, identity). Quantity, monetary and input-error vectors wait for D-3 and D-4.

### 3. Documentation structure

Reuse of existing locations first; new locations only where a new kind of artifact appears.

| Location | Content | State |
|---|---|---|
| `docs/design/MVP_CONTRACT_AND_REPORT.md` | Description of the implemented MVP; stays as an informative document; gets corrected where it is wrong (G-02, G-06, G-25) only after decisions | Exists |
| `docs/specification/PROTOCOL_SPECIFICATION.md` | The normative text. One document first; split by area only when it becomes too large to review | Draft created |
| `docs/specification/GAP_RESOLUTION_REGISTER.md`, `OBSERVED_BEHAVIOR_CLASSIFICATION.md`, `CONTRACT_STRICTNESS_REVIEW.md`, `TRACEABILITY_MATRIX.md` | Evidence, per-item classification of observed behavior, the strict-object review and traceability for the draft | Drafts created |
| `docs/architecture/decisions/` | ADRs, including ADR-0006 (decimals) and ADR-0007 (JSON input profile) | Exists; both proposed |
| `docs/standards/STANDARDS_REGISTER.md` | The register the project rules require | Draft created |
| `docs/rfcs/` | This RFC and RFC 0001 (contract and report compatibility) | Exists |
| `docs/governance/SPECIFICATION_LICENSING_AND_REVIEW.md` | License options and the review mechanism | Draft created |
| Specification schemas | `docs/specification/schemas/` (contract, report) | Not created |
| `conformance/` (top level, outside `crates/`) | `requirements/`, `vectors/`, `schemas/` (vector, adapter), `profiles/`, `runner/` | Not created; created with its first artifact, not before |

The specification MUST NOT refer to Rust types, crate names or file paths. The traceability matrix and the gap register are where references to the code live. A requirement whose only evidence is the code is marked O and needs confirmation.

Splitting the MVP document: its normative content moves into the specification once accepted; the MVP document then keeps what is implementation-specific (CLI, exit codes, limits of the reference, MSRV). Until then both exist and the specification states the differences. That avoids two definitions: the MVP document will say it is superseded in the sections the specification covers.

### 4. Requirement registry

Each requirement has an ID (`MPR-<area>-<number>`), the specification version that introduced it, normative text, a status (Active, Deprecated), a mandatory flag decided at stage 4, and the vectors that cover it. A requirement without a vector is reported by a registry check; a vector without a requirement is rejected. The IDs are the ones in the specification draft; no other document defines its own.

### 5. Test-vector format

A vector is one JSON file, format `meaningproof.conformance-vector`, version `0.1.0` (draft). Inputs are carried as text or base64 so that malformed JSON, duplicate keys and invalid UTF-8 can be represented; a parsed JSON value would lose them.

```json
{
  "vector_format": "meaningproof.conformance-vector",
  "vector_version": "0.1.0",
  "id": "MPV-QTY-0003",
  "title": "A weight left unconverted fails",
  "requirements": ["MPR-QTY-003", "MPR-QTY-004"],
  "protocol": { "contract_version": "0.1.0" },
  "profiles": ["core"],
  "mandatory": false,
  "inputs": {
    "contract": { "text": "{\"format\":\"meaningproof.semantic-contract\",\"version\":\"0.1.0\",\"id\":\"vec.example\",\"rules\":[{\"kind\":\"quantity\",\"id\":\"net-weight\",\"factor\":\"1000\",\"source\":{\"value\":\"/w\",\"unit\":\"/u\",\"expected_unit\":\"kg\"},\"target\":{\"value\":\"/w\",\"unit\":\"/u\",\"expected_unit\":\"g\"}}]}" },
    "source":   { "text": "{\"w\":\"2.5\",\"u\":\"kg\"}" },
    "target":   { "text": "{\"w\":\"2.5\",\"u\":\"g\"}" }
  },
  "parameters": { "max_input_bytes": 8388608 },
  "expected": {
    "outcome": "FAIL",
    "summary": { "pass": 0, "fail": 1, "indeterminate": 0, "error": 0 },
    "results": [
      { "rule_id": "net-weight", "kind": "quantity", "outcome": "FAIL", "code": "VALUE_MISMATCH" }
    ]
  },
  "justification": {
    "reasoning": "MPR-QTY-003: the expected target is the exact product of the source value and the factor, 2.5 times 1000. MPR-QTY-004: it differs from the target 2.5 and is not its negation, so FAIL with VALUE_MISMATCH.",
    "derivation": "2.5 * 1000 = 2500, by hand; no implementation was run."
  },
  "review": { "status": "proposed", "author": "<name>", "reviewers": [] }
}
```

Illustrative only; it is not part of any suite. Its expected result was derived from the requirement text and compared with the reference tool only afterwards.

| Field | Meaning |
|---|---|
| `id` | `MPV-<family>-<number>`, unique, never reused |
| `requirements` | One or more requirement IDs from the specification. A vector without one is invalid. A vector MUST NOT cite a requirement that is pending a decision (basis X) or unspecified by design |
| `protocol.contract_version` | The contract version the vector targets. An implementation that does not declare it gets `UNSUPPORTED` |
| `profiles`, `mandatory` | Which profiles include it and whether it is mandatory there. `mandatory` may be true only after stage 4 |
| `inputs.*` | Exactly one of `text` (UTF-8 string) or `base64` (raw bytes) |
| `parameters` | `max_input_bytes`, small enough that no vector needs a large file. The default limit (8 MiB) is an implementation default and is not conformance-tested |
| `expected.outcome` | PASS, FAIL, INDETERMINATE or ERROR |
| `expected.error` | For input errors: `code` and `input` (`contract`, `source`, `target`); `results` is then empty |
| `expected.summary`, `expected.results` | Counts, and per rule in contract order: `rule_id`, `kind`, `outcome`, `code` |
| `justification` | `reasoning` from the requirement text; `derivation` of any arithmetic by a method independent of the implementation under test |
| `review` | Author, reviewers, status (`proposed`, `reviewed`, `accepted`) and the independence level reached |

**Authoring constraints** (from the specification): one defect per rule and, within one input, one parse-level defect, because the order among several is unspecified (MPR-QTY-006, MPR-MON-006, MPR-ERR-003, MPR-ERR-006, MPR-ERR-007); a vector that tests the stage order has exactly one defect at each of two stages and expects the earlier one (MPR-ERR-001); product vectors stay in the agreement region of ADR-0006 until D-22 is decided; no vector for a requirement whose basis is X or whose decision is open; no mandatory vector before independent review; synthetic data only.

**What is compared:** headline outcome, error code and input, summary counts, and per-rule `rule_id`, `kind`, `outcome`, `code` in order. **Not compared:** messages, `detail`, values in full disclosure, `engine_version`, key order, whitespace, bytes (MPR-DET-003, MPR-RPT-005).

Vectors are data. A vector that names a command, a path or a URL is invalid by schema.

### 6. Adapter interface

An implementation in any language provides an adapter: an executable and a manifest.

- **Manifest (JSON):** implementation name and version; supported contract versions (resolves G-21); supported profiles; the command line with placeholders for the three input files and the size limit; a per-vector timeout.
- **Invocation, one process per vector:** the runner writes the three inputs as files in a fresh temporary directory, runs the command in a clean environment with that directory as the working directory, and reads one JSON report from standard output. The runner ignores the exit code, because the reference CLI exits non-zero for FAIL, INDETERMINATE and ERROR.
- **Reference adapter:** the reference CLI already fits: `meaningproof verify --contract {c} --source {s} --target {t} --max-input-bytes {n}`. It writes a redacted report by default, which is all the comparison needs. No new code is needed.
- **Response checks:** the report must validate against the report schema (stage 0c); duplicate keys in the output are an error; output has a size limit.
- **Results per vector:** `PASS`, `FAIL` (output differs from the expected result), `UNSUPPORTED` (declared unsupported by the implementation), `SKIPPED` (not run), `ERROR` (no parseable report, a crash or a harness failure), `TIMEOUT`, `RESOURCE_LIMIT`. Only `PASS` counts as passed.

### 7. Python runner (design only)

The runner is a single program using only the Python standard library, no packages, no network. Design points, none implemented:

- JSON reading of vectors and of implementation output uses `json` with `object_pairs_hook` to reject duplicate keys, because the default behavior silently keeps the last one. It rejects non-integer numbers where the schema requires integers.
- Process control with `subprocess`, timeouts, a cap on captured output, a temporary directory per vector, a clean environment. It does not sandbox; for an untrusted implementation, run it in a container or virtual machine. No sandbox is promised.
- Independent arithmetic oracle scripts use the `decimal` module with the `Inexact` and `Rounded` traps enabled and a precision large enough that no operation is silently rounded. The default context rounds, so a script that does not enable the traps could repeat the very defect the project exists to catch.
- The runner's own tests include implementations that always PASS, always FAIL, crash, hang, flood output or emit duplicate keys. All must be reported non-conformant or `ERROR`.
- It reads vectors and writes a result file; it never evaluates any vector field.
- Python version policy and the location of the runner (`conformance/runner/`) are part of stage 3.

### 8. Independent expected-result methodology and the blind review process

Independent review is a required principle (approved 2026-12-03): **no vector becomes mandatory before an independent reviewer has re-derived its expected result.** The procedure separates writing, review and execution.

| Step | Rule |
|---|---|
| 0. Requirement | The requirement text exists, has a settled basis and decision, and states the behavior without reference to code |
| 1. Authoring | The author writes the inputs and derives the expected result from the requirement text only, with arithmetic by a method independent of the implementation (hand calculation, or exact arithmetic in another tool with rounding trapped). The implementation is not run. The author records the derivation |
| 2. Blind review | The reviewer receives only the specification text (the requirements cited) and the three inputs. The reviewer derives the expected outcome, the per-rule codes and, for input errors, the error code and input, **and writes the reasoning down before seeing the author's expected result, any implementation output, or the reference implementation's behavior**. The reviewer states whether the reference implementation was run; the reasoning is not accepted if it was seen first |
| 3. Comparison | Only after the reviewer's record is submitted, it is compared with the author's. Each difference is a finding: the requirement is ambiguous, the vector is wrong, or the reviewer erred. It is documented and **adjudicated in the open** by the maintainer, with the reason recorded; a finding that changes the text or the vector goes through the usual pull request |
| 4. Execution | Implementations are run. The expected result is never edited to match an output |
| 5. Disagreement with an implementation | Triage: specification ambiguous (fix the text, then the vector), vector wrong (fix with a recorded reason), or implementation wrong (record it; a defect or a non-conformance) |
| 6. Provenance | A review record is kept for every vector: reviewer handle, date, whether the reviewer declared independence from the author and from any implementation, the reasoning, the agreement or differences, the adjudication and the independence level reached. The record is part of the vector's `review` block and of the repository history. It is never rewritten |

Independence levels per vector: **O0** copied from an implementation's output (not allowed); **O1** derived by the author (optional vectors); **O2** re-derived by a reviewer independent of the author and of the implementation (required for a mandatory vector); **O3** O2, and a second implementation written from the specification agrees (needed before any interoperability claim).

**What counts as independent.** A reviewer who did not write the vector and did not see the author's result or implementation output before submitting. The declaration is the reviewer's; it cannot be verified by the project and is reported as such. **An internal review is never presented as an external independent review.** Reviews by automated tools, and the drafter's own cross-checks of this draft, are labeled internal and do not count toward O2 or O3. The project's own probes (the gap register) are evidence of the reference's behavior, not review of the expectation.

Consequence: with one author and no reviewer, no vector can reach O2 today. The suite can be built and run, every vector is `proposed`, none is mandatory, and no implementation can be called fully conformant. The mechanism for obtaining reviewers without meetings or direct outreach is in the [licensing and review proposal](../governance/SPECIFICATION_LICENSING_AND_REVIEW.md); its approval is D-20.

### 9. Conformance evaluation

The result is always stated with its scope: implementation name and version, protocol version, suite version, profile, date. A statement without the scope is invalid. "100% compatible" is not used.

| Status | Definition |
|---|---|
| **Fully conformant** | In the stated profile, every mandatory vector is `PASS`, no mandatory vector is `FAIL`, `UNSUPPORTED`, `SKIPPED`, `ERROR`, `TIMEOUT` or `RESOURCE_LIMIT`, and the suite and profile are at an accepted (not draft) status |
| **Partially conformant** | No mandatory vector of the declared capability groups is `FAIL`, but some mandatory vector is `UNSUPPORTED` or `SKIPPED` and the implementation declared those capabilities as not supported. The result lists which groups passed and which were not claimed. A description of coverage, not a conformance claim |
| **Non-conformant** | At least one mandatory vector in a claimed profile is `FAIL`. A `FAIL` where the implementation returned PASS and the expected outcome was not PASS (a false PASS) is reported separately as a safety failure and is always non-conformant |
| **Not evaluated** | The suite was not run, was run only partly or was interrupted; a protocol or suite version does not match; or a mandatory vector ended in `ERROR`, `TIMEOUT` or `RESOURCE_LIMIT` that was not re-run to a conclusive result |

Honest statements while the suite is a draft:

| Allowed | Not allowed |
|---|---|
| "Implementation X 0.1.0 passes suite 0.1.0 (draft), profile core 0.1, protocol 0.1.0; 38 of 40 vectors; no vector independently reviewed" | "X is conformant", "X is compatible", "X is certified", "100% compatible", "interoperable with the reference" |
| "The reference implementation fails vector V; see issue N" | A result without the suite version and profile |

A skipped or unsupported mandatory vector is never counted as passed. An optional vector that fails does not change the status but is reported. Certification is a separate governance process and is out of scope.

**Profiles** (proposed, version 0.1 each): `core` (strict input, contract validation, identity, quantity, monetary, presence, reserved kinds, aggregation, outcomes, reason and error codes; the basis of any claim); `disclosure` (redacted reports contain no input-derived text; optional); `cli` (the reference CLI's exit codes and flags; optional, not part of the protocol). An optional capability is never a dependency of `core`.

### 10. Versioning and compatibility

Four independent version numbers, all [VERSIONING.md](../../VERSIONING.md) SemVer: the protocol (contract version and report version); the vector schema; the suite; the profile. The suite declares which protocol versions it covers. While the protocol major is 0, a suite release applies to exactly one protocol version and results are valid only for that pair. From 1.0, an implementation declares supported contract versions in its manifest and a vector for another version is `UNSUPPORTED`, not `FAIL`. A correction to an expected result is a suite PATCH published with an erratum so earlier evaluations can be re-read. Results are tied to a suite version and are never carried across versions silently. [RFC 0001](0001-contract-and-report-compatibility.md) remains the draft for the compatibility policy after 1.0.

## Alternatives considered

- **Only extend the Rust test suite.** Rejected: expectations would remain one author's and no other implementation could run them.
- **Treat the reference implementation as the oracle.** Rejected by the project rules, and G-02, G-05 and G-25 are live examples of the reference differing from its documents.
- **Write vectors first and the specification later.** Rejected: vectors for undefined behavior freeze accidents.
- **A shared library API for every implementation.** Rejected: favors one language and mixes protocol with implementation.
- **Differential testing between two implementations only.** Useful as O3 evidence; insufficient alone, because two implementations by one author can share a misreading.
- **Existing frameworks.** Other projects with several implementations are known to share data-driven test suites run through per-implementation adapters (for example the JSON Schema test suite; not examined for this RFC, so a lead and not evidence). No compliance with any of them is claimed. The standards evaluated for the input profile are in the [standards register](../standards/STANDARDS_REGISTER.md).

## Compatibility

No behavior or format is changed by this RFC. Resolving G-02, G-05 and G-25 as recommended would change the reference (stricter in each case); each is a separate decision with an ADR, regression tests and a changelog entry, and is an incompatible change under the 0.x policy. The vector format is new.

## Security and privacy

Threat model for the conformance layer: a vector or an implementation output is untrusted.

| Threat | Control |
|---|---|
| A vector executes code or reads files | Vectors are schema-validated data with no command, path or URL fields; the runner never evaluates them |
| A hostile implementation hangs or floods output | Per-vector timeout, output size limit, process isolation, clean environment |
| A hostile implementation reads other files or the network | The runner does not sandbox. Run it in a container or virtual machine for untrusted implementations |
| An expected result is wrong, or favors one implementation | Independent review, public erratum, expected results never taken from an implementation |
| A conformance claim is misrepresented | The scope is mandatory in every statement; statuses are defined; no certification wording |
| Sensitive data in vectors | Synthetic data only |
| Reports in the suite disclose input values | The default is redacted; the disclosure profile tests it with sentinel strings |

Fail-closed: unparseable output, a schema violation, a duplicate key in the output or a member the schema forbids is `ERROR`, never `PASS`. The specification's security section covers the verifier; a threat model for the verifier itself is not written.

## Tests

For the conformance layer itself, not the protocol: schema validation of every vector; the registry check; a runner test with deliberately wrong implementations (always PASS, always FAIL, crash, hang, flood output, duplicate keys) that must be reported non-conformant or `ERROR`; a determinism check that two runs give the same result; an authoring check that vectors cite only settled requirements and contain one defect per rule. Existing tests unusable as vectors without change are listed in the [traceability matrix](../specification/TRACEABILITY_MATRIX.md).

## Costs and unresolved questions

- Maintenance: every protocol change needs specification, vector and traceability changes, and review. A second implementation doubles the surface.
- Review is the bottleneck, and the project has no reviewer. This is a risk to the whole proposal.
- The schemas and the review of the specification text are the largest remaining work; neither is started.
- Open: the exact text of the standards-register decisions; whether the specification stays in one file; the Python version policy for the runner.

## Implementation roadmap

| Step | Depends on | Who |
|---|---|---|
| 1. Decide D-3, D-4, D-13 to D-15, D-17, D-18, D-21, D-22 | This RFC and its companions | Founder |
| 2. Apply the approved reference changes (possibly G-25 and G-11; G-05 envelope; D-15b noncharacters; D-22 products), each with its regression tests written first and shown to fail, expectations derived by hand, an ADR where one is needed and a changelog entry. G-02 needs no code under M2 | Step 1 | Maintainer, with review |
| 3. Correct the MVP document and ADR-0002 where they are wrong (digit limit, nesting depth, unknown members) | Step 1 | Maintainer |
| 4. Write the contract and report schemas | Step 1 | Maintainer |
| 5. Open the specification for the 14-day comment period; decide | Steps 1 to 4 | Founder |
| 6. Registry, vector schema, first non-mandatory vectors, Python runner | Step 5 | Maintainer |
| 7. Review pack and tracking issue for independent review | D-19, D-20, step 6 | Founder (publication) |
| 8. Mandatory vectors for reviewed requirements | Step 7 produces a reviewer | Founder decides status |
| 9. Second implementation in TypeScript, then interoperability statement | Step 8 | Independent contributor or maintainer |

## Decisions

### Approved by the founder on 2026-12-03

These are recorded here as the founder stated them. They are principles and directions, not repository decisions until accepted under the RFC process. None of them authorizes a code change.

| # | Approval | Decision |
|---|---|---|
| A1 | Specification-first development | D-1, D-2 |
| A2 | The specification is drafted without waiting for practitioner interviews | D-2 |
| A3 | A Python standard-library conformance runner is the future direction. Not implemented | D-5 |
| A4 | Independent review is mandatory before any vector becomes a mandatory conformance requirement | principle of D-6 |
| A5 | `conformance/` is the eventual single source of truth for vectors, created when the first approved vector is introduced | D-7 (location); the fate of `examples/` is not decided |
| A6 | A standards register is required | D-9 (requirement); the entries are drafts |
| A7 | Unknown contract members are rejected wherever the relevant object schema is strict; G-25 is a real defect | principle of D-17; no implementation is authorized yet |
| A8 | An asynchronous independent-review process, with no founder-led meetings or individual outreach, is to be designed | principle of D-20; the mechanism is a proposal |

Also stated as **preferences, not final**: model M2 for decimals (D-3); a maximum nesting depth of 127 (D-14).

### Decision summary

| Class | Decisions |
|---|---|
| **Approved** | D-1 direction; D-2 specification first; D-5 Python standard-library runner (future); D-7 location `conformance/` (when the first approved vector exists); the principles A4, A6, A7, A8 |
| **Approved and implemented in the working tree on 2026-12-03** (uncommitted) | D-3 decimal literal model M2 (documents corrected, no code); D-4 stage model; D-14 nesting depth 127; D-17 strict `rounding` and `representation`; D-21 strict reserved rules; D-22 value-based exact products |
| **Proposed** (awaiting the founder) | D-13 per-item classification of observed behavior (still individual; nothing adopted automatically); D-15a, D-15b JSON profile Option C and rejecting noncharacters; D-16 location and structure of the specification and standards register; D-19 license option, subject to legal review; D-20 the blind-review mechanism; D-6 levels O2 and O3; D-9 entries of the register; D-10 `cli` profile; D-11 wording of statements |
| **Deferred** | D-12 outreach to find reviewers (deferred until a review pack exists and passive channels have been tried); D-18 renaming `half_up` (deferred to the preparation of a first release); D-19 final license (not selected until a legal review); D-15c integer range (deferred, see evidence) |
| **Require further evidence** | D-15c: whether practitioner data uses unsigned 64-bit identifiers or identifiers above 2^53. D-15 as a whole: the JavaScript and Go parser behavior in ADR-0007 was not verified (the tools are not installed on the machine used). D-22: whether any real data reaches the product corners, and how a second implementation fares. D-13, G-20: whether identifier content constraints are needed. D-20: whether any independent reviewer comes forward |

### Decision register

Statuses as of 2026-12-03. "Open" means no decision has been taken.

| ID | Decision | Status | Options | Recommendation |
|---|---|---|---|---|
| D-1 | Adopt the direction: specification, then vectors, then runner | **Approved** (direction) | | |
| D-2 | Specification first; do not wait for interviews | **Approved**. Draft written; acceptance of the text is a later step | | |
| D-3 | Decimal literal model (G-02) | **Approved 2026-12-03: M2**; documents corrected, no code change | M1 28 significant digits and scale 28; M2 scale at most 28 and coefficient at most 2^96 - 1; M3 declared capability | M2: it matches the reference on 3391 of 3391 literals tested and needs no code change; the documents are corrected afterwards ([ADR-0006](../architecture/decisions/ADR-0006-decimal-semantics.md)) |
| D-4 | Stage model and error precedence (G-04, G-05) | **Approved and implemented 2026-12-03** (option B) | (A) keep the observed order; (B) envelope and version before structure, order among parse-level defects unspecified; (C) document order; (D) class order | (B). Unsupported version plus unknown members is `UNSUPPORTED_CONTRACT_VERSION`; the order inside a rule stays unspecified |
| D-5 | Runner language | **Approved**: Python standard library only; not implemented | | |
| D-6 | Independent-review policy for mandatory vectors | Principle approved (A4); levels open | O2 required; O1 with a label; O3 required | O2 for mandatory, O3 before any interoperability claim |
| D-7 | Where vectors live | **Approved** for the location (`conformance/`, created with the first approved vector). The fate of `examples/` is open | Examples generated from vectors or removed; vectors beside examples | Vectors as the single source; decide `examples/` when the first vector exists |
| D-8 | License | Merged into D-19 | | |
| D-9 | Standards register | Requirement approved (A6); entries are drafts | | Confirm the entries; open questions are listed in the register |
| D-10 | A `cli` profile | Open | Yes, optional; no, protocol only | Yes, optional (full text below) |
| D-11 | Wording of conformance statements | Open | As defined in this RFC; stricter; looser | As defined, with "draft" until a reviewer exists (full text below) |
| D-12 | Searching for reviewers by outreach | Deferred | Ask for independent reviewers publicly through an approved post; ask no one (first draft). See below for the second wording | Deferred to the founder; it needs outreach (full text below) |
| D-13 | Observed behavior | Open; **replaced by individual classification** | Each item: adopt, detail, change, deprecate, unresolved | See the [classification](../specification/OBSERVED_BEHAVIOR_CLASSIFICATION.md): 33 adopt, 5 detail, 6 change, 4 unresolved, 0 deprecate (rows) |
| D-14 | Nesting depth | **Approved 2026-12-03: 127, with the counting of MPR-JSN-010**; documents corrected; tests added | 127 (documentation fix); 128 (code change) | 127 |
| D-15 | JSON input profile | Open | Option A strict I-JSON-based; Option B reference as observed; Option C I-JSON-aligned MUSTs with exact number tokens. Sub-decisions D-15a profile, D-15b noncharacters, D-15c integer range | Option C; reject noncharacters; leave the range unresolved ([ADR-0007](../architecture/decisions/ADR-0007-json-input-profile.md)) |
| D-16 | Location and structure of the specification and the standards register | Open | `docs/specification/`, `docs/standards/` as proposed; elsewhere | As proposed (full text below) |
| D-17 | G-25: reject extra members in `rounding` and `representation` | **Approved and implemented 2026-12-03** | Reject; document as ignored | Reject, with the regression tests of the [strictness review](../specification/CONTRACT_STRICTNESS_REVIEW.md) |
| D-18 | Rename `half_up` before a first release | Deferred | Keep and define; rename to `half_away_from_zero` | Keep and define unless a rename is wanted before the first release (full text below) |
| D-19 | License of specification text and vectors, patent position, legal review | Open; the license is **not** selected | See the proposal | Option A subject to a legal review, decided before outside contributions to the specification are accepted |
| D-20 | The blind-review mechanism and channels | Principle approved (A8); mechanism open | Approve; modify | Approve the mechanism; publish the tracking issue with the first review pack |
| D-21 | Reserved rule bodies (G-11) | **Approved and implemented 2026-12-03** | Strict: exactly `kind` and `id`; keep ignoring | Strict; no example, fixture or test is affected |
| D-22 | Product representability (G-03) | **Approved and implemented 2026-12-03** (M2a, value-based) | M2a value-based; M2b the reference's algorithm; M2c unspecified corner | M2a; vectors stay in the agreement region until decided ([ADR-0006](../architecture/decisions/ADR-0006-decimal-semantics.md)) |

### Decision definitions as written (D-10, D-11, D-12, D-16, D-18)

The following reproduces the definitions of these decisions as they were first written, without additions. Where wording changed between drafts, both wordings are shown. Missing detail is marked and not invented.

**D-10, a `cli` profile.** Context (section 9): profiles are `core`, `disclosure` and `cli`; `cli` is "the reference CLI's exit codes and flags; optional, not part of the protocol"; "an optional capability is never a dependency of `core`". Question as first written: "Whether a `cli` profile exists". Options as first written: "Yes, optional; no, protocol only". Recommendation as first written: "Yes, optional, so the reference CLI is testable without making it normative". In the second draft: question "A `cli` profile", options "Yes, optional; no", recommendation "Yes, optional". Effect of each option, from the same sections: with the profile, the CLI's exit codes (0 PASS, 1 FAIL, 2 INDETERMINATE, 3 ERROR, 64 usage error, 66 unreadable input) and flags can be tested without becoming part of the protocol; without it, they are untested by the suite. Not defined: the exact vectors of the profile.

**D-11, wording of conformance statements.** Context (section 9): four statuses (fully conformant, partially conformant, non-conformant, not evaluated) with their definitions, a table of allowed and disallowed wording, and the rule that a statement without implementation, protocol version, suite version and profile is invalid. Question: "Wording of conformance statements". Options: "As defined above; stricter; looser" (in the first draft "above" meant the section 9 text; it still does). Recommendation: "As defined above, with "draft" until a reviewer exists". Not defined: what "stricter" or "looser" would be.

**D-12, reviewer search.** First draft: "Reviewer search"; options "Ask for independent reviewers publicly through an approved post; ask no one"; recommendation "Deferred to the founder; it needs outreach. The project does not depend on it for Stages 0 to 3". Second draft: "Searching for reviewers by outreach"; options "Approve an approved post only; approach groups; nothing"; recommendation "Passive channels only for now (see the review proposal)". Context: the licensing and review proposal lists passive channels (a tracking issue, the README line, the RFC comment period, Discussions if enabled, a note in approved announcement posts) and states that the project does not message individuals. The two wordings differ in the second option ("approach groups"); the founder's instruction of 2026-12-03 excludes individual outreach and founder-led meetings, so the status is Deferred. Not defined: which groups, and who would approach them.

**D-16, location and structure of the specification and the standards register.** First written in the second draft: "Location and structure of the specification and the standards register"; options "`docs/specification/`, `docs/standards/` as proposed; elsewhere"; recommendation "As proposed". The proposal is in section 3: the specification and its companion documents in `docs/specification/`, the register in `docs/standards/`, ADRs in `docs/architecture/decisions/`, RFCs in `docs/rfcs/`, licensing in `docs/governance/`, vectors and the runner in `conformance/` (decided under D-7). Not defined: the "elsewhere" option.

**D-18, rename `half_up`.** First written in the gap register (G-13) and the second draft: "Rename `half_up` before a first release"; options "Keep and define; rename to `half_away_from_zero`"; recommendation "Keep and define unless a rename is wanted before the first release". Context: the name suggests rounding toward positive infinity; the behavior (and the challenge C-001 explanation) is rounding ties away from zero, so -2.5 becomes -3. A rename is a breaking change of an identifier in the contract format. Not defined: a migration for existing contracts (none is known to exist outside the examples and tests).

This RFC needs the founder's decision under [GOVERNANCE.md](../../GOVERNANCE.md) and at least 14 days open for comment before it can be accepted.
