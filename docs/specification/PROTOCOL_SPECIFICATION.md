# MeaningProof verification protocol: specification, version 0.1.0 (draft)

Status: **Draft. Not normative until accepted by the founder.** Nothing in this document has been reviewed by anyone other than its drafter, so no requirement has had independent review. It describes protocol version 0.1.0 of the contract and report formats. First drafted 2026-12-03; hardened the same day after the founder's decisions of that date; requirements marked A were implemented in the reference's working tree after the founder approved decisions D-3, D-4, D-14, D-17, D-21 and D-22. The Rust code is evidence of existing behavior; it is not the authority for this text. Where the code and this text differ, the difference is recorded in the [gap resolution register](GAP_RESOLUTION_REGISTER.md) and is not silently resolved.

An independent developer SHOULD be able to implement the verifier from this document, the [decimal semantics record](../architecture/decisions/ADR-0006-decimal-semantics.md), the [JSON profile record](../architecture/decisions/ADR-0007-json-input-profile.md) and the schemas that will accompany them, without reading Rust. That goal is not yet met: the contract and report schemas do not exist, and several founder decisions are open ([RFC 0002](../rfcs/0002-conformance-framework.md), decision register and decision summary).

## 0. How to read this draft

**Normative language.** MUST, MUST NOT, SHOULD, SHOULD NOT and MAY are used as in RFC 2119 and RFC 8174, and only when written in capitals. Text outside requirement tables is informative unless it contains those words.

**Requirement identifiers.** Each requirement has an identifier `MPR-<area>-<number>`. Identifiers are never reused. The [traceability matrix](TRACEABILITY_MATRIX.md) maps each to the reference implementation and to existing tests.

**Basis of each requirement.** The last column of every requirement table states where the requirement comes from, so that established behavior is not mistaken for a proposal. A requirement that depends on an open decision carries the decision identifier in square brackets.

| Basis | Meaning |
|---|---|
| E | Established. Stated in the project documents ([MVP_CONTRACT_AND_REPORT.md](../design/MVP_CONTRACT_AND_REPORT.md), the ADRs) and observed in the reference implementation |
| O | Observed. Behavior of the reference implementation (read in the code or reproduced by a probe) that no project document states. **Not converted into a normative requirement by being observed.** Every O requirement is classified individually in the [observed behavior classification](OBSERVED_BEHAVIOR_CLASSIFICATION.md) (adopt, implementation detail, change, deprecate, or unresolved). Only requirements the founder accepts as "adopt" (decision D-13) stay normative; the classes named in the Basis column are proposals |
| P | Proposed. New text that neither the documents nor the reference behavior contradict, filling a gap |
| A | Approved and implemented. The founder approved the decision named in the cell on 2026-12-03 and the reference implementation was changed in the working tree (not committed, not released). The change is recorded in the changelog |
| X | Proposed change. Would differ from the reference behavior or from an existing document. **Pending a decision; the reference is not changed** |

A requirement marked X shows the recommended option. The alternatives are in the [gap register](GAP_RESOLUTION_REGISTER.md) and the decision records.

**What is not part of the protocol.** See section 16.

## 1. Scope

This specification defines how a verifier decides, for one contract, one source document and one target document, whether the target preserves what the contract declares, and what result it reports. It does not define how documents are obtained, how results are stored or transmitted, signatures, fingerprints, proofs, units registries, currency conversion, relationship rules or batch operation. A verification result states that declared rules held; it does not state that any document is true.

## 2. Terms

| Term | Meaning |
|---|---|
| Document | A source, target or contract input after successful parsing: one JSON value |
| Pointer | A string with the syntax of JSON Pointer, RFC 6901 |
| Present state | One of: absent, null, value. A pointer that does not resolve is absent; resolving to JSON `null` is null; anything else is a value |
| Decimal | An exact base-10 number as defined in section 6 |
| Rule | One member of the contract's `rules` array |
| Verifier | An implementation of this specification |
| Parameters | Values supplied to a verification besides the three inputs: `max_input_bytes` (section 4) |
| Strict object | An object for which every member not listed in this specification is rejected (section 5.3) |

## 3. Verification procedure and stages

A verification is a sequence of stages. At the first stage that fails, the verifier stops and reports that failure.

| Stage | Applies to | Checks | Failure codes |
|---|---|---|---|
| S1 | Contract octets | Size, then encoding, then JSON parsing under the profile of section 4 | `INPUT_TOO_LARGE`, `INVALID_ENCODING`, `INVALID_JSON`, `DUPLICATE_KEY`, `NESTING_TOO_DEEP`, `UNSUPPORTED_NUMBER` |
| S2 | Parsed contract | Envelope: the contract is an object whose `format` member equals the format identifier, then whose `version` member is a string, then that version is supported | `INVALID_CONTRACT` (envelope malformed or wrong format), `UNSUPPORTED_CONTRACT_VERSION` |
| S3 | Parsed contract | Structure and semantic validation as defined for the contract version supported (section 5) | `INVALID_CONTRACT` |
| S4 | Source octets | As S1 | As S1 |
| S5 | Target octets | As S1 | As S1 |
| S6 | All three accepted | Evaluation of the rules (sections 7 to 10, 12) | Rule results |

