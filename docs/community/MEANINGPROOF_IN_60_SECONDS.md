# MeaningProof in 60 seconds

**One line.** A local command-line tool that checks, under a contract you write, whether the things you declared important (identifiers, quantities, units, amounts, required fields) survived a data transformation.

**Status.** Experimental public alpha. Not production-ready. No known users, no independent review, no written protocol specification yet. Whether the need exists is an open hypothesis.

## The problem

A product record moves from one system to another. The weight was `2.5 kg` and the new record says `2.5 g`. Both are valid JSON, both are decimals, both pass a schema. Nothing is syntactically wrong; the meaning changed by a factor of 1000. The same happens when a GTIN stored as `"09506000134352"` becomes the number `9506000134352`, or when an amount in cents is copied as dollars.

## What it does

You provide three JSON files: a contract (the rules), a source record and a target record. It returns a report with one outcome per rule and one overall outcome.

| Outcome | Meaning |
|---|---|
| PASS | Every rule in the contract held for this source and target |
| FAIL | At least one rule was violated |
| INDETERMINATE | A rule could not be decided (for example, its kind is not implemented); never PASS |
| ERROR | The contract or an input is malformed, or a value cannot be used |

Rule kinds implemented today: identity (exact, type-preserving), quantity (declared conversion factor, exact decimals, unit labels), monetary (minor units versus decimal, same currency). The tool runs offline, is deterministic, and by default writes no input values into the report.

## Try it

Requires Rust 1.88 or newer.

```sh
cargo build --release --locked
./target/release/meaningproof verify \
  --contract examples/supply-chain/contract.json \
  --source examples/supply-chain/source.json \
  --target examples/supply-chain/targets/fail-net-weight-unconverted.json \
  --include-values
echo "exit code: $?"
```

Expected: overall `FAIL`, rule `net-weight`, reason `VALUE_MISMATCH`, source `2.5 kg`, expected `2500.0 g`, target `2.5 g`, exit code `1`. This was run on 2026-12-03 with the debug build; the output is the same.

## What a PASS does not mean

It does not mean the data is true, that the contract is complete, or that the data conforms to GS1, UCUM, ISO 4217 or any other standard. It means the rules you wrote held for these two records.

## What is not there

One record pair per run, JSON only, no batch mode, no record matching, no unit registry, no currency conversion, no relationship rules (reported as INDETERMINATE), no signatures or proofs, no AI component. See the [status table](../../README.md#status).

## Where next

| You want to | Go to |
|---|---|
| Know when this is better or worse than SQL or a schema | [Why MeaningProof](WHY_MEANINGPROOF.md) |
| Solve a problem without installing anything | [Challenges C-004 to C-006](VERIFICATION_CHALLENGES.md#tool-independent-challenges-c-004-to-c-006) |
| Try to break the rules | [Verification challenges](VERIFICATION_CHALLENGES.md), [testing program](TESTING_PROGRAM.md) |
| Build and contribute | [Contributor journey](CONTRIBUTOR_JOURNEY.md), [good first issues](GOOD_FIRST_ISSUES.md) |
| Report a vulnerability | [SECURITY.md](../../SECURITY.md), privately |
