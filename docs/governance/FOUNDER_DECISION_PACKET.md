# Founder decision packet

Status: 2026-12-03. A single document for the founder to decide every open question without reading the rest of the repository. Nothing here is decided by this document. Evidence comes from commands run on 2026-12-03 on this machine (the working tree on `main` at `fe00984`, uncommitted); where a fact was not verified it says so. The decision identifiers are the ones in the register of [RFC 0002](../rfcs/0002-conformance-framework.md); none was added or renumbered, and the original wording of D-10, D-11, D-12, D-16 and D-18 is reproduced in section 9.

## 1. One-page summary

| ID | Question in plain English | Recommendation | Blocks the next phase? |
|---|---|---|---|
| D-13 | Which observed behaviors of the Rust code become protocol rules? 48 rows, section 3 | Approve the 31 "adopt" rows still awaiting you and the 5 "implementation detail" rows as listed; the 2 adopt rows and 5 change rows already approved need nothing; leave the 4 unresolved rows open and decide row 47 with D-15 | Yes, for writing vectors and for accepting the specification |
| D-15 | How strict is the JSON input profile? Section 4 | Option C: RFC 8259 grammar, I-JSON's MUST rules (including rejecting Unicode noncharacters), numbers judged from the token text; leave the integer range unresolved | Yes, for the JSON part of the specification and its vectors |
| D-16 | Where do the specification and the standards register live? Section 5 | Keep `docs/specification/`, `docs/standards/`, `docs/rfcs/` as they are | No |
| D-18 | Is the name `half_up` acceptable? Section 6 | Keep the value, define it in the specification now, decide a rename before the first release | No |
| D-19 | Which license for the specification, the vectors, the code and the documents? Section 7 | Do not choose yet; the draft position is Apache-2.0 for all four, subject to a legal review | Blocks accepting outside contributions to the specification |
| D-20 | How are independent reviewers obtained? Section 8 | Approve the blind-review mechanism; publish nothing until the first review pack exists | Blocks any mandatory vector |
| D-10, D-11, D-12 | `cli` profile; wording of conformance statements; searching for reviewers | Yes optional / as defined with "draft" / deferred (section 9) | No |
| D-6, D-7 (examples), D-9 | Review levels; fate of `examples/`; standards register entries | Section 10 | D-6 blocks mandatory vectors |
| Unnumbered | Housekeeping and findings that need your approval: section 11 | Section 11 | Commit grouping blocks CI evidence |

Closed since the previous packet (approved on 2026-12-03 and implemented in the working tree, uncommitted): D-1, D-2, D-3 (M2), D-4 (stage model), D-5 (Python runner, future), D-14 (depth 127), D-17 (strict `decimal` and `none`), D-21 (strict reserved rules), D-22 (value-based exact products). Their evidence is in the [Phase 4 report](../design/PHASE_4_IMPLEMENTATION_REPORT.md) and [ADR-0006](../architecture/decisions/ADR-0006-decimal-semantics.md). **D-22 is not open**: it was approved and implemented.

Which of these decisions block the public experimental launch, which block conformance and which block a first release is in the Phase 6 section of the [community readiness audit](../community/COMMUNITY_READINESS_AUDIT.md): none of them has to be answered before an explicitly experimental public challenge programme.

## 2. How to answer

For each decision say "approve" or "amend" and, for D-13, name the rows. A decision is recorded in the repository only when it appears in a reviewed change; an answer in conversation guides the work and is not itself a repository decision. No decision in this packet requires or authorizes a commit.

## 3. D-13: observed behavior, row by row

**What D-13 asks.** The Rust implementation has behaviors that no project document states. Each row below was observed (read in the code or reproduced by a probe) and is classified as one of: *adopt* (becomes a protocol rule), *detail* (stays an implementation detail, not in the protocol, not tested by conformance), *change* (the protocol says something different from the code; needs a decision), *deprecate* (none; 0.1.0 has no users), *unresolved* (left open; no test vector may depend on it). The classification is a proposal. It does not claim the behaviors are correct, only that they are consistent and can be written down. All rows have author-written expectations and no independent review.