| ID | Requirement | Basis |
|---|---|---|
| MPR-PRC-001 | A verifier MUST accept three octet sequences (contract, source, target) and the parameters, and MUST produce exactly one result as defined in section 13 | E |
| MPR-PRC-002 | The stages MUST be applied in the order S1 to S6. Source octets (S4) MUST NOT be examined before the contract has passed S3, and target octets (S5) MUST NOT be examined before the source has passed S4. Version extraction (S2) happens after parsing (S1): a version cannot be read from octets that are not valid JSON | O (order of inputs); A (S2 before structural validation: decision D-4, implemented in the working tree on 2026-12-03) |
| MPR-PRC-003 | At the first failure of any stage the verifier MUST stop, MUST NOT evaluate any rule, and MUST report a result of kind "input error" (section 11.3): headline ERROR, an `error` member, an empty `results` array | E |
| MPR-PRC-004 | Only when S1 to S5 have succeeded MUST the verifier evaluate each rule, in the order of the contract's `rules` array, and report exactly one result per rule | O (proposed class adopt) |
| MPR-PRC-005 | The verifier MUST NOT read any other data (files, network, clock, environment) while verifying. Missing data MUST NOT be fetched | E |

## 4. Input profile

Each input is an octet sequence. The profile is RFC 8259 JSON text with the restrictions below. It is a MeaningProof-specific profile, aligned with the MUST-level requirements of RFC 7493 (I-JSON) where it states them, with documented deviations. **No conformance to I-JSON or to RFC 8785 is claimed.** The comparison of options is in [ADR-0007](../architecture/decisions/ADR-0007-json-input-profile.md); the recommended option is used here and is pending decision D-15.

| ID | Requirement | Basis |
|---|---|---|
| MPR-JSN-001 | The size of each input in octets MUST be compared with the parameter `max_input_bytes` before any other check of that input. An input with more octets than the limit MUST be rejected with `INPUT_TOO_LARGE`. An input with exactly the limit MUST NOT be rejected for its size. The limit applies to each input separately. The default of the parameter is implementation-defined; 8 MiB (8 388 608) is the default of the reference implementation | E (default, per-input limit); O (order, inclusive boundary) |
| MPR-JSN-002 | The input MUST be encoded as UTF-8 (RFC 3629). Otherwise it MUST be rejected with `INVALID_ENCODING`. This includes overlong sequences, encoded surrogate code points and UTF-16 | O (proposed class adopt) |
| MPR-JSN-003 | A byte order mark at the start MUST cause rejection with `INVALID_JSON`. A verifier MUST NOT strip it silently. (RFC 8259 permits parsers to ignore it; the profile does not, so that two implementations agree on what the document is) | O (proposed class adopt) |
| MPR-JSN-004 | The input MUST be exactly one JSON value as defined by RFC 8259, optionally surrounded by whitespace (space, tab, line feed, carriage return). Empty input, whitespace only, trailing content, comments, trailing commas, `NaN`, `Infinity` and any other non-standard form MUST be rejected with `INVALID_JSON` | E (trailing content); O (proposed class adopt) |
| MPR-JSN-005 | The value MAY be of any JSON type. In a document that is not an object or array every non-empty pointer resolves to absent | O (proposed class adopt) |
| MPR-JSN-006 | Within one object, two member names that are equal after decoding escape sequences MUST cause rejection with `DUPLICATE_KEY`, at any depth, in all three inputs. Names are compared as sequences of Unicode scalar values without normalization. A verifier MUST NOT keep the first or the last of the duplicates | E |
| MPR-JSN-007 | A string, in a member name or a value, that contains an escape for a lone surrogate (a high surrogate not immediately followed by a low surrogate, or a lone low surrogate) MUST cause rejection with `INVALID_JSON` | O (proposed class adopt) |
| MPR-JSN-008 | A JSON number MUST be an integer token: an optional minus sign followed by `0` or a nonzero digit followed by digits, and nothing else. A token with a fraction part, an exponent, a minus sign on zero (`-0`), or a value outside the range -9 223 372 036 854 775 808 to 18 446 744 073 709 551 615 inclusive MUST cause rejection with `UNSUPPORTED_NUMBER`. This applies to every number in every input, including members that no rule reads | E (fractions, exponents, `-0`, out of range); O (the range is the union of signed and unsigned 64-bit) [range open: D-15] |
| MPR-JSN-009 | A verifier MUST preserve integers exactly. It MUST NOT convert a JSON integer through binary floating point at any point where the exact value matters (identity comparison, decimal conversion) | P |
| MPR-JSN-010 | **Nesting depth.** The depth of a value is: 0 for a string, number, `true`, `false` or `null`; for an array or object, 1 plus the largest depth among its elements or member values, and 1 for an empty array or object. A verifier MUST reject an input whose depth is 128 or more with `NESTING_TOO_DEEP`. The deepest accepted input therefore has depth 127. Depth is a property of the whole input: it is checked in all three inputs, and in a contract the root object, the `rules` array and a rule object count as depth 1, 2 and 3. Examples: `[]` depth 1; `{"a":[1]}` depth 2; 127 nested arrays depth 127 (accepted); 128 nested arrays or objects, empty or holding a scalar, depth 128 (rejected); a root object holding a chain of 127 arrays depth 128 (rejected); a root array of any number of arrays each 126 deep depth 127 (accepted) | A (D-14, approved 2026-12-03: maximum accepted depth 127 with this counting; the MVP document, which said "128", was corrected; tested in `nesting.rs`) |
| MPR-JSN-011 | String values MUST be compared as sequences of Unicode scalar values after decoding escapes (equivalently, as UTF-8 octets). No Unicode normalization, case folding or trimming is applied anywhere in this specification | E |
| MPR-JSN-012 | A string, in a member name or a value, that contains a Unicode noncharacter (U+FDD0 to U+FDEF, and U+FFFE and U+FFFF of each of the 17 planes), written directly or through an escape, MUST cause rejection with `INVALID_JSON` | X (the reference accepts noncharacters; aligns with RFC 7493 section 2.1) [D-15] |
| MPR-JSN-013 | A verifier MUST decide the properties required by MPR-JSN-008 from the **text of the number token**: whether it has a fraction or exponent, whether it is `-0`, and whether its integer value is in range (comparing the digit string with the bounds). It MUST NOT parse numbers into binary floating point first. A JSON parser that delivers only binary floating-point numbers MUST NOT be used for number handling | P [D-15] |

