# Conformance readiness: what is specified, what is not

Status: analysis, 2026-12-03. Design input for [RFC 0002](../rfcs/0002-conformance-framework.md). This analysis is a dated snapshot of 2026-12-03 before the implementation work; gaps G-02, G-03, G-05, G-06, G-11 and G-25 have since been resolved by approved decisions (see the register). The proposals that resolve each gap are in the [gap resolution register](../specification/GAP_RESOLUTION_REGISTER.md), which also records one more gap (G-25) found afterwards. Nothing here changes behavior, and nothing is implemented. Evidence labels: **READ** (source or document read), **RAN** (command executed on 2026-12-03 against the debug build of `main` at `fe00984`), **NOT CHECKED**.

Conformance testing needs a statement of required behavior that is independent of the Rust code. This document measures how far [MVP_CONTRACT_AND_REPORT.md](../design/MVP_CONTRACT_AND_REPORT.md) is from that. It is not a published specification (it says so itself), and the file `crates/meaningproof-core/src/contract.rs` describes itself as "the only definition of the contract structure". Where the two disagree, this document records the discrepancy and does not decide which is right.

## 1. Boundary between protocol and implementation

| Layer | Content | Today |
|---|---|---|
| Normative protocol (candidate) | Contract structure and validation; rule semantics (identity, quantity, monetary, presence, reserved kinds); strict input handling; outcomes, aggregation, reason codes, error codes; the report members that carry them | Described in the MVP document; not a specification; no schema |
| Normative parameters | Limits an implementation must state and honor: input size, nesting depth, rule count, decimal range | Values exist in code; the meaning at the boundary is not defined (gaps G-02, G-06, G-07) |
| Optional capability | Disclosure policy (redacted by default, no input-derived text in messages) | Documented and tested; separable from core semantics |
| Implementation-defined | Message text, `detail` text, decimal rendering of values in full disclosure, JSON key order and whitespace of the report, engine version, performance | Not normative; excluded from comparison |
| Reference-implementation and CLI behavior | Exit codes 0 to 3, 64 and 66, flags, file I/O, `--max-input-bytes` | A CLI profile at most; not protocol |

Authority order for any future suite, from the project rules: normative specification, normative schemas, conformance requirements, versioned vectors, reference implementation, SDKs. The reference implementation is last.

## 2. Readiness by area

| Area | Sufficiently specified for vectors? | Blocking gaps |
|---|---|---|
| Outcomes, aggregation precedence, empty contract | Yes. Precedence and examples are written, and [ADR-0003](../architecture/decisions/ADR-0003-aggregation-precedence.md) gives the rationale | None; the error code for an empty contract is implied (G-22) |
| Presence (absent, null, value): outcome | Yes for the outcome | G-17 for the reason code |
| Identity | Mostly | G-10 |
| Quantity | Partly | G-02, G-03, G-04, G-13, G-14 |
| Monetary | Partly | G-04, G-13, G-14 |
| Reserved rule kinds | Partly | G-11 |
| Strict JSON handling | Partly | G-06, G-08, G-09, G-12 |
| Contract structure and validation | No | G-01, G-05, G-20, G-21 |
| Report structure | Partly | G-19 |
| Resource limits | Partly | G-06, G-07 |
| Disclosure policy | Yes; testable with sentinel strings as `error_disclosure.rs` does | G-18 (value rendering is not normative) |
| Determinism | Per implementation only | G-24 |

## 3. Specification gap register

Each gap states what the documents say, what was observed, and what decision is needed. Gaps are recorded, not resolved. No rule is invented here. "Observed" describes the reference implementation and is not authority.

