# Project research

Public repositories where problems close to MeaningProof's scope are discussed, and where an independent engineer might find useful work. Collected on 2026-12-03 from the GitHub REST API (repository metadata, issue search, community profile). Nothing was posted, starred, forked or commented on, and MeaningProof was not mentioned anywhere in the course of this research.

## How to read this

- **Evidence** column: issue URLs returned by the search. Only titles were read; issue bodies were not. A title that describes a concrete defect is recorded as class B (technical discussion). No item here is class A. The class scale is in [Practitioner evidence](PRACTITIONER_EVIDENCE.md).
- **Relevance**: high means the same defect class as MeaningProof (a value changing meaning under mapping or conversion); medium means adjacent; low means generic data handling.
- **Participation** records only whether a contributing guide exists (CP) and whether Discussions are enabled (D), taken from the repository's community profile. The guides were not read. Check each project's own rules before taking part.
- Stars and last-push dates are as of 2026-12-03 and change.
- The "contribution" column lists a useful, non-promotional act, such as adding a reproduction or an independently derived expected value. The purpose is to help that project. These are not outreach for MeaningProof.

## Group 1: evidence found (25 repositories)

| # | Repository | Purpose, language | Evidence (issue numbers in the repository) | Relevance | CP / D | Useful contribution |
|---|---|---|---|---|---|---|
| 1 | https://github.com/paupino/rust-decimal | Decimal type, Rust (a MeaningProof dependency) | #895 formatting truncates instead of rounding; #838 scientific-notation parse rounds the mantissa; #853 Postgres NUMERIC decode double-rounds; #471 precision differs from Python Decimal | High | yes / yes | Add reproductions or independently derived expected values |
| 2 | https://github.com/ericmj/decimal | Decimal, Elixir | #247 `round/3` ignores the rounding mode; #236 division mis-rounds on a guard digit of 5 | Medium | no / no | Cross-check tie cases against an independent oracle |
| 3 | https://github.com/MikeMcl/decimal.js | Decimal, JavaScript | #272, #273 rounding of `exp` and `toFraction` | Medium | no / no | As above |
| 4 | https://github.com/pydantic/pydantic | Validation, Python | #13970 Decimal `multiple_of` wrong beyond 28 digits; #7457 Decimals dumped to JSON as strings | High | yes / yes | Minimal reproductions of boundary behavior |
| 5 | https://github.com/dlt-hub/dlt | ELT, Python | #4304 schema conversion drops precision and scale; #4257 MSSQL MONEY mapped without precision; #3918 unstable precision and scale | High | yes / no | Test cases for precision and scale preservation |
| 6 | https://github.com/datacontract/datacontract-cli | Data contracts CLI | #1145 SQL importer writes invalid YAML for DECIMAL precision and scale; #662, #751 data-type issues | High | no / no | A minimal contract example where on topic |
| 7 | https://github.com/sodadata/soda-core | Data quality checks | #1330 missing BigQuery types in schema check; #1202 test coverage for data types | Medium | yes / no | Test coverage for data types |
| 8 | https://github.com/fivetran/great_expectations | Data validation (repository moved from great-expectations) | #12253 Decimal column statistics fail; #12251 DECIMAL Infinity crashes serialization | Medium | yes / yes | Answer discussion questions on decimal handling |
| 9 | https://github.com/dbt-labs/dbt (dbt-core) | Transformation framework | #17294 TRY_TO_DECIMAL overflow returns a value; #17354 fixed-point division computed as DOUBLE; #9627 precision cannot be unit tested | High | yes / yes | Add reproductions |
| 10 | https://github.com/dbt-labs/dbt-audit-helper | Compare model outputs | #127, #117 comparison macros behave unexpectedly; no precision or unit issue found | Low to medium | no / no | None identified |
| 11 | https://github.com/hgrecco/pint | Units, Python | #2578 `np.add` ignores offset-unit rules; #1350 compound offset units; #2441 `ptp` returns absolute temperature | High | no / yes | Answer unit questions; offset-unit test cases |
| 12 | https://github.com/unitsofmeasurement/indriya | Units (JSR 385), Java | #329 float precision not preserved on conversion; #384 incorrect equality | Medium | no / yes | Independent conversion test values |
| 13 | https://github.com/ucum-org/ucum | UCUM specification | #383 ambiguity in annotation text | Medium | no / no | Careful spec-reading comments only |
| 14 | https://github.com/dinerojs/dinero.js | Money, JavaScript | #477 conversion between currencies with different bases gives the wrong scale; #889 `toDecimal` accepts non-decimal bases | High | yes / yes | Reproductions for scale cases |
| 15 | https://github.com/py-moneyed/py-moneyed | Money, Python (last push 2024-04-23) | #122 default rounding mode; #39 automatic float conversion | Medium | yes / no | Low activity; answer only if active |
| 16 | https://github.com/akeneo/pim-community-dev | Product information management | #9675 exported metric shows 9 millimeter as 90000; #5750 metric symbol not exported; #16179 metric filter bug | High | yes / yes | Check that #9675 reproduces on a current version before commenting (the issue is dated 2019 and open) |
| 17 | https://github.com/frictionlessdata/frictionless-py | Data validation, Python | #1853 JSON geopoints cannot round-trip Decimal; #1838 integer fields crash on large Decimal; #1232 type inference gives wrong extracted values | High | yes / yes | Test cases |
| 18 | https://github.com/unionai-oss/pandera | DataFrame validation, Python | #2669 string column validated against a Decimal schema raises AssertionError; #1675 how to use the Decimal dtype | Medium | yes / yes | Answer the Decimal dtype question |
| 19 | https://github.com/airbytehq/airbyte | ELT | #79687 timestamps lose the 7th decimal digit; #84400 sub-microsecond rounding gap drops rows | Medium | yes / yes | Reproduce and comment on rounding behavior |
| 20 | https://github.com/apache/arrow | Columnar format | #53288 decimal narrowing drops bits before the check; #44061 rescale data-loss message hides values; #43252 multiplying decimals errors | High | yes / yes | Boundary test inputs |
| 21 | https://github.com/pola-rs/polars | DataFrame engine, Rust | #30873 integer Series times Decimal truncates the scalar; #30728 Decimal sum wraps in some paths | High | yes / no | Minimal reproductions (recent issues; not re-run) |
| 22 | https://github.com/trinodb/trino | SQL engine | #15895 decimal "Rounding necessary"; #22960 decimal arrays of unspecified precision | Medium | yes / yes | Reproductions |
| 23 | https://github.com/json-schema-org/JSON-Schema-Test-Suite | Shared JSON Schema test vectors | #536 `multipleOf` bignum tests; #321 `multipleOf` scale; #901 doubtful expected value for 0.0075 as a multiple of 0.0001 | High (a model for shared test vectors; number semantics) | yes / yes | Review of conformance-suite design and numeric tests |
| 24 | https://github.com/ajv-validator/ajv | JSON Schema validator, JavaScript | #2537 `multipleOf` precision loss; #1116 integer type versus bigint; #652 | High (JSON number interoperability) | yes / yes | As above |
| 25 | https://github.com/python-jsonschema/jsonschema | JSON Schema validator, Python | #557 integer type versus numerically integral float; #575 0 equals False | Medium to high | yes / yes | As above |

