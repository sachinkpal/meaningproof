# Competitive capability matrix

Date of assessment: 2026-12-02 (first section); supply-chain comparison executed the same day, see the last section. Purpose: find out what existing tools already do before investing further. This is an evidence log, not a market study. It says nothing about demand.

Evidence labels: **RAN** = executed and observed; **DOCS** = read documentation or source, not executed; **NV** = not verified. "No" always means "not found at the stated evidence level", never proof of absence.

Versions or commits consulted: Pint 0.26.2 (RAN); datacontract-cli 1.2.11 with ODCS 3.2.0 (RAN, JSON-schema checks only, SQL backends not installed); Great Expectations 1.25.0 (DOCS); soda-core 4.32.0 / bc3a892 (DOCS); dbt-audit-helper 71817f0 (DOCS) and 0.14.0 (RAN, see the last section); OpenLineage da84ec4 (DOCS); in-toto attestation 50bf017 (DOCS); Deequ d7f7783 (DOCS, skimmed); DataContractGate (`nightmoose/contractgate`) 9ee97d8 (DOCS, partial read). SCITT: RFC 9943 status confirmed on the IETF datatracker; its content was not assessed here.

## Matrix

| Capability | Pint | datacontract-cli / ODCS | Great Expectations | Soda | dbt-audit-helper | Deequ | OpenLineage | in-toto | DataContractGate | MeaningProof MVP 0.1.0 |
|---|---|---|---|---|---|---|---|---|---|---|
| Source-to-target comparison | No (RAN) | No for data; compares contract files (RAN/DOCS) | Column-pair equality exists (DOCS) | Not found (DOCS) | Yes, key-joined query comparison (DOCS) | Yes, DataFrame sync checks (DOCS) | No (DOCS) | No (DOCS) | No; one payload at a time (DOCS) | Yes (RAN, tests) |
| Semantic equivalence across representations | No (RAN) | No (RAN) | Only via user-written expressions (DOCS) | NV | Only via user-written SQL (DOCS) | NV | No (DOCS) | No | No (DOCS) | Declared rule kinds only (RAN, tests) |
| Exact decimal handling | Optional `Decimal` (RAN) | Strings, schema-level (RAN) | NV | NV | Warehouse-dependent (DOCS) | NV | No | n/a | Floats for min/max (DOCS) | Yes, 28-digit limit (RAN, tests) |
| Currency semantics | Not built in; user-defined (RAN) | Enum and required checks only (RAN) | NV | NV | Only if modeled in columns (DOCS) | NV | No | n/a | Not found (DOCS, partial) | Preservation only; no conversion (RAN, tests) |
| Unit conversion | Yes (RAN) | Not found (DOCS) | NV | NV | User SQL | NV | No | n/a | Not found (DOCS, partial) | Contract-declared factor only (RAN, tests) |
| Identity preservation | n/a | Not found | Possible via expectations (DOCS) | NV | Yes, primary-key based (DOCS) | Yes, key columns (DOCS) | No | n/a | No | Yes (RAN, tests) |
| Relationship preservation | n/a | Not found | NV | NV | NV | Referential integrity checks (DOCS) | Lineage only (DOCS) | n/a | Cross-field in one record (DOCS) | Not implemented |
| Transformation declarations | n/a | Descriptive fields, not executed (DOCS) | n/a | n/a | n/a | n/a | Yes, descriptive facets (DOCS) | Custom predicates possible (DOCS) | n/a | Contract only; no transformation record |
| Explainable verification | n/a | Check results (RAN) | Yes (DOCS) | Yes (DOCS) | Row-level diff (DOCS) | Yes (DOCS) | n/a | n/a | Yes (DOCS) | Per-rule reason code and values (RAN, tests) |
| Portable proof | No | No | No | NV | No | No | No | Envelope format exists (DOCS) | No | Not implemented |
| Cryptographic verification | No | Image signing only (DOCS) | Not found | NV | No | No | No | Yes, signed statements (DOCS) | PII hashing only (DOCS) | Not implemented |
| Independent offline verification | n/a | No | No | No | No | No | No | Yes, for signatures (DOCS) | No | Verification is offline; proof not implemented |
| Blockchain anchoring | No | No | No | No | No | No | No | No | No | Not implemented |
| Language interoperability | Python | Python / CLI | Python | Python | SQL | Scala/JVM | Multiple clients | Multiple | Rust service | Rust only |

## Observations (evidence-based)

