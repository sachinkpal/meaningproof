# Use-case catalogue

This document is the authoritative taxonomy of problem domains MeaningProof may address. Status labels are defined below and must not be promoted without evidence.

Status labels:
- **IMPLEMENTED**: code and tests exist and pass. Evidence cited.
- **PARTIALLY_IMPLEMENTED**: some aspects are covered; gaps are listed.
- **RESEARCH**: hypothesis under investigation; no implementation decision made.
- **PLANNED**: adoption decision made pending practitioner validation.
- **OUT_OF_SCOPE**: explicitly excluded from the current engine design.

No use case is IMPLEMENTED without code and test evidence. RESEARCH use cases are hypotheses, not commitments.

---

## A. Supply chain product data

**Problem statement (hypothesis, partially validated by synthetic data):** Product master data moves between systems (ERP to PIM, supplier catalog to retailer, PIM to marketplace). Mapping changes field names, units and types. Defects that keep data structurally valid — a weight left in the wrong unit, a GTIN that lost its leading zero, a pack size changed — pass schema validation. The hypothesis is that a declarative per-attribute semantic contract can detect these defects with per-rule explanations.

**Initial research wedge, selected by the founder on 2026-12-02.**

| Use case ID | Scenario | Status | Evidence |
|---|---|---|---|
| SC-001 | Product identity (SKU, identifiers) preserved exactly, type-sensitive | IMPLEMENTED | `supply_chain.rs` tests, `examples/supply-chain/` fixtures |
| SC-002 | GTIN field preserved including leading zeros (via string identity) | IMPLEMENTED | `fail-gtin-leading-zero-lost.json` test |
| SC-003 | GTIN structure, check digit, GS1 prefix validity | OUT_OF_SCOPE | No GS1 conformance claimed; not implemented |
| SC-004 | Net and gross weight conversion with declared factor (kg to g) | IMPLEMENTED | `fail-net-weight-unconverted.json`, `fail-gross-weight-1000x.json` |
| SC-005 | Dimension conversion with declared factor (mm to cm) | IMPLEMENTED | `fail-width-unconverted.json` |
| SC-006 | Unit labels in data checked against contract declaration | IMPLEMENTED | `fail-net-weight-unit-label.json` |
| SC-007 | UCUM dimensional analysis, unit registry validation | RESEARCH | Deferred; declared factors may suffice (needs practitioner input) |
| SC-008 | Pack size and case quantity as exact integer identity | IMPLEMENTED | `fail-pack-size-wrong.json`, `fail-pack-size-as-string.json` |
| SC-009 | Classification codes preserved exactly | IMPLEMENTED | `fail-category-changed.json` |
| SC-010 | Attribute renaming and field mapping (source/target pointer) | IMPLEMENTED | Multiple fixtures using pointer mapping |
| SC-011 | Relationship between attributes (net ≤ gross, case contains N units) | OUT_OF_SCOPE (current) | Reserved rule kind, always INDETERMINATE |
| SC-012 | Batch comparison of multiple record pairs | OUT_OF_SCOPE (current) | One pair per CLI invocation |
| SC-013 | Record matching across systems (join by key) | OUT_OF_SCOPE (current) | No matcher; a driver script is needed |
| SC-014 | Non-JSON inputs (CSV, XML, GS1 messages) | OUT_OF_SCOPE (current) | JSON only |
| SC-015 | Missing and null critical attribute detection | IMPLEMENTED | `fail-missing-net-weight.json`, `fail-null-gross-weight.json` |
| SC-016 | Real-world incidents, practitioner validation | RESEARCH | No interviews or pilots conducted |

**Current limitations:** Conversion factors are declared in the contract; the engine does not validate them against a unit registry. A wrong factor in the contract causes a wrong result with no warning. This is a design decision, not an oversight; see ADR discussion in `docs/design/MVP_CONTRACT_AND_REPORT.md`.

---

## B. Finance

**Problem statement (hypothesis):** Financial records undergo transformation between source systems and reporting systems: minor-unit integers (cents) become decimal strings (dollars), currencies are reformatted, sign conventions differ. These transformations preserve the same amount in a different representation; defects include scaling errors, sign flips, rounding drift and currency substitution.