Where an item's status is "recent, not re-run", the issue was seen in a search result and the reported behavior was not reproduced.

## Group 2: domain-adjacent, no semantic-defect issue found (9 repositories)

These are listed because the domain fits. A search of only one to three keywords returned no relevant issue, so they are not counted as evidence-backed. Absence of a hit is not evidence of absence.

| # | Repository | Facts | Relevance | Note |
|---|---|---|---|---|
| 26 | https://github.com/OpenLineage/OpenLineage | Java; lineage metadata | Low to medium | Search hits were unrelated |
| 27 | https://github.com/OpenRefine/OpenRefine | Java; data cleanup | Medium | A "leading zeros" search returned no issues |
| 28 | https://github.com/meltano/meltano | Python; ELT | Low to medium | One decimal setting issue, unrelated to semantics |
| 29 | https://github.com/duckdb/duckdb | C++; database | Medium | No current evidence found |
| 30 | https://github.com/JavaMoney/jsr354-api | Java money API | Medium | Issues not searched |
| 31 | https://github.com/python-quantities/python-quantities | Python units | Medium | Issues not searched |
| 32 | https://github.com/apache/nifi | Java dataflow | Low | Issues not searched |
| 33 | https://github.com/datahub-project/datahub and https://github.com/open-metadata/OpenMetadata | Metadata catalogs | Low | Issues not searched |
| 34 | https://github.com/awslabs/deequ | Scala data quality | Low to medium | Issues not searched |

Checked and not recommended: dagster, airflow, openapi-generator, cpython, sqlpage (orchestration or general purpose).

## Findings

- 25 repositories have issue-level evidence of the defect classes; 11 are rated high relevance. The strongest overlaps are decimal and rounding libraries, JSON Schema validators and their shared test suite, type-mapping tools (dlt, frictionless, dinero.js) and unit libraries (pint).
- The JSON Schema test suite is the closest existing model for what a shared conformance corpus looks like and for the number-semantics problems [ADR-0007](../architecture/decisions/ADR-0007-json-input-profile.md) describes.
- No GTIN or leading-zero issue turned up in these repositories. That evidence is in [Practitioner evidence](PRACTITIONER_EVIDENCE.md).
- The most useful acts are independent test cases and reproductions in projects that welcome them. Writing about MeaningProof in those projects' trackers is not proposed: it would add no value to their issues and would read as promotion.

## Limits

- Issue bodies were not read. Reproduction status was not checked. Contributing guides were detected, not read.
- Keyword searches were few; the list reflects what the searches returned, not a census.
- Star and activity figures are a snapshot.