1. Observed (RAN): datacontract-cli with a schema contract caught a missing and a changed currency, but accepted a 100x scaling error, a sign flip, a one-cent drift and a changed identifier, because each is a well-formed value. It never saw the source record.
2. Observed (DOCS): dbt-audit-helper and Deequ can compare source and target. Cross-representation rules (cents versus decimal) require the user to write them. Whether that is acceptable to practitioners is unknown.
3. Observed (RAN): Pint converts units and supports exact decimals when configured, and has no notion of currency conversion. It is a candidate component for unit conversion, not a competitor.
4. Observed (DOCS): in-toto and SCITT address signed statements and transparency, which overlaps the planned proof layer, not the semantic check.

## What this does not establish

- That any tool lacks the capability: Great Expectations, Soda, Deequ, OpenLineage and DataContractGate were not run, and the ODCS and DataContractGate reviews were partial. ODCS custom properties could carry currency or unit by convention (not checked).
- Whether practitioners already solve this with hand-written SQL or tests and consider it adequate.
- Any claim of uniqueness. The defensible statement is narrower: in the tools reviewed, a declarative, source-versus-target semantic check with per-rule explanations was not found as a built-in feature.
- Demand. No users have been interviewed.

## Genuine gap candidates (hypotheses to test, not conclusions)

1. A declarative source-to-target semantic contract that does not require writing SQL or code.
2. Explainable per-rule results with a defined meaning for INDETERMINATE.
3. A proof that a third party can verify offline (depends on layers not yet built; in-toto or SCITT may already be the right container).

## Supply-chain comparison: hand-written SQL and dbt-audit-helper (executed 2026-12-02)

Question: on the synthetic ERP-to-PIM scenarios in `examples/supply-chain/` (22 cases, see [SUPPLY_CHAIN_USE_CASE.md](SUPPLY_CHAIN_USE_CASE.md)), which defects does each approach detect, and at what authoring effort?

Environment (RAN): macOS x86_64, Python 3.12.8 in a throwaway virtual environment (deleted afterwards), dbt-core 1.10.23, dbt-duckdb 1.11.1, DuckDB 2.0.1, dbt-labs/audit_helper 0.14.0, dbt_utils 1.4.2, MeaningProof engine 0.1.0.

Installation: `pip install "dbt-core<1.11" dbt-duckdb duckdb`, then `dbt deps`. An unpinned `pip install dbt-core dbt-duckdb` failed because a newer dbt-core pulls a package whose build downloads a wheel from github.com and failed certificate verification in this environment; newer dbt-core was not tested.

Artifacts (kept in the repository): [comparison/verify.sql](comparison/verify.sql) with [comparison/run_sql.py](comparison/run_sql.py), and [comparison/dbt_project/](comparison/dbt_project). Commands: `python run_sql.py <path to examples/supply-chain>`; in the dbt project `dbt deps`, `dbt run`, then `dbt run-operation run_audit --args '{mode: <mode>, suffix: ""}'` (modes listed in `macros/run_audit.sql`; suffix `_v2` selects the second model set). MeaningProof: `meaningproof verify --contract contract.json --source source.json --target targets/<case>.json --include-values`. Only the final paths in the artifacts were edited after the run (absolute paths replaced by relative ones); the edited files were not re-executed. Raw command logs from the run were kept outside the repository and are not part of the evidence here.

Inputs: one source record, 22 target files paired by a `case_id` column (the join key is the case, not the SKU, so identity mismatches appear as column differences and not as missing rows). Expected results were written from the contract rules before running any tool.

### Results (RAN)

"Detected" means a difference was reported in the right place. dbt v1 compares naturally typed models; dbt v2 adds shadow columns for JSON type, unit label and well-formedness.