| # | Requirement | Current behavior | Evidence | Class proposed | Compatibility | Code change | Founder action |
|---|---|---|---|---|---|---|---|
| 1 | MPR-PRC-002, input order | Contract, then source, then target; a later input is not examined after a failure | `stages.rs` (S3/S4/S5 order tests) | Adopt | none | No | Approve: adopt |
| 2 | MPR-PRC-002, position of the version step | Reference now reads format then version before the structure | `stages.rs` (unsupported version with unknown members) | Change | Contracts with an unsupported version plus another defect report a different code | Done in Phase 4 (D-4) | Already approved and implemented |
| 3 | MPR-PRC-004 | Rules run only when all inputs are accepted, in contract order, one result each | `aggregation.rs`, `supply_chain.rs`, `challenges.rs` | Adopt | none | No | Approve: adopt |
| 4 | MPR-JSN-001, order and boundary | Size checked first, per input, inclusive limit | probe 2026-12-03 (limit 137/138); `stages.rs::size_is_checked_before_encoding`. The exact-boundary test is a good first issue | Adopt | none | No | Approve: adopt |
| 5 | MPR-JSN-001, default 8 MiB | Default limit 8 MiB | `verify.rs` `Limits::default` | Detail | none | No | Approve: implementation detail only |
| 6 | MPR-JSN-002 | UTF-8 only; overlong and UTF-16 rejected | `adversarial.rs::invalid_utf8_is_rejected`; probe | Adopt | none | No | Approve: adopt |
| 7 | MPR-JSN-003 | Byte order mark rejected as `INVALID_JSON` | `adversarial.rs::malformed_json_in_each_input` | Adopt | none | No | Approve: adopt |
| 8 | MPR-JSN-004 | One JSON value; no comments, trailing commas, NaN | `adversarial.rs` | Adopt | none | No | Approve: adopt |
| 9 | MPR-JSN-005 | Any JSON type at the top level | `nesting.rs::scalars_have_depth_zero`; probe | Adopt | none | No | Approve: adopt |
| 10 | MPR-JSN-007 | Lone surrogate escapes rejected | `adversarial.rs::lone_surrogate_escape_is_rejected` | Adopt | none | No | Approve: adopt |
| 11 | MPR-JSN-008, token form | Integer tokens only; fraction, exponent and `-0` rejected | `adversarial.rs::non_integer_numbers_are_rejected` | Adopt | none | No | Approve: adopt |
| 12 | MPR-JSN-008, range | Integers from -2^63 to 2^64 - 1 accepted (signed plus unsigned 64-bit) | probe 2026-12-03 only; no test | Unresolved | Narrowing later would reject inputs accepted today | No (until D-15c) | Leave unresolved (needs evidence) |
| 13 | MPR-JSN-010 | Maximum accepted depth 127; counting as defined | `nesting.rs` (6 tests) | Adopt | none | No (documents corrected) | Already approved (D-14) |
| 14 | MPR-CON-001 | Root members and their types | `adversarial.rs::invalid_contracts_are_errors`; probes | Adopt | none | No | Approve: adopt |
| 15 | MPR-CON-002, `format` | `format` must equal the identifier | `stages.rs::s2_envelope_errors_are_invalid_contract` | Adopt | none | No | Approve: adopt |
| 16 | MPR-CON-002, position | Wrong `format` is reported before the version | `stages.rs::a_wrong_format_wins_over_an_unsupported_version` | Change | Wrong format plus unsupported version changes code | Done in Phase 4 (D-4) | Already approved and implemented |
| 17 | MPR-CON-005, non-empty `id` | Empty contract id rejected | probe | Adopt | none | No | Approve: adopt |
| 18 | MPR-CON-005, content | Any non-empty id accepted (NUL, 5000 characters, non-ASCII) | probe | Unresolved | A character or length profile would reject some ids | No | Leave unresolved |
| 19 | MPR-CON-007, non-empty, unique, case-sensitive | Rule ids non-empty, unique, case-sensitive | `adversarial.rs::invalid_contracts_are_errors` (duplicate); probe | Adopt | none | No | Approve: adopt |
| 20 | MPR-CON-007, content | Rule id content unconstrained | probe | Unresolved | as above | No | Leave unresolved |
| 21 | MPR-CON-010 | `optional` and `nullable` must be JSON booleans | probe | Adopt | none | No | Approve: adopt |
| 22 | MPR-CON-012, shape and range | `minor_units` exponent 0 to 18, or `decimal` | `adversarial.rs` (19); `rounding_and_exponent.rs` (0, 1, 2, 18) | Adopt | none | No | Approve: adopt |
| 23 | MPR-CON-012 / 013, extra members | Extra members in `decimal` and `none` were ignored | `strict_contract.rs` | Change | Contracts with such members become `INVALID_CONTRACT` | Done in Phase 4 (D-17) | Already approved and implemented |
| 24 | MPR-CON-013, shape | `rounding` modes none, half_even, half_up; scale 0 to 28 | `adversarial.rs`; `rounding_and_exponent.rs` (28 accepted, 29 and above rejected) | Adopt | none | No | Approve: adopt |
| 25 | MPR-CON-014 | `factor` is a string, a valid literal, greater than zero | probe | Adopt | none | No | Approve: adopt |
| 26 | MPR-CON-015 | `expected_unit` must not be empty | probe | Adopt (may be relaxed) | A later version may allow an explicit dimensionless form | No | Approve: adopt (relaxable later) |
| 27 | MPR-CON-016 (was G-11) | Reserved rules ignored every member except `id` | `strict_contract.rs` | Change | Reserved rules with other members become `INVALID_CONTRACT` | Done in Phase 4 (D-21) | Already approved and implemented |
| 28 | MPR-DEC-002 | Literal accepted if scale at most 28 and coefficient at most 2^96 - 1 | `decimal_boundaries.rs`; 3391 literals probed, 0 disagreements | Adopt (preferred direction M2) | none | No (documents corrected) | Already approved (D-3) |
| 29 | MPR-DEC-003 | Decimals compared by value; trailing zeros do not matter | `decimal_boundaries.rs`; `supply_chain.rs` (pass-equivalent-formatting) | Adopt | none | No | Approve: adopt |
| 30 | MPR-DEC-004 | Product refused only if not representable (value-based, 256-bit) | `decimal_boundaries.rs` (11 tests, property test) | Change | Some products refused before are now evaluated | Done in Phase 4 (D-22) | Already approved and implemented |
| 31 | MPR-DEC-005, tie direction and target not rounded | `half_up` rounds ties away from zero; the target is never rounded | `rounding_and_exponent.rs` (12 tie cases); `challenges.rs` C-001 | Adopt | none | No | Approve: adopt (the name is D-18) |
| 32 | MPR-DEC-005, the name `half_up` | The name `half_up` for ties-away-from-zero | `rounding_and_exponent.rs` | Unresolved | A rename breaks existing contracts that say `half_up` | Only if renamed | Leave unresolved (D-18) |
| 33 | MPR-DEC-006 | Integer minor-unit count; `1250.0` accepted | `semantics.rs::minor_units_must_be_integers`; probe | Adopt | none | No | Approve: adopt |
| 34 | MPR-PRS-001 | RFC 6901 evaluation (no leading zeros, `-` does not resolve) | `adversarial.rs::pointers_cannot_escape_the_document`; probe | Adopt | none | No | Approve: adopt |
| 35 | MPR-PRS-002 | Codes per presence state, null counted as present | `report_format.rs::identity_presence_follows_the_documented_table`; probe | Adopt | none | No | Approve: adopt |
| 36 | MPR-PRS-003 | `optional` affects only absent/absent, `nullable` only null/null | `semantics.rs::optional_and_nullable_flags_are_explicit` | Adopt | none | No | Approve: adopt |
| 37 | MPR-IDN-002 | Boolean, array, object identity values give ERROR | `supply_chain.rs::identity_boundaries` | Adopt | none | No | Approve: adopt |
| 38 | MPR-QTY-002, non-string unit | Non-string unit gives ERROR | probe | Adopt | none | No | Approve: adopt |
| 39 | MPR-OUT-004, zero summary on input error | Summary counts are zero on an input error | `aggregation.rs::empty_contract_and_input_level_errors_are_error_with_no_results` | Adopt | none | No | Approve: adopt |
| 40 | MPR-ERR-001 | The first failing stage is reported | `stages.rs` | Adopt | none | No | Approve: adopt |
| 41 | MPR-ERR-002 | Size before encoding | `stages.rs::size_is_checked_before_encoding` | Adopt | none | No | Approve: adopt |
| 42 | MPR-RPT-002 | `results` in contract order | probe; `challenges.rs` indexes results | Adopt | none | No | Approve: adopt |
| 43 | Section 13, `contract` member | `contract` member only when the contract was accepted | `stages.rs::the_report_names_the_contract_only_once_it_was_accepted` | Adopt | none | No | Approve: adopt |
| 44 | Former text "reserved rules do not read the documents" | Reserved rules never read the documents | probe | Detail | none | No | Approve: implementation detail only |
| 45 | Order of checks inside a rule | Internal order of checks inside one rule | gap register G-04 probes | Detail | none | No | Approve: implementation detail only (unspecified) |
| 46 | Rendering of values, `detail` text | Rendering of values and `detail` text | probe (`2500.0 g`) | Detail | none | No | Approve: implementation detail only |
| 47 | Noncharacters accepted | Unicode noncharacters accepted in strings | probe (U+FFFE) | Change | Inputs with noncharacters become `INVALID_JSON` if rejected | Yes, small (string visitor), after D-15 | Change if D-15b is approved |
| 48 | Error among several parse defects | Which code is reported when one input has several parse-level defects | `stages.rs` accepts either of two codes | Detail | none | No | Approve: implementation detail only (unspecified) |