Which error code is reported when one input contains defects of several kinds in S1, S4 or S5 is defined in section 11.4.

## 5. Contract

A contract is a JSON object. The contract format identifier is `meaningproof.semantic-contract`.

### 5.1 Envelope and version

| ID | Requirement | Basis |
|---|---|---|
| MPR-CON-002 | The contract MUST be a JSON object whose member `format` is a string equal to `meaningproof.semantic-contract`, compared exactly, and whose member `version` is a string. If the contract is not an object, or `format` is missing, is not a string or differs, or `version` is missing or is not a string, the verifier MUST report `INVALID_CONTRACT` | O (proposed class adopt for format); A (the envelope is checked before the version and before structural validation: D-4, implemented) |
| MPR-CON-003 | `version` MUST be exactly one of the contract versions the verifier supports, compared as a string without trimming or normalization (`0.1`, `0.1.0 ` and `00.1.0` differ from `0.1.0`). Otherwise the verifier MUST report `UNSUPPORTED_CONTRACT_VERSION`. A verifier for this specification supports `0.1.0` | E |
| MPR-CON-004 | The version check MUST come before any other examination of the contract's members. If `version` is not supported, the verifier MUST report `UNSUPPORTED_CONTRACT_VERSION` and MUST NOT report any other contract defect, including unknown members, because unknown members are defined relative to a version's structure. A contract with an unsupported version and unknown members is `UNSUPPORTED_CONTRACT_VERSION`; a contract with a supported version and unknown members is `INVALID_CONTRACT` | A (D-4, implemented: before, the reference checked structure first and reported `INVALID_CONTRACT`) |
### 5.2 Structure of contract version 0.1.0

After S2, the contract MUST have exactly the members below. This section defines the structure for version 0.1.0 only. A later version defines its own.

| ID | Requirement | Basis |
|---|---|---|
| MPR-CON-001 | The contract MUST have exactly the members `format`, `version`, `id` (string) and `rules` (array of rule objects). A missing member, a member of another type, or a member not listed MUST be rejected with `INVALID_CONTRACT` | E (unknown members rejected); O (names and types) |
| MPR-CON-005 | `id` MUST be a string with at least one character. Constraints on its content (length, character set) are not defined by this version | O (proposed class adopt non-empty); content constraints unresolved [D-13, G-20] |
| MPR-CON-006 | `rules` MUST contain at least one and at most 1000 rules. An empty array or more than 1000 rules MUST be rejected with `INVALID_CONTRACT` | E |
| MPR-CON-007 | Every rule MUST be an object with a member `kind` (string) and a member `id` (string with at least one character). Rule ids MUST be unique within the contract, compared exactly (case-sensitive, no normalization). A duplicate id MUST be rejected with `INVALID_CONTRACT`. Constraints on the content of ids are not defined by this version | E (unique ids); O (proposed class adopt non-empty, case-sensitive); content constraints unresolved [D-13, G-20] |
| MPR-CON-008 | `kind` MUST be one of `identity`, `monetary`, `quantity`, `currency_conversion`, `relationship`. Any other value MUST be rejected with `INVALID_CONTRACT` | E |
| MPR-CON-009 | Every location member (a pointer) MUST be a valid JSON Pointer string as in RFC 6901 section 3: empty, or starting with `/`, with `~` always followed by `0` or `1`. Otherwise `INVALID_CONTRACT` | E |
| MPR-CON-010 | The Boolean members `optional` and `nullable`, where allowed, MUST be JSON `true` or `false` and default to `false` when absent. `null` and other types are rejected | E (defaults); O (proposed class adopt strict types) |
| MPR-CON-011 | Any contract defect found at S3 MUST be reported as `INVALID_CONTRACT` with input `contract`. Which of several S3 defects is found first is not specified and is not observable in the reported code | E |

Members of the rule kinds. A member not listed for a kind is unknown (MPR-CON-017).

| Kind | Members |
|---|---|
| `identity` | `kind`, `id`, `source` (pointer), `target` (pointer); optional `optional`, `nullable` |
| `monetary` | `kind`, `id`, `source` (side object), `target` (side object); optional `rounding`, `optional`, `nullable`. A side object has `amount` (pointer), `currency` (pointer) and `representation` |
| `quantity` | `kind`, `id`, `source` (side object), `target` (side object), `factor` (string); optional `rounding`, `optional`, `nullable`. A side object has `value` (pointer), `unit` (pointer) and `expected_unit` (string) |
| `currency_conversion`, `relationship` | `kind`, `id` only (reserved; MPR-CON-016) |

