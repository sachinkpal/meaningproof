# Gap resolution register

Status: draft, 2026-12-03, hardened after the founder's decisions of that date; the entries G-02, G-03, G-05, G-06, G-11 and G-25 carry the outcome of their implementation. Resolves, in proposal form, the 21 gaps recorded in [CONFORMANCE_READINESS.md](../archive/CONFORMANCE_READINESS.md) and one more found while resolving them (G-25). Every proposal points to a requirement in the [specification draft](PROTOCOL_SPECIFICATION.md). **No proposal is adopted until the founder decides it.** No Rust code was changed. Nothing here edits the MVP format document to match the code; where code and document differ, the difference is recorded and the choice is left to a decision.

## How to read an entry

Each entry gives: the current documentation, the observed behavior of the reference implementation, the reproduction, the proposed rule, alternatives, the compatibility impact, whether code must change, and the decision needed. "Observed" is evidence of existing behavior and not authority.

**Reproduction.** Probes were run on 2026-12-03 with the debug build of `main` at `fe00984`, using `meaningproof verify --contract C --source S --target T --include-values` and the contracts below. The scripts were kept outside the repository; the inputs are given in each entry so that a reviewer can repeat them. Contract headers are `{"format":"meaningproof.semantic-contract","version":"0.1.0","id":"p","rules":[RULES]}`.

| Name | RULES |
|---|---|
| **I** | `{"kind":"identity","id":"i","source":"/v","target":"/v"}` |
| **Q** | `{"kind":"quantity","id":"q","factor":"1","source":{"value":"/v","unit":"/u","expected_unit":"g"},"target":{"value":"/v","unit":"/u","expected_unit":"g"}}` (source and target documents are given separately; they are the same for the decimal probes) |
| **M** | `{"kind":"monetary","id":"m","source":{"amount":"/a","currency":"/c","representation":{"type":"decimal"}},"target":{"amount":"/a","currency":"/c","representation":{"type":"decimal"}}}` |

**Decision identifiers** refer to the register in [RFC 0002](../rfcs/0002-conformance-framework.md). D-13 is no longer a batch confirmation: each observed behavior is classified individually in the [classification](OBSERVED_BEHAVIOR_CLASSIFICATION.md). "None" means the proposal is an implementation detail that is not compared by any vector.

## Summary

| Gap | Topic | Proposal in short | Code change | Decision |
|---|---|---|---|---|
| G-01 | No contract grammar | Specify members, types and limits (spec section 5) and write a JSON Schema | No (schema is new) | D-13 |
| G-02 | Digit limit | Model M2: scale at most 28 and coefficient at most 2^96 - 1 ([ADR-0006](../architecture/decisions/ADR-0006-decimal-semantics.md)); preferred by the founder | No | **D-3** |
| G-03 | Product representability | Value-based rule; the reference refuses some representable products | Yes, if value-based | **D-22** |
| G-04 | Order inside one rule | Leave unspecified; vectors have one defect per rule | No | D-4 |
| G-05 | Precedence of input errors | Stage model S1 to S6 with the envelope and version before structure; order within parsing unspecified | Yes for envelope first | **D-4** |
| G-06 | Nesting limit | Maximum accepted depth 127; exact counting defined and probed | No (documentation fix) | D-14 |
| G-07 | Size limit | Parameter checked first; boundary defined | No | D-13 |
| G-08 | "Valid JSON" | Option C of ADR-0007: RFC 8259 with I-JSON-aligned restrictions, noncharacters rejected | Only for noncharacters | **D-15** |
| G-09 | "64-bit range" | Keep as observed, mark unresolved; exact token parsing required | No | D-15c |
| G-10 | Identity details | String or integer only; other types ERROR | No | D-13 |
| G-11 | Reserved rule bodies | Exactly `kind` and `id`; other members rejected | Yes | **D-21** |
| G-12 | Pointer evaluation | RFC 6901 section 4, states absent, null, value | No | D-13 |
| G-13 | Rounding | Define scale, modes, direction, application | No | D-13 |
| G-14 | Decimal equality | Numeric; negative zero equals zero | No | D-13 |
| G-17 | Codes for null versus absent | Complete table; null counts as present | No | D-13 |
| G-18 | Value rendering | Not normative, not compared | No | None |
| G-19 | No report schema | Specify members (spec section 13) and write a schema | No (schema is new) | D-13 |
| G-20 | Identifier constraints | Non-empty, case-sensitive, no more | No | D-13 |
| G-21 | Supported versions | Exact string match; implementation declares its set | No | D-13 |
| G-22 | Empty contract | `INVALID_CONTRACT` | No | None |
| G-24 | Report determinism | Compare results, not bytes, across implementations | No | None |
| G-25 | Extra members in `rounding` and `representation` (new) | Reject; every contract object strict ([review](CONTRACT_STRICTNESS_REVIEW.md)) | Yes, if rejected | **D-17** |

