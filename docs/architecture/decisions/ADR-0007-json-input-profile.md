# ADR-0007: JSON input profile (decision D-15)

Status: **Proposed** (2026-12-03), continued the same day. Not adopted. Needs the founder's decision D-15; the JSON parsing behavior is deliberately unchanged while the decision is under design. The Phase 4 implementation work (D-3, D-4, D-14, D-17, D-21, D-22) did not touch JSON parsing. This is the comparative decision document the founder requested; it compares three options for the profile that every input (contract, source, target) must satisfy before any rule is evaluated.

## Context

Three inputs are untrusted JSON. The verifier's job is to detect meaning changes that survive well-formedness, so the profile must remove places where two correct implementations of "parse JSON" disagree. RFC 8259 leaves several of them open: duplicate names are allowed to be unpredictable, unpaired surrogates are syntactically valid, a byte order mark may be ignored, and numbers are only interoperable as binary doubles. RFC 7493 (I-JSON) closes some of these. The reference implementation closes others in its own way. This record decides what the protocol requires, and what an independent implementer must do.

## Facts used

| Fact | Source | Evidence |
|---|---|---|
| RFC 8259 section 4: names within an object "SHOULD be unique" | RFC text read 2026-12-03 | READ |
| RFC 8259 section 8.1: UTF-8 MUST be used between systems; parsers MAY ignore a byte order mark | same | READ |
| RFC 8259 section 8.2: unpaired surrogates are allowed by the grammar and the behavior of software receiving them is "unpredictable" | same | READ |
| RFC 8259 section 6: implementations may set limits on range and precision of numbers; integers in [-(2^53)+1, 2^53-1] are interoperable | same | READ |
| RFC 8259 section 9: a parser MUST accept all texts that conform to the JSON grammar; it MAY accept extensions; it may set limits on size, depth, number range and string content | same | READ |
| RFC 7493 section 2.1: UTF-8 MUST; member names and string values MUST NOT include surrogates (unpaired) or noncharacters, escaped or not | RFC text read | READ |
| RFC 7493 section 2.2: messages SHOULD NOT include numbers beyond binary64 magnitude or precision; integers beyond 2^53 - 1 in absolute value cannot be expected to be exact; 64-bit integers should be encoded as strings | same | READ |
| RFC 7493 section 2.3: duplicate member names MUST NOT occur | same | READ |
| RFC 7493 section 4.1 and 4.2: any JSON value may be top level (objects or arrays recommended); recommends a must-ignore policy for protocol elements | same | READ |
| RFC 8785 relies on the I-JSON subset and ECMAScript number serialization; its purpose is a canonical form for hashing and signing | Introduction read | READ |
| The reference rejects: byte order mark, duplicate names, lone surrogate escapes, fractions, exponents, `-0`, integers outside -2^63..2^64-1, depth 128 or more; it accepts: noncharacters, any top-level type | Probes 2026-12-03 | RAN |
| Python 3.12.8 `json.loads`: keeps the last of duplicate names; returns a string containing a lone surrogate (which then cannot be encoded to UTF-8); strips a byte order mark from `bytes` input; accepts `NaN`, `Infinity` and `1e400`; parses `9007199254740993` as an exact int; parses `1.0` as a float and `-0` as the int 0; has no depth limit at 1000 levels; hooks (`object_pairs_hook`, `parse_float`, `parse_int`, `parse_constant`) give access to pairs and number tokens | Script run 2026-12-03 | RAN |
| Binary64: `float(9007199254740993)` is `9007199254740992.0` | Python | RAN |
| JavaScript, Go | `node` and `go` are not installed on this machine. Behavior stated below for them is general knowledge, **not verified in this session** | NOT CHECKED |

## Three kinds of validity

The decision concerns the middle layer only. The three are kept apart in the specification and in the reports.