| Scenario | MeaningProof | Hand-written SQL | dbt-audit-helper v1 | dbt-audit-helper v2 |
|---|---|---|---|---|
| pass, pass-equivalent-formatting | PASS | PASS | no difference | no difference |
| SKU changed, SKU case changed | FAIL | FAIL | detected | detected |
| GTIN leading zero lost | FAIL | FAIL (type mismatch) | detected as value difference | detected, type column shows it |
| GTIN transposed | FAIL | FAIL | detected | detected |
| net weight unconverted, drift | FAIL | FAIL | detected | detected |
| net weight unit label wrong | FAIL (UNIT_MISMATCH) | FAIL | **not detected** | detected (needs extra unit column) |
| net weight missing | FAIL (TARGET_VALUE_ABSENT) | FAIL | reported as null in target | reported, missing and null distinguished via extra column |
| gross weight 1000x, width unconverted, category changed, pack size wrong | FAIL | FAIL | detected | detected |
| gross weight null | FAIL (NULL_MISMATCH) | FAIL | reported as null in target | detected |
| pack size as string `"12"` | FAIL | FAIL (type mismatch) | **not detected** | detected (needs extra type column) |
| multiple defects | FAIL (2 rules) | FAIL (2 rules) | both detected | both detected |
| decimal comma `"2,500"` | ERROR (MALFORMED_VALUE) | ERROR | flagged as a null, no reason | flagged; well-formedness column hints why |
| mixed FAIL and malformed value | FAIL, one rule FAIL and one ERROR | same | both flagged, no FAIL/ERROR distinction | same |
| JSON number with fraction | ERROR (UNSUPPORTED_NUMBER) | ERROR | flagged as a value difference | flagged; type column shows DOUBLE |
| duplicate JSON key | ERROR (DUPLICATE_KEY) | ERROR | **not detected** (DuckDB keeps the first key) | **not detected** |
| truncated JSON | ERROR (INVALID_JSON) | ERROR | row shown as missing, no reason | same |
| contract with reserved rule kind | INDETERMINATE | not applicable | not applicable | not applicable |

MeaningProof matched all 22 expected outcomes. The hand-written SQL matched all 22. dbt-audit-helper v1 missed 3 scenarios, v2 missed 1 (duplicate keys, which DuckDB resolves before the macros run); an additional 6-line model, written by the same author and not part of the package, detected all three document-level problems.

### Observations (RAN unless marked)

1. Hand-written SQL can express every rule here. The version in `verify.sql` is 96 lines (76 without comments and blank lines) plus a 10-line Python runner, with the rules held in a 7-row table so one query handles all of them.
2. SQL pitfalls found: a cast to `DECIMAL` silently rounded an over-precise value (`2499.9999999` became `2500.000000`), so a regular-expression guard was added; invalid JSON makes DuckDB raise instead of returning null, so well-formedness must be checked first; duplicate keys needed a separate key-count check, and it is top-level only.
3. dbt-audit-helper compares two relations. It has no notion of a rule, an expected unit, or FAIL versus ERROR; it shows which column differs but not why. The conversions (x1000, x0.1) and the shadow columns were written by the SQL author, not supplied by the package.
4. The package lists Postgres as its supported adapter (DOCS: `SUPPORTED_ADAPTERS`); it was run on DuckDB. Of the macros tried, `compare_all_columns`, `compare_relations`, `compare_row_counts`, `compare_which_relation_columns_differ` and `compare_relation_columns` ran; `compare_and_classify_relation_rows` failed with a DuckDB binder error on `count(distinct a, b)`. That is an adapter limitation and says nothing about detection capability.
5. One `dbt run-operation` exited with code 120 and empty output in a background run; a foreground rerun succeeded.
6. Effort (mechanical line counts): SQL 76 lines in one file; dbt v1 5 models (25 lines), a macro (23) and YAML (25); dbt v2 adds 41 lines and a 6-line document-error model. Authoring effort for a MeaningProof contract was not measured in this comparison (the contract is 7 rules in 26 lines of JSON). Difficulty and maintainability are the observer's impressions, not measurements.

### Fairness assessment

- The conversion logic for SQL and dbt was written by the person running the comparison; MeaningProof reads the factor from its contract. Neither side is a third party's best effort.
- The SQL and dbt author knew the scenarios in advance, and copied MeaningProof's reason-code vocabulary after seeing its output. A blind author might not have written every check. This favours SQL and dbt.
- dbt-audit-helper is designed to compare two versions of a model, not to verify declared rules; using it for rule checking is the supported-workflow reading of the task, not its purpose. This disfavours it.
- The expected outcomes were written from MeaningProof's rules; they are not an oracle independent of it.
- Not tested: nested JSON, exponent or spacing variants of decimals (the SQL treats them as malformed), data volume, performance, adding a second attribute, a different SQL dialect, or a blind author.

### What this does and does not show

- Shows (RAN): for these 22 synthetic cases, hand-written SQL reaches the same per-rule outcomes as MeaningProof; dbt-audit-helper alone does not distinguish unit-label and type defects without extra columns, and none of the SQL or dbt approaches produce a FAIL versus ERROR distinction or per-rule reason codes by default.
- Does not show: that MeaningProof saves effort, that practitioners prefer it, or that it detects anything SQL cannot. The honest reading is that the differentiator, if any, is declarative reuse, explainable per-rule results and ease of authoring for people who do not write SQL, which are hypotheses for the interviews and pilot.