| ID | Gap | Evidence | Decision needed |
|---|---|---|---|
| G-01 | **No normative contract grammar.** The documents show one example with `"rules": [ ... ]`. Member names, types, defaults (`optional`, `nullable`, `rounding`) and the rule-specific members exist only as Rust structs | READ `contract.rs` | A contract schema (JSON Schema 2020-12 for structure, text for semantics) |
| G-02 | **Decimal digit limit disagrees with the documentation.** The document says "at most 28 significant digits". Observed: `10000000000000000000000000000` (29 digits) and `1.2345678901234567890123456789` (29 significant digits) are accepted; `79228162514264337593543950335` (29 digits) is accepted and `79228162514264337593543950336` is rejected; `0.0000000000000000000000000001` (28 places) is accepted and 29 places are rejected; `1.000000000000000000000000000000` (numerically 1, 30 places) is rejected. The effective limit is the 96-bit mantissa and a scale of at most 28, which comes from the decimal library. The existing test uses a 33-digit value, so the boundary is not tested | RAN, `semantics.rs` | Define the limit independently of any library. Per project rule the specification is not edited to match the code; this needs an ADR |
| G-03 | **"Outside the supported range" (`NUMERIC_OVERFLOW`) is undefined.** The range is the 96-bit mantissa | READ `decimal.rs` | State the range numerically |
| G-04 | **Order of checks inside one rule is unspecified.** Quantity: presence, source value, target value, factor, source unit, target unit, product, comparison. Monetary: presence, source amount, target amount, source currency, target currency, currency comparison, amount comparison. A rule with two defects (a malformed amount and a missing currency, or a malformed value and a wrong unit) gives ERROR or FAIL depending on that order | READ `evaluate/quantity.rs`, `evaluate/monetary.rs` | Define the order, or restrict vectors to one defect per rule |
| G-05 | **Precedence among input-level errors is unspecified.** Observed order: contract JSON, contract structure, contract version, contract validity, source, target. A contract with version `9.9.9` and an unknown member reports `INVALID_CONTRACT`, not `UNSUPPORTED_CONTRACT_VERSION`. If source and target are both invalid, only the source is reported. This affects forward compatibility in [RFC 0001](../rfcs/0001-contract-and-report-compatibility.md) | RAN (version and unknown member), READ `verify.rs` | Define the order and which errors are reported |
| G-06 | **Nesting limit boundary.** The document says "limited by the parser (128)". Observed: 127 nested arrays are accepted, 128 are rejected with `NESTING_TOO_DEEP`. How depth is counted is not defined, and the limit comes from the parser library | RAN | Define the depth count and the limit as a parameter |
| G-07 | **Size limit parameter.** The default is 8 MiB per input and is configurable. Whether the limit applies before or after the UTF-8 check, and whether it is a conformance parameter, is not stated. Conformance cannot ship 8 MiB vectors | READ `json.rs` | Make the limit a vector parameter (see the RFC) |
| G-08 | **"Valid JSON" is not profiled.** Observed: a lone surrogate escape is rejected as `INVALID_JSON` (tested). RFC 8259 permits the syntax. The restrictions (no duplicate names, no lone surrogates, UTF-8 only) resemble I-JSON (RFC 7493), which has not been evaluated in a standards register (none exists) | READ `adversarial.rs` | Evaluate RFC 7493 and RFC 8259 and state the profile |
| G-09 | **"64-bit range" is ambiguous.** Observed: the accepted range is -2^63 to 2^64-1; `18446744073709551615` is accepted and `18446744073709551616` is rejected | RAN, `adversarial.rs` | State the range |
| G-10 | **Identity comparison details.** The document says "string or integer, byte-identical". Not stated: a boolean, array, object is `ERROR`/`MALFORMED_VALUE`; a string never equals an integer; strings are compared after JSON unescaping (so `"\u0041"` and `"A"` are equal); integers are compared numerically | READ `evaluate/identity.rs` | State these |
| G-11 | **Reserved rule bodies.** For `currency_conversion` and `relationship` only `id` is read and other members are ignored, while every other kind rejects unknown members. A reserved rule with an invalid pointer is accepted | READ `contract.rs`, RFC 0001 | State whether reserved bodies are validated |
| G-12 | **JSON Pointer evaluation.** Syntax (RFC 6901) is checked in the contract. Evaluation against arrays and through non-containers is delegated to the library. Observed: `/a/01` resolves as absent (leading zero is not an index) | RAN | Reference RFC 6901 section 4 and add vectors from it |
| G-13 | **Rounding is under-specified in the format document.** Not stated: `scale` means decimal places; `half_up` rounds ties away from zero (stated only in [challenge C-001](../community/VERIFICATION_CHALLENGES.md)); the policy is applied to the expected value derived from the source, never to the target; `scale` 0 to 28 | READ | State these in the format text |
| G-14 | **Decimal comparison is numeric.** `12.5` equals `12.50`, and negative zero equals zero; "equals" in the document does not say so (the zero rule is stated in the module comment and tested by `pass-trailing-zero-omitted`) | READ, tests | State it |
| G-17 | **Reason codes for null versus absent.** The presence table gives FAIL for the mixed states but not the code. Observed: source null and target absent give `TARGET_VALUE_ABSENT`; source absent and target null give `TARGET_VALUE_UNEXPECTED` (not `NULL_MISMATCH`); null against a value gives `NULL_MISMATCH` | READ `evaluate/presence.rs` | Complete the table |
| G-18 | **Value rendering is not normative.** The product `2.5 * 1000` is rendered `2500.0` in the full report because the scale follows the arithmetic | RAN (C-004 output) | Exclude values from conformance comparison, or define a rendering |
| G-19 | **No report schema.** Members and a presence table exist in prose; there is no JSON Schema, so an adapter's output cannot be validated mechanically | READ | A report schema |
| G-20 | **Identifier constraints.** Contract `id` and rule `id` must be non-empty; nothing else (length, characters, Unicode) | READ `contract.rs` | State constraints |
| G-21 | **Supported versions.** The contract `version` must equal the engine's exactly. An independent implementation needs to declare which versions it supports, and the suite needs to know | READ `verify.rs`, RFC 0001 | Declare in the adapter manifest |
| G-22 | **Empty contract.** "A contract with no rules is an ERROR". The code is `INVALID_CONTRACT` (READ) but the document does not say it | READ | State it |
| G-24 | **Report determinism.** "Equal inputs produce identical bytes" holds per implementation. Across implementations, whitespace, key order and decimal rendering would have to be specified | READ | Do not test bytes across implementations |

