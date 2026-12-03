# Contract strictness review (G-25 and unknown members)

Status: draft, 2026-12-03. Reviews every object level of a contract of version 0.1.0 for the rule that unknown members are rejected, defines how they are reported and how future members are introduced, and proposes regression tests and a minimal code change. **Nothing is implemented: no Rust file, test or fixture was changed.** The founder's decision of 2026-12-03: unknown contract members must be rejected wherever the relevant object schema is strict, and G-25 is a real defect. Related: [specification section 5](PROTOCOL_SPECIFICATION.md), [gap register G-11 and G-25](GAP_RESOLUTION_REGISTER.md).

## 1. Review of every contract object

Probes: contract with one extra member `"x":1` at each level, run on 2026-12-03 against the debug build of `main` at `fe00984`. Result "rejected" means ERROR `INVALID_CONTRACT` on `contract`; "accepted" means the contract was evaluated and the extra member was ignored.

| # | Object | Members defined for 0.1.0 | Reference behavior | Defect? | Proposed |
|---|---|---|---|---|---|
| 1 | Contract root | `format`, `version`, `id`, `rules` | Rejected | No | Strict |
| 2 | `rules` (array) | Elements are rule objects | A non-object element is rejected | No | Strict |
| 3 | Rule `identity` | `kind`, `id`, `source`, `target`, `optional`, `nullable` | Rejected | No | Strict |
| 4 | Rule `monetary` | `kind`, `id`, `source`, `target`, `rounding`, `optional`, `nullable` | Rejected | No | Strict |
| 5 | Rule `quantity` | `kind`, `id`, `source`, `target`, `factor`, `rounding`, `optional`, `nullable` | Rejected | No | Strict |
| 6 | Rule `currency_conversion` | `kind`, `id` | **Accepted**: any other member is ignored, including an invalid pointer or a nested value | **Yes (G-11)** | Strict (D-21) |
| 7 | Rule `relationship` | `kind`, `id` | **Accepted** as above | **Yes (G-11)** | Strict (D-21) |
| 8 | Monetary side (`source`, `target`) | `amount`, `currency`, `representation` | Rejected (both sides) | No | Strict |
| 9 | Quantity side (`source`, `target`) | `value`, `unit`, `expected_unit` | Rejected (both sides) | No | Strict |
| 10 | `representation` of type `minor_units` | `type`, `exponent` | Rejected | No | Strict |
| 11 | `representation` of type `decimal` | `type` | **Accepted**, including `{"type":"decimal","exponent":2}` | **Yes (G-25)** | Strict (D-17) |
| 12 | `rounding` of mode `half_even` | `mode`, `scale` | Rejected | No | Strict |
| 13 | `rounding` of mode `half_up` | `mode`, `scale` | Rejected | No | Strict |
| 14 | `rounding` of mode `none` | `mode` | **Accepted**, including `{"mode":"none","scale":1}` and a member with value `null` | **Yes (G-25)** | Strict (D-17) |

Other checks in the same probes: the tag members are case-sensitive (`Mode`, `Kind` are rejected); a wrong type for `optional`, `nullable`, `scale`, `exponent` or `factor` is rejected; a missing required member is rejected; a duplicate member is rejected earlier at the JSON level (`DUPLICATE_KEY`).

**Result.** 11 of the 14 object levels are strict. Three are not: the two reserved rule kinds (rows 6 and 7) and the unit variants of the two internally tagged objects (rows 11 and 14).

**Cause of rows 11 and 14.** The structures use `#[serde(deny_unknown_fields)]`. In a scratch project outside the repository (serde 1.0.229 and serde_json 1.0.154, the versions in `Cargo.lock`), an internally tagged enum with a unit variant accepted `{"mode":"none","scale":1}` and `{"type":"decimal","exponent":2}`, while struct variants rejected extra members. The same enum with the unit variant written as an empty struct variant (`None {}`, `Decimal {}`) rejected the extra member with the message "unknown field `scale`, there are no fields". So the attribute is effective on struct variants and not on unit variants. This confirms the cause by experiment, not by reading serde's source.

**Cause of rows 6 and 7.** `ReservedRule` has no `deny_unknown_fields`. It was written to read only `id` (the comment in `contract.rs` says so), so this is a deliberate choice, but it is a silent-ignore behavior.

**Severity of G-25.** Low to medium. A contract author who writes `{"type":"decimal","exponent":2}` believes the amount is in minor units; the tool treats it as a decimal and verifies something else without saying so. No test exercises these two cases, which is why it was not found earlier.