| ID | Requirement | Basis |
|---|---|---|
| MPR-CON-012 | `representation` MUST be exactly `{"type":"decimal"}` or `{"type":"minor_units","exponent":N}` where N is a JSON integer from 0 to 18 inclusive. An exponent above 18, a missing, negative or non-integer exponent, an unknown `type`, a member not listed for the type (for example `exponent` with `decimal`), or any other shape MUST be rejected with `INVALID_CONTRACT` | E (limit 18); O (shape); A (D-17, implemented: an extra member with `decimal` was accepted and ignored, gap G-25) |
| MPR-CON-013 | `rounding` MUST be exactly `{"mode":"none"}`, `{"mode":"half_even","scale":S}` or `{"mode":"half_up","scale":S}` where S is a JSON integer from 0 to 28 inclusive. Any member not listed for the mode (for example `scale` with `none`) MUST be rejected with `INVALID_CONTRACT`; so MUST a scale above 28, a negative or non-integer scale, a missing scale for `half_even` or `half_up`, an unknown mode, and `null`. When `rounding` is absent the mode is `none` | E (limit 28, default); O (shape); A (D-17, implemented: an extra member with `none` was accepted and ignored, gap G-25) |
| MPR-CON-014 | `factor` MUST be a string that is a valid decimal literal within the limits of section 6 and is greater than zero. A JSON number is not valid. Otherwise `INVALID_CONTRACT` | O (proposed class adopt) |
| MPR-CON-015 | `expected_unit` MUST be a string with at least one character | O (proposed class adopt; may be relaxed by a later version) |
| MPR-CON-016 | A rule of kind `currency_conversion` or `relationship` is reserved. It MUST have exactly the members `kind` and `id`. Any other member MUST be rejected with `INVALID_CONTRACT` | A (D-21, implemented: the reference read only `id` and silently ignored other members; no example, fixture or test had other members) |
### 5.3 Strict objects and extensibility

| ID | Requirement | Basis |
|---|---|---|
| MPR-CON-017 | Every object in a contract of version 0.1.0 is a strict object: the contract root, every rule (including reserved rules), every side object, every `representation` and every `rounding` object. A member that this specification does not list for that object MUST be rejected with `INVALID_CONTRACT`. A verifier MUST NOT ignore, skip or keep an unknown member, whatever its value (`null` included). The complete list of objects is in the [strictness review](CONTRACT_STRICTNESS_REVIEW.md) | E (root, rules, side objects, `minor_units`, `half_even`, `half_up`); A (`decimal`, `none`, reserved rules: D-17 and D-21, implemented) |
| MPR-CON-018 | **Extensibility.** A member that a later contract version adds is unknown to this version. Compatibility is obtained through the version, not through ignoring members: the later contract carries a different `version`, which a verifier for 0.1.0 reports as `UNSUPPORTED_CONTRACT_VERSION` (MPR-CON-004). This specification defines no extension member, no comment member and no vendor-specific namespace; a contract that carries one is invalid. A mechanism for optional extensions would be a new feature and needs its own decision | P [D-17] |

## 6. Decimals

Quantities, amounts and factors are exact decimals. Binary floating point MUST NOT be used for any value that a rule compares or computes. The record of the decision and its evidence is [ADR-0006](../architecture/decisions/ADR-0006-decimal-semantics.md).

**Literal.** A decimal is read from a JSON string that matches the grammar `-?(0|[1-9][0-9]*)(\.[0-9]+)?` entirely, or from a JSON integer (section 4). Nothing else is a decimal: no exponent notation (`1e3`, `1E3`), no plus sign, no leading zeros (`01`), no leading or trailing point (`.5`, `5.`), no whitespace, no thousands separators, no decimal comma.

**Coefficient and scale.** For a literal, the *digit string* is the integer digits followed by the fraction digits, with the point removed. The *coefficient* C is the integer that digit string denotes (leading zeros do not change it; the digit string of `0.0` is `00` and C is 0). The *scale* S is the number of fraction digits written (0 when there is no point). The *value* is the sign times C times 10 to the power -S. **Trailing zeros of the fraction are part of the digit string**: they increase C and S, and they count for the limits below; they do not change the value.

**Significant digits versus coefficient.** The limits below are on C and S, not on a count of digits. A literal with at most 28 digits after leading zeros are removed and S at most 28 is always accepted. A literal with 29 such digits is accepted if and only if C is at most 79 228 162 514 264 337 593 543 950 335. A literal with 30 or more is never accepted.