| Layer | Question | Examples of failure | Code today |
|---|---|---|---|
| 1. JSON syntax validity | Is the text a JSON text under RFC 8259? | truncation, trailing comma, comments, `NaN` | `INVALID_JSON` |
| 2. MeaningProof input-profile validity | Is it inside the profile accepted for every input (contract, source, target)? | not UTF-8, too large, duplicate names, depth 128, a number with a fraction, a huge integer, a lone surrogate, a byte order mark, (a noncharacter, if D-15b) | `INVALID_ENCODING`, `INPUT_TOO_LARGE`, `DUPLICATE_KEY`, `NESTING_TOO_DEEP`, `UNSUPPORTED_NUMBER`, and `INVALID_JSON` for the byte order mark and the lone surrogate |
| 3. Semantic contract validity | Is the parsed contract valid for a supported version? | wrong format, unknown member, empty rules, unsupported version | `INVALID_CONTRACT`, `UNSUPPORTED_CONTRACT_VERSION` |

A text that passes layer 1 can fail layer 2 (a JSON document with a duplicate name is valid JSON syntax under RFC 8259, which only says names SHOULD be unique). A text that passes layers 1 and 2 can fail layer 3. Two layer-2 violations (byte order mark, lone surrogate) are reported with the layer-1 code `INVALID_JSON`; this is the observed and tested behavior, and no change is proposed.

## Options

**Option A. Strict I-JSON-based profile.** An input must satisfy the MUST requirements of RFC 7493 section 2 (UTF-8; no unpaired surrogates or noncharacters; no duplicate names) and follow its number advice as a rule: integers only, with absolute value at most 2^53 - 1. MeaningProof additions: byte order mark rejected, depth below 128, no fractions or exponents.

**Option B. MeaningProof-specific subset (the reference as observed).** UTF-8; byte order mark rejected; duplicate names rejected; unpaired surrogate escapes rejected; noncharacters accepted; integers only, range -2^63 to 2^64 - 1; depth below 128; any top-level type.

**Option C (recommended). MeaningProof-specific profile aligned with I-JSON's MUSTs, with exact number-token parsing.** Option B, plus: noncharacters rejected (the one MUST of RFC 7493 section 2.1 the reference does not meet), plus an explicit requirement that numbers be judged from the **raw token text** and never through binary floating point. The integer range stays as observed pending evidence (sub-decision D-15c).

The raw-token requirement is not an alternative profile. It is needed under every option, because the profile rejects `1.0`, `1e2` and `-0`, which a parser that returns only binary doubles cannot distinguish from `1`, `100` and `0`.

## Evaluation by topic

| Topic | Option A | Option B | Option C | Notes |
|---|---|---|---|---|
| UTF-8 | Required | Required | Required | All agree; RFC 8259 section 8.1 requires UTF-8 for exchange. A parser that decodes with a lenient error handler is not conformant; Python's `json.loads` on bytes uses `surrogatepass` for UTF-8 and so accepts a lone surrogate encoded in bytes (RAN). An implementation must decode strictly |
| Byte order mark | Rejected | Rejected | Rejected | RFC 8259 allows ignoring it; a profile that rejects it gives one answer. Python strips it from bytes silently (RAN), so implementers must check first |
| Duplicate names | Rejected | Rejected | Rejected | RFC 8259 only says SHOULD be unique; RFC 7493 MUST NOT. Python, and Go and JavaScript in general (not verified), keep the last silently. Needs a custom hook or parser |
| Surrogate code points | Unpaired rejected | Unpaired escapes rejected | Unpaired escapes rejected | An unpaired surrogate directly in UTF-8 is already invalid UTF-8 |
| Noncharacters (U+FDD0 to U+FDEF; U+FFFE, U+FFFF of each plane) | Rejected | **Accepted** | Rejected | RFC 7493 forbids; RFC 8259 allows. Rejecting needs a scan of strings and names, including escaped forms. Small, cheap, testable. No current example uses them |
| Integer limits | |n| at most 2^53 - 1 | -2^63 to 2^64 - 1 | -2^63 to 2^64 - 1 (open, D-15c) | RFC 7493 2.2 recommends strings for 64-bit integers. A wider range preserves exact identity of 64-bit identifiers. The union of signed and unsigned 64-bit is an artifact of the reference parser's integer callbacks, not a documented intent |
| Binary64 limitations | Avoided by the range | Not avoided: an implementation on binary64 corrupts values above 2^53 | Handled by the raw-token requirement: an implementation must not use binary64 | `9007199254740993` becomes `9007199254740992` in binary64 (RAN) and the two would compare equal |
| Exact decimal numbers | Strings | Strings; JSON integers as a convenience | Strings; JSON integers as a convenience | Decimals are always strings (ADR-0002); JSON fractions and exponents are rejected, so no decimal ever depends on binary floating point |
| Large integer representation | Strings only above 2^53 | Number or string | Number or string; a number and a string are different values (MPR-IDN-003) | A producer that emits a 64-bit identifier as a number and a consumer that stores it as a string is exactly the type change the verifier reports |
| Raw number-token parsing | Required | Implied | Required, explicit | See below |
| Top-level type | Any (objects or arrays recommended) | Any | Any | Pointers into a scalar root are absent |
| Nesting depth | Not addressed by I-JSON; protocol limit | 127 | 127 | RFC 8259 section 9 allows implementations to limit depth |
| Unknown members | I-JSON recommends must-ignore for protocol elements | Contracts are strict | Contracts are strict | A deliberate divergence: contracts are evidence of intent, and a half-understood contract must not produce PASS (MPR-CON-017) |