## G-01: no normative contract grammar

- **Current documentation.** The MVP document shows one example with `"rules": [ ... ]`, names the rule kinds and says unknown members are rejected. No member list per kind. `contract.rs` calls itself "the only definition of the contract structure".
- **Observed.** Members, types and defaults exist only in Rust types (`contract.rs`). Every unknown member in the contract and in identity, monetary and quantity rules gives `INVALID_CONTRACT` (reproduced), with the exceptions in G-11 and G-25.
- **Reproduction.** Contract with an extra rule member `"note":"x"`: ERROR, `INVALID_CONTRACT`. A contract of `[]`, `"x"` or `null`: `INVALID_CONTRACT`. `rules` an object or a number inside the array: `INVALID_CONTRACT`. Quantity without `factor`: `INVALID_CONTRACT`.
- **Proposed rule.** Spec section 5 (MPR-CON-001 to MPR-CON-016) lists the members, types and limits. A JSON Schema 2020-12 for the structure is a later artifact; semantic rules stay in text (the project rule: do not fold semantic rules into JSON Schema).
- **Alternatives.** Keep the Rust types as the definition (rejected: not independent). A schema without text (rejected: it cannot express uniqueness of rule ids or the rule that `factor` is positive).
- **Compatibility.** None; it documents existing structure.
- **Code change.** No.
- **Decision.** D-13 (confirm the structure as intended); the schema work belongs to the roadmap.

## G-02: decimal digit limit

- **Current documentation.** "At most 28 significant digits. Longer values are rejected, never rounded" (MVP document); ADR-0002 repeats it and says an independent verifier must implement the same 28-digit limit.
- **Observed.** Acceptance depends on the coefficient (at most 2^96 - 1) and a scale of at most 28, not on a digit count.
- **Reproduction.** Contract Q, source and target both `{"v":X,"u":"g"}`. X = `10000000000000000000000000000` (29 digits): PASS. X = `79228162514264337593543950335`: PASS. X = `79228162514264337593543950336`: ERROR `MALFORMED_VALUE`. X = `1.00000000000000000000000000000` (scale 29): ERROR. The full table is in ADR-0006.
- **Cause.** An incomplete decimal model in the documents, approximated by a digit count; not a safety defect. See ADR-0006.
- **Faithfulness of M2.** The founder's preferred model M2 (scale at most 28 and coefficient at most 2^96 - 1) predicted the reference on all 3391 distinct literals tested, 2306 of them accepted, 0 disagreements. It describes literals faithfully. It does not describe the reference's product limit (G-03).
- **Proposed rule.** MPR-DEC-002: M2, defined on coefficient and scale; significant digits are not a criterion; trailing zeros count; no exponent notation.
- **Alternatives.** M1 (28 significant digits and scale 28; differs from the reference on 422 of the 3391 literals); M3 (declared capability).
- **Compatibility.** M2 changes no behavior. The MVP document and ADR-0002 must be corrected afterwards (the list is in ADR-0006). M1 would turn some accepted literals into `MALFORMED_VALUE`.
- **Code change.** None for M2.
- **Decision.** **D-3.** The founder's preferred direction is M2; final adoption is recorded when D-3 is decided.
- **Status after implementation (2026-12-03).** D-3 approved: model M2 adopted for literals; no code change. The specification, ADR-0006, the MVP document, ADR-0002 and the README were corrected. Boundary tests: `tests/decimal_boundaries.rs`.

## G-03: "outside the supported range" for products

