# Independent implementations

You can implement MeaningProof in any language, without Rust and without asking anyone. This page says how, how to test your work against public cases, how to describe it honestly, and how to tell us where you disagree. Writing a second implementation from the written rules is the most useful test of those rules: every place where you had to guess is a gap in the specification.

**Status.** Experimental. There are no software development kits, no conformance suite, no reviewed specification and no certification. An independent implementation today is a research artifact. Nobody can yet say that an implementation "conforms", and this project will not say so until the rules and test vectors have been independently reviewed (see [what is missing](#what-is-missing-before-anyone-can-claim-conformance)).

## What to build

A program that reads three JSON files (a contract, a source record and a target record) and reports, for each rule in the contract, an outcome (`PASS`, `FAIL`, `INDETERMINATE`, `ERROR`) and a reason code, plus one overall outcome. The rule kinds are `identity`, `quantity` and `monetary`; two more kinds are reserved and always `INDETERMINATE`. You can start small:

| Level | What you implement | What you can then compare |
|---|---|---|
| 1 | Strict JSON parsing and the `identity` rule | The per-rule results of the identity rules. Most supply-chain contracts mix rule kinds, so compare rule by rule (for example `sku-preserved`, `gtin-preserved`, `units-per-case`, `category-code`) |
| 2 | Exact decimals, `quantity` and `monetary` rules, rounding | Whole cases for the quantity, financial and rounding themes |
| 3 | Contract validation, the version check, the error reports and the reserved kinds | Every case, including the unsupported and malformed ones |

## Where the rules are

| Source | What it is | Authority |
|---|---|---|
| [Protocol specification draft](../specification/PROTOCOL_SPECIFICATION.md) | Numbered requirements, with a column saying where each came from | A draft. Not accepted, not independently reviewed. It is meant to become the authority |
| [Contract and report format](../design/MVP_CONTRACT_AND_REPORT.md) | What the reference implementation does, in prose, with the reason and error code registry | Describes the implementation |
| [Public case list](../../examples/challenges/cases.json) | Cases: files, the question, the result the reference reports today | Experimental; not independently reviewed |
| The Rust source | The reference implementation | Evidence of behavior, not the authority |

When these disagree, the disagreement is a finding. Please report it.

## Test your implementation against the public cases

`examples/challenges/cases.json` lists the public cases. Each has a contract, a source and a target (paths relative to `examples/`), a semantic question, the author's reading of the rule that decides it, and the result the reference implementation reports today. Compare **the outcome, the per-rule `rule_id`, `outcome` and `code`, and, for rejected input, the error `code` and `input`**. Do not compare messages, values or report bytes: those are implementation details.

Your program must accept `verify --contract <file> --source <file> --target <file>` and print the report as JSON on standard output with the members `outcome`, `results` (each with `rule_id`, `outcome`, `code`) and, for rejected input, `error` (`code`, `input`). The report format is in the [format document](../design/MVP_CONTRACT_AND_REPORT.md). This comparison script uses only the Python standard library; run it from the repository root (it is shown here as documentation, not as a tool the project supports):

```python
import json, subprocess, sys

cmd = sys.argv[1:]  # for example: ./target/release/meaningproof   or: python3 my_impl.py
manifest = json.load(open("examples/challenges/cases.json"))
different = 0
for case in manifest["cases"]:
    f = {role: "examples/" + path for role, path in case["files"].items()}
    run = subprocess.run(
        cmd + ["verify", "--contract", f["contract"], "--source", f["source"], "--target", f["target"]],
        capture_output=True, text=True)
    got, want = json.loads(run.stdout), case["reference_result"]
    rules = lambda r: [(x["rule_id"], x["outcome"], x["code"]) for x in r]
    error = lambda r: (r["error"]["code"], r["error"]["input"]) if r.get("error") else None
    if (got["outcome"], rules(got["results"]), error(got)) != (want["outcome"], rules(want["rules"]), error(want)):
        different += 1
        print("DIFFERENT", case["id"], case["title"])
print(len(manifest["cases"]) - different, "of", len(manifest["cases"]), "cases agree with the reference result")
```

With the reference built (`cargo build --locked`), `python3 compare.py ./target/debug/meaningproof` printed `33 of 33 cases agree with the reference result` on 2026-12-03, when the list had 33 cases. Run it yourself for the current count. A different result for your program is interesting, not a failure. Three explanations are possible: your implementation has a bug, the written rule is ambiguous, or the reference is wrong. Which one it is should be decided in the open.

## Things that will trip you up

These are the places where the rules differ from what a general-purpose library does. Each is recorded with its evidence in the [JSON profile record](../architecture/decisions/ADR-0007-json-input-profile.md) and the [decimal record](../architecture/decisions/ADR-0006-decimal-semantics.md).

- **Duplicate object keys are an error**, in every input. Most JSON libraries keep the last one silently.
- **Numbers must be integer tokens.** A fraction, an exponent or `-0` is rejected. Decimal quantities are JSON strings. Judge numbers from their text; do not convert through binary floating point (`9007199254740993` becomes `9007199254740992` in a double).
- **Exact decimals.** A decimal is accepted when its scale is at most 28 and its coefficient (all digits, leading zeros ignored) is at most 2^96 - 1. Trailing zeros count toward both limits and do not change the value. Products are exact: refuse a product that is not representable, never round it.
- **A string is never equal to a number**: `"09506000134352"` and `9506000134352` are different identifiers.
- **No Unicode normalization anywhere.** A look-alike hyphen is a different character.
- **A byte order mark, a lone surrogate escape and invalid UTF-8 are rejected.** Some standard libraries strip or accept them silently.
- **Nesting deeper than 127 levels is rejected.** Depth is counted as open arrays and objects; a scalar has depth 0.
- **`half_up` rounds ties away from zero**, so -2.5 becomes -3. The name is under discussion (D-18).
- **Version before structure.** An unsupported contract `version` is reported before any unknown member is looked at.
- **Uncertainty is never PASS.** An unsupported rule is `INDETERMINATE`, never `PASS`.

## How to describe your implementation

Use words like these: "Experimental implementation of the MeaningProof 0.1.0 draft. Agrees with the reference result on N of M public cases (M is the number of cases in the list you ran). Not reviewed; not a conformance claim." Please do **not** write "conformant", "compatible", "certified", "interoperable" or "100% compatible": no suite exists that could justify those words, and this project will not endorse them.

## Submit it

Open an issue with the form **Independent implementation submission**. Say: the language and the repository link, the level you implemented, the result of the comparison, the places where the written rules were unclear, and any case where you believe the reference or the cases are wrong. Nothing needs to be approved first. A listing under "Experimental implementations" below states what was tested and by whom; it is not an endorsement.

### Experimental implementations

None yet.

## Where a disagreement goes

| You found | Open |
|---|---|
| A case where your result differs and you think the reference is wrong | The form **Semantic verification case**, with the case id and your reasoning |
| A place where the written rule is ambiguous or missing | The form **Protocol clarification** |
| A behavior you think should change | The form **Protocol or research proposal** (changes to rules follow the [RFC process](RFC_PROCESS.md)) |
| A defect in the reference | The form **Bug report** |
| A security problem | The private process in [SECURITY.md](../../SECURITY.md) |

## What is missing before anyone can claim conformance

1. A specification that has been accepted by the maintainer and independently reviewed. The draft exists; open decisions are listed in the [decision packet](../governance/FOUNDER_DECISION_PACKET.md).
2. Contract and report JSON Schemas (not written).
3. Test vectors whose expected results were derived by someone other than their author and checked blind ([review process](../governance/SPECIFICATION_LICENSING_AND_REVIEW.md)).
4. A runner independent of Rust and a documented evaluation model ([RFC 0002](../rfcs/0002-conformance-framework.md)).
5. At least one second implementation that agrees with the reference on those vectors.

Until then, the public cases are the shared material, and your disagreements are what move the rules forward. Your code is yours; the example data in this repository is under the Apache License 2.0. The license of the specification text is not yet decided.
