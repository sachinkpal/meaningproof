# RFC 0001: Contract and report compatibility

Status: Draft. Nothing in this document is decided or implemented.
Author: drafted for the maintainer's review
Created: 2026-12-03

## Summary

The contract and report formats are at version 0.1.0 and unstable. This RFC records how compatibility works today, so that an independent implementer can rely on it, and proposes the smallest rules to keep behavior predictable once the formats are specified. It adds no machinery: no version negotiation, no per-rule versions.

## Motivation and evidence

An independent verifier (a stated goal in the [roadmap](../ROADMAP.md)) can only agree with this one if both follow the same compatibility rules. Today the rules exist only as Rust code. The statements below were checked on 2026-12-03 against the code and by running the tool; they are facts about version 0.1.0, not a specification.

| Behavior today (fact) | Where it comes from |
|---|---|
| The contract `version` must equal the engine's `CONTRACT_VERSION` (`0.1.0`) exactly. Any other value is an ERROR with `UNSUPPORTED_CONTRACT_VERSION` before any rule runs | `verify.rs`, `contract.rs::version_supported`; `adversarial.rs` |
| Unknown members in every object of the contract are rejected (`INVALID_CONTRACT`). **Updated 2026-12-03:** this now includes `rounding` of mode `none`, `representation` of type `decimal` and reserved rules (D-17, D-21); the version is read before the structure (D-4) | `#[serde(deny_unknown_fields)]` in `contract.rs` |
| An unknown rule kind is rejected (`INVALID_CONTRACT`) | the rule enum in `contract.rs` |
| The reserved kinds `currency_conversion` and `relationship` are accepted and yield INDETERMINATE (`UNSUPPORTED_RULE`). **Updated 2026-12-03:** they accept exactly `kind` and `id`; before decision D-21 they read only `id` and ignored every other member | `contract.rs`, `evaluate/mod.rs` |
| Reports carry `report_format`, `report_version` and `engine_version`; there is no negotiation of the report version | `report.rs` |
| Reason codes, error codes and outcomes are stable identifiers; their spelling is pinned by a test | `report_format.rs` |
| Unsupported or ambiguous semantics never produce PASS | tests listed in the [coverage map](../architecture/VERIFICATION_CASE_CATALOG.md#invariant-coverage-map) |

Hypothesis (not evidence): a strict, fail-closed policy is easier for independent implementers to follow than a permissive one.

## Proposal

1. **Two version strings, nothing more.** `version` in the contract and `report_version` in the report, each `MAJOR.MINOR.PATCH` as in [VERSIONING.md](../../VERSIONING.md). The engine version is separate and not part of compatibility.
2. **While MAJOR is 0**, any change may be incompatible; each one is recorded in the changelog and the format document. This is the current state.
3. **From 1.0.0**, for the contract: an engine accepts a contract whose MAJOR equals its own and whose MINOR is not greater than its own; anything else is `UNSUPPORTED_CONTRACT_VERSION`. A new rule kind, a new rule member or any change in the meaning of an existing one raises MINOR (additive) or MAJOR (incompatible). Because unknown members stay rejected, a newer contract is refused by an older engine instead of being half understood. PATCH never changes meaning.
4. **Rule semantics are versioned with the contract.** A rule kind has no version of its own. Changing what `identity`, `monetary` or `quantity` means is a MAJOR change. A different meaning is a new rule kind.
5. **Unknown rule kinds** stay `INVALID_CONTRACT`. **Reserved kinds** stay INDETERMINATE. Neither is ever PASS. A reserved kind becomes implemented only with a MINOR (or MAJOR) bump.
6. **Reports:** within a MAJOR, only additions. A consumer MUST ignore report members it does not know. Removing or renaming a member, changing its meaning, or changing the meaning of an outcome or code is MAJOR. Messages are not part of compatibility; codes are. A code is never reused for a different meaning.
7. **Deprecation:** a member, rule kind or code is marked deprecated in the format document and the changelog for at least one MINOR release before removal in a MAJOR release.
8. **Conformance vectors (when a specification exists):** language-independent files, each with a contract, a source, a target and the expected headline outcome and per-rule `rule_id`, `outcome` and `code`. Expected values are written from the specification, not from an implementation. Independent verifiers are compared on outcomes and codes, never on messages or on serialized bytes. Required behaviors: strict JSON (no duplicate keys, integers only within 64 bits), decimal strings of at most 28 significant digits, exact products or an error, the aggregation precedence, and the disclosure policy for errors.

## Alternatives considered

- **Accept any contract of the same MAJOR and ignore unknown members.** Rejected: an engine would run part of a contract and could report PASS for rules it skipped.
- **Per-rule versions.** Not needed while there are three rule kinds and one author; revisit if rule kinds evolve independently.
- **Version negotiation between producer and consumer.** Not needed offline; it adds states that need tests.
- **Calendar versions.** Existing policy is SemVer.

## Compatibility

No change to the current behavior. The rules above apply from the first stable version. Today's 0.1.0 contracts remain valid under proposal 3 as 0.1 contracts.

## Security and privacy

Fail-closed handling of unknown versions and members is the safety property: a contract the engine does not fully understand is never partly evaluated. Reports must keep the redaction policy: fixed messages, input-derived text only in `detail`. Resource limits stay part of the format, because two implementations with different limits would disagree.

## Tests

Existing tests cover the version check, unknown members, unknown and reserved kinds, and code spellings. Needed before this RFC could be accepted: a vector set derived from the written rules and reviewed by someone other than the author, and a test that an older-MINOR engine refuses a newer-MINOR contract (not testable until a second MINOR exists).

## Costs and unresolved questions

- Is `MINOR <= engine MINOR` the right acceptance rule, or should an engine accept only exact versions until 1.0?
- Should the report carry the contract version it evaluated (it carries the contract id and version today)?
- Who reviews the vectors independently? No reviewer exists today.
- This RFC needs the founder's decision under [GOVERNANCE.md](../../GOVERNANCE.md) and at least 14 days open for comment.
