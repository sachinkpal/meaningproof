# ADR-0006: Decimal semantics of the protocol (G-02, G-03; decisions D-3 and D-22)

Status: **Adopted** (2026-12-03) for decisions D-3 (literals: model M2) and D-22 (products: value-based rule M2a), both approved by the founder on 2026-12-03 after the analysis in this record. Implemented in the working tree (not committed, not released); the implementation and its evidence are in the section "Implementation" at the end. The text below the evidence tables was written as a proposal before the approval and is kept as the record of the analysis; where it says "proposed" or "preferred", read "approved".

## Context

The MVP format document states "at most 28 significant digits. Longer values are rejected, never rounded" and "only the first 28 significant digits are supported (library limit)". [ADR-0002](ADR-0002-exact-decimal-no-float.md) says the engine uses a type "with at most 28 significant digits" and that an independent verifier "must implement the same 28-digit limit". The reference implementation accepts some 29-digit values. An independent implementer who follows the text would reject inputs the reference accepts, and neither would be wrong by its own reading.

## Evidence

Produced on 2026-12-03 with the debug build of `main` at `fe00984`, by a quantity rule with factor `1` and the same value in source and target (probe scripts outside the repository, run once on macOS x86_64). "Accepted" means PASS; "rejected" means ERROR `MALFORMED_VALUE`. C is the coefficient and S the scale as defined below.

| Literal | C | S | Reference | M2 predicts | M1 predicts |
|---|---|---|---|---|---|
| `0` | 0 | 0 | Accepted | Accept | Accept |
| `-0` | 0 | 0 | Accepted | Accept | Accept |
| `0.0` | 0 | 1 | Accepted | Accept | Accept |
| `12.50` | 1250 | 2 | Accepted | Accept | Accept |
| `9999999999999999999999999999` (28 digits) | 10^28 - 1 | 0 | Accepted | Accept | Accept |
| `10000000000000000000000000000` (29 digits) | 10^28 | 0 | **Accepted** | Accept | Reject |
| `79228162514264337593543950335` | 2^96 - 1 | 0 | **Accepted** | Accept | Reject |
| `79228162514264337593543950336` | 2^96 | 0 | Rejected | Reject | Reject |
| `-79228162514264337593543950335` | 2^96 - 1 | 0 | **Accepted** | Accept | Reject |
| `-79228162514264337593543950336` | 2^96 | 0 | Rejected | Reject | Reject |
| `99999999999999999999999999999` | 10^29 - 1 | 0 | Rejected | Reject | Reject |
| `1234567890123456789012345678.9` | 12345678901234567890123456789 | 1 | **Accepted** | Accept | Reject |
| `7.9228162514264337593543950335` | 2^96 - 1 | 28 | **Accepted** | Accept | Reject |
| `7.9228162514264337593543950336` | 2^96 | 28 | Rejected | Reject | Reject |
| `1.0000000000000000000000000000` | 10^28 | 28 | **Accepted** | Accept | Reject |
| `1.00000000000000000000000000000` | 10^29 | 29 | Rejected | Reject | Reject |
| `0.0000000000000000000000000001` | 1 | 28 | Accepted | Accept | Accept |
| `0.00000000000000000000000000001` | 1 | 29 | Rejected | Reject | Reject |
| `0.0000000000000000000000000000` | 0 | 28 | Accepted | Accept | Accept |
| `0.00000000000000000000000000000` | 0 | 29 | Rejected | Reject | Reject |
| `1e3`, `1E3`, `+1`, `01`, `.5`, `5.`, `1,5` | | | Rejected (outside the grammar) | Reject | Reject |

The library documentation (rust_decimal 1.43.0, README, read on the same date) states: "the maximum number of significant digits that can be represented is roughly 28 base-10 digits (29 in some cases)" and describes a 96-bit mantissa with a scale. The existing test `semantics.rs::more_than_28_digits_is_an_error_not_a_rounded_pass` uses a 33-digit value, so no test pins the boundary.

## Cause