Counts: 33 adopt, 5 detail, 6 change (5 already approved and implemented, 1 pending D-15), 4 unresolved. "Already approved" rows need no further action.

**Founder approval table (concise).**

| You approve | Rows |
|---|---|
| Adopt as normative | 1, 3, 4, 6, 7, 8, 9, 10, 11, 14, 15, 17, 19, 21, 22, 24, 25, 26, 29, 31, 33, 34, 35, 36, 37, 38, 39, 40, 41, 42, 43 (plus 13 and 28, already approved) |
| Implementation detail only | 5, 44, 45, 46, 48 |
| Change (pending) | 47 (noncharacters, with D-15b) |
| Leave unresolved | 12 (integer range), 18 and 20 (id content), 32 (the name, D-18) |
| Already approved and implemented | 2, 16, 23, 27, 30 (and 13 and 28) |

## 4. D-15: the JSON input profile

**Three kinds of validity, kept separate.**

| Layer | Question | Examples of failure | Code today |
|---|---|---|---|
| 1. JSON syntax validity | Is this text a JSON text under RFC 8259? | truncated text, trailing comma, comments, `NaN` | `INVALID_JSON` |
| 2. MeaningProof input-profile validity | Is it inside the profile that MeaningProof accepts for any input (contract, source, target)? | not UTF-8, too large, duplicate names, depth 128, a number with a fraction or a huge integer, a lone surrogate escape, a byte order mark | `INVALID_ENCODING`, `INPUT_TOO_LARGE`, `DUPLICATE_KEY`, `NESTING_TOO_DEEP`, `UNSUPPORTED_NUMBER`, and `INVALID_JSON` for a byte order mark and for a lone surrogate |
| 3. Semantic contract validity | Is it a valid contract for a supported version? | wrong format, unknown member, empty rules, unsupported version | `INVALID_CONTRACT`, `UNSUPPORTED_CONTRACT_VERSION` |