| ID | Requirement | Basis |
|---|---|---|
| MPR-DEC-001 | A value that is read as a decimal and is not a valid literal or JSON integer (another JSON type, a string outside the grammar, any exponent notation) is malformed. The rule result is `ERROR` with `MALFORMED_VALUE` | E |
| MPR-DEC-002 | **Capacity of a literal.** A literal MUST be accepted if and only if S is at most 28 **and** C is at most 2^96 - 1 = 79 228 162 514 264 337 593 543 950 335. Any other literal that matches the grammar is malformed (MPR-DEC-001). It MUST NOT be rounded or truncated. JSON integers are covered by the same rule; every JSON integer the profile accepts is far below the bound | A (D-3, approved 2026-12-03: model M2, which matches the reference; no code change). The MVP document and ADR-0002 said "28 significant digits" and were corrected |
| MPR-DEC-003 | Decimals MUST be compared by value, never as text: `12.5` equals `12.50`; `-0`, `0` and `-0.0` are equal | E (negative zero); O (proposed class adopt for trailing zeros) |
| MPR-DEC-004 | **Exact product.** The product of two decimals is the exact mathematical product. It is representable if and only if, after removing all trailing zeros of its fraction, its scale is at most 28 and its coefficient is at most 2^96 - 1. If it is not representable, the rule result is `ERROR` with `NUMERIC_OVERFLOW`. A product MUST NOT be rounded to fit | E (no silent rounding, `NUMERIC_OVERFLOW`); A (D-22, implemented: the representability test is value-based; the reference refused some representable products) |
| MPR-DEC-005 | **Rounding.** A rounding mode is applied only to an expected value that the verifier computed from the source (the product for `quantity`, the major-unit amount for `monetary`), never to the target value. With mode `none` the expected value is used unchanged. With mode `half_even` or `half_up` and scale S, the expected value is rounded to S digits after the point. When the discarded part is exactly one half, `half_even` chooses the result whose last retained digit is even, and `half_up` chooses the result with the larger absolute value (away from zero: 2.5 becomes 3 and -2.5 becomes -3). Otherwise the nearer result is chosen. The rounded value is exact and is not subject to the limits of MPR-DEC-002 | E (modes; challenge C-001); O (proposed class adopt: away from zero for negatives, applied to the expected value only); the name `half_up` is misleading [D-18] |
| MPR-DEC-006 | **Minor units.** A source or target amount with representation `minor_units` and exponent N MUST be a decimal whose value is an integer (`1250` and `1250.0` qualify; `12.5` does not). Its major-unit value is that integer divided by 10 to the power N, exactly. A value that is not an integer is malformed (MPR-DEC-001) | E (integer required); O (proposed class adopt: `1250.0` accepted) |
| MPR-DEC-007 | **No tolerance.** No rule applies a tolerance, epsilon or relative error | E |
| MPR-DEC-008 | **No exponent notation.** A decimal is never written with an exponent. A JSON number token with an exponent is rejected at S1 with `UNSUPPORTED_NUMBER` (MPR-JSN-008); a string with an exponent is malformed (MPR-DEC-001) | E |

## 7. Presence

A rule reads one pointer per side to decide presence. For `identity` they are `source` and `target`; for `monetary` the `amount` pointers; for `quantity` the `value` pointers. These are the primary locations. The result is decided by presence alone, before any value is examined, unless both primary locations hold a value.

| ID | Requirement | Basis |
|---|---|---|
| MPR-PRS-001 | A pointer resolves in a document by RFC 6901 section 4. Absent, null and value are three different states. Null is a state, not an absent value. A pointer into a scalar, to an object member that does not exist, to an array index that does not exist or is written with a leading zero, a plus sign, a minus sign or a non-digit, or to `-`, resolves to absent | O (proposed class adopt: RFC 6901 behavior confirmed by probes, G-12) |
| MPR-PRS-002 | The result for the states of the two primary locations MUST be as in the table below | E (outcomes); O (proposed class adopt the codes, which the reason-code registry describes with null counted as a present state) |
| MPR-PRS-003 | `optional: true` changes only the case absent/absent. `nullable: true` changes only the case null/null. Neither affects any other row | O (proposed class adopt) |

| Source state | Target state | Result | Code |
|---|---|---|---|
| value | value | The rule continues with the values | - |
| absent | absent | `optional`: PASS. Otherwise FAIL | `OK`; `REQUIRED_VALUE_ABSENT` |
| null | null | `nullable`: PASS. Otherwise FAIL | `OK`; `NULL_NOT_ALLOWED` |
| absent | null or value | FAIL | `TARGET_VALUE_UNEXPECTED` |
| null or value | absent | FAIL | `TARGET_VALUE_ABSENT` |
| null | value | FAIL | `NULL_MISMATCH` |
| value | null | FAIL | `NULL_MISMATCH` |

For `monetary`, the currency pointers are not read when the table decides the rule. For `quantity`, the unit pointers are not read when the table decides the rule.

## 8. Identity

| ID | Requirement | Basis |
|---|---|---|
| MPR-IDN-001 | A rule of kind `identity` compares the value at `source` in the source document with the value at `target` in the target document after the presence table (section 7) has allowed it to continue | E |
| MPR-IDN-002 | An identity value MUST be a JSON string or a JSON integer. If either is another type (Boolean, array, object), the result is ERROR with `MALFORMED_VALUE` | O (proposed class adopt) |
| MPR-IDN-003 | Two strings are equal if and only if they are equal by MPR-JSN-011. Two integers are equal if and only if they are numerically equal. A string is never equal to an integer, whatever its characters: `"09506000134352"` and `9506000134352` are different | E |
| MPR-IDN-004 | If equal, the result is PASS with `OK`. If not, FAIL with `VALUE_MISMATCH` | E |

## 9. Quantity

A rule of kind `quantity` verifies that the target value equals the source value multiplied by the contract's `factor`, with the unit labels declared in the contract. The verifier does not know what the units are.

