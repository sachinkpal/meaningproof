# Architecture overview

Status: describes the code as it exists (engine 0.1.0). Boundaries marked "future" do not exist.

Related: [diagrams](../architecture/ARCHITECTURE_DIAGRAMS.md), [decision records](../architecture/decisions/), [technology stack](../architecture/TECHNOLOGY_STACK.md), [source-of-truth map](../architecture/SOURCE_OF_TRUTH_MAP.md).

## Workspace

One Cargo workspace, `crates/`:

| Crate | Responsibility | Depends on |
|---|---|---|
| `meaningproof-core` | Pure verification: parsing, contract model, exact decimal handling, rule evaluation, outcome aggregation, report | `serde`, `serde_json`, `rust_decimal` |
| `meaningproof-cli` | Adapter: reads files, applies size limits, calls the core, prints the report, maps outcomes to exit codes | `meaningproof-core` |

Dependencies point inward: the core does no I/O, reads no clock and uses no randomness, which is what makes reports deterministic. `unsafe` code is forbidden workspace-wide (`unsafe_code = "forbid"`), and `unwrap`, `expect` and `panic!` are denied by lint outside tests.

## Core modules

| Module | Responsibility |
|---|---|
| `json` | Strict JSON parsing at the trust boundary: size, depth, duplicate keys, integer-only numbers |
| `decimal` | Exact decimal literals, minor-unit conversion, rounding policies |
| `contract` | The only definition of the contract structure and its validation |
| `evaluate/` | One module per rule kind (`identity`, `monetary`, `quantity`) plus shared `presence` (absent, null, value) semantics |
| `error` | Stable error codes and the error record for failures that stop verification before any rule runs |
| `outcome` | PASS, FAIL, INDETERMINATE, ERROR and the aggregation precedence |
| `report` | Report structure, disclosure (redacted or full), deterministic serialization |
| `verify` | Orchestration: contract, inputs, rules, report |

## Assessment (observations, 2026-12-02)

- Boundaries are adequate for the current scope. Splitting into more crates now would add cost without benefit; the module split above is the extension point.
- The contract format is defined only by the Rust types and the design note. There is no language-independent schema and no conformance suite; the Rust code is therefore the only definition of behavior. This conflicts with the project goal of an independently implementable protocol and is the main architectural gap. The first step is a reviewed written specification and test vectors with independently derived expected results, not more code.
- Supply-chain attribute support is expressed through generic rules (identity, quantity) with contract-declared factors. There is no product-specific model, no GTIN validation and no unit registry; adding them is a design decision for the research phase, not an omission to patch quietly.
- Single-document verification only. Batch execution and record matching are not implemented and would belong in an adapter, not in the core.

## Target layout (future, not created)

`protocol/` (specification, schemas, test vectors), `conformance/` (runner and reports), independent implementations in other languages. Do not add these directories until content exists. The existing `crates/` convention stays.