- **Current documentation.** `NUMERIC_OVERFLOW`: "the exact product is outside the supported range or needs more than 28 decimal places once trailing zeros are dropped".
- **Observed.** The reference multiplies the coefficients of the operands (trailing fraction zeros removed) in 128-bit arithmetic, drops zeros only while the scale exceeds 28, and then requires the coefficient to be at most 2^96 - 1. A model of those steps matched the reference on all 4058 operand pairs tested.
- **Reproduction.** Quantity with factor `10`, value `5000000000000000000000000000`: PASS (product 5e28 below 2^96). Factor `7.9228162514264337593543950335`, value `2`: `NUMERIC_OVERFLOW`. Factor `0.0000000000000000000000000001`, value `0.1`: `NUMERIC_OVERFLOW`. Exactly representable products that the reference refuses: `7922816251426433759354395033.5 x 10 = 79228162514264337593543950335`; `0.0001208925819614629174706176 x 0.0002910383045673370361328125 = 0.000000035184372088832` (exact values by Python `decimal` with `Inexact` and `Rounded` trapped). See ADR-0006.
- **Proposed rule.** MPR-DEC-004, value-based: representable if and only if the exact product, with all trailing fraction zeros removed, has scale at most 28 and coefficient at most 2^96 - 1.
- **Alternatives.** State the reference's four-step algorithm (no code change; leaks a 127-bit intermediate limit); declare the corner unspecified. See ADR-0006, options M2a, M2b, M2c.
- **Compatibility.** The value-based rule accepts a few products the reference refuses (454 of 4058 designed pairs differ; all are refusals by the reference). It accepts no unrepresentable product. In the agreement region (operand-coefficient product at most 2^96 - 1, or below 2^127 and not divisible by 10 unless the scale is 0) the two agree on all 1899 pairs tested.
- **Code change.** M2a: yes, in `exact_mul` (a wider multiplication). M2b, M2c: none.
- **Decision.** **D-22**, a new decision split from D-3. Until it is decided, vectors on products stay in the agreement region.
- **Status after implementation (2026-12-03).** D-22 approved and implemented (value-based exact product, 256-bit arithmetic in `exact_mul`, no new dependency). Both reported counterexamples and the boundaries are permanent regression tests in `tests/decimal_boundaries.rs`, with a property test against independent exact arithmetic. See ADR-0006 and the Phase 4 report.

## G-04: order of checks inside one rule

- **Current documentation.** None.
- **Observed.** Quantity: presence, source value, target value, factor, source unit, target unit, product, comparison. Monetary: presence, source amount, target amount, source currency, target currency, currency equality, amount comparison. A rule with two defects reports whichever comes first.
- **Reproduction.** Contract Q with source `{"v":"x","u":"kg"}`, target `{"v":"1","u":"g"}`: ERROR `MALFORMED_VALUE`. Wrong unit only: FAIL `UNIT_MISMATCH`. Contract M with source `{"a":"x"}`, target `{"a":"1","c":"USD"}`: ERROR `MALFORMED_VALUE`; missing currency only: FAIL `CURRENCY_MISSING`. Source `{"a":"1","c":"usd"}`, target `{"a":"2","c":"USD"}`: ERROR `MALFORMED_VALUE`. Source `{"a":"1","c":"USD"}`, target `{"a":"2","c":"EUR"}`: FAIL `CURRENCY_MISMATCH` (the amount mismatch is not reported: one result per rule).
- **Proposed rule.** MPR-ERR-006, MPR-QTY-006, MPR-MON-006: unspecified among the applicable results; never PASS; presence first (it is a precondition, not a choice); one defect per rule in conformance vectors.
- **Alternatives.** Define a total order (rejected for now: the protocol does not need it, an order would fix an accident of the reference as permanent, and the user instruction is not to invent ordering inside rules). Report all defects of a rule (rejected: changes the report format).
- **Compatibility.** None.
- **Code change.** No.
- **Decision.** D-4 (confirm that the order inside a rule stays unspecified).

## G-05: precedence of input errors

