# ADR-0004: Reports redact input-derived values by default

Status: Adopted (2026-12-02)

## Context

Verification reports contain rule outcomes and reason codes. They may also contain the actual source value, the expected target value and the actual target value for each rule. These can be business-sensitive (prices, dimensions, identifiers, quantities).

The verifier is designed to run in supply-chain and financial contexts where reports may be shared beyond the data owner's organization. Sharing a full-disclosure report unintentionally leaks source or target data.

## Decision

The default disclosure mode is `Disclosure::Redacted`. In this mode:
- `source_value`, `expected_target_value`, `target_value` are omitted from rule results.
- `detail` fields (which may contain input-derived text such as a duplicate key name or a unit label mismatch) are omitted.
- `message` is a fixed string that contains no input-derived text.
- Rule ids, rule kinds, outcomes, reason codes, summary counts, and the contract id and version are always present.

Full disclosure (`--include-values` on the CLI, or `Disclosure::Full` in the library) includes all fields.

## Options considered

| Option | Rejected reason |
|---|---|
| Full disclosure default | Leaks business data in automated pipelines where reports are forwarded to third parties |
| No disclosure toggle | Prevents legitimate debugging; practitioners need to see values to diagnose failures |
| Redacted default (chosen) | Safe default; opt-in for debugging; consistent with privacy-by-default principles |

## Consequences

- Library users calling `verify()` with the default `Options` get redacted reports. This is the safe path; they must opt into full disclosure.
- The CLI requires an explicit flag for full disclosure, which is visible in shell history and scripts.
- Reason codes still disclose which attribute class failed (e.g., `UNIT_MISMATCH` on `net-weight` reveals that the net weight had a unit problem). This is unavoidable for a usable report and is documented as a limitation.
- Redaction does not make reports anonymous and is not a claim of compliance with any privacy regulation.
- Error messages are fixed text per cause. Anything quoted from an input (an unknown contract member, a rule id, a pointer, a version, a duplicate key, a size) goes into `detail`, which only full disclosure shows. Before 2026-12-03 contract errors put serde's text into `message` and leaked contract text in the default report; the change is covered by `crates/meaningproof-core/tests/error_disclosure.rs`. The contract's own `id` and `version` and the rule ids are still shown in evaluated reports, because contract content is treated as non-sensitive.

## Security implications

Redaction by default reduces the risk of data leakage through reports in automated pipelines, CI outputs, log aggregators or ticketing systems. It does not prevent the caller from logging the input documents themselves.

## Tests

`crates/meaningproof-core/tests/redaction.rs` checks that default reports contain no input values for any supply-chain fixture, that full disclosure includes them, that unit labels and duplicate keys are redacted, and that both modes are deterministic. Run: `cargo test -p meaningproof-core --test redaction --locked`.

## Revisit conditions

If a future proof layer requires values in the report to be signed, the signing must be performed before redaction, with the redacted report carrying a commitment to the signed full report.