| Hypothesis | Assessment |
|---|---|
| The documentation is incorrect | In part. "28 significant digits" is a simplification of the library's capacity; the documents repeat it and add "(library limit)" |
| The implementation is defective | No. It never accepts a value it cannot hold exactly, never rounds, and rejects the rest. It differs from the text only in accepting a range the text does not mention. A false PASS cannot result |
| The decimal model is incomplete | **Yes, the main cause.** The documents define the limit by a digit count, but acceptance depends on a coefficient bound and a scale bound. A digit count does not determine acceptance (`10000000000000000000000000000` and `99999999999999999999999999999` have the same number of digits and different results) |
| "Significant digits" is ambiguous | Yes, secondarily. The text does not say whether leading zeros, trailing zeros or the scale count. Trailing zeros of a fraction do count: `1.0000000000000000000000000000` is accepted and `1.00000000000000000000000000000` is rejected although both equal 1 |

## Intended semantics: model M2, defined precisely

**Literal.** A decimal literal is a JSON string matching `-?(0|[1-9][0-9]*)(\.[0-9]+)?` entirely, or a JSON integer accepted by the JSON profile. Nothing else is a decimal. In particular there is no exponent notation (`1e3`), no plus sign, no leading zeros, no `.5` or `5.`, no whitespace.

**Digit string, coefficient, scale.** The *digit string* is the integer digits followed by the fraction digits, without the point. The *coefficient* C is the non-negative integer that the digit string denotes; leading zeros contribute nothing. The *scale* S is the number of digits written after the point (0 if none). The *value* is the sign times C times 10^(-S).

**Acceptance (M2).** A literal is accepted if and only if

- S is at most 28, and
- C is at most 2^96 - 1 = 79 228 162 514 264 337 593 543 950 335 (a 29-digit number).

Otherwise it is malformed (`MALFORMED_VALUE`). Never rounded or truncated.

**Consequences, all following from the two bounds.**

- *Range.* The accepted values are the multiples of 10^-28 whose absolute value is at most 2^96 - 1 divided by 10^S for their own scale S. Every integer up to 79 228 162 514 264 337 593 543 950 335 in absolute value is accepted at S = 0. The largest accepted value with S = 28 is 7.9228162514264337593543950335.
- *Significant digits versus coefficient length.* Because 10^28 - 1 is below 2^96 - 1 and 10^29 is above it: a literal whose coefficient has at most 28 digits (leading zeros removed) and whose S is at most 28 is always accepted; a coefficient of 29 digits is accepted if and only if it is at most 79228162514264337593543950335; a coefficient of 30 or more digits is never accepted. "Significant digits" is therefore not a criterion; C is.
- *Trailing zeros.* They are digits of the literal: they enlarge C and S and count against both bounds; they do not change the value or equality (`12.5` equals `12.50`). A literal is not normalized before the bounds are tested.
- *Zero.* Any literal whose digits are all zero has C = 0, and is accepted when S is at most 28. `-0` equals `0`.
- *Sign.* Symmetric: the bound is on the absolute value.
- *JSON integers.* A JSON integer has S = 0 and at most 20 digits (-2^63 to 2^64 - 1), so it is always accepted when the JSON profile accepts it.
- *Minor units.* The integer count (a decimal whose value is an integer, so `1250` and `1250.0` qualify) is divided by 10^N exactly, N at most 18. The result has coefficient equal to the integer and scale N, and fits whenever the integer literal did.
- *Exponent notation.* Never a decimal. A JSON number token with an exponent is rejected earlier with `UNSUPPORTED_NUMBER`; a string with an exponent is `MALFORMED_VALUE`.
- *Arithmetic is exact.* A verifier that cannot hold a value exactly MUST reject it, not round it.

## Does M2 faithfully represent all observed behavior?