- **Current documentation.** None; the format document lists the errors without an order.
- **Observed.** Order: contract size, encoding, parsing; contract structure; contract version; contract validity (format, id, rules); source (size, encoding, parsing); target (size, encoding, parsing). First failure wins. The source is fully examined before the target's size is checked. Version is checked after the structural check and before the format check.
- **Reproduction.** Contract `{"format":"x","version":"9.9.9","id":"p","rules":[]}`: `UNSUPPORTED_CONTRACT_VERSION` (version before format and before empty rules). The same with an extra member `"bogus":1`: `INVALID_CONTRACT`. Contract `{`, source `{`, target `{`: `INVALID_JSON` on `contract`. Valid contract, source `{`, oversized target: `INVALID_JSON` on `source`. Source `{"a":1,"a":2}`, target `{`: `DUPLICATE_KEY` on `source`. An oversize input that is also not UTF-8 with a small limit: `INPUT_TOO_LARGE`.
- **Proposed stage model (specification section 3).** S1 contract size, encoding, JSON parsing. S2 envelope: the contract is an object, `format` equals the identifier, `version` is a string, the version is supported. S3 structure and semantic validation of the supported version. S4 source size, encoding, parsing. S5 target size, encoding, parsing. S6 rule evaluation. A version cannot be read before valid JSON can be parsed, so S2 follows S1. An unsupported version stops at S2: unknown members are not examined (they are defined relative to a version), and a contract with an unsupported version and unknown members is `UNSUPPORTED_CONTRACT_VERSION`. A supported version with unknown members is `INVALID_CONTRACT`. Which code is reported for several defects among the parsing-level codes of one input (`INVALID_JSON`, `DUPLICATE_KEY`, `NESTING_TOO_DEEP`, `UNSUPPORTED_NUMBER`) and among S3 defects is unspecified (S3 defects share one code).
- **Why the envelope first.** RFC 0001 relies on an older engine refusing a newer contract. A newer contract usually adds members, so a structural check first would report `INVALID_CONTRACT` and hide the cause.
- **Differences from the reference.** (1) Version before structure (the reference checks structure first). (2) `format` checked with the envelope, before the version: for a contract that has both a wrong `format` and an unsupported version the reference says `UNSUPPORTED_CONTRACT_VERSION` and the proposal says `INVALID_CONTRACT`. Both affect only inputs with more than one defect, and one of the two defects is in the contract. No single-defect result changes.
- **Alternatives.** (A) Keep the observed order (no change). (B) The stage model above (recommended). (C) Define the order among parsing defects as document order, as the reference does (rejected: a parse-then-check implementation, which is the common design, would report differently, and the order matters only for inputs with several defects). (D) A class order of syntax, duplicate, depth, number (rejected: changes the reference for rare inputs and forces two passes).
- **Compatibility.** (B) changes the reported code for a contract with an unsupported version and another defect (and for wrong `format` with an unsupported version). A contract with a supported version and one defect is unaffected. No example, fixture or test has such a contract, except the test case `version 9.9.9 with empty rules`, which already expects `UNSUPPORTED_CONTRACT_VERSION` and keeps passing.
- **Code change.** (B): yes, an envelope check before deserialization of the rules (`verify.rs`; see the [strictness review](CONTRACT_STRICTNESS_REVIEW.md), section 6).
- **Vectors.** Normative vectors use one defect per input at the stage under test. A vector that tests the stage order uses one defect at each of two stages and expects the earlier one. No vector combines several defects within one stage.
- **Decision.** **D-4.** Recommended: (B).
- **Status after implementation (2026-12-03).** D-4 approved and implemented: envelope (`format`, then `version`) before structure; unsupported version with unknown members is `UNSUPPORTED_CONTRACT_VERSION`; wrong `format` with an unsupported version is `INVALID_CONTRACT`. The order among simultaneous parse-level defects stays unspecified and is not asserted. Tests: `tests/stages.rs`.

## G-06: nesting limit

- **Current documentation.** "Nesting depth is limited by the parser (128)."
- **Observed.** Maximum accepted depth 127; 128 rejected. Depth counts open arrays and objects along a path. Scalars add nothing. An empty array or object counts 1. The limit is checked in the contract too (the root object, `rules` array and a rule count as 1, 2 and 3). Other probes, all consistent: 127 nested arrays accepted, 128 rejected; 127 nested objects with a scalar innermost value accepted, 128 rejected; a root object holding a 127-array chain (depth 128) rejected; a root object holding a 126-array chain (127) accepted; a root array of 50 arrays each 126 deep (127) accepted; two arrays each 127 deep inside a root array (128) rejected; bracket characters inside a string do not count; a deep structure followed by garbage is reported as `NESTING_TOO_DEEP` when depth is exceeded first and as `INVALID_JSON` when the syntax error comes first (order of parse-level defects, unspecified).
- **Reproduction.** Contract I; source `'['*127 + ']'*127` accepted, `'['*128 + ']'*128` `NESTING_TOO_DEEP`; the same with `{"a":` nests and with a scalar innermost; a reserved rule body of 124 nested arrays inside the contract accepted, 125 rejected.
- **Proposed rule.** MPR-JSN-010: depth defined recursively (scalar 0; container 1 plus the largest child, 1 if empty); reject depth 128 or more; maximum accepted depth 127. The founder's preferred maximum is 127.
- **Alternatives.** Accept depth 128 and reject 129 (needs a code change: a custom depth counter). Make the limit a parameter (not needed).
- **Compatibility.** A documentation correction (128 to 127); no behavior change.
- **Code change.** No.
- **Decision.** D-14. Counting is defined and probed; the founder confirms the final text. The constant 127 matches a parser recursion limit of the reference (source not read).
- **Status after implementation (2026-12-03).** D-14 approved: maximum accepted depth 127, with the counting defined in MPR-JSN-010. Documents corrected (MVP document, ADR-0005, technology stack, diagrams). Tests: `tests/nesting.rs`. No code change.