| ID | Requirement | Basis |
|---|---|---|
| MPR-QTY-001 | After section 7 allows the rule to continue, the source value and the target value are read as decimals (section 6). A value that is not a decimal makes the result ERROR with `MALFORMED_VALUE` | E |
| MPR-QTY-002 | The unit at `source.unit` in the source document MUST be a string equal (MPR-JSN-011) to `source.expected_unit`, and the unit at `target.unit` in the target document MUST be a string equal to `target.expected_unit`. A unit that is absent or null, or a string that differs, makes the result FAIL with `UNIT_MISMATCH`. A unit that is another JSON type makes the result ERROR with `MALFORMED_VALUE` | E (mismatch and missing); O (proposed class adopt: non-string) |
| MPR-QTY-003 | The expected target value is the exact product (MPR-DEC-004) of the source value and the factor, rounded as MPR-DEC-005 states | E |
| MPR-QTY-004 | If the expected value equals the target value (MPR-DEC-003), the result is PASS with `OK`. Otherwise, if the expected value is not zero and the target value equals the negation of the expected value, the result is FAIL with `SIGN_CHANGE`. Otherwise it is FAIL with `VALUE_MISMATCH` | E |
| MPR-QTY-005 | The factor comes only from the contract. The verifier MUST NOT consult a units registry, infer a factor from the unit labels or check a factor for dimensional correctness | E |
| MPR-QTY-006 | A result of a rule that has more than one defect (for example an unusable value and a wrong unit label) is **unspecified** between the applicable results. The outcome is never PASS. See section 11.5 | P |

## 10. Monetary

A rule of kind `monetary` verifies that an amount and its currency are preserved, between two representations if the contract says so. It is not a currency conversion.

| ID | Requirement | Basis |
|---|---|---|
| MPR-MON-001 | After section 7 allows the rule to continue, the source and target amounts are read according to their `representation`: as decimals for `decimal`, as MPR-DEC-006 states for `minor_units`. An unusable amount makes the result ERROR with `MALFORMED_VALUE` | E |
| MPR-MON-002 | The currency at `currency` in the source document and in the target document MUST each be present. A currency that is absent or null makes the result FAIL with `CURRENCY_MISSING`. A currency that is present and is not a string of exactly three uppercase ASCII letters (A to Z) makes the result ERROR with `MALFORMED_VALUE` | E |
| MPR-MON-003 | If the two currencies are not equal (MPR-JSN-011), the result is FAIL with `CURRENCY_MISMATCH` | E |
| MPR-MON-004 | The expected target amount is the source amount in major units, rounded as MPR-DEC-005 states. If it equals the target amount in major units, the result is PASS with `OK`. Otherwise, if it is not zero and the target amount is its negation, the result is FAIL with `SIGN_CHANGE`; otherwise FAIL with `VALUE_MISMATCH` | E |
| MPR-MON-005 | The verifier MUST NOT convert between currencies, look up a currency in ISO 4217 or derive a minor-unit exponent from a currency. Currency codes are compared as text; the exponent comes from the contract | E |
| MPR-MON-006 | The unspecified order of MPR-QTY-006 applies to a monetary rule with more than one defect | P |

## 11. Outcomes, reasons, errors and precedence

### 11.1 Outcomes

| ID | Requirement | Basis |
|---|---|---|
| MPR-OUT-001 | A rule result has one of four outcomes: `PASS` (the rule held), `FAIL` (it was violated), `INDETERMINATE` (it could not be decided and no violation was shown, which in this version happens only for reserved kinds), `ERROR` (a value is unusable) | E |
| MPR-OUT-002 | The overall outcome is chosen by the precedence FAIL, then ERROR, then INDETERMINATE, then PASS: the highest present among the rule outcomes. Rule results are never altered or dropped by aggregation | E |
| MPR-OUT-003 | An input error (section 11.3) gives the overall outcome `ERROR` with no rule results | E |
| MPR-OUT-004 | The summary counts the rules per outcome. The four counts add up to the number of rule results; for an input error all four are zero | E (counts); O (proposed class adopt: zeros for an input error) |
| MPR-OUT-005 | The overall outcome MUST be PASS only if all rules were evaluated and each result is PASS. Uncertainty is never PASS | E |

### 11.2 Reason codes

Every rule result carries exactly one reason code. The table is the registry. A code MUST only be reported with the outcome listed. Messages are for people and are not part of the protocol (MPR-RPT-005).

| Code | Outcome | Used when | Basis |
|---|---|---|---|
| `OK` | PASS | The rule held, or optional/absent or nullable/null applied | E |
| `VALUE_MISMATCH` | FAIL | Target value differs from the source (identity) or from the expected value (quantity, monetary) | E |
| `SIGN_CHANGE` | FAIL | Target equals the expected value with the sign reversed (expected not zero) | E |
| `CURRENCY_MISMATCH` | FAIL | Currencies differ | E |
| `CURRENCY_MISSING` | FAIL | A currency is absent or null in the source or the target | E |
| `UNIT_MISMATCH` | FAIL | A unit label is absent, null or differs from the expected unit | E |
| `REQUIRED_VALUE_ABSENT` | FAIL | Absent in both and not optional | E |
| `TARGET_VALUE_ABSENT` | FAIL | Present (value or null) in the source, absent in the target | E |
| `TARGET_VALUE_UNEXPECTED` | FAIL | Absent in the source, present (value or null) in the target | E |
| `NULL_MISMATCH` | FAIL | Null in one document and a value in the other | E |
| `NULL_NOT_ALLOWED` | FAIL | Null in both and not nullable | E |
| `MALFORMED_VALUE` | ERROR | A value cannot be used (MPR-DEC-001, MPR-IDN-002, MPR-QTY-002, MPR-MON-002) | E |
| `NUMERIC_OVERFLOW` | ERROR | The exact product is not representable (MPR-DEC-004) | E |
| `UNSUPPORTED_RULE` | INDETERMINATE | The rule kind is reserved | E |

