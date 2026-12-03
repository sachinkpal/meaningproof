# ADR-0002: Exact decimal arithmetic; no floating-point protocol values

Status: Adopted (2026-12-02). Updated 2026-12-03: the digit limit in items 2 and 3 and the text on exact multiplication are superseded by [ADR-0006](ADR-0006-decimal-semantics.md); see the note at the end.

## Context

Supply-chain and financial data frequently involves unit conversion (kg to g: factor 1000, mm to cm: factor 0.1) and minor-unit conversion (cents to dollars: divide by 100). Floating-point arithmetic introduces rounding errors that are invisible in many use cases but constitute the exact class of defect MeaningProof is designed to detect.

For example: `2.5 * 1000 = 2500.0` in f64 is correct, but `0.1 * 3` is not `0.3` in IEEE 754 double precision. A tool that reports PASS on a value that is `0.30000000000000004` instead of `0.30` would be counterproductive.

## Decision

1. All quantities, monetary amounts and conversion factors in the protocol wire format are JSON strings matching the pattern `-?(0|[1-9][0-9]*)(\.[0-9]+)?`. JSON integers within the 64-bit range are also accepted for convenience. JSON fractions, exponents, and out-of-range integers are rejected at the parsing boundary (`json.rs`).
2. Internally, all arithmetic uses `rust_decimal::Decimal`, a 96-bit fixed-point type with at most 28 significant digits.
3. Values that exceed 28 significant digits are rejected as a malformed value (`MALFORMED_VALUE`, outcome ERROR), never silently rounded. `NUMERIC_OVERFLOW` is a different condition: a conversion whose product overflows the decimal range (quantity rule).
4. Negative zero is defined to equal zero (by the library's implementation).
5. A quantity conversion multiplies exactly or fails. `Decimal`'s own `*` and `checked_mul` round silently when the product needs more than 28 decimal places, so the engine uses `decimal::exact_mul`, which returns no value in that case and the rule reports `NUMERIC_OVERFLOW`. Added 2026-12-03 after a test showed a PASS for a product that differed from the exact result (`crates/meaningproof-core/tests/semantics.rs`).

## Options considered

| Option | Rejected reason |
|---|---|
| `f64` | Cannot represent 0.1, 0.3, etc. exactly; introduces systematic errors in the class of values MeaningProof verifies |
| `bigdecimal` crate | Arbitrary precision; heavier; `rust_decimal` is sufficient and well-established |
| Scaled integers | Requires a known scale at the type level; contract-declared factors have variable scales |
| `rust_decimal` (chosen) | 28-digit fixed-point; good ergonomics; `from_str_exact` preserves trailing zeros; pure Rust |

## Consequences

- Contract authors write quantities as strings (`"2.5"`, `"1000"`, `"0.1"`). This is unusual for JSON but is the only correct representation.
- Tools that serialize quantities as `f64` produce data that the verifier rejects. This is intentional: a float in a source document is evidence of a precision problem, not an edge case to handle silently.
- The 28-digit limit is a fixed constraint of `rust_decimal`. Values outside this range are uncommon in supply-chain and financial data at the attribute level.

## Security implications

Rejecting floats eliminates a category of "just slightly wrong" values that could otherwise pass a less strict comparator. The 28-digit rejection and the checked multiplication in the quantity rule prevent silent overflow or rounding in the decimal arithmetic.

## Interoperability

An independent verifier in another language must implement the same decimal string syntax and the same 28-digit limit to pass shared conformance vectors. The choice of representation must be documented in the protocol specification when it is written.

## Revisit conditions

If a practitioner use case requires values beyond 28 significant digits, evaluate `bigdecimal` and record the trade-off.

## Update, 2026-12-03

The statements "at most 28 significant digits" (items 2 and 3, the consequences and the revisit condition) were an approximation. The limit is a scale of at most 28 and a coefficient of at most 2^96 - 1; a value with 29 digits is accepted when it does not exceed 79228162514264337593543950335. Item 5 is refined: a product is refused only if the exact product is not representable under that limit, and the multiplication is done in 256-bit integer arithmetic so that no intermediate value decides the outcome. Both changes are recorded in ADR-0006; the earlier text is kept as written.