The identifiers G-15, G-16 and G-23 are not used. Result order (rule order in the contract) is implied by the document but not stated; it needs to be stated together with G-17.

Severity of G-02: the reference accepts more than the document states, so it cannot produce a false PASS for a value the document says to reject. An independent implementation with a true 28-digit limit would reject inputs the reference accepts: the two would disagree without either violating its own reading of the text.

## 4. Existing artifacts and their reuse

The existing fixtures are language-independent JSON. The expectations live in Rust code, written by the same author as the implementation (the catalogue says they were written from the rules before running; no one else reviewed them).

| Artifact | Count (READ) | Reuse as vectors | Note |
|---|---|---|---|
| `examples/supply-chain/` targets, plus `contract.json`, `contract-unsupported.json`, `source.json` | 22 targets | Yes, after independent re-derivation of each expectation | The expectations are in `supply_chain.rs`. Covers identity, quantity, presence, malformed values, duplicate key, truncated JSON, mixed outcomes |
| `examples/finance/` targets, plus two contracts and a source | 11 targets | Yes, after re-derivation | Expectations in `finance_examples.rs` |
| `examples/challenges/` C-001 to C-003 | 5 contract and target combinations | Yes | C-001 depends on G-13 |
| `aggregation.rs` | Every combination of up to four rules (generated) | Redesign as a compact set: each ordered pair of outcomes plus singletons | The policy is specified |
| `adversarial.rs` | 12 tests | Partly: malformed JSON, trailing content, invalid UTF-8, duplicate keys, non-integer numbers, invalid contracts | Depth and size need parameters; lone surrogate needs G-08 |
| `semantics.rs` | 11 tests | Partly | 28-digit and overflow tests need G-02 and G-03 first |
| `report_format.rs` | 6 tests | As a report-schema test, not a vector | Pins identifiers and field order |
| `properties.rs` | 5 tests | No. Randomized properties of one implementation | The invariants can become vector families |
| `redaction.rs`, `error_disclosure.rs` | 5 and 6 tests | As an optional disclosure profile using sentinel strings | Messages are not compared |
| `cli.rs` | 5 tests | CLI profile only | Exit codes are not protocol |

Independent specifications still needed (no test or fixture today, each requires a requirement first):

- Contract grammar: unknown member, missing member, wrong type, duplicate rule id, empty ids, rule count limit, invalid pointer, unknown kind, unsupported version.
- Identity: boolean, array, object (G-10); string versus integer; escaped equal strings; integer boundaries.
- Pointers: `~0`, `~1`, array indexes, a non-container in the path (G-12).
- Quantity: wrong source unit; unit absent; factor not positive; sign change; zero; rounding of negative ties (G-13).
- Monetary: exponent 0 and 18 (good first issue 4), lower-case currency, currency null, minor units not an integer, decimal-to-decimal, amount scale rendering.
- Presence: all nine state combinations with the codes completed in G-17, for each rule kind.
- Limits: input at the limit and one over, as parameterized vectors.

## 5. Candidate vector inventory

Counts are candidates, not commitments. Each family needs its requirement text first (RFC 0002, Stage 0).

| Family | Candidates | Source | Blocked by |
|---|---|---|---|
| Aggregation and outcomes | about 16 | `aggregation.rs` redesigned | None |
| Presence | 9 states times 3 kinds, about 27 | New | G-17 |
| Identity | about 12 | Supply-chain fixtures plus new | G-10 |
| Quantity | about 20 | Supply-chain fixtures, C-004, new | G-02, G-03, G-04, G-13, G-14 |
| Monetary | about 18 | Finance fixtures, C-006, new | G-04, G-13, G-14 |
| Rounding | about 10 | C-001, new | G-13 |
| Reserved kinds | about 4 | C-003, `contract-unsupported.json` | G-11 |
| Strict input and limits | about 20 | `adversarial.rs`, new | G-05, G-06, G-07, G-08, G-09 |
| Contract validation | about 15 | New | G-01, G-05, G-20, G-21 |
| Disclosure (optional profile) | about 6 | `error_disclosure.rs` | None |
| Total | about 150 | | |

An estimated 40 of these (aggregation, disclosure, and the supply-chain and finance scenarios that touch no gap) could be written as soon as their requirement text exists. The rest wait for the gap resolutions.