| Use case ID | Scenario | Status | Evidence |
|---|---|---|---|
| FIN-001 | Minor-unit to decimal conversion (cents to dollars) | IMPLEMENTED | `finance_examples.rs`, `examples/finance/` fixtures |
| FIN-002 | Currency identity preservation (three uppercase ASCII) | IMPLEMENTED | `fail-currency.json` |
| FIN-003 | Decimal to decimal amount preservation | IMPLEMENTED | `pass.json`, `fail-rounding.json` |
| FIN-004 | Sign preservation and sign-change detection | IMPLEMENTED | `fail-sign.json` |
| FIN-005 | Scaling error detection (factor off by power of 10) | IMPLEMENTED | `fail-scaling.json` |
| FIN-006 | Rounding policies (half-even, half-up with scale) | IMPLEMENTED | `fail-rounding.json` |
| FIN-007 | Trailing zero equivalence (1.50 == 1.5) | IMPLEMENTED | `pass-trailing-zero-omitted.json` |
| FIN-008 | ISO 4217 currency code membership check | OUT_OF_SCOPE (current) | Format check only; registry not consulted |
| FIN-009 | Currency conversion (EUR → USD with exchange rate) | OUT_OF_SCOPE (current) | Reserved rule; requires external rate evidence |
| FIN-010 | Multi-currency reconciliation | RESEARCH | Requires currency conversion, evidence model |
| FIN-011 | Transaction identity preserved across format change | IMPLEMENTED | `fail-identity.json` |

---

## C. Enterprise data integration

**Problem statement (hypothesis):** Data moves between enterprise systems (CRM to data warehouse, legacy to SaaS) with field renaming, type changes and schema evolution. Critical attributes (identifiers, states, values) may be silently lost or changed. The verifier's pointer-based addressing and rule types already support simple cases.

| Use case ID | Scenario | Status | Evidence |
|---|---|---|---|
| ENT-001 | Field renaming (source pointer to target pointer) | IMPLEMENTED | Multiple supply-chain examples use pointer mapping |
| ENT-002 | Null versus absent value semantics | IMPLEMENTED | `fail-null-gross-weight.json`, presence logic in `evaluate/presence.rs` |
| ENT-003 | Type-sensitive identity (string vs integer) | IMPLEMENTED | `fail-pack-size-as-string.json`, `fail-gtin-leading-zero-lost.json` |
| ENT-004 | Schema evolution (optional new fields) | PARTIALLY_IMPLEMENTED | `optional: true` on rules; no contract evolution mechanism |
| ENT-005 | Relationship preservation | OUT_OF_SCOPE (current) | Reserved rule kind |
| ENT-006 | Batch, streaming or multi-record integration | OUT_OF_SCOPE (current) | One pair per CLI invocation |

---

## D. AI-mediated workflows

**Problem statement (hypothesis):** When a language model summarizes, translates or reformats a document, critical information (conditions, quantities, qualifiers, entities) may be omitted, altered or invented. The question is whether a semantic contract can detect these failures.

**This is future research. No AI component exists. No implementation is planned for the current engine. See `docs/research/AI_SEMANTIC_VERIFICATION.md` for the research boundary.**

| Use case ID | Scenario | Status |
|---|---|---|
| AI-001 | Source-to-summary critical information preservation | RESEARCH |
| AI-002 | Claim-to-evidence linkage | RESEARCH |
| AI-003 | Unsupported claim detection | RESEARCH |
| AI-004 | Critical omission detection | RESEARCH |
| AI-005 | Contradiction detection | RESEARCH |
| AI-006 | Numerical value preservation in AI-generated output | RESEARCH |

The deterministic verification core cannot evaluate AI-generated content without a structured contract declaring what must be preserved. Even with such a contract, probabilistic AI outputs cannot produce a deterministic PASS; they would produce INDETERMINATE at best.

---

## E. Healthcare and scientific data (candidate, not approved)

**Problem statement:** Scientific measurement data (laboratory results, sensor readings, clinical observations) must preserve units, precision and provenance across system boundaries. The same failure class applies: a measurement in a wrong unit passes schema validation.

| Use case ID | Scenario | Status |
|---|---|---|
| HLT-001 | Measurement unit preservation (temperature, mass, concentration) | RESEARCH |
| HLT-002 | Patient or specimen identity preservation | RESEARCH |
| HLT-003 | Temporal information preservation | RESEARCH |
| HLT-004 | Provenance and lineage | RESEARCH |

**Not an approved research direction.** Listed for completeness. Requires practitioner validation before any work is scoped.

---

## Classification index

| Status | Count |
|---|---|
| IMPLEMENTED | 20 |
| PARTIALLY_IMPLEMENTED | 1 |
| RESEARCH | 13 |
| PLANNED | 0 |
| OUT_OF_SCOPE | 9 |

The IMPLEMENTED count is derived from code and test evidence in the Rust workspace, verified by `cargo test --locked` on 2026-12-02 (66 tests passed). Counts were tallied from the tables above (43 use cases). A use case marked IMPLEMENTED has a fixture or test; whether each has an independent review is a separate question (none has). It does not include capabilities claimed only in documentation.