**Literals and integers: yes, as far as tested.** A Python model of the M2 predicate (grammar, S at most 28, C at most 2^96 - 1) was compared with the reference on 3391 distinct literals, from 6000 randomly generated ones (coefficients near 2^96 and near 10^28 and 10^29, scales 0 to 31, 15 percent negative, lengths up to 33 digits) and 31 hand-picked boundary and grammar cases, after removing duplicates; 2306 were accepted by the reference. **0 disagreements.** Six JSON integers at the edges of the integer range were accepted. The model also explains the earlier probes. It is not a proof: the reference was tested, not derived from its source for every input, and the random generator used a fixed seed (20261203) that was not kept in the repository.

**Minor-unit conversion: yes, by derivation and probe.** Exponents 0 and 18 and the string `1250.0` were probed. The reference divides the integer by 10^N by setting the scale; this cannot fail when the integer fits, so no extra limit arises.

**Rounding and comparison: no decimal limit involved.** Rounding is applied to values that already fit and does not enlarge the representation beyond scale 28.

**Products: no.** M2 as a rule about literals does not describe what the reference does for products. The reference's multiplication (`exact_mul`) behaves as follows, derived from the code and confirmed by experiment:

1. Remove the trailing zeros of the fraction from each operand (not from integers).
2. Multiply the two coefficients as 128-bit signed integers. If the product does not fit in 127 bits, report overflow.
3. Add the scales. While the scale exceeds 28, the product must be divisible by 10: drop one zero and reduce the scale; if it is not divisible, report overflow.
4. If the remaining coefficient exceeds 2^96 - 1, report overflow.

A model of exactly these steps agreed with the reference on all 4058 operand pairs tested (the pairs were generated to hit the boundary classes: powers of 2 and 5 whose product has many trailing zeros, operands with a trailing zero after the operation, and random large operands; 0 disagreements). That model differs from a **value-based** rule (accept if and only if the exact product, with all trailing fraction zeros removed, has scale at most 28 and coefficient at most 2^96 - 1) on 454 of the 4058 pairs, in two classes. In every one the reference refuses (`NUMERIC_OVERFLOW`) a product that is exactly representable; it never accepts an unrepresentable one:

| Class | Why the reference refuses | Count | Example, with the exact product computed by an independent method |
|---|---|---|---|
| Intermediate overflow | The multiplication of the coefficients exceeds 127 bits although dropping trailing zeros afterwards would bring it into range | 387 | `0.0001208925819614629174706176 x 0.0002910383045673370361328125 = 0.000000035184372088832` |
| Coefficient checked before trailing zeros are removed | The scale is already at most 28, so no zeros are dropped, and the unreduced coefficient exceeds 2^96 - 1 | 67 | `7922816251426433759354395033.5 x 10 = 79228162514264337593543950335` (exactly 2^96 - 1); also `2 x 7.9228162514264337593543950335 = 15.845632502852867518708790067` |

Exact products were computed with Python's `decimal` module with the `Inexact` and `Rounded` traps enabled and 200 digits of precision, so that no step rounds. In 1899 of the 4058 pairs the two rules agree by construction (the *agreement region* below); there are no disagreements in that region.

Both classes need operands of about 20 or more significant digits, and in the second class one operand with 29. Neither is likely in product data. They matter because they are not documented and because an independent implementation using arbitrary-precision integers would compute the value-based rule and disagree with the reference.

**Agreement region (usable for vectors).** Let P be the product of the two operand coefficients after removing the trailing zeros of each operand's fraction, and S the sum of their scales. Reference and value-based rule agree whenever P is at most 2^96 - 1, or P is below 2^127 and (S is 0 or P is not divisible by 10). Verified on the 1899 pairs that fall in this region: 0 disagreements. Vectors on products should stay in this region until D-22 is decided.

## Options for products (D-22)

| Option | Rule | Code change | Notes |
|---|---|---|---|
| **M2a. Value-based** (recommended) | Representable if and only if the exact product, with all trailing fraction zeros removed, has scale at most 28 and coefficient at most 2^96 - 1 | Yes: a wider multiplication (the product of two 96-bit coefficients needs up to 192 bits) and a final zero-stripping step in `exact_mul` | Simple to state, independent of operation order, same in any language with big integers. Accepts a few more products than today (those the reference refuses); never accepts an unrepresentable one |
| M2b. Reference algorithm | State the four steps above in the specification | None | Includes an arbitrary 127-bit intermediate limit and the rule that zeros are stripped only while the scale exceeds 28. Faithful to the code, hard to justify, and leaks an implementation detail into the protocol |
| M2c. Narrow by definition | Declare products outside the agreement region unspecified (an implementation MAY report `NUMERIC_OVERFLOW`) | None | Two conformant implementations may then disagree on such inputs; weakens the "same input, same outcome" promise. Not recommended |

