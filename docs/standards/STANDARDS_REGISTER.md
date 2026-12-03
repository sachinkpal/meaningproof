# Standards register

Status: draft, 2026-12-03, updated after the founder's decisions of that date (the register is required; the JSON profile choice is decision D-15). Records which standards the MeaningProof protocol uses, profiles or leaves out, and why. Statuses: **Adopted** (the specification depends on it), **Evaluated** (read and compared; not adopted), **Deferred** (relevant to a later layer; nothing is done now), **Rejected** (considered and not used, with the reason). No entry is a claim of compliance or conformance: the project has no conformance evidence for any standard here.

"Sections read" lists what was actually read on the date of the entry. A standard whose text was not read is marked as such.

## JSON and data representation

| Standard | Status | Role in the protocol | Evidence and notes |
|---|---|---|---|
| RFC 8259, JSON | Adopted as a profile | Base grammar of all three inputs. The protocol adds restrictions (specification section 4). Any JSON type is accepted at the top level | Sections read (text from rfc-editor.org, 2026-12-03): 4 ("names SHOULD be unique"), 6 (numbers; implementations may limit range and precision; integers in [-(2^53)+1, 2^53-1] are interoperable), 8.1 (UTF-8 MUST be used between systems; parsers MAY ignore a byte order mark), 8.2 (unpaired surrogates are allowed by the grammar; receiving software behaves unpredictably), 8.3 (strings must be compared after unescaping), 9 (a parser MUST accept all conforming texts, MAY accept extensions, may limit size, depth, number range and string content). The reference rejects a byte order mark and accepts nothing outside the grammar, which the RFC permits |
| RFC 7493, I-JSON | Evaluated. **Profiled in part. No claim of I-JSON conformance** | A reference for a stricter, interoperable subset. The recommended profile (ADR-0007, Option C) follows the MUST requirements of section 2 (UTF-8; no unpaired surrogates; no noncharacters; no duplicate names) and deviates on numbers (section 2.2, a SHOULD NOT) and on the must-ignore recommendation (section 4.2) | Sections read: 2.1, 2.2, 2.3, 3, 4.1, 4.2. See the comparison below and [ADR-0007](../architecture/decisions/ADR-0007-json-input-profile.md) |
| RFC 6901, JSON Pointer | Adopted | Syntax of every location in a contract and the evaluation of locations against documents | Sections 3 and 4 read, including the array index ABNF (`0` or digits without a leading zero) and the rule that `-` refers to a nonexistent element. Behavior of the reference for array indices (no leading zero, `-` does not resolve) agrees with the text in the probes recorded for gap G-12. Not a conformance claim |
| RFC 3629, UTF-8 | Adopted through RFC 8259 | Encoding of inputs | Not read separately |
| RFC 8785, JSON Canonicalization Scheme (JCS) | **Deferred**. Not used now. **No claim of RFC 8785 compliance or applicability** | Needed only when a document is hashed or signed. 0.1.0 has no fingerprint, so there is no canonicalization step | Introduction read. JCS constrains its input to the I-JSON subset and serializes numbers as ECMAScript does, which treats numbers as binary doubles. MeaningProof accepts integers beyond 2^53 and, today, noncharacters, so JCS could not be applied to every accepted input without a further restriction or a separate decision. JCS does not normalize Unicode, as the project rules state. Decision needed before any fingerprint design |
| Unicode normalization (UAX #15) | **Rejected** for the protocol | No normalization of identifiers or names. Equality is on code points. A normalization step could be added later as an explicit, versioned step | Basis: MVP document; challenge C-002; project rules. Not read for this register |
| JSON Schema 2020-12 | Adopted as the intended baseline for structure only. **No schema exists yet** | Structure of the contract, the report and the conformance vector. Semantic rules stay in text | Not a conformance claim; no schema written or validated |
| IEEE 754-2008 / 2019 decimal formats (decimal128) | Evaluated. Not adopted | A fixed decimal capacity could replace "28 digits" with 34 digits | Known property (not read here): decimal128 holds 34 digits. A fixed digit count is also what model M1 in [ADR-0006](../architecture/decisions/ADR-0006-decimal-semantics.md) uses, with a different number. Changing 28 to 34 is not needed for the use case. Binary floating point is rejected by ADR-0002 |

### How the input profile compares with RFC 8259 and RFC 7493

| Topic | RFC 8259 | RFC 7493 (I-JSON) | MeaningProof 0.1.0 (reference observed; spec draft) | Relationship |
|---|---|---|---|---|
| Encoding | UTF-8 required for exchange | UTF-8 | UTF-8 only; other encodings `INVALID_ENCODING` | Aligned |
| Byte order mark | Parsers MAY ignore | Not addressed in the sections read | Rejected as `INVALID_JSON` | Stricter than RFC 8259 |
| Duplicate member names | SHOULD be unique | MUST NOT (after unescaping) | Rejected, `DUPLICATE_KEY`, any depth | Aligned with I-JSON |
| Unpaired surrogate escapes | Syntactically allowed | MUST NOT | Rejected, `INVALID_JSON` | Aligned with I-JSON |
| Noncharacters (for example U+FFFE) | Allowed | MUST NOT (section 2.1, escaped or not) | **Accepted** in the reference (probe, 2026-12-03); rejected in the recommended profile (MPR-JSN-012, an X change) | Differs from I-JSON in the reference; aligned in the proposal (D-15b) |
| Number magnitude and precision | Implementation-defined; 2^53 interoperable | SHOULD NOT exceed IEEE binary64; integers beyond 2^53 not exact; recommends strings for 64-bit integers | Integer tokens only; range -2^63 to 2^64 - 1 (open, D-15c); decimals as strings; numbers judged from the token text, never through binary64 (MPR-JSN-013) | Narrower in kind (no fractions or exponents), wider in range. A deliberate deviation from a SHOULD NOT |
| Top-level type | Any value | Any value; recommends object or array | Any value accepted | Aligned with RFC 8259 |
| Unknown members | n/a | Recommends a Must-Ignore policy for protocol elements (4.2) | **Must-Understand**: unknown contract members and rule kinds are rejected; unknown report members are ignored by consumers | A deliberate divergence. Fail-closed handling prevents running part of a contract and reporting PASS |
| Nesting depth | Implementation-defined | Not addressed | Maximum accepted depth 127 | A protocol limit |
| Object member order | Not significant | Not significant | Not significant for inputs; the report key order is fixed per implementation | Aligned |

## Domain standards

| Standard | Status | Role | Evidence and notes |
|---|---|---|---|
| RFC 2119 and RFC 8174 | Adopted | Requirement language of the specification | Used as stated in the spec |
| ISO 4217, currency codes | **Deferred** | The protocol checks only that a currency is three uppercase ASCII letters. It does not look up codes or minor-unit exponents (MPR-MON-005). Using the list would need a versioned copy of it and a decision about its license and update policy | Not read. No ISO 4217 compliance claim |
| UCUM, units of measure | **Deferred** | Quantity rules use conversion factors from the contract and unit labels as opaque strings (MPR-QTY-005) | Not read. No UCUM claim. A registry would be a separate rule kind or capability |
| ISO 8601, dates and times | **Deferred** | No time handling in 0.1.0 | Not read |

## Layers that do not exist yet

All of these are **Deferred**: nothing in 0.1.0 uses them, so nothing is evaluated beyond the date of this register. Adopting any of them needs its own evaluation and, where it changes a format, an RFC.

| Standard | Possible later role |
|---|---|
| RFC 8949, CBOR (deterministic encoding) | Compact encoding of proofs, if justified |
| RFC 3161, time-stamp protocol | Trusted timestamps for proofs |
| COSE | Signed envelopes |
| IETF SCITT, in-toto attestations | Transparency and attestation containers for a proof layer |
| W3C PROV-O | Provenance vocabulary |
| GS1 (GTIN structure and check digit) | The protocol checks preservation of an identifier only; no GS1 validation or claim |

## Open questions

1. Whether to reject noncharacters to align with RFC 7493 section 2.1: recommended in ADR-0007 (D-15b; a behavior change).
2. The integer range: keep, restrict to signed 64-bit, or restrict to 2^53 - 1 (D-15c, unresolved pending evidence).
3. Which canonicalization applies if documents are ever hashed: JCS requires I-JSON input, which the current profile does not guarantee.
4. The text of RFC 8259 sections not listed above, and of RFC 7493 from section 4.3, has not been read.
5. The behavior of JavaScript and Go parsers was not verified (the tools are not installed on the machine used); the Python behavior in ADR-0007 was run on Python 3.12.8.