### 11.3 Input errors

| Code | Stage | Used when | Basis |
|---|---|---|---|
| `INPUT_TOO_LARGE` | S1, S4, S5 | MPR-JSN-001 | E |
| `INVALID_ENCODING` | S1, S4, S5 | MPR-JSN-002 | E |
| `INVALID_JSON` | S1, S4, S5 | MPR-JSN-003, -004, -007, -012, or any other syntax error | E |
| `DUPLICATE_KEY` | S1, S4, S5 | MPR-JSN-006 | E |
| `NESTING_TOO_DEEP` | S1, S4, S5 | MPR-JSN-010 | E |
| `UNSUPPORTED_NUMBER` | S1, S4, S5 | MPR-JSN-008 | E |
| `UNSUPPORTED_CONTRACT_VERSION` | S2 | MPR-CON-003 | E |
| `INVALID_CONTRACT` | S2, S3 | MPR-CON-002 and section 5 | E |

An input error is reported with the code and the input it refers to: `contract`, `source` or `target`. An unknown member in a contract is reported as `INVALID_CONTRACT`; no separate code exists. In full disclosure the `detail` member MAY name the member; the message is fixed text (MPR-RPT-003).

### 11.4 Precedence of input errors

| ID | Requirement | Basis |
|---|---|---|
| MPR-ERR-001 | The verifier reports the error of the first stage (S1 to S5) that fails. A defect in the contract is reported even if the source is also defective, and a defect in the source is reported even if the target is also defective. A later input is not examined, not even for its size, when an earlier stage failed | O (proposed class adopt; confirmed by probes) |
| MPR-ERR-002 | Within S1, S4 and S5 the order is: size (`INPUT_TOO_LARGE`), then encoding (`INVALID_ENCODING`), then parsing. An oversized input that is also not UTF-8 is reported as `INPUT_TOO_LARGE` | O (proposed class adopt) |
| MPR-ERR-003 | Within the parsing step of one input, when the input has more than one defect among `INVALID_JSON`, `DUPLICATE_KEY`, `NESTING_TOO_DEEP` and `UNSUPPORTED_NUMBER`, which code is reported is **unspecified**. A verifier MUST report one of the applicable codes. Conformance tests MUST NOT rely on the choice | P [D-4] |
| MPR-ERR-004 | At S2, `UNSUPPORTED_CONTRACT_VERSION` takes precedence over every contract defect except a missing, mistyped or wrong `format` and a missing or mistyped `version` (MPR-CON-002). In particular an unsupported version together with unknown members, missing members, wrong types or an invalid rule is `UNSUPPORTED_CONTRACT_VERSION` (MPR-CON-004) | A (D-4, implemented) |
| MPR-ERR-005 | An input error result has outcome `ERROR`, an `error` member with `code` and `input`, an empty `results` array and a zero summary | E |
| MPR-ERR-007 | Within S3 no order among defects is specified; all are reported as `INVALID_CONTRACT` | P |

### 11.5 Defects inside one rule

| ID | Requirement | Basis |
|---|---|---|
| MPR-ERR-006 | When one rule has several defects, the protocol does not define which of the applicable results is reported, except that the outcome MUST NOT be PASS, and that presence (section 7) decides before values are examined. The reference implementation's order is informative: quantity checks presence, source value, target value, factor, source unit, target unit, product, comparison; monetary checks presence, source amount, target amount, source currency, target currency, currency equality, amount comparison. Conformance vectors MUST contain at most one defect per rule | P [D-4] |

## 12. Unsupported semantics

| ID | Requirement | Basis |
|---|---|---|
| MPR-UNS-001 | A rule of a reserved kind (`currency_conversion`, `relationship`) MUST produce the result INDETERMINATE with `UNSUPPORTED_RULE`, whatever the documents contain | E |
| MPR-UNS-002 | A reserved rule MUST NOT contribute PASS. If every other rule passes, the overall outcome is INDETERMINATE; if another rule fails, the overall outcome is FAIL (MPR-OUT-002) | E |
| MPR-UNS-003 | A verifier MUST NOT implement a reserved kind under its reserved name with different semantics. A future version defines the semantics and changes the version (section 15) | P |
| MPR-UNS-004 | A verifier MUST reject, not ignore, any contract member, rule kind, algorithm identifier or version it does not support | E |

## 13. Result and report

The result of a verification is a JSON report with the following members, in this order. Serialization (whitespace, key order) is not normative across implementations (MPR-DET-003). Members marked optional are omitted, not null, when not present.

| Member | Type | Presence | Meaning | Basis |
|---|---|---|---|---|
| `report_format` | string | always | `meaningproof.verification-report` | E |
| `report_version` | string | always | Version of the report format; `0.1.0` | E |
| `engine_version` | string | always | Identifies the implementation; implementation-defined | E |
| `contract` | object `{id, version}` | present if and only if the contract was accepted (S3 passed), including when the source or the target is rejected | The contract id and version | O (proposed class adopt) |
| `outcome` | string | always | `PASS`, `FAIL`, `INDETERMINATE` or `ERROR` | E |
| `disclosure` | string | always | `redacted` or `full` | E |
| `summary` | object `{pass, fail, indeterminate, error}` | always | Counts of rule results per outcome | E |
| `error` | object `{code, input, message, detail?}` | only for an input error | Section 11.3 | E |
| `results` | array | always; empty for an input error | One entry per rule, in the order of the contract | O (proposed class adopt) |

