# Verification challenges

A MeaningProof Verification Challenge is a small, reproducible data-transformation problem. You get a contract, a source and a target, and you work out what a careful verifier should say and why. The point is to find disagreements between the written rules, the tool's behavior and your expectation, in the open.

Status: six detailed challenges (C-001 to C-006) and a list of 33 cases are prepared. They have not been announced; announcing them is a founder decision. C-001 to C-003 have fixtures in `examples/challenges/`, kept reproducible by `crates/meaningproof-core/tests/challenges.rs`. C-004 to C-006 are [tool-independent](#tool-independent-challenges-c-004-to-c-006) and reuse the fixtures in `examples/supply-chain/` and `examples/finance/`, which `supply_chain.rs` and `finance_examples.rs` test. A challenge never presents an unimplemented feature as supported; where the tool cannot decide, the challenge says so.

## How to take part

1. Read the contract, the source and the target. Decide your expected outcome from the rules in the [contract and report format](../design/MVP_CONTRACT_AND_REPORT.md) before you run anything.
2. Run the command from the repository root after `cargo build --locked` ([contributor journey](CONTRIBUTOR_JOURNEY.md)).
3. Compare. If the tool disagrees with you, open an issue with the "Semantic verification case" form: say which of your expectation, the written rule or the tool you think is wrong, and why.
4. Propose a new challenge the same way, with synthetic data only.

Discussion questions are for the issue tracker or, when the maintainer enables them, GitHub Discussions.

## The public case list

All challenges below, and the examples in `examples/`, are collected in one machine-readable file, [`examples/challenges/cases.json`](../../examples/challenges/cases.json): 33 cases, each with the three files, the semantic question, the author's reading of the rule that decides it, the result the reference implementation reports today, and a limitation. It is **experimental**. It is not a conformance suite, the expected results have had no independent review, and a test in the repository only keeps the list in step with the reference implementation. The question for every case is the same: is the result right, and why?

| Theme | Cases | What it asks |
|---|---|---|
| Quantity conversion | CH-001 to CH-004 | Was a value converted by the declared factor? (C-004) |
| Unit label and scale | CH-005 to CH-007 | Do the unit label, the magnitude and the count survive? |
| Identifier preservation | CH-008 to CH-011 | Is an identifier exactly the same one, including its type and its characters? (C-002, C-005) |
| Financial scaling | CH-012 to CH-015 | Is an amount, its currency and its sign preserved? (C-006) |
| Decimal precision and rounding | CH-016 to CH-020 | Does exactness, trailing zeros and the rounding policy behave as declared? (C-001) |
| Missing or altered constraints | CH-021 to CH-026 | What happens when a value is absent, null, retyped or changed? |
| Unsupported or ambiguous semantics | CH-027 to CH-029 | What does a verifier say when it cannot decide? (C-003) |
| Malformed input | CH-030 to CH-033 | What happens with input that is not usable? |

**Run one case.** From the repository root, after `cargo build --locked`, take the three paths from `cases.json` (relative to `examples/`):

```sh
./target/debug/meaningproof verify \
  --contract examples/supply-chain/contract.json \
  --source examples/supply-chain/source.json \
  --target examples/supply-chain/targets/fail-net-weight-unconverted.json \
  --include-values
```

That is CH-002; the reference reports `FAIL` with `VALUE_MISMATCH` for the rule `net-weight`.

**Challenge a result.** Open the issue form **Semantic verification case** and give the case id, the result you expect and the reason, quoted from the written rules or from a standard. A documented disagreement is a contribution, including one that shows the reference is wrong. **Submit a counterexample** (a transformation defect the tool cannot see, or a case that should be INDETERMINATE) with the same form, with synthetic data only. **Write your own implementation** in any language and compare it with the list: [independent implementations](INDEPENDENT_IMPLEMENTATIONS.md). Nothing needs the maintainer's permission.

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

## Tool-independent challenges C-004 to C-006

C-001 to C-003 ask you to run the reference tool. The next three can be solved and checked without installing MeaningProof or Rust. Each states the data, the required semantics and the evaluation criteria in neutral terms, so any tool, query or script can attempt it. They reuse existing fixtures; no new files were added.

**Verdict vocabulary.** `PRESERVED` (the declared meaning holds), `VIOLATED` (it does not), `UNDETERMINED` (the rule cannot be decided from the given information). The reference tool calls these PASS, FAIL and INDETERMINATE.

**Evaluation criteria (all three).**

1. The correct target gets `PRESERVED`. A false alarm on it counts as a failure of the approach.
2. The defective target gets `VIOLATED`, and the result names the defective attribute.
3. The result does not depend on formatting that carries no meaning, such as the number of trailing zeros in a decimal.
4. The same inputs give the same result on every run.
5. Anything the approach cannot decide is `UNDETERMINED`, never `PRESERVED`.

**Honest scope.** Each case here is easy for a hand-written check: the [comparison](../validation/COMPETITIVE_MATRIX.md) found that hand-written SQL reached the same result as the reference tool on all 22 supply-chain scenarios. These challenges do not show that a declarative contract is better. They test whether an approach is correct, and the open question is the effort, reuse and explainability around it.

### C-004: a weight value that was not converted

**Problem.** A product record moves from a system that stores weight in kilograms to one that stores grams. The field is renamed and the unit label is set. Is the net weight preserved?

**Source.**

```json
{ "net_weight": "2.5", "net_weight_unit": "kg" }
```

**Required semantics.** The target weight in grams equals the source weight in kilograms times exactly 1000, compared as exact decimals. The target unit label must be `g`.

| Target | Verdict |
|---|---|
| `{ "net_weight_g": "2500", "net_weight_unit": "g" }` | `PRESERVED` |
| `{ "net_weight_g": "2.5", "net_weight_unit": "g" }` | `VIOLATED`: the value was copied, so it now means 2.5 g (a factor 1000 too small) |

**Why it is a useful case.** Both targets are well-formed and have the expected types; a structural check accepts both. Only the relation between the two values, given the units, separates them.

**Reference result.** Files: `examples/supply-chain/contract.json`, `source.json`, `targets/pass.json` and `targets/fail-net-weight-unconverted.json` (the source record there has further fields; only net weight is discussed here). The second target gives FAIL, `VALUE_MISMATCH`, exit code 1, with `source 2.5 kg`, `expected 2500.0 g`, `target 2.5 g` in the full report. Covered by `crates/meaningproof-core/tests/supply_chain.rs`.

**Known limits.** The factor 1000 comes from the contract. The tool does not know that kilograms and grams are related; a contract with a wrong factor would be applied as written.

### C-005: an identifier that lost its leading zero

**Problem.** A GTIN is stored as text of 14 digits and arrives in the target as a number. Is the identity preserved?

**Source.**

```json
{ "gtin": "09506000134352" }
```

**Required semantics.** The identifier is compared as exact text of the same type. No numeric interpretation, trimming or padding is allowed.

| Target | Verdict |
|---|---|
| `{ "gtin": "09506000134352" }` | `PRESERVED` |
| `{ "gtin": 9506000134352 }` | `VIOLATED`: the leading zero is gone and the type changed from text to number |

**Why it is a useful case.** The digits that remain are all correct. A check that parses both values as numbers sees equal values (9506000134352) and accepts the defect. In many systems a number-typed identifier column causes exactly this loss.

**Reference result.** Files: `examples/supply-chain/contract.json`, `targets/pass.json`, `targets/fail-gtin-leading-zero-lost.json`. The second target gives FAIL, `VALUE_MISMATCH` on the rule `gtin-preserved`, exit code 1. Covered by `supply_chain.rs`.

**Known limits.** The reference tool checks preservation only. It does not validate the GTIN structure or check digit, and it does not claim GS1 conformance. It does not separate "type changed" from "zero lost"; both are reported as `VALUE_MISMATCH`. Only this target (a number) is a fixture; other ways to lose the zero, such as a text value of 13 digits, follow the same rule but are not separate fixtures.

### C-006: an amount that changed scale

**Problem.** A payment amount is stored in minor units (cents) in the source and as a decimal in the target. Is the amount preserved?

**Source.**

```json
{ "amount_cents": 1250, "currency": "USD" }
```

**Required semantics.** The source representation is minor units with an exponent of 2, declared by the contract and not inferred from the currency. The expected target is therefore the decimal amount `12.50` with the same currency. No currency conversion is involved and none is allowed.

| Target | Verdict |
|---|---|
| `{ "amount": "12.50", "currency": "USD" }` | `PRESERVED` |
| `{ "amount": "1250.00", "currency": "USD" }` | `VIOLATED`: the amount is 100 times too large; the cent value was copied as if it were dollars |

**Why it is a useful case.** A schema accepts both amounts, and so does a check that only tests for a positive decimal with two fraction digits. The defect is a wrong scale, not a wrong format.

**Reference result.** Files: `examples/finance/contract.json`, `source.json`, `targets/pass.json`, `targets/fail-scaling.json`. The second target gives FAIL, `VALUE_MISMATCH`, with `source 12.50 USD`, `expected 12.50 USD`, `target 1250.00 USD`, exit code 1. Covered by `finance_examples.rs`.

**Known limits.** The exponent is declared in the contract; the tool does not look it up in ISO 4217. Currencies with another exponent need a different contract. Converting between currencies is not supported and would require explicit rate evidence.

### Reproducing C-004 to C-006 without MeaningProof

Any language with exact decimals works. This Python sketch applies the semantics above to the same fixture files and was run on 2026-12-03 from the repository root with `python3 -I`; it printed `True` for each correct target and `False` for each defective one.

```python
from decimal import Decimal
import json

def weight(src, tgt):   # C-004: 1 kg = 1000 g exactly
    return (Decimal(tgt["net_weight_g"]) == Decimal(src["net_weight"]) * 1000
            and tgt["net_weight_unit"] == "g")

def gtin(src, tgt):     # C-005: identifier is exact text
    return isinstance(tgt["gtin"], str) and tgt["gtin"] == src["gtin"]

def amount(src, tgt):   # C-006: minor units with a declared exponent of 2
    return (Decimal(tgt["amount"]) == Decimal(src["amount_cents"]).scaleb(-2)
            and tgt["currency"] == src["currency"])

load = lambda p: json.load(open(p))
s, f = load("examples/supply-chain/source.json"), load("examples/finance/source.json")
for name in ("pass", "fail-net-weight-unconverted"):
    print("C-004", name, weight(s, load(f"examples/supply-chain/targets/{name}.json")))
for name in ("pass", "fail-gtin-leading-zero-lost"):
    print("C-005", name, gtin(s, load(f"examples/supply-chain/targets/{name}.json")))
for name in ("pass", "fail-scaling"):
    print("C-006", name, amount(f, load(f"examples/finance/targets/{name}.json")))
```

The sketch is a baseline, not a contract language: it hard-codes three rules for three fields. What it does not give you is a per-rule reason, a distinction between a violated rule and a malformed input, duplicate-key and size handling, or a way to reuse the rules for another pair of systems. Whether that matters is the open question.

### How to submit a result

Open an issue with the "Semantic verification case" form ([TESTING_PROGRAM.md](TESTING_PROGRAM.md)) and state: the challenge id, the approach used (tool, query or script, with version), the verdict for each target, and any disagreement with the required semantics above and why. For a disagreement, say which you think is wrong: the stated semantics, the expected verdict or the reference tool. Results are read as reported; the maintainer re-runs a result before treating it as evidence. Use synthetic data only.

## Later challenges

Candidate themes, none prepared yet: decimal precision beyond 28 digits, a currency changed during a mapping (a currency fixture exists in `examples/finance/targets/fail-currency.json` but is not yet a challenge), aggregation of several rule results, null versus absent, conflicting contract rules, JSON normalization. Proposals are welcome.
