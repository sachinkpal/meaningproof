# Good first issues

The open tasks are GitHub issues, not a list in this file, so they cannot go out of date here.

- [Good first issues](https://github.com/sachinkpal/meaningproof/issues?q=is%3Aopen+label%3A%22good+first+issue%22): small, scoped tasks for a first contribution.
- [Help wanted](https://github.com/sachinkpal/meaningproof/issues?q=is%3Aopen+label%3A%22help+wanted%22): larger tasks, such as checking parser behavior or writing an independent implementation.

## How to choose and start

1. Read the issue to the end. Each one states the problem, the behavior observed when it was written (with the date), the expected result, the scope, how to know it is done, and what skills it needs.
2. Comment on the issue that you are taking it, so two people do not do the same work. If the observed behavior in the issue no longer reproduces, say so in a comment instead of starting.
3. Set up with the [contributor journey](CONTRIBUTOR_JOURNEY.md). Code and test tasks need Rust 1.88 or newer. Run `cargo fmt --all`, clippy and the tests before you open the pull request, and sign off your commits with `git commit -s`. Details are in [CONTRIBUTING](../../CONTRIBUTING.md).
4. Keep the change to what the issue asks. If you find something else, open a separate issue.

## Work that is not code

- **Review the rule semantics and expected results.** Every rule, test and expectation so far comes from one author. Reviewers with product-data or financial-data experience are the most needed. See [acceptance and test integrity](../validation/MVP_ACCEPTANCE_AND_PILOT.md).
- **Check the supply-chain terminology.** If you work with product data, tell us where the [use-case document](../validation/SUPPLY_CHAIN_USE_CASE.md) uses a term differently from practice.
- **Reproduce a result or dispute it.** See the [verification challenges](VERIFICATION_CHALLENGES.md).

## Not first issues

These need an accepted proposal before any pull request:

- A new command-line flag, such as `--help` or `--version`. It changes the public command-line interface.
- A check that the code registry in the format document matches the Rust enums. It changes CI, so the maintainer reviews it.
- Anything that changes outcomes, codes, formats or rule semantics: use the [RFC process](RFC_PROCESS.md).