An observation to decide on: two layer-2 violations (a byte order mark and a lone surrogate) are reported with the layer-1 code `INVALID_JSON`. That is stable today and documented; changing it would be a code change that no one asked for, so it is left as is.

**The options.** (A) is a strict I-JSON profile with integers up to 2^53 - 1. (B) is the RFC 8259-based MeaningProof profile as the reference behaves today. (C) is B plus the I-JSON MUST rules the reference lacks (noncharacters) plus an explicit requirement that numbers are judged from the token text. The raw-token requirement is needed by every option, because rejecting `1.0`, `1e2` and `-0` needs the token.

| Topic | A: strict I-JSON based | B: RFC 8259 based, as today | C (recommended) |
|---|---|---|---|
| UTF-8 | required | required | required |
| Byte order mark | rejected | rejected | rejected |
| Duplicate property names | rejected | rejected | rejected |
| Lone surrogate escapes | rejected | rejected | rejected |
| Unicode noncharacters | rejected | **accepted** | rejected (the one code change) |
| Integer boundaries | 2^53 - 1 | -2^63 to 2^64 - 1 | -2^63 to 2^64 - 1, unresolved (D-15c) |
| Binary64 precision loss | avoided by the range | possible in a binary64-only implementation | avoided by the raw-token rule |
| Exact decimals | strings | strings (integers also accepted) | strings (integers also accepted) |
| Large unsigned integers | rejected above 2^53 - 1 | accepted to 2^64 - 1 | accepted to 2^64 - 1 |
| Raw number-token parsing | required | implied | required, written down |
| JavaScript | works with `JSON.parse` only for safe integers; still needs a custom tokenizer for duplicates and `1.0` | needs a custom tokenizer | needs a custom tokenizer |
| Rust | trivial (custom visitor, as the reference) | the reference | the reference plus one string check |
| Python | hooks (`object_pairs_hook`, `parse_float`, `parse_int`, `parse_constant`) plus strict UTF-8 decoding, a surrogate scan | the same | the same plus a noncharacter scan |
| Go | `UseNumber` and a custom duplicate check | the same | the same |

