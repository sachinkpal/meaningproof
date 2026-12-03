# ADR-0005: Strict JSON parsing at the trust boundary

Status: Adopted (2026-12-02)

## Context

Standard JSON parsers accept JSON that creates ambiguity or hides defects:
1. **Duplicate object keys**: RFC 8259 says the behavior is undefined. Most parsers silently keep the last (or first) value. A duplicate key in a source or target document could hide a defect or be used to confuse the verifier.
2. **Floating-point numbers**: JSON numbers like `1.5` or `1e3` are parsed as `f64` by most parsers, introducing the precision problems described in ADR-0002.
3. **Oversized or deeply nested inputs**: unbounded inputs can exhaust memory or stack.

## Decision

The `json.rs` module implements a custom `serde` visitor (`StrictVisitor`) that:
1. Rejects duplicate object keys: if a key is already present in the object being built, parsing returns an error with code `DUPLICATE_KEY`.
2. Rejects floating-point numbers: `visit_f64` always returns a custom error with code `UNSUPPORTED_NUMBER`. JSON integers within `i64`/`u64` range are accepted.
3. Enforces a byte-size limit (`max_input_bytes`, default 8 MiB) before parsing.
4. Relies on `serde_json`'s built-in recursion limit for the depth check. The accepted depth is 127: an input of depth 128 or more is rejected (depth is defined in the contract and report format document).

All three inputs (contract, source, target) go through `parse_strict`. Errors produce `ErrorCode` values with stable machine-readable codes.

## Options considered

| Option | Rejected reason |
|---|---|
| Standard `serde_json::from_str` | Accepts floats and silently drops duplicate keys |
| Pre-process with a separate JSON normalizer | Two-pass; complexity; normalization may alter behavior |
| Custom parser from scratch | High cost; `serde_json` is well-audited |
| Custom serde visitor (chosen) | Minimal; composes with `serde_json`'s parser; exact control over what is rejected |

## Consequences

- Source and target documents with floating-point numbers are rejected with ERROR. This is intentional; the error tells the caller to represent the value as a string.
- Documents with duplicate keys are rejected with ERROR. `DuckDB`, which silently keeps the first key, would not detect this; MeaningProof does.
- The contract is also parsed strictly; a contract with a float value or a duplicate key is rejected.
- The maximum accepted depth of 127 follows `serde_json`'s internal recursion limit. It is not configurable in the current version. It is now stated as a protocol limit (specification requirement MPR-JSN-010) and is tested at the boundary (`tests/nesting.rs`).

## Security implications

Duplicate key rejection prevents an attacker from crafting a document with a "shadow" key that overrides a semantic field seen by the verifier but ignored by a downstream system. Float rejection prevents precision exploitation. Size limits prevent memory exhaustion.

## Tests

`crates/meaningproof-core/tests/adversarial.rs` covers all these error conditions. The property tests in `properties.rs` also confirm that malformed input never produces PASS or a panic. Run: `cargo test -p meaningproof-core --test adversarial --test properties --locked`.

## Revisit conditions

If a future version needs to accept numeric formats beyond integers and decimal strings (for example CBOR or binary formats), a new parsing layer is added, not a relaxation of the JSON parser.
