# Classification of observed behavior (decision D-13)

Status: draft, 2026-12-03. The founder did not approve the observed (O) behaviors as a batch; this document classifies each one individually. **Every class below is a proposal. No behavior becomes normative by being observed.** A requirement stays in the specification only after the founder accepts its class. Where a class differs from the reference implementation, no code is changed.

Evidence: the probes recorded in the [gap register](GAP_RESOLUTION_REGISTER.md) (macOS x86_64, debug build of `main` at `fe00984`, 2026-12-03), the existing tests listed in the [traceability matrix](TRACEABILITY_MATRIX.md), and the project documents.

## Classes

| Class | Meaning |
|---|---|
| **Adopt** | Becomes normative text as observed. The reason is given |
| **Detail** | Preserved as an implementation detail only. It is not in the specification, or is explicitly informative, and conformance does not test it |
| **Change** | The specification says something different from the reference. Needs a documented decision; the reference is changed later, in a separate step, or the difference is accepted |
| **Deprecate** | Normative for now, scheduled for removal under a deprecation rule |
| **Unresolved** | Left open. No vector may depend on it |

No item is classified Deprecate. Deprecation applies to behavior that users may rely on in a released version. 0.1.0 is an unreleased alpha with no known users, so an observed behavior is adopted, changed, kept as a detail or left open. The deprecation procedure proposed in RFC 0001 (at least one minor release before removal) applies from 1.0.

## Classification