Verified here (Python 3.12.8, run 2026-12-03): `json.loads` keeps the last duplicate silently, returns a lone surrogate string, strips a byte order mark from bytes, accepts `NaN` and `Infinity`, and parses big integers exactly. **Not verified** (the tools are not installed): JavaScript and Go behavior; those cells follow the RFC text and general knowledge.

I-JSON is not claimed: Option C differs in the integer range (a SHOULD NOT in RFC 7493), accepts any top-level type, rejects fractions entirely (stricter), and keeps contracts strict where RFC 7493 recommends must-ignore. The full list is in [ADR-0007](../architecture/decisions/ADR-0007-json-input-profile.md). RFC 8785 is not used and no compliance is claimed.

**Recommendation.** Adopt Option C. D-15a: the profile. D-15b: reject noncharacters (the reference accepts them today; no example, fixture or test contains one; code change after approval, a small check in the string visitor). D-15c: leave the integer range unresolved until evidence shows whether unsigned 64-bit identifiers are used; signed 64-bit is the likely simplification. **No parser behavior is changed until you approve.**

## 5. D-16: location of the specification

Current structure: `docs/specification/` (specification draft, gap register, observed-behavior classification, strictness review, traceability matrix), `docs/standards/` (standards register), `docs/rfcs/` (RFC 0001 and RFC 0002), `docs/architecture/decisions/` (ADR-0001 to ADR-0007), `docs/governance/` (settings checklist, licensing and review proposal, this packet). All relative links were checked on 2026-12-03 and resolve. **Recommendation: keep it.** The only alternative worth stating is merging `docs/standards/` into `docs/specification/` (one file would move); it saves a directory and loses the standing the project rules give to a standards register. The cost of keeping the structure is zero. Moving later is cheap while the specification is a draft and expensive after links are published.