## G-07: size limit

- **Current documentation.** "Each input is limited in size (default 8 MiB, `--max-input-bytes`)."
- **Observed.** The limit applies to each input separately, in octets, before the encoding check. An input of exactly the limit is accepted; one octet more is rejected. A limit of 0 rejects every input, including the contract. The contract is checked first.
- **Reproduction.** Limit 136 with a 137-octet contract: `INPUT_TOO_LARGE` on `contract`. Limit 137: PASS. Source of exactly 137 octets: PASS; 138: `INPUT_TOO_LARGE` on `source`. Multibyte text is counted in octets.
- **Proposed rule.** MPR-JSN-001: `max_input_bytes` is a parameter; the check comes first; the boundary is stated. The default is implementation-defined (the reference uses 8 MiB).
- **Alternatives.** Fix the limit in the protocol (rejected: it would make every conformance test carry multi-megabyte inputs; a parameter is enough).
- **Compatibility.** None.
- **Code change.** No.
- **Decision.** D-13.

## G-08: "valid JSON" is not profiled

- **Current documentation.** "Input must be valid UTF-8 JSON. Duplicate object keys are rejected" and the number rule.
- **Observed.** The input is accepted when it is exactly one RFC 8259 value with the restrictions: no duplicate names; no lone surrogate escapes; no byte order mark; UTF-8 only; integers only. Any JSON type is accepted at the top level. Vertical tab is not whitespace. Noncharacters are accepted.
- **Reproduction.** As source with contract I: BOM: `INVALID_JSON`. Lone `\ud800` or `\udc00`: `INVALID_JSON`. A valid surrogate pair escape (`\ud83d\ude00`) is accepted and equal to the same character written directly in UTF-8. Trailing comma, comment, `NaN`, `01`, single quotes, a raw control character in a string: `INVALID_JSON`. Overlong UTF-8 or UTF-16: `INVALID_ENCODING`. Top-level `"x"`, `5` or `null`: accepted (the pointer `/v` is absent). Empty or whitespace only: `INVALID_JSON`. Two values: `INVALID_JSON`. `\u0000` and U+FFFE accepted.
- **Proposed rule.** MPR-JSN-002 to MPR-JSN-007, MPR-JSN-011, MPR-JSN-012 (noncharacters rejected), MPR-JSN-013 (raw token parsing). The comparative decision record is [ADR-0007](../architecture/decisions/ADR-0007-json-input-profile.md); the recommended option is C (aligned with I-JSON's MUSTs, exact number tokens). No I-JSON conformance is claimed.
- **Alternatives.** Option A (strict I-JSON with integers to 2^53 - 1), Option B (the reference as it is). Compared in ADR-0007.
- **Compatibility.** Rejecting noncharacters is the one behavior change in the recommended option. No example, fixture or test contains one.
- **Code change.** Only for noncharacters, after D-15.
- **Decision.** **D-15.**

## G-09: "64-bit range" is ambiguous

- **Current documentation.** "JSON numbers must be integers within the 64-bit range."
- **Observed.** The accepted range is -9 223 372 036 854 775 808 to 18 446 744 073 709 551 615, the union of signed and unsigned 64-bit.
- **Reproduction.** Contract I, same value on both sides: `18446744073709551615` PASS; `18446744073709551616` and `-9223372036854775809`: `UNSUPPORTED_NUMBER`; `9223372036854775808` PASS; `-0`, `1.5`: `UNSUPPORTED_NUMBER`.
- **Proposed rule.** MPR-JSN-008 states the range as observed and marks it open; MPR-JSN-009 and MPR-JSN-013 require exact handling from the token text.
- **Interoperability risk.** Binary64 cannot hold integers above 2^53 exactly (`9007199254740993` becomes `9007199254740992`, RAN in Python). JavaScript's `JSON.parse` yields binary64 (not verified in this session). An implementation on such a parser would compare two different identifiers as equal. A custom tokenizer is needed for duplicate keys and number tokens in any case, so exact 64-bit integers cost little. See ADR-0007.
- **Alternatives.** Restrict to 2^53 - 1 (RFC 7493; safest for JavaScript producers, rejects legitimate 64-bit identifiers); restrict to signed 64-bit; keep as observed.
- **Compatibility.** None for the proposal.
- **Code change.** No.
- **Decision.** D-15c, left unresolved pending evidence about unsigned 64-bit identifiers.

## G-10: identity comparison

- **Current documentation.** "`identity`: string or integer is byte-identical in source and target. No normalization."
- **Observed.** Boolean, array and object values give ERROR `MALFORMED_VALUE`. A string never equals an integer. Strings are compared after unescaping. Integers compare numerically.
- **Reproduction.** Contract I: `"A"` against `"A"`: PASS. `"5"` against `5`: FAIL `VALUE_MISMATCH`. `true`, `[1]`, `{"x":1}` on both sides: ERROR `MALFORMED_VALUE`. `"é"` against `"é"`: FAIL. Empty string against empty string: PASS.
- **Proposed rule.** MPR-IDN-001 to MPR-IDN-004.
- **Alternatives.** A boolean or compound identity value is FAIL, or INDETERMINATE, instead of ERROR (ERROR means "unusable value" and fits; but it is a choice).
- **Compatibility.** None.
- **Code change.** No.
- **Decision.** D-13.

## G-11: reserved rule bodies

- **Current documentation.** "`currency_conversion`, `relationship`: reserved. Always INDETERMINATE." RFC 0001 notes that the body is ignored.
- **Observed.** Only `id` is read; every other member is ignored, including an invalid pointer and unknown members. A missing, empty or duplicate id is `INVALID_CONTRACT`. The documents are not read when the rule is evaluated.
- **Reproduction.** `{"kind":"relationship","id":"r","source":"not a pointer","bogus":1}`: INDETERMINATE `UNSUPPORTED_RULE`. `{"kind":"relationship"}` and `{"kind":"relationship","id":""}`: `INVALID_CONTRACT`. Two reserved rules with the same id: `INVALID_CONTRACT`. With empty documents the result is the same.
- **Proposed rule.** MPR-CON-016: a reserved rule has exactly `kind` and `id`; any other member is `INVALID_CONTRACT`. MPR-UNS-001: the result is INDETERMINATE whatever the documents contain.
- **Why the change.** Silent ignoring of a rule body is the behavior the founder excluded. A reserved rule has no defined body, so nothing can be validated and nothing can be relied on.
- **Alternatives.** Keep ignoring (a placeholder could carry notes, but a verifier would skip declarations it cannot interpret).
- **Compatibility.** The three example contracts, the challenge contract and the tests that build reserved rules use only `kind` and `id`; none changes.
- **Code change.** Yes, after D-21: `#[serde(deny_unknown_fields)]` on `ReservedRule`.
- **Decision.** **D-21**, new.
- **Status after implementation (2026-12-03).** D-21 approved and implemented: `ReservedRule` rejects unknown members. Tests: `tests/strict_contract.rs`.

## G-12: JSON Pointer evaluation

- **Current documentation.** "Locations are JSON Pointers. A pointer that does not resolve means absent; an explicit null is a different state." Pointer syntax follows RFC 6901.
- **Observed.** Evaluation follows RFC 6901 section 4.
- **Reproduction.** `/a~1b` finds `{"a/b":...}`; `/m~0n` finds `{"m~n":...}`; `/a/0` finds the first element; `/a/01`, `/a/-`, `/a/+1`, `/a/ 1`, `/a/-1`, `/a/00`, an index past the end, and `/a/99999999999999999999999999` are absent; `/a/0/b` through a string is absent; `""` is the whole document and `/` is the member named `""`; `/0` on an object finds member `"0"`; `/a/0` on `{"a":{"0":"x"}}` finds it. Syntax errors in the contract (`a`, `~`, `~2`, `/a~`, `a/b`): `INVALID_CONTRACT`.
- **Proposed rule.** MPR-PRS-001 and MPR-CON-009.
- **Alternatives.** None needed; RFC 6901 is the reference.
- **Compatibility.** None.
- **Code change.** No.
- **Decision.** D-13.

## G-13: rounding

- **Current documentation.** `rounding`: `none` (default, exact), `half_even` or `half_up` with a `scale`. No definition. Challenge C-001 explains `half_up` as "away from zero".
- **Observed.** The mode is applied to the expected value computed from the source. The target is never rounded. `half_up` rounds ties away from zero. A scale of 29 is `INVALID_CONTRACT`.
- **Reproduction.** Quantity, factor 1, source 2.5, scale 0: half_even target 2: PASS, target 3: FAIL; half_up target 3: PASS. Source -2.5: half_up target -3 PASS, target -2 FAIL; half_even target -2 PASS. Source 0.25 scale 1: half_up 0.3 PASS; half_even 0.2 PASS. `{"mode":"half_up","scale":29}`: `INVALID_CONTRACT`.
- **Proposed rule.** MPR-DEC-005, MPR-CON-013.
- **Alternatives.** Rename `half_up` to `half_away_from_zero` (accurate, a breaking change of an identifier; the founder may prefer it before the first release). Round the target as well (rejected: the target is what is being checked).
- **Compatibility.** None for the text; a rename would be breaking.
- **Code change.** No.
- **Decision.** D-13 (text); the rename is a separate, optional question (D-18).

## G-14: numeric equality and negative zero

- **Current documentation.** "Negative zero equals zero." The monetary and quantity rows say "equals".
- **Observed.** Equality is by value; trailing fraction zeros are insignificant.
- **Reproduction.** Contract Q: `12.5` against `12.50`, `-0` against `0`, `-0.0` against `0`: all PASS. Sign: source 5 against target -5: FAIL `SIGN_CHANGE`; source 0 against `-0`: PASS.
- **Proposed rule.** MPR-DEC-003 and the SIGN_CHANGE definitions in MPR-QTY-004 and MPR-MON-004.
- **Alternatives.** Compare as text (rejected: contradicts the existing fixture `pass-trailing-zero-omitted.json`).
- **Compatibility.** None.
- **Code change.** No.
- **Decision.** D-13.

## G-17: reason codes for null versus absent

- **Current documentation.** The presence table gives FAIL for mixed states without codes. The reason-code registry describes `TARGET_VALUE_ABSENT`, `TARGET_VALUE_UNEXPECTED` and `NULL_MISMATCH`.
- **Observed.** Null counts as a present state.
- **Reproduction.** Contract I; (source, target): (absent, absent) `REQUIRED_VALUE_ABSENT`; (absent, null) and (absent, value) `TARGET_VALUE_UNEXPECTED`; (null, absent) and (value, absent) `TARGET_VALUE_ABSENT`; (null, null) `NULL_NOT_ALLOWED`; (null, value) and (value, null) `NULL_MISMATCH`; (value, value) PASS. With `optional: true`, (absent, absent) PASS and (null, null) still FAIL; with `nullable: true`, (null, null) PASS and (absent, absent) still FAIL.
- **Proposed rule.** MPR-PRS-002 with its table and MPR-PRS-003. Result order: MPR-RPT-002.
- **Alternatives.** (absent, null) as `NULL_MISMATCH` (rejected: the registry text for `TARGET_VALUE_UNEXPECTED` fits better and the reference already does it).
- **Compatibility.** None.
- **Code change.** No.
- **Decision.** D-13.

## G-18: rendering of values

- **Current documentation.** None.
- **Observed.** The full report prints `2500.0 g` for 2.5 times 1000 because the scale follows the arithmetic.
- **Reproduction.** Run the supply-chain example `fail-net-weight-unconverted.json` with `--include-values`.
- **Proposed rule.** MPR-RPT-005: values, details and messages are implementation-defined; conformance does not compare them.
- **Alternatives.** Define a rendering (a canonical decimal form). Not needed for the protocol's purpose; revisit if a signed report is introduced.
- **Compatibility.** None.
- **Code change.** No.
- **Decision.** None.

## G-19: report schema

- **Current documentation.** A list of report members and a presence table in prose.
- **Observed.** Members and their presence are fixed by `report.rs`. `contract` is absent when the contract was not accepted, including for an unsupported version. `results` is always present and empty for input errors; `summary` is all zero then; `error` is absent otherwise.
- **Reproduction.** Contract `{`: members `report_format`, `report_version`, `engine_version`, `outcome`, `disclosure`, `summary`, `error`, `results`, no `contract`. Valid contract with source `{`: the same plus `contract`. A valid contract with version `0.2.0`: no `contract`.
- **Proposed rule.** Spec section 13 (MPR-RPT-001 to MPR-RPT-006). A JSON Schema 2020-12 for the report is a later artifact.
- **Alternatives.** None.
- **Compatibility.** None.
- **Code change.** No.
- **Decision.** D-13.

## G-20: identifier constraints

- **Current documentation.** "Duplicate rule ids" are rejected. Nothing about the content of ids.
- **Observed.** Contract and rule ids must be non-empty strings. Any content is accepted (spaces, control characters, NUL, non-ASCII, 5000 characters). Ids are compared exactly, so `A` and `a` are different.
- **Reproduction.** Contract id `""`: `INVALID_CONTRACT`. Ids ` `, `é`, a 5000-character string, `\u0000`, a string with a newline: PASS. Rule ids `A` and `a` in one contract: both evaluated.
- **Proposed rule.** MPR-CON-005, MPR-CON-007.
- **Alternatives.** Restrict to printable ASCII up to 128 characters (cleaner reports and logs; incompatible with existing contracts that might use other text, and a change in what is valid). A SHOULD recommendation for ids is possible without changing validity.
- **Compatibility.** None for the proposal.
- **Code change.** No.
- **Decision.** D-13 (a stricter profile is a separate, later decision).

## G-21: supported versions

- **Current documentation.** "The contract `version` must equal the engine's exactly."
- **Observed.** String equality with `0.1.0`.
- **Reproduction.** Versions `0.1`, `0.1.0 ` (trailing space), `00.1.0`, `0.2.0`: all `UNSUPPORTED_CONTRACT_VERSION`.
- **Proposed rule.** MPR-CON-003 and MPR-CMP-002: a verifier declares the versions it supports and compares exactly.
- **Alternatives.** Semantic comparison of versions (not before 1.0; see RFC 0001).
- **Compatibility.** None.
- **Code change.** No.
- **Decision.** D-13.

## G-22: empty contract

- **Current documentation.** "A contract with no rules is an ERROR, not a PASS."
- **Observed.** `INVALID_CONTRACT` on `contract`. More than 1000 rules: the same; 1000 rules: PASS.
- **Reproduction.** Contract `rules: []`; contracts built with 1000 and 1001 identity rules.
- **Proposed rule.** MPR-CON-006, MPR-CON-011.
- **Alternatives.** None.
- **Compatibility.** None.
- **Code change.** No.
- **Decision.** None.

## G-24: report determinism

- **Current documentation.** "Equal inputs produce identical bytes."
- **Observed.** Three runs of the same inputs produce identical bytes. The statement is about one implementation.
- **Reproduction.** Run the same verification three times and compare the output.
- **Proposed rule.** MPR-DET-001 to MPR-DET-003: result equivalence across implementations, byte identity within one.
- **Alternatives.** Define a canonical report form (not needed unless reports are signed; RFC 8785 would then be evaluated, see the standards register).
- **Compatibility.** None.
- **Code change.** No.
- **Decision.** None.

## G-25 (new): extra members in `rounding` and `representation` are accepted

The founder treats this as a real defect (2026-12-03). The complete review of every object level, the reporting rules, the extensibility model, the regression test table and the minimal code change are in the [contract strictness review](CONTRACT_STRICTNESS_REVIEW.md). Summary:

- **Current documentation.** "Contracts reject unknown members" (MVP document); RFC 0001 states that unknown members in identity, monetary and quantity rules are rejected. The structures use `#[serde(deny_unknown_fields)]`.
- **Observed.** The two internally tagged enums accept and ignore a member that does not belong to a variant without fields of its own: `{"mode":"none","scale":1}`, `{"mode":"none","x":null}` and `{"type":"decimal","exponent":2}`. 11 of the 14 object levels are strict; the other three are the two reserved rules (G-11) and these two variants.
- **Cause, confirmed by experiment.** In a scratch project (serde 1.0.229, serde_json 1.0.154, not part of the repository), the attribute has no effect on unit variants of an internally tagged enum; written as empty struct variants (`None {}`, `Decimal {}`) the extra member is rejected.
- **Severity.** Low to medium: a contract author who writes `{"type":"decimal","exponent":2}` believes the amount is in minor units and the tool verifies something else, silently. No test covers it.
- **Proposed rule.** MPR-CON-012, MPR-CON-013, MPR-CON-016, MPR-CON-017, MPR-CON-018: every object of a 0.1.0 contract is strict. Extensibility is by version, not by ignoring members.
- **Alternatives.** Document that extra members are ignored for these objects (rejected: contradicts the documents and the fail-closed principle).
- **Compatibility.** A contract with such a member, valid today, becomes `INVALID_CONTRACT`. No example, fixture or test uses one.
- **Code change.** Yes: write the two unit variants as empty struct variants and adjust four match sites (the proposal, with a regression test table, is in the strictness review). **Not implemented.**
- **Decision.** **D-17**, with D-21 for reserved rules. The principle (strict wherever the object schema is strict) is approved; the exact change awaits the founder's go-ahead.
- **Status after implementation (2026-12-03).** D-17 approved and implemented: `Rounding::None {}` and `Representation::Decimal {}`; every contract object is strict. The regression tests were written first and failed against the previous implementation (see the Phase 4 report). Tests: `tests/strict_contract.rs`.

## Evidence limits

Each reproduction was run once on one machine (macOS x86_64) with one build. They are probes, not tests, and are not part of the test suite. A reviewer who repeats them with the inputs above should obtain the same results; any difference is a finding. The cause analysis for G-02 uses the library's own README as secondary evidence and was not confirmed against its source.
