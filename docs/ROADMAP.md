# Roadmap

Direction: show that the problem is real and that a small verifier addresses it, before building a protocol ecosystem. Nothing below is a commitment or a date.

## Done

- A local, deterministic Rust verifier and CLI for identity, monetary and quantity rules, with exact decimals and explicit PASS, FAIL, INDETERMINATE and ERROR outcomes. See [contract and report format](design/MVP_CONTRACT_AND_REPORT.md).
- Reports omit input values by default.
- Synthetic supply-chain and finance examples, and tests that pin behavior, code spellings and report format.
- A comparison with hand-written SQL and dbt-audit-helper on synthetic data. See [comparison](validation/COMPETITIVE_MATRIX.md).
- Public repository with a protected `main`, required checks (tests, dependency advisory, license and dependency-review checks) and documented governance. See [pull request governance](security/PR_GOVERNANCE_POLICY.md).

## Now: validate

1. Independent review of the rule semantics and of the expected results in the tests. Until then every rule, test and expectation comes from one author.
2. Public test cases from outside contributors: [testing program](community/TESTING_PROGRAM.md).
3. Conversations with people who move product data between systems, and one pilot on sanitized real record pairs with a partner's consent. Method and decision criteria: [acceptance and pilot](validation/MVP_ACCEPTANCE_AND_PILOT.md).

## Later, only if validation supports it

These are designs or ideas. None is implemented.

1. A written specification of the contract and report formats, with JSON Schema and test vectors that do not depend on the Rust code.
2. A decision on units: an established registry such as UCUM, or factors declared in the contract. Handling of ISO 4217 currency codes.
3. Fingerprints and a portable proof format, evaluating in-toto and SCITT before defining anything new.
4. An independent verifier in another language, checked against the shared test vectors.
5. Optional anchoring of proofs.

Research, not planned work: [AI semantic verification](research/AI_SEMANTIC_VERIFICATION.md).