| Requirement | Observed behavior | Class | Explanation | Decision |
|---|---|---|---|---|
| MPR-PRC-002, input order | Contract, then source, then target; a later input is not examined when an earlier one fails | Adopt | Predictable, cheap, and makes the reported error independent of file order on disk. Confirmed by probes | D-4 |
| MPR-PRC-002, position of the version step | Structure is checked before the version | Change | A newer contract with new members would be reported as `INVALID_CONTRACT`, hiding the real cause. The proposal checks the envelope and version first | D-4 |
| MPR-PRC-004 | Rules are evaluated only when all inputs are accepted, in contract order, one result each | Adopt | Partial results would let a consumer read a PASS count from an incomplete run. Order is relied on by consumers and by existing tests | D-13 |
| MPR-JSN-001, order and boundary | Size is checked first, per input, inclusive limit | Adopt | Cheapest check first bounds work on hostile input. An inclusive boundary is the usual meaning of "limit" and is stated in the CLI behavior | D-13 |
| MPR-JSN-001, default 8 MiB | Default limit of the reference | Detail | A tuning value, not a protocol property; conformance vectors set the limit as a parameter | none |
| MPR-JSN-002 | UTF-8 only; overlong and UTF-16 rejected | Adopt | RFC 8259 section 8.1 requires UTF-8 between systems; accepting other encodings would make documents ambiguous | D-13 |
| MPR-JSN-003 | A byte order mark is rejected | Adopt | RFC 8259 lets parsers ignore it; some libraries do (Python's `json.loads` on bytes strips it silently), others reject. A profile that rejects it gives one answer | D-13 |
| MPR-JSN-004 | One JSON value; no comments, trailing commas, `NaN` | Adopt | That is the RFC 8259 grammar, restated. Python's `json.loads` accepts `NaN` and `Infinity` by default, so the explicit rule matters | D-13 |
| MPR-JSN-005 | Any JSON type at the top level | Adopt | RFC 8259 and RFC 7493 allow it; the effect is only that every pointer is absent. Restricting to objects would be a later, versioned change | D-13 |
| MPR-JSN-007 | Lone surrogate escapes are rejected | Adopt | RFC 7493 forbids them and RFC 8259 section 8.2 warns that behavior is unpredictable. Python's `json.loads` produces a string that cannot be encoded to UTF-8 | D-13 |
| MPR-JSN-008, token form | Integers only; fractions, exponents and `-0` rejected | Adopt | Documented in the MVP document (E) and required for exactness | D-13 |
| MPR-JSN-008, range | Integers from -2^63 to 2^64 - 1 (union of signed and unsigned 64-bit) | **Unresolved** | The reference accepts the unsigned part because of how its parser delivers numbers; no document states that as intent. A signed 64-bit range, an I-JSON range (2^53 - 1) and the current range are all defensible. Evidence needed: whether practitioners' data uses unsigned 64-bit identifiers | D-15 (range) |
| MPR-JSN-010 | Maximum accepted depth 127; 128 rejected | Adopt | The founder's preferred limit; counting is now defined exactly and was probed (127 and 128 for arrays, objects and mixed; scalars add no depth; empty containers count 1). The constant matches a parser recursion limit in the reference (source not read), so it is inherited, not derived from a requirement | D-14 |
| MPR-CON-001 | Root members and their types | Adopt | The documented contract format; the strict set is needed for independent implementation | D-13 |
| MPR-CON-002, `format` | Must equal `meaningproof.semantic-contract` | Adopt | A document of another format is not a contract | D-13 |
| MPR-CON-002, position | Checked after the version | Change | An unrecognized document should not be reported as an unsupported version of a contract | D-4 |
| MPR-CON-005, non-empty `id` | Empty contract id rejected | Adopt | An empty id gives a report that cannot name its contract | D-13 |
| MPR-CON-005, content | No other constraint (a NUL character, 5000 characters and non-ASCII accepted) | Unresolved | A character or length profile would be stricter and affect existing contracts; no evidence either way | D-13, G-20 |
| MPR-CON-007, non-empty, unique, case-sensitive | As observed | Adopt | Ids are keys in the report; duplicates make results ambiguous. Case sensitivity follows MPR-JSN-011 | D-13 |
| MPR-CON-007, content | No constraint | Unresolved | As for the contract id | D-13, G-20 |
| MPR-CON-010 | Booleans must be JSON booleans; `null` rejected | Adopt | A string `"true"` silently read as false would be a defect class this project exists to catch | D-13 |
| MPR-CON-012, shape and range | `minor_units` with exponent 0 to 18, or `decimal` | Adopt | Documented limit 18 (E) | D-13 |
| MPR-CON-012 / 013, extra members | `decimal` and `none` accept and ignore extra members | Change | A defect against the documented rule that unknown members are rejected; silent ignoring is what the founder excluded | D-17 |
| MPR-CON-013, shape | `none`, `half_even` and `half_up` with a scale from 0 to 28 | Adopt | Documented limit 28 (E) | D-13 |
| MPR-CON-014 | `factor` is a string, a valid literal, greater than zero | Adopt | A zero factor makes every conversion zero; a negative factor makes the sign-change code ambiguous. A JSON number could lose precision | D-13 |
| MPR-CON-015 | `expected_unit` must not be empty | Adopt (may be relaxed) | An empty label is a likely authoring mistake; a later version can allow an explicit "dimensionless" form | D-13 |
| MPR-CON-016 (was G-11) | Reserved rules read only `id`; other members are ignored without any check | Change | Silent ignoring of a rule body is the behavior the founder excluded. Existing examples, fixtures and tests use only `kind` and `id`, so rejecting other members changes none of them | D-21 |
| MPR-DEC-002 | Literal accepted if scale at most 28 and coefficient at most 2^96 - 1 | Adopt (preferred direction M2) | The model faithfully predicted all 3391 literals tested (0 disagreements). Final after D-3 | D-3 |
| MPR-DEC-003 | Numeric equality; trailing zeros do not matter | Adopt | Required by the existing fixture for omitted trailing zeros and by the idea that a decimal has a value | D-13 |
| MPR-DEC-004 | Product limit: the reference refuses some exactly representable products | Change | The reference has two further refusal classes (an internal 127-bit intermediate and a coefficient check before zeros are removed) that no document states. A value-based rule is simpler to specify. See ADR-0006 | D-22 |
| MPR-DEC-005, tie direction and target not rounded | `half_up` rounds ties away from zero; the target is never rounded | Adopt | Matches the C-001 explanation; rounding the target would hide the error being checked | D-13 |
| MPR-DEC-005, the name `half_up` | Misleading for negative numbers | Unresolved | A rename is a breaking change of an identifier; the founder may prefer it before a first release | D-18 |
| MPR-DEC-006 | `1250.0` accepted as an integer count of minor units | Adopt | Decimals are value-based throughout (MPR-DEC-003); requiring scale 0 would make one rule lexical | D-13 |
| MPR-PRS-001 | RFC 6901 evaluation: no leading zeros in indices, `-` never resolves | Adopt | That is RFC 6901 section 4; the probes agree | D-13 |
| MPR-PRS-002 | Codes for each presence state, null counted as present | Adopt | The registry text for `TARGET_VALUE_ABSENT`, `TARGET_VALUE_UNEXPECTED` and `NULL_MISMATCH` already implies it | D-13 |
| MPR-PRS-003 | `optional` affects only absent/absent, `nullable` only null/null | Adopt | A flag that silently also relaxed other rows would hide differences | D-13 |
| MPR-IDN-002 | Boolean, array and object identity values give ERROR `MALFORMED_VALUE` | Adopt | ERROR means "a value cannot be used"; reporting it as FAIL would call a typing problem a violation. Pinned by the existing test `identity_boundaries` | D-13 |
| MPR-QTY-002, non-string unit | ERROR `MALFORMED_VALUE` | Adopt | Same reasoning as for identity values | D-13 |
| MPR-OUT-004, zero summary on input error | All four counts are zero | Adopt | A consumer can rely on the counts adding up to the number of results | D-13 |
| MPR-ERR-001 | The first failing stage is reported | Adopt | See MPR-PRC-002 | D-4 |
| MPR-ERR-002 | Size before encoding | Adopt | Cheapest check first | D-13 |
| MPR-RPT-002 | `results` follows contract order | Adopt | Consumers index the array; a vector compares in order | D-13 |
| Section 13, `contract` member | Present only when the contract was accepted | Adopt | A report for a contract that failed validation should not carry its unvalidated id | D-13 |
| Former text "reserved rules do not read the documents" | The reference never reads the documents for a reserved rule | Detail | What matters is that the result does not depend on the documents (MPR-UNS-001); how the verifier arrives there is its own business | none |
| Order of checks inside a rule | The reference's internal order | Detail | The protocol leaves it unspecified (MPR-ERR-006); vectors use one defect per rule | D-4 |
| Rendering of values, `detail` text | Implementation text | Detail | Not compared (MPR-RPT-005) | none |
| Noncharacters accepted | U+FFFE accepted in strings | Change | I-JSON forbids them; not tagged O in the specification because it is a gap in an unwritten rule, but it is observed behavior that would otherwise stay silent | D-15 |
| Error among several parse defects | The first in document order | Detail | The protocol leaves it unspecified (MPR-ERR-003) | D-4 |

## Summary

| Class | Rows |
|---|---|
| Adopt (including "Adopt (may be relaxed)" and "Adopt (preferred direction M2)") | 33 |
| Detail | 5 |
| Change | 6 |
| Deprecate | 0 |
| Unresolved | 4 |
| Total rows | 48 |

Each row of the table has one class; a requirement with two behaviors (for example the size limit, whose order is adopted and whose default is a detail) appears in two rows. The counts are of rows and measure nothing but this document.

## What this document does not do

It does not decide. It does not make any observed behavior normative, and the classes do not bind the founder. It does not claim that the adopted behaviors are correct, only that they are consistent and can be written down. The expectation values in the existing tests were written by the same author as the implementation and have had no independent review; independent review (RFC 0002) is required before any of these becomes a mandatory conformance vector.
