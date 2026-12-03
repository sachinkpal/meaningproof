# Public testing program

Purpose: collect transformation examples that challenge the verifier and the written rules, so that behavior is checked against more than one person's expectations. Participation is open. No community, contributors or results exist yet.

Status: the submission format below is a draft. There is no automated runner for submitted cases; a maintainer runs them manually until one exists. Accepted cases may be rewritten to fit the final format.

## What to submit

| Category | Looks for |
|---|---|
| Valid permitted transformation | Equivalent values under a declared conversion that must PASS |
| Semantic violation | A meaning change that must FAIL |
| Product identity mismatch | SKU, GTIN or other identifier changed, retyped or truncated |
| Quantity or unit conversion | Wrong factor, wrong unit label, unconverted value |
| Missing and null information | Absent or null source or target values |
| Precision and rounding | Digit loss, rounding that the contract did not permit |
| Unsupported semantics | A rule the engine reports as INDETERMINATE |
| Adversarial or malformed input | Duplicate keys, deep nesting, oversized or invalid input that must yield ERROR without a crash |

## Data rules

Submit only synthetic data or data that is fully sanitized and that you are authorized to share. Never submit customer data, personal data, secrets, or confidential business information. Mark the origin honestly (synthetic, sanitized incident, public source). A synthetic case is never described as a customer incident.

## Format (draft, version 0.1.0)

One directory per case: `examples/community/<category>/<case-id>/` containing:

- `contract.json`, `source.json`, `target.json`: documents as accepted by the CLI.
- `case.json`:

```json
{
  "case_format": "meaningproof.test-case",
  "version": "0.1.0",
  "id": "unit-kg-to-g-unconverted",
  "title": "Weight left in kilograms in a gram field",
  "category": "quantity-unit-conversion",
  "origin": "synthetic",
  "expected": {
    "outcome": "FAIL",
    "rules": [{ "rule_id": "net-weight", "outcome": "FAIL", "code": "VALUE_MISMATCH" }]
  },
  "justification": "Contract factor is 1000, so 2.5 kg must appear as 2500 g.",
  "license": "Apache-2.0"
}
```

Rules for `expected`: the expected values must follow from the written contract rules (and the aggregation policy in docs/design/MVP_CONTRACT_AND_REPORT.md), not from the tool's output. For input-level errors give `"error_code"` instead of rule outcomes. List only deviations from PASS in `rules`.

## Process

1. Open a "Semantic verification case" issue, or a pull request that adds the directory with a sign-off (see CONTRIBUTING.md).
2. A maintainer checks the data statement, runs the case, and compares with the expectation.
3. If the tool and the expectation disagree, the maintainer opens an issue to decide whether the rule text, the expectation or the implementation is wrong. Nothing is changed silently.
4. Accepted cases are merged with a record of the origin and reviewer. A case reviewed only by its author is marked as such.

## What the program does not do

It does not certify implementations, measure market demand, or establish that the tool is correct. Passing all submitted cases shows only that no submitted case found a disagreement.