## 2. Proposed rule

Requirements MPR-CON-012, MPR-CON-013, MPR-CON-016, MPR-CON-017 and MPR-CON-018 of the specification: every object of a 0.1.0 contract is strict, with no exception for reserved rules, unit variants or members whose value is `null`.

**Consequence for existing material.** No example, fixture or test uses an extra member in a rule, a rounding object or a representation object. Reserved rules in `examples/supply-chain/contract-unsupported.json`, `examples/finance/contract-unsupported.json` and `examples/challenges/c003-unsupported-relationship/contract.json` contain only `kind` and `id`; `aggregation.rs` and `report_format.rs` build reserved rules with only `kind` and `id`. Rejecting extra members therefore changes the result of none of them.

## 3. How an unknown member is reported

| Aspect | Rule |
|---|---|
| Code | `INVALID_CONTRACT`, input `contract`, outcome ERROR, empty results (MPR-PRC-003) |
| Message | Fixed text (the reference uses "contract structure is invalid"); no member name in the default report (MPR-RPT-003) |
| Detail | In full disclosure only, the reference quotes the parser's explanation, for example ``unknown field `x`, expected one of `id`, `source`, `target`, `optional`, `nullable` `` (observed). The text is not normative |
| Position | S3 (structure and semantic validation), after the version has been found supported (MPR-CON-004) |
| Which unknown member is named when there are several | Unspecified |
| New error code | Not proposed. A separate code (for example `UNKNOWN_MEMBER`) would allow a consumer to distinguish an unknown member from a wrong type, but it adds a code to the registry and the vector comparison already works on `INVALID_CONTRACT`. Revisit if consumers need it |

## 4. How future extensibility works

The principle: compatibility is carried by the version, not by ignoring members.

| Option | Description | Assessment |
|---|---|---|
| A. Strict by version (proposed) | Each contract version defines its objects completely. A new member requires a new version. A verifier that does not support the version reports `UNSUPPORTED_CONTRACT_VERSION` and does not look at the members | No silent ignoring, simple, fail closed. A new member costs a version bump |
| B. A must-ignore extension area | A member such as `x-...` or `extensions` is skipped | Rejected: it is the silent-ignore behavior the founder excluded, and a verifier could skip meaning-bearing declarations |
| C. A must-understand declaration | The contract lists the capabilities it requires (for example `"requires": ["..."]`); a verifier that does not know one refuses | A new feature, not needed in 0.1.0. Possible later, with its own decision |
| D. Descriptive members | A later version adds an explicit `description` or similar whose only effect is documentation | Compatible with A: it is a defined member of the later version |

**Interaction with versioning.** While the major version is 0, any version may change the structure (MPR-CMP-001). From 1.0, if RFC 0001 is accepted, a minor version adds members; an engine of an older minor version reports `UNSUPPORTED_CONTRACT_VERSION` for a contract of a newer minor version, because the contract's version string is not in its supported set. That is consistent with strict objects: the older engine never sees the new members as unknown, because it stops at the version.

**An unsupported version together with unknown members.** The result is `UNSUPPORTED_CONTRACT_VERSION`. Unknown members are defined relative to a version's structure, and the verifier does not know the structure of an unsupported version, so it cannot call any member unknown. The reference implementation currently reports `INVALID_CONTRACT` in this case (it checks structure first, RAN: version `9.9.9` with member `bogus` gives `INVALID_CONTRACT`); the change is part of D-4 and is recorded in the gap register (G-05). A supported version with unknown members is `INVALID_CONTRACT`. The order of the contract checks is: S1 parsing, S2 envelope (object, `format`, `version` string, version supported), S3 structure of the supported version.

## 5. Proposed regression tests (not implemented)

Style: the existing `adversarial.rs` table with `error_code`, using the helpers of `tests/common.rs`. The expected results come from the rule text above, not from running the engine. The cases for rows 11, 14, 6 and 7 fail on the current code, which is the purpose of a regression test for a defect. Expected code in all rows is `ErrorCode::InvalidContract`, except the version rows that say otherwise. "Already passes" means the current code already gives the expected result when the case is run (observed with probes); no test for that case exists yet.