## Options for the literal rule (D-3)

| Option | Rule | Matches the documents | Matches the reference | Code change |
|---|---|---|---|---|
| **M2 (preferred direction)** | S at most 28 and C at most 2^96 - 1 | No (documents are corrected) | Yes (0 disagreements in 3391 literals) | None |
| M1 | At most 28 significant digits and S at most 28 | Yes | No (rejects some literals the reference accepts: 422 of the 3391 tested differ) | Yes |
| M3 | A declared capability, at least 28 digits | Partly | No | Yes, plus a declaration |

M2 is the preferred direction. Its weakness is that the bound 2^96 - 1 comes from the storage format of one library and has no meaning for a user. Its strengths are that it matches the reference without a code change, that an implementer with arbitrary-precision integers can reproduce it exactly with two comparisons, and that it is testable at exact boundaries (the table above). M1 would give a simpler user-facing sentence at the cost of a behavior change that no use case demands. A user-facing statement for M2 is: "up to 28 digits are always accepted; with 29 digits the value must not exceed 79 228 162 514 264 337 593 543 950 335; at most 28 digits after the point."

## Ambiguities found and how they are recorded

1. Significant digits versus coefficient: resolved by defining the rule on C and S (above).
2. Trailing zeros count toward S and C even though they do not change the value: stated; an alternative that normalizes before the test would accept `1.00000000000000000000000000000` and is not proposed.
3. The reference's product behavior differs from a value-based rule (two classes): D-22.
4. The limits come from a library's storage format: a revisit condition, not a defect.
5. The bound applies to the written literal; a value produced by arithmetic (a product, a rounded result) is judged by the product rule or exempt (rounded results are exact and unlimited).
6. The tests are probes made once on one machine; no independent reviewer has repeated them.

## Compatibility with documents

Under M2 the following statements are to be corrected, **after** D-3 and not before (this record does not edit them): in the MVP format document, the input-handling bullet "at most 28 significant digits", the `MALFORMED_VALUE` and `NUMERIC_OVERFLOW` rows, and the known limitation "only the first 28 significant digits are supported (library limit)"; in ADR-0002, decision items 2 and 3 and the interoperability paragraph. The correct statement is the user-facing sentence above. This ADR does not supersede ADR-0002 until it is accepted.

## Consequences

If M2 is adopted with M2a for products: documentation corrections as above; a Rust change limited to `exact_mul`, with regression tests whose expectations are computed independently (the products above, with `decimal` traps on); boundary vectors for literals using the table above (the expected result of each row is derived from the definition, not from the engine); a changelog entry. If M2 is adopted with M2b: documentation corrections only.

## Security

No option accepts an unrepresentable value or rounds silently. M2a accepts a few more exactly representable products than today. No new input class is introduced.

## Interoperability

Under M2 an implementation in Python (arbitrary precision; the default context precision is 28 but construction from a string is exact), Java or TypeScript with a decimal library needs: the grammar check, a count of fraction digits, a comparison of the digit string against 79228162514264337593543950335. For products it needs exact multiplication and the rule chosen in D-22. Independent implementations must not use binary floating point.

## Revisit conditions

If a practitioner needs more than 28 fraction digits or a coefficient above 2^96 - 1, define a larger fixed limit as a new protocol version, not as a capability. If a second implementation cannot reproduce the product rule, revisit D-22.

## Implementation (2026-12-03)

**Literals (D-3).** No code change: the reference already implements M2. The documents were corrected (MVP format document, ADR-0002 with an update note, technology stack, README, case catalogue). Boundary tests: `tests/decimal_boundaries.rs::literal_capacity_is_a_coefficient_bound_and_a_scale_bound` (25 literals at and around every boundary, expectations derived from the definition).