## Interoperability by language

Only rows marked RAN were verified. The rest is stated so that a reviewer knows what to check before a vector depends on it.

| Concern | Rust (reference, serde_json with a custom visitor) | Python 3.12.8 `json` | JavaScript (`JSON.parse`) | Go (`encoding/json`) |
|---|---|---|---|---|
| Duplicate names | Rejected by the reference's visitor (RAN) | Silently last wins (RAN); use `object_pairs_hook` | Silently last wins (not verified) | Silently last wins (not verified) |
| Exact large integers | Exact through `i64` and `u64` callbacks (RAN) | Exact (RAN) | Binary64 only; values above 2^53 lose precision. A custom tokenizer or a library that keeps number text is needed (not verified; RFC 7493 section 2.2 mentions JavaScript's limits) | `float64` by default into `interface{}`; `Decoder.UseNumber` keeps text (not verified) |
| Token inspection (`-0`, `1.0`, `1e2`) | Fractions reach `visit_f64` and are rejected; `-0` was rejected in the tests (RAN) | `parse_int` and `parse_float` receive the token text (RAN for `parse_float`); `-0` int becomes 0 unless the hook rejects it | Not available through `JSON.parse` (not verified) | Available through `json.Number` (not verified) |
| Lone surrogate escape | Rejected (RAN) | Accepted into the string (RAN); scan needed | Accepted into the string in practice (not verified) | Replaced with U+FFFD in practice (not verified) |
| Invalid UTF-8 bytes | Rejected before parsing (RAN) | Raises with strict decode; accepted with `surrogatepass` for encoded surrogates (RAN) | Depends on how the text is decoded before `JSON.parse` | Replaced with U+FFFD in practice (not verified) |
| BOM | Rejected (RAN) | Stripped silently from bytes (RAN) | Depends on decoding | Rejected by the parser (not verified) |
| Depth limit | 127 (RAN) | None by default (RAN to 1000) | Stack-dependent | Has its own limit (not verified) |
| `NaN`, `Infinity` | Rejected (RAN) | Accepted by default (RAN); `parse_constant` rejects | Rejected | Rejected |

Conclusion: no mainstream standard-library parser delivers the whole profile out of the box. An independent verifier needs either a custom tokenizer or hooks, in every language. That weakens the usual argument for I-JSON's 2^53 limit (that ordinary parsers could then be used), because a verifier must write its own checks for duplicates and tokens anyway; with a custom tokenizer, exact 64-bit integers cost nothing.

## Exact raw-number-token requirements (proposed text)

For every number in every input (MPR-JSN-008, MPR-JSN-013):

1. Recognize the token by the RFC 8259 grammar before converting it.
2. If the token contains a fraction part or an exponent, reject with `UNSUPPORTED_NUMBER`.
3. If the token is `-0`, reject.
4. Compare the token's digits with the bounds as digit strings (length, then lexical order for equal length), or convert into an integer type that holds the whole range, never into binary floating point.
5. Reject out-of-range tokens with `UNSUPPORTED_NUMBER`. Do not clamp or round.

## Recommendation

Adopt **Option C**:

- D-15a: the profile of Option C.
- D-15b: reject noncharacters (the one behavior change, MPR-JSN-012). Compatibility: the reference currently accepts them; no example, fixture or test contains one. Cost: a scan of every string and member name; an escaped form such as `"\uFFFE"` and a character written directly must both be rejected.
- D-15c: keep the integer range as observed for now and mark it unresolved. Evidence needed: whether practitioners' data carries unsigned 64-bit identifiers, which would favor keeping it, or only signed ones, which would favor the simpler signed range. A restriction to 2^53 - 1 would be the safest for JavaScript producers and the least useful for 64-bit identifiers; it is not recommended.

Reasons: Option C changes the reference only where it falls short of a MUST in RFC 7493, keeps exact identifiers, and states the raw-token requirement that every option needs. Option A is the most conservative and would turn legitimate 64-bit identifiers into errors. Option B leaves a known divergence from I-JSON undocumented.

## Compatibility impact and examples

Outcomes for an input used as the source with a one-rule identity contract (`/v` to `/v`, same value in the target). "Accept" means the document was parsed and the rule evaluated.

| Input | Option A | Option B (reference today) | Option C | Result in the table row |
|---|---|---|---|---|
| `{"v":"\uFFFE"}` | `INVALID_JSON` | Accept | `INVALID_JSON` | Differs from the reference under A and C |
| `{"v":"\ud800"}` | `INVALID_JSON` | `INVALID_JSON` | `INVALID_JSON` | Same everywhere |
| `{"v":"\ud83d\ude00"}` (a valid pair) | Accept | Accept | Accept | Same |
| `{"v":9007199254740993}` | `UNSUPPORTED_NUMBER` | Accept, exact | Accept, exact | A rejects |
| `{"v":18446744073709551615}` | `UNSUPPORTED_NUMBER` | Accept | Accept | A rejects |
| `{"v":18446744073709551616}` | `UNSUPPORTED_NUMBER` | `UNSUPPORTED_NUMBER` | `UNSUPPORTED_NUMBER` | Same |
| `{"v":1.0}`, `{"v":-0}`, `{"v":1e2}` | `UNSUPPORTED_NUMBER` | `UNSUPPORTED_NUMBER` | `UNSUPPORTED_NUMBER` | Same; needs token inspection |
| BOM before `{` | `INVALID_JSON` | `INVALID_JSON` | `INVALID_JSON` | Same |
| `{"v":1,"v":2}` | `DUPLICATE_KEY` | `DUPLICATE_KEY` | `DUPLICATE_KEY` | Same |
| `"x"` as a whole document | Accept | Accept | Accept | Same |
| 128 nested arrays | `NESTING_TOO_DEEP` | `NESTING_TOO_DEEP` | `NESTING_TOO_DEEP` | Same |

## Where the recommended profile differs from full I-JSON

The recommended profile (Option C) is not I-JSON and no I-JSON conformance is claimed. The complete list of differences, checked against RFC 7493 sections 2 to 4 as read on 2026-12-03:

| # | Topic | RFC 7493 | Recommended profile | Direction |
|---|---|---|---|---|
| 1 | Integer magnitude | SHOULD NOT exceed binary64 precision; integers above 2^53 - 1 not exact; recommends strings for 64-bit integers | Integers up to 2^64 - 1 and down to -2^63 are accepted and kept exact (D-15c open) | Looser than I-JSON; deliberate |
| 2 | Fractions and exponents | Allowed within binary64 | Every number with a fraction or an exponent is rejected; `-0` is rejected | Stricter than I-JSON |
| 3 | Noncharacters | MUST NOT | Rejected only if D-15b is adopted; the reference accepts them today | Equal to I-JSON after D-15b; looser today |
| 4 | Byte order mark | Not addressed in the sections read | Rejected | Stricter |
| 5 | Top-level value | Any value; objects or arrays recommended (4.1) | Any value | Accepts what the recommendation discourages |
| 6 | Unknown protocol elements | Recommends must-ignore (4.2) | Contracts are strict: unknown members are rejected | Stricter, deliberate; applies to the contract format, not to JSON |
| 7 | Nesting depth | Not addressed | Depth 128 or more rejected | Additional limit |
| 8 | Size | Not addressed | Per-input octet limit, a parameter | Additional limit |
| 9 | Unpaired surrogates, duplicate names, UTF-8 | MUST | Rejected (already the case) | Equal |

The reports that MeaningProof produces keep the must-ignore rule for consumers (MPR-RPT-004); that is the one place where the recommendation of 4.2 is followed.

## Integer range options (D-15c)

Values accepted (A) or rejected (R) with `UNSUPPORTED_NUMBER`, when the number appears as a JSON number anywhere in an input. A number written as a string is never affected: strings are compared as text.

| Value | 2^53 - 1 only (I-JSON advice) | Signed 64-bit | As observed (signed and unsigned 64-bit) | Strings only (no JSON integers) |
|---|---|---|---|---|
| 9007199254740991 (2^53 - 1) | A | A | A | R |
| 9007199254740992 (2^53) | R | A | A | R |
| 9007199254740993 (2^53 + 1) | R | A | A | R |
| 9223372036854775807 (2^63 - 1) | R | A | A | R |
| 9223372036854775808 (2^63) | R | R | A | R |
| 18446744073709551615 (2^64 - 1) | R | R | A | R |
| 18446744073709551616 (2^64) | R | R | R | R |
| -9223372036854775808 (-2^63) | R | A | A | R |

| Criterion | 2^53 - 1 | Signed 64-bit | As observed | Strings only |
|---|---|---|---|---|
| Needs a change in the reference | Yes | Yes | No | Yes, and a breaking change of identity semantics (integers are an identity type today) |
| Exact in a binary64-only implementation | Yes | No | No | Yes |
| Holds the common 64-bit database identifiers (signed `bigint`) | No | Yes | Yes | Only as strings |
| Holds unsigned 64-bit identifiers | No | No | Yes | Only as strings |
| Simplicity for an independent implementer | Highest | High (a native `int64`) | Medium (needs more than 64 bits to hold 2^64 - 1 as a signed value) | High, but removes a feature |
| Evidence that it is needed | None | None | None | None |

No evidence exists yet on which identifiers real data uses. The recommendation stays: keep as observed and mark the range unresolved until evidence arrives; signed 64-bit is the likely simplification if unsigned identifiers prove unnecessary.

## Large integer representation: guidance for producers

A producer that has an identifier of more than 15 or 16 decimal digits should write it as a JSON string. A string is compared as text and cannot lose precision in any parser. A JSON number above 2^53 is exact only if every component between the producer and the verifier reads it without converting to binary64. Because the verifier treats the number `9007199254740993` and the string `"9007199254740993"` as different values (MPR-IDN-003), a mapping that turns one into the other is reported, which is the intended behavior.

## JavaScript interoperability: what an implementer must do

Not verified in this session (`node` is not installed); stated from the RFC text and from the language's known number type. A JavaScript or TypeScript verifier cannot use `JSON.parse` for the three inputs: it returns binary64 numbers and silently keeps the last of duplicate names, so it can neither preserve integers above 2^53, nor distinguish `1.0` from `1`, nor reject duplicates. It needs its own tokenizer (or a library that keeps number text and rejects duplicates, which would have to be evaluated before use), `BigInt` or a digit-string comparison for the integer bounds, and a scan for unpaired surrogates and noncharacters. The same applies, with different details, to Go (`encoding/json` into `float64` by default) and is straightforward in Python with hooks and in Rust with a custom visitor. This is a cost of the profile, shared by all options, and it is the reason the profile's number rule is stated on token text (MPR-JSN-013).

## Code change implied (not implemented)

Option C changes the reference in one place: reject noncharacters in `visit_str` and `visit_string` of the strict visitor and for member names, mapped to `INVALID_JSON`. Everything else already behaves as Option C. The integer range would change only if D-15c were decided otherwise. No change is made by this record.

## Security

A smaller input language lowers the risk of two components reading the same bytes differently (parser differentials). Rejecting noncharacters and unpaired surrogates removes strings that some systems treat as terminators or replace. Raw-token parsing removes the silent precision loss that the verifier exists to detect. No claim is made that the profile is complete or free of parser differentials.

## What this record does not claim

It does not claim I-JSON conformance (the integer range deviates from RFC 7493 section 2.2 and top-level objects are not required). It does not claim RFC 8785 conformance or suitability: a canonicalization step is not part of 0.1.0, and JCS requires I-JSON input and ECMAScript number serialization, so it could not be applied to every input this profile accepts. It does not claim to have verified JavaScript or Go behavior.

## Revisit conditions

Before any fingerprint or signature design (the canonicalization question); if practitioners show use of unsigned 64-bit identifiers or of identifiers above 2^53 (the range); when a second implementation reports a parser difficulty.
