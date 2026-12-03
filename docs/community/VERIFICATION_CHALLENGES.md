# Verification challenges

A MeaningProof Verification Challenge is a small, reproducible data-transformation problem. You get a contract, a source and a target, and you work out what a careful verifier should say and why. The point is to find disagreements between the written rules, the tool's behavior and your expectation, in the open.

Status: three challenges are prepared. They have not been announced; announcing them is a founder decision. The fixtures are in `examples/challenges/` and the tests in `crates/meaningproof-core/tests/challenges.rs` keep them reproducible. A challenge never presents an unimplemented feature as supported; where the tool cannot decide, the challenge says so.

## How to take part

1. Read the contract, the source and the target. Decide your expected outcome from the rules in the [contract and report format](../design/MVP_CONTRACT_AND_REPORT.md) before you run anything.
2. Run the command from the repository root after `cargo build --locked` ([contributor journey](CONTRIBUTOR_JOURNEY.md)).
3. Compare. If the tool disagrees with you, open an issue with the "Semantic verification case" form: say which of your expectation, the written rule or the tool you think is wrong, and why.
4. Propose a new challenge the same way, with synthetic data only.

Discussion questions are for the issue tracker or, when the maintainer enables them, GitHub Discussions.

## C-001: the rounding policy is part of the contract

**Problem.** A width of `12.25` mm is converted to centimetres with the factor `0.1`, exactly `1.225` cm, and the result is rounded to two decimals. The target holds `1.23`. Is it correct?

**Data.** `examples/challenges/c001-rounding-policy/`: `source.json` (`"width": "12.25"`, unit `mm`), `target.json` (`"width_cm": "1.23"`, unit `cm`), and two contracts that differ only in the rounding mode: `contract-half-even.json` and `contract-half-up.json`.

```sh
./target/debug/meaningproof verify \
  --contract examples/challenges/c001-rounding-policy/contract-half-even.json \
  --source examples/challenges/c001-rounding-policy/source.json \
  --target examples/challenges/c001-rounding-policy/target.json --include-values
```

**Expected outcome.** With `contract-half-even.json`: **FAIL**, `VALUE_MISMATCH`, exit code 1; the tool expected `1.22`. With `contract-half-up.json`: **PASS**, exit code 0.

**Explanation.** `1.225` lies exactly between `1.22` and `1.23`. Half-even rounding picks the even last digit, `1.22`. Half-up rounds away from zero, `1.23`. Neither is wrong in general; the contract states which one the two systems agreed on, and the verifier applies exactly that, with no tolerance.

**Discussion.** Should a contract be allowed to accept either result? How would you detect that two systems silently use different rounding? What should the report show to make this easy to diagnose?

## C-002: a look-alike character is a different identifier

**Problem.** The product identifier is `ACME-1001` in the source and looks the same in the target. Does the identifier survive?

**Data.** `examples/challenges/c002-lookalike-hyphen/`: `source.json` (`"sku": "ACME-1001"`), `target.json` (`"product_id": "ACME\u20111001"`), `contract.json` (an identity rule from `/sku` to `/product_id`). The target writes the hyphen as the JSON escape `\u2011`, so the difference is visible in the file.

```sh
./target/debug/meaningproof verify \
  --contract examples/challenges/c002-lookalike-hyphen/contract.json \
  --source examples/challenges/c002-lookalike-hyphen/source.json \
  --target examples/challenges/c002-lookalike-hyphen/target.json --include-values
```

**Expected outcome.** **FAIL**, `VALUE_MISMATCH`, exit code 1.

**Explanation.** The source uses U+002D HYPHEN-MINUS; the target uses U+2011 NON-BREAKING HYPHEN. Identity is compared byte for byte, with no Unicode normalization, so the two strings are different identifiers. Normalization would not help here: U+2011 has a compatibility mapping to U+2010, not to U+002D, and the project does not normalize.

**Discussion.** Is byte-exact identity the right default for product identifiers? When would you want a contract to declare a normalization, and how should that be specified so that two independent implementations agree? What does this mean for identifiers that people retype?

## C-003: what an unsupported rule means

**Problem.** A contract requires that the net weight does not exceed the gross weight. The tool has no rule for relationships between attributes. What does it say, in two situations: when the data is fine, and when the net weight is above the gross weight?

**Data.** `examples/challenges/c003-unsupported-relationship/`: `contract.json` (an identity rule on `/sku`, plus a rule of the reserved kind `relationship`), `source.json`, `target-consistent.json` (net 2500 g, gross 2750 g) and `target-net-above-gross.json` (net 2900 g, gross 2750 g).

```sh
./target/debug/meaningproof verify \
  --contract examples/challenges/c003-unsupported-relationship/contract.json \
  --source examples/challenges/c003-unsupported-relationship/source.json \
  --target examples/challenges/c003-unsupported-relationship/target-net-above-gross.json
```

**Expected outcome.** Both targets: **INDETERMINATE**, exit code 2. The identity rule passes (`OK`); the `relationship` rule reports `UNSUPPORTED_RULE`.

**Explanation.** Relationship rules are reserved and not implemented, so the tool cannot decide them. It does not guess, and it does not report PASS because the other rule passed. The second target contains a real defect that this version of the tool **cannot detect**; INDETERMINATE says exactly that. A consumer that needs certainty must treat INDETERMINATE as "not verified".

**Discussion.** How should a relationship rule be defined so that it is deterministic and independent of any implementation? Which relationships are common in product data (net and gross weight, case quantity and units)? Is INDETERMINATE the right exit code for pipelines, or should a contract be able to declare a rule as optional?

## Later challenges

Candidate themes, none prepared yet: decimal precision beyond 28 digits, a currency changed during a mapping, aggregation of several rule results, null versus absent, conflicting contract rules, JSON normalization. Proposals are welcome.
