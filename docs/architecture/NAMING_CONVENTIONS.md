# Naming conventions

This document is the authoritative naming standard for the MeaningProof project. All new code, files and protocol definitions must follow it. Exceptions require a note here.

## 1. Repository and directory names

- All lowercase, words separated by hyphens: `meaningproof-core`, `docs/architecture`, `docs/validation`.
- No underscores in directory names. Underscores are for Rust module files only (see §2).
- Singular for concept directories (`docs/architecture`, `docs/research`), plural for collections (`examples`, `crates`, `tests`, `scripts`).
- Reserved names that must not be duplicated: `main`, `lib`, `mod`, `core`, `cli`, `protocol`, `conformance`.
- Do not add `v2`, `new`, `final`, `copy`, `old` suffixes to any file or directory. Rename or version the content instead.

## 2. Rust naming

Follow the [Rust API Guidelines](https://rust-lang.github.io/api-guidelines/) unless a documented exception is recorded here.

| Item | Convention | Example |
|---|---|---|
| Crate | `kebab-case` in `Cargo.toml`, `snake_case` when imported | `meaningproof-core` → `use meaningproof_core` |
| Module / source file | `snake_case` | `evaluate/monetary.rs`, `mod decimal` |
| Struct | `PascalCase` | `Report`, `ContractRef` |
| Enum | `PascalCase` | `Outcome`, `ErrorCode` |
| Enum variant | `PascalCase` | `Outcome::Pass`, `ErrorCode::DuplicateKey` |
| Trait | `PascalCase` | future use |
| Function / method | `snake_case` | `verify()`, `parse_strict()` |
| Constant | `SCREAMING_SNAKE_CASE` | `CONTRACT_FORMAT`, `MAX_RULES` |
| Static | `SCREAMING_SNAKE_CASE` | (none currently) |
| Feature flag | `snake_case` | (none currently) |
| Error type | `PascalCase` ending in `Error` | `DecimalError` |
| Lifetime | short lowercase | `'de` |

**Rule evaluation modules**: each rule kind has its own file under `evaluate/`. File names match the rule kind string: `identity.rs`, `monetary.rs`, `quantity.rs`. Shared logic lives in `presence.rs` within the same module.

**Public API surface**: keep it minimal. A crate's `lib.rs` re-exports only what callers need; internal types are `pub(crate)` or private.

## 3. JSON and protocol naming

The protocol wire format uses `snake_case` for all JSON property names.

| Item | Convention | Example |
|---|---|---|
| Object property | `snake_case` | `rule_id`, `report_format`, `expected_target_value` |
| Format identifier | `reverse-domain.noun` | `meaningproof.semantic-contract` |
| Format version | Semantic version string | `"0.1.0"` |
| Outcome and reason codes | `SCREAMING_SNAKE_CASE` | `"PASS"`, `"VALUE_MISMATCH"` |
| Rule kind tag | `snake_case` | `"identity"`, `"monetary"`, `"quantity"` |
| Representation type tag | `snake_case` | `"minor_units"`, `"decimal"` |
| Rounding mode tag | `snake_case` | `"none"`, `"half_even"`, `"half_up"` |
| Boolean fields | positive sense, no `is_` prefix | `"optional": false`, `"nullable": false` |

**Rust versus JSON mapping**: Rust uses `PascalCase` for enum variants, which are serialized as `SCREAMING_SNAKE_CASE` for outcome and error codes (via `#[serde(rename_all = "SCREAMING_SNAKE_CASE")]`) and `snake_case` for tag fields (via `rename_all = "snake_case"`). Do not expose Rust naming in the wire format.

**Missing versus null**: a JSON Pointer that does not resolve is treated as absent; a pointer that resolves to `null` is treated as null. These are distinct states in the protocol. Document both behaviors whenever a field has either state.

**Unknown fields**: contracts use `#[serde(deny_unknown_fields)]`. Reports are produced by the engine; unknown fields in a report parsed by a consumer should be ignored (forward compatibility). Record this policy in future SDK documentation.

## 4. Error and reason codes

Error codes (`ErrorCode`) identify failures that stop verification before any rule runs. Reason codes (`ReasonCode`) identify per-rule outcomes.

| Namespace | Style | Stability |
|---|---|---|
| `ErrorCode` | `SCREAMING_SNAKE_CASE` JSON, `PascalCase` Rust | Stable; removing or renaming a code is a breaking change |
| `ReasonCode` | `SCREAMING_SNAKE_CASE` JSON, `PascalCase` Rust | Stable; same policy |

The registry of codes (names, outcomes and meanings) is in [MVP_CONTRACT_AND_REPORT.md](../design/MVP_CONTRACT_AND_REPORT.md#reason-codes); this document defines only the naming rule. A new code needs a registry entry there, a changelog entry, and an update to `crates/meaningproof-core/tests/report_format.rs`, which pins the spellings. A code keeps its meaning for ever; do not reuse a code for something else.

## 5. CLI naming

| Item | Convention | Current value |
|---|---|---|
| Binary name | `kebab-case`, one word preferred | `meaningproof` |
| Subcommand | `kebab-case` verb | `verify` |
| Long flags | `--kebab-case` | `--contract`, `--source`, `--target`, `--max-input-bytes`, `--include-values` |
| Short flags | Single ASCII letter; none defined currently | (none) |
| Output format | JSON, printed to stdout | Fixed |
| Error output | Plain text, to stderr only | Fixed |

Do not abbreviate flag names unless the abbreviation is unambiguous and documented here. The binary and subcommand names are part of the public API; renaming them is a breaking change.

## 6. Version naming

| Dimension | Format | Example |
|---|---|---|
| Crate / platform version | Semantic version 2.0.0 | `0.1.0` |
| Pre-release tag | `vX.Y.Z-alpha.N` or `-beta.N`, enforced by `scripts/check-release-tag.sh` ([release policy](../RELEASE_POLICY.md)) | `v0.1.0-alpha.1` |
| Contract format version | Semantic version string | `"0.1.0"` |
| Report format version | Semantic version string | `"0.1.0"` |
| Test suite version | Semantic version | (not yet assigned) |
| Conformance profile version | Semantic version | (not yet assigned) |

When a version must move with another: when the contract or report format changes, both the data-format version and the crate version that introduced the change must be updated together. The version registry in `VERSIONING.md` is the cross-reference.

Do not add a new versioning dimension without updating `VERSIONING.md` and this table.

## 7. Example and fixture naming

| Item | Convention | Example |
|---|---|---|
| Example domain directory | `kebab-case` noun | `examples/supply-chain/`, `examples/finance/` |
| Target fixture files | `{outcome}-{brief-description}.json` | `fail-net-weight-unconverted.json`, `pass.json`, `error-duplicate-key.json` |
| Contract file | `contract.json` (one per domain) | `examples/supply-chain/contract.json` |
| Unsupported-rule variant | `contract-unsupported.json` | `examples/supply-chain/contract-unsupported.json` |

## 8. Document naming

| Item | Convention |
|---|---|
| Public documentation | `SCREAMING_SNAKE_CASE.md` for top-level files; `docs/area/SCREAMING_SNAKE_CASE.md` |
| ADR files | `docs/architecture/decisions/ADR-NNNN-brief-title.md` |
| Draft documents | No `DRAFT-` prefix in public directories; use the status field inside the document |

## 9. Naming enforcement

There is no automated lint for naming conventions beyond `rustfmt` and `clippy`. Manual review during pull requests is the current enforcement mechanism. If naming violations become frequent, a lightweight script may be added.

Do not rename public items once released (`Outcome`, `ReasonCode`, `ErrorCode`, report field names, CLI flags, binary name; nothing is released yet, so changes today need only a changelog entry) without an ADR recording the migration implications.