## 6. D-18: the name `half_up`

**Current behavior.** `half_up` with scale S rounds a value to S places; when the discarded part is exactly one half it picks the neighbor with the larger absolute value, that is, **away from zero**. The target is never rounded.

**Definition.** For a value x and scale S, let r be the value of x rounded to S places. Non-ties: the nearer neighbor. Ties: the neighbor y with |y| the larger.

| x | scale | `half_even` | `half_up` (today) | toward positive infinity ("round half up" in the arithmetic-textbook sense) |
|---|---|---|---|---|
| 2.5 | 0 | 2 | 3 | 3 |
| -2.5 | 0 | -2 | **-3** | **-2** |
| 3.5 | 0 | 4 | 4 | 4 |
| -3.5 | 0 | -4 | -4 | -3 |
| 0.5 | 0 | 0 | 1 | 1 |
| -0.5 | 0 | 0 | **-1** | **0** |
| 0.25 | 1 | 0.2 | 0.3 | 0.3 |
| -0.25 | 1 | -0.2 | **-0.3** | **-0.2** |
| 1.005 | 2 | 1.00 | 1.01 | 1.01 |
| -1.005 | 2 | -1.00 | **-1.01** | **-1.00** |

The first two columns were computed with Python's `decimal` module (`ROUND_HALF_EVEN`, and `ROUND_HALF_UP`, which is ties away from zero) and the engine matches them in `tests/rounding_and_exponent.rs`; the last column is the arithmetic of "ties toward positive infinity", for comparison only.