**Products (D-22).** Changed `exact_mul` in `crates/meaningproof-core/src/decimal.rs`. No new dependency (`Cargo.lock` is unchanged): the product of two 96-bit coefficients needs up to 192 bits, which `u128` cannot hold, so the function multiplies in 256-bit arithmetic made of four 64-bit limbs (about 40 lines: `wide_mul`, `wide_div10`, `wide_as_coefficient`). A big-integer crate was not needed: only multiplication, division by ten and a comparison with 2^96 - 1 are required, each is a few lines, and each is covered by tests that compare the engine with an independent implementation. Semantics:

1. Operands are normalized as before (trailing zeros of the fraction removed), which keeps the written form of products that already worked unchanged (`2.5 x 1000` is still `2500.0`).
2. The magnitude is the exact 192-bit product of the two coefficients; the scale is the sum of the scales; the sign is the exclusive or of the signs. A zero product is `0`.
3. While the scale exceeds 28 or the coefficient exceeds 2^96 - 1: if the scale is 0 or the magnitude is not divisible by 10, the product is not representable; otherwise divide by 10 and reduce the scale by one.
4. The result is the exact product. It is never rounded.

Because stripping a trailing zero never changes the value, and the fully reduced form is the smallest representation, a representation within the limits exists if and only if this loop ends within them. The decision depends on the value only, not on the size of any intermediate integer.

**Evidence after the change** (probes run on 2026-12-03 against the rebuilt debug binary, scripts outside the repository):

| Check | Before | After |
|---|---|---|
| 4058 operand pairs, engine against the value-based rule | 454 disagreements (all refusals) | **0 disagreements** |
| the same pairs, engine against the old four-step algorithm | 0 | 454 (expected: these are the products now accepted) |
| 3391 distinct literals against the M2 predicate | 0 disagreements | 0 disagreements |
| `7922816251426433759354395033.5 x 10` | `NUMERIC_OVERFLOW` | exact product `79228162514264337593543950335`: PASS against that value |
| `0.0001208925819614629174706176 x 0.0002910383045673370361328125` | `NUMERIC_OVERFLOW` | exact product `0.000000035184372088832`: PASS against that value |
| `2 x 7.9228162514264337593543950335` | `NUMERIC_OVERFLOW` | exact product `15.845632502852867518708790067`: PASS against that value |
| `1e-13 x 1e-16` (1e-29) and `1.5 x 1e-28` | `NUMERIC_OVERFLOW` | `NUMERIC_OVERFLOW`, whatever the target (never rounded) |
| `2^95 x 2` (2^96), `(2^96 - 1) x (2^96 - 1)` | `NUMERIC_OVERFLOW` | `NUMERIC_OVERFLOW` |

Permanent tests, all in `tests/decimal_boundaries.rs`: both counterexamples, a third coefficient-before-stripping case, the coefficient boundary (`3 x 26409387504754779197847983445` = 2^96 - 1 accepted; `2 x 2^95` refused; the two largest operands refused without panic), the scale boundary (1e-28 accepted; 1e-29 refused; 1.5e-28 refused), products that need trailing zeros removed (6e-28), operands with trailing zeros, zero and negative values, products that already worked, and a property test with 400 random cases against an independent digit-string multiplication in the test file. In every accepted case a different value is shown to FAIL (never PASS); in every refused case several different targets give `NUMERIC_OVERFLOW`, so no rounding can turn the comparison into a PASS. The written expectations were computed with Python's `decimal` module (`Inexact` and `Rounded` trapped) and with the test-side digit arithmetic, not with the engine. They are the author's expectations and have had no independent review.

**Limits of the evidence.** The probes ran once, on one machine, with a fixed seed; the property test uses proptest's default seeding for 400 cases per run. The independent oracle was written by the same author as the implementation. No external reviewer has repeated any of it. MSRV 1.88 was not run locally (the toolchain is not installed).