| Case | Contract change | Expected |
|---|---|---|
| root | `"extra":1` in the contract | `InvalidContract` (already passes) |
| identity rule | `"x":1` in the rule | `InvalidContract` (already passes) |
| monetary rule | `"x":1` in the rule | `InvalidContract` (already passes: `unknown`) |
| quantity rule | `"x":1` in the rule | `InvalidContract` |
| monetary side, source and target | `"x":1` in the side | `InvalidContract`, two cases |
| quantity side, source and target | `"x":1` in the side | `InvalidContract`, two cases |
| `minor_units` | `"x":1` in the object | `InvalidContract` |
| `decimal` with exponent (G-25) | `{"type":"decimal","exponent":2}` | `InvalidContract` (fails today) |
| `decimal` with unknown | `{"type":"decimal","x":1}` | `InvalidContract` (fails today) |
| `half_even`, `half_up` | `"x":1` in the object | `InvalidContract`, two cases |
| `none` with scale (G-25) | `{"mode":"none","scale":1}` | `InvalidContract` (fails today) |
| `none` with unknown or `null` value | `{"mode":"none","x":null}` | `InvalidContract` (fails today) |
| reserved rule, extra member (D-21) | `{"kind":"relationship","id":"r","x":1}` and the same for `currency_conversion` | `InvalidContract` (fails today) |
| reserved rule with only `kind` and `id` | `{"kind":"relationship","id":"r"}` | Still INDETERMINATE `UNSUPPORTED_RULE` (guards the change) |
| case sensitivity | `{"Mode":"none"}` | `InvalidContract` (already passes) |
| unsupported version and unknown member (D-4) | version `9.9.9`, member `bogus`, valid-looking rules | `UnsupportedContractVersion` (fails today) |
| supported version and unknown member | version `0.1.0`, member `bogus` | `InvalidContract` (already passes) |
| unsupported version and wrong format (D-4) | `"format":"x"`, version `9.9.9` | `InvalidContract` (fails today; reference gives `UnsupportedContractVersion`) |

An illustrative test, as it would look in `adversarial.rs` (not added to the repository):

```rust
#[test]
fn unknown_members_are_rejected_at_every_contract_level() {
    let l = Limits::default();
    let base = monetary_contract("");
    let cases: Vec<String> = vec![
        // G-25: unit variants of internally tagged objects
        base.replace(r#""type":"decimal""#, r#""type":"decimal","exponent":2"#),
        base.replace(r#""type":"decimal""#, r#""type":"decimal","x":1"#),
        monetary_contract(r#","rounding":{"mode":"none","scale":1}"#),
        monetary_contract(r#","rounding":{"mode":"none","x":null}"#),
        // objects that were already strict stay strict
        monetary_contract(r#","rounding":{"mode":"half_up","scale":2,"x":1}"#),
    ];
    for contract in cases {
        assert_eq!(
            error_code(contract.as_bytes(), &good_source(), &good_target(), l),
            ErrorCode::InvalidContract,
            "{contract}"
        );
    }
}
```

## 6. Minimal code-change proposal (not implemented)

| Change | Where | Verified how |
|---|---|---|
| Rows 11 and 14: write the two unit variants as empty struct variants, `Rounding::None {}` and `Representation::Decimal {}`; remove `#[default]` from `Rounding::None` and implement `Default` for `Rounding` by hand to return `Rounding::None {}` | `contract.rs` (the two enums, `Rounding::mode`, `Rounding::scale`), `evaluate/monetary.rs` line 98 | Scratch project, serde 1.0.229, serde_json 1.0.154: `{"mode":"none"}` and `{"type":"decimal"}` still accepted; extra members rejected. Not yet applied to the real code |
| Rows 6 and 7: add `#[serde(deny_unknown_fields)]` to `ReservedRule` | `contract.rs` | By analogy with the other rule structs, which reject extra members in the same enum (RAN). Not tried on the real code |
| D-4 envelope: before `serde_json::from_value::<Contract>`, check that the parsed value is an object with string `format` equal to the identifier and string `version`, and return `UnsupportedContractVersion` when the version is not supported | `verify.rs` (`verify_inner`) | Not tried. About a dozen lines; the structural error for a malformed envelope keeps `InvalidContract` |

The three changes are independent. Each needs: its decision, the regression tests of section 5 written before the change and shown to fail, a changelog entry marking an incompatible change under the 0.x policy, a correction of the MVP document where it says "unknown members are rejected" without exceptions, and a traceability matrix update. None of the changes alters a result for any example, fixture or existing test, apart from the tests added.

## 7. Limits of this review

The probes ran once on one machine. The scratch project was outside the repository and was not kept as evidence beyond the results above. Only the objects of 0.1.0 were reviewed; the report is not strict (consumers ignore unknown report members, MPR-RPT-004) and was out of scope. The serde behavior may differ in other versions of serde.