**Does the name describe the behavior?** For positive values yes. For negative values the word "up" suggests toward +infinity, which gives different results (the bold cells). Some libraries use `half_up` for ties away from zero (Python `decimal`, as verified; Java's `BigDecimal.HALF_UP`, from general knowledge), others use "round half up" for ties toward +infinity (not verified here). So the name is ambiguous between ecosystems.

**Alternatives.** `half_away_from_zero` (accurate; matches the name of the IEEE 754 mode "roundTiesToAway" in idea); `half_up_magnitude`; keep `half_up` and define it.

**Compatibility.** The value `half_up` appears in `examples/challenges/c001-rounding-policy/contract-half-up.json` and in tests. A rename is a breaking change of a contract identifier; under the 0.x policy it is allowed with a changelog entry and no migration is needed for outside users (none are known). A softer path: accept both names in a later version and deprecate the old one.

**Recommendation.** Do not rename now. Keep `half_up`, define it exactly in the specification (done: MPR-DEC-005), and decide the rename before the first release. **No protocol value is renamed without your approval.**

## 7. D-19: licensing

**The license is not selected by this document, and none is published.** The current facts: source code under Apache-2.0 (`LICENSE`, `NOTICE`); documentation: "treat as Apache-2.0 until decided"; contributions under the Developer Certificate of Origin and Apache-2.0 per `CONTRIBUTING.md`; contributors keep their copyright; no contributor license agreement. Summaries of licenses below are from general knowledge and were not re-verified against the license texts.

| Artifact | Options | Draft position |
|---|---|---|
| Reference implementation (Rust code) | Keep Apache-2.0 (already in place; patent grant from contributors) | Keep. No change proposed |
| Normative specification text | Apache-2.0; CC BY 4.0 (attribution, no patent grant); a standards-body policy (needs a body) | Apache-2.0 as a draft position, pending legal review |
| Conformance vectors (data) | Apache-2.0; CC0 (no conditions, no attribution trail, no patent grant); CC BY 4.0 | Apache-2.0 as a draft position; revisit CC0 if copying into other repositories without notices is a goal |
| Documentation and examples | Apache-2.0 (current statement); CC BY 4.0 for prose | Keep the current statement until decided |

Software and documentation licensing are separated in the table; the draft position is the same license for all four to avoid a mixed-license repository, which is a simplicity argument and not a legal conclusion. **Legal-review considerations** (the full checklist is in the [licensing and review proposal](SPECIFICATION_LICENSING_AND_REVIEW.md)): suitability of a software license for specification text; reach of the DCO and `CONTRIBUTING.md` over specification and vector contributions; patent position and the need for a patent policy statement; attribution when vectors are copied; the name and any conformance-statement policy; relicensing when contributors keep their copyright; quoting IETF text; the terms for reviewers' submissions; jurisdiction and employer claims. **Decide before** any outside contribution to the specification is accepted, because relicensing later needs each contributor's consent.

## 8. D-20: independent review

**Mechanism (blind, asynchronous, no meetings, no individual outreach).**

1. A review pack contains the requirement text and the three inputs of each case, and nothing else.
2. The reviewer derives the expected outcome and codes alone and writes the reasoning down **before** seeing the author's expected result, any implementation output or the reference's behavior.
3. The reviewer submits through an issue form or a pull request. A submission is data.
4. Only afterwards is it compared with the author's result. Each difference is documented, adjudicated in the open with a reason, and fixed through a pull request; an expected result is never edited to match an implementation.
5. The review record (reviewer handle, date, independence declaration, whether the reference was run, reasoning, differences, adjudication, level reached) is kept and never rewritten.

**Four things that must never be confused.**

| Term | Meaning | May be called |
|---|---|---|
| Internal review | By the maintainer, a tool or the author's own cross-check | "internal review"; never external validation; never raises a vector above O1 |
| Independent external review | A reviewer independent of the author and of any implementation re-derived the result blind | "independently reviewed" for that vector, at level O2, with the declaration unverifiable by the project |
| Independent implementation | A second verifier written from the specification without reading the Rust code | "second implementation"; evidence about the specification's clarity |
| Interoperability evidence | Two or more independent implementations agree on the same vectors | "interoperable with the stated scope" only at level O3, with suite and protocol versions |

None of these exists today except internal review. The suite stays a draft until a reviewer exists. **Recommendation:** approve the mechanism; publish the tracking issue with the first review pack, not before; no payment, titles or personal outreach.

## 9. D-10, D-11, D-12 and the original wording of D-16 and D-18

### Decision definitions as written (D-10, D-11, D-12, D-16, D-18)

The following reproduces the definitions of these decisions as they were first written, without additions. Where wording changed between drafts, both wordings are shown. Missing detail is marked and not invented.

**D-10, a `cli` profile.** Context (section 9): profiles are `core`, `disclosure` and `cli`; `cli` is "the reference CLI's exit codes and flags; optional, not part of the protocol"; "an optional capability is never a dependency of `core`". Question as first written: "Whether a `cli` profile exists". Options as first written: "Yes, optional; no, protocol only". Recommendation as first written: "Yes, optional, so the reference CLI is testable without making it normative". In the second draft: question "A `cli` profile", options "Yes, optional; no", recommendation "Yes, optional". Effect of each option, from the same sections: with the profile, the CLI's exit codes (0 PASS, 1 FAIL, 2 INDETERMINATE, 3 ERROR, 64 usage error, 66 unreadable input) and flags can be tested without becoming part of the protocol; without it, they are untested by the suite. Not defined: the exact vectors of the profile.

**D-11, wording of conformance statements.** Context (section 9): four statuses (fully conformant, partially conformant, non-conformant, not evaluated) with their definitions, a table of allowed and disallowed wording, and the rule that a statement without implementation, protocol version, suite version and profile is invalid. Question: "Wording of conformance statements". Options: "As defined above; stricter; looser" (in the first draft "above" meant the section 9 text; it still does). Recommendation: "As defined above, with "draft" until a reviewer exists". Not defined: what "stricter" or "looser" would be.

**D-12, reviewer search.** First draft: "Reviewer search"; options "Ask for independent reviewers publicly through an approved post; ask no one"; recommendation "Deferred to the founder; it needs outreach. The project does not depend on it for Stages 0 to 3". Second draft: "Searching for reviewers by outreach"; options "Approve an approved post only; approach groups; nothing"; recommendation "Passive channels only for now (see the review proposal)". Context: the licensing and review proposal lists passive channels (a tracking issue, the README line, the RFC comment period, Discussions if enabled, a note in approved announcement posts) and states that the project does not message individuals. The two wordings differ in the second option ("approach groups"); the founder's instruction of 2026-12-03 excludes individual outreach and founder-led meetings, so the status is Deferred. Not defined: which groups, and who would approach them.

**D-16, location and structure of the specification and the standards register.** First written in the second draft: "Location and structure of the specification and the standards register"; options "`docs/specification/`, `docs/standards/` as proposed; elsewhere"; recommendation "As proposed". The proposal is in section 3: the specification and its companion documents in `docs/specification/`, the register in `docs/standards/`, ADRs in `docs/architecture/decisions/`, RFCs in `docs/rfcs/`, licensing in `docs/governance/`, vectors and the runner in `conformance/` (decided under D-7). Not defined: the "elsewhere" option.

**D-18, rename `half_up`.** First written in the gap register (G-13) and the second draft: "Rename `half_up` before a first release"; options "Keep and define; rename to `half_away_from_zero`"; recommendation "Keep and define unless a rename is wanted before the first release". Context: the name suggests rounding toward positive infinity; the behavior (and the challenge C-001 explanation) is rounding ties away from zero, so -2.5 becomes -3. A rename is a breaking change of an identifier in the contract format. Not defined: a migration for existing contracts (none is known to exist outside the examples and tests).



## 10. Other registered decisions

D-1, D-2, D-3, D-4, D-5, D-14, D-17, D-21, D-22: approved (section 1). D-6: the principle is approved (independent review is required before a vector is mandatory); the levels (O2 for mandatory, O3 before an interoperability claim) are the recommendation and remain open. D-7: the location `conformance/` is approved for when the first approved vector exists; whether `examples/` is generated from vectors or stays beside them is open, recommended to decide when the first vector exists. D-8: merged into D-19. D-9: the standards register is required; the entries are drafts (open questions: noncharacter policy, integer range, canonicalization before any fingerprint, unread RFC sections, unverified JavaScript and Go behavior).

The register as it stands, verbatim:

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



## 11. Items that need your approval and have no decision identifier

1. **The commit grouping and the signed commits.** Nothing is committed. The plan is in [Phase 5 commit readiness](../design/PHASE_5_COMMIT_READINESS.md). Without commits, the CI evidence (cargo-deny, cargo-audit, macOS, and the CI repeat of MSRV 1.88, which already passed locally) cannot be obtained.
2. **The proptest regression file** `crates/meaningproof-core/tests/decimal_boundaries.proptest-regressions`. It holds one seed, written when the property test failed against the previous implementation. Recommendation: **track it**. It is small, deterministic and replayed on every run; the failing case it encodes is also written out as an explicit test (`the_case_found_by_the_property_test_against_the_previous_implementation`), so the regression is preserved even if the file is later removed. Removing it needs no proof of obsolescence now because the case is preserved elsewhere, but proptest's own guidance is to keep such files.
3. **Findings of the security review that need approval to act on** (section F of the [security review](../security/PHASE_5_SECURITY_REVIEW.md)): the memory amplification of about 18 times the input size and the CPU time on adversarial 8 MiB inputs, and whether to lower the default `--max-input-bytes` or document the cost. Not urgent for a local tool; a decision before any embedding in a service.
4. **The untracked internal draft** `docs/releases/DRAFT-public-alpha.md`: keep it untracked (it was excluded on purpose earlier).