A rule result has `rule_id`, `kind`, `outcome`, `code`, `message` and, only in full disclosure and when applicable, `source_value`, `expected_target_value`, `target_value` and `detail`.

| ID | Requirement | Basis |
|---|---|---|
| MPR-RPT-001 | The report MUST contain the members above with the stated presence | E |
| MPR-RPT-002 | `results` MUST list the rules in the order of the contract's `rules` array, one entry per rule, with `rule_id` and `kind` equal to the rule's | O (proposed class adopt) |
| MPR-RPT-003 | In redacted disclosure the report MUST NOT contain any text derived from the inputs apart from the contract id, the contract version and rule ids. In particular `source_value`, `expected_target_value`, `target_value` and `detail` MUST be omitted and `message` MUST be fixed text per cause. The only variable parts of a message are line and column numbers of a syntax error | E |
| MPR-RPT-004 | A consumer MUST ignore report members it does not know. A producer MUST NOT add members that change the meaning of existing ones. (This rule is about reports, which a verifier produces. It does not apply to contracts, which are strict: section 5.3) | P (from RFC 0001, Draft) |
| MPR-RPT-005 | Messages, `detail` text, `engine_version` and the rendering of values in full disclosure are implementation-defined and are not part of the protocol. The `code` values are | E |
| MPR-RPT-006 | The default disclosure of a verifier SHOULD be `redacted` | E |

The report schema will be a JSON Schema 2020-12 document (planned; not written). Until it exists this table is the definition.

## 14. Determinism

| ID | Requirement | Basis |
|---|---|---|
| MPR-DET-001 | For equal inputs and equal parameters, a verifier MUST produce equal results: the overall outcome, the error code and input, the summary, and for each rule the `rule_id`, `kind`, `outcome` and `code`. The result MUST NOT depend on time, randomness, locale, environment, file system, network, hash-table iteration order or the order of other runs | E |
| MPR-DET-002 | A single implementation SHOULD produce identical report octets for identical inputs, parameters and disclosure | E (the reference does) |
| MPR-DET-003 | Identical octets across different implementations are NOT required. Conformance compares the elements of MPR-DET-001 only | P |

## 15. Compatibility and versioning

| ID | Requirement | Basis |
|---|---|---|
| MPR-CMP-001 | This specification defines contract version `0.1.0` and report version `0.1.0`. While the major version is 0, any later version MAY be incompatible; no compatibility is promised between 0.x versions | E |
| MPR-CMP-002 | A verifier MUST declare the contract versions it supports. It MUST reject any other version (MPR-CON-003) and MUST NOT evaluate part of a contract it does not fully understand | E |
| MPR-CMP-003 | A new rule kind, a new rule member or any change to the meaning of an existing one requires a new contract version. A reserved kind becomes implemented only with a new version. Because contracts are strict (section 5.3) a new member never appears silently in a contract of an older version | P |
| MPR-CMP-004 | A reason code or error code MUST NOT be reused for a different meaning. A code MUST NOT be removed within a major version | E (registry rule in the MVP document); P |
| MPR-CMP-005 | From version 1.0.0 the compatibility rules proposed in [RFC 0001](../rfcs/0001-contract-and-report-compatibility.md) apply if accepted. That RFC is a Draft and is not part of this specification | P |

## 16. Implementation-defined and out of scope

Not part of the protocol and not compared by any conformance test: message and detail text; `engine_version`; the decimal rendering of values in full disclosure (the reference prints `2500.0` for the product 2.5 times 1000); report whitespace and key order; error text of any kind; the default `max_input_bytes`; command-line flags, exit codes and file handling (the reference CLI uses 0, 1, 2, 3, 64 and 66); performance; memory use; the programming language; how the three inputs are supplied; the internal order of checks inside one rule.

Out of scope for this version: fingerprints, signatures, proofs, anchoring, trusted time, units registries, currency conversion, relationships between attributes, batch operation, record matching, input formats other than JSON.

## 17. Security considerations

All three inputs are untrusted. The size, nesting and rule-count limits and the strict JSON profile bound resource use and remove ambiguity (duplicate keys, silent number conversion, byte order marks, lone surrogates). Exact decimals remove floating-point rounding. Unsupported or ambiguous semantics never produce PASS. A reserved rule is INDETERMINATE, not PASS. Strict contracts mean a verifier never evaluates a contract it only partly understands, so a newer contract cannot be silently downgraded to an older meaning. Redacted reports avoid copying input values into logs; rule ids and reason codes still reveal which attribute failed and how. A PASS is not evidence that either document is true or that the contract is complete. A threat model for the conformance layer is in RFC 0002. A threat model for the verifier itself is not written.

## 18. Open items

Contract schema and report schema (JSON Schema 2020-12): not written. Open decisions that change or confirm text in this draft: D-3 (decimal capacity), D-22 (product representability), D-4 (stages and precedence), D-13 (classification of observed behavior), D-14 (nesting counting), D-15 (JSON profile), D-17 (strict nested objects), D-18 (`half_up` name), D-21 (reserved rule bodies). D-16 and D-19 concern where the specification lives and its license. The member set of the reserved rule `currency_conversion` is undefined; its definition belongs to a later version.
