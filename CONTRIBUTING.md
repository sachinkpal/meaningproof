# Contributing

MeaningProof is an experimental public alpha with one maintainer. Contributions are welcome, including criticism of its claims, rules and tests. The project has no known external users, and normative behavior can still change.

Please read [GOVERNANCE.md](GOVERNANCE.md) and the [Code of Conduct](CODE_OF_CONDUCT.md) first.

## Ways to help

| Area | Examples |
|---|---|
| Core development | Bug fixes, better errors, performance measurements |
| Testing | Test cases, adversarial inputs, review of expected results ([testing program](docs/community/TESTING_PROGRAM.md)) |
| Rules and format | Rule semantics, standards analysis, format proposals |
| Challenges and independent implementations | Reproduce or dispute a [verification challenge](docs/community/VERIFICATION_CHALLENGES.md), submit a counterexample, write your own implementation in any language ([guide](docs/community/INDEPENDENT_IMPLEMENTATIONS.md)). No permission needed |
| Supply-chain research | Real product-data problems, unit practice, mappings ([scope](docs/validation/SUPPLY_CHAIN_USE_CASE.md)) |
| AI verification research | Notes and evaluation designs only; no AI component exists ([scope](docs/research/AI_SEMANTIC_VERIFICATION.md)) |

First time here? Follow the [contributor journey](docs/community/CONTRIBUTOR_JOURNEY.md) and look at the [good first issues](docs/community/GOOD_FIRST_ISSUES.md). More detail: [community guide](docs/community/COMMUNITY_GUIDE.md).

## Before you write code

Search the existing issues. For anything larger than a small fix, open an issue first so the scope can be agreed.

A change to behavior needs an accepted issue or an [RFC](docs/community/RFC_PROCESS.md) before the pull request. Behavior means outcomes, exit codes, reason or error codes, report fields, the contract format, and rule semantics. Such changes also need tests, updated documentation and a changelog entry.

## Before you start: tools

Any change to code or tests needs a working Rust toolchain, **Rust 1.88 or newer** (install with [rustup](https://rustup.rs)), and `git`. Please do not submit Rust code that you have not compiled and run: the pull request checks will fail, and fixing it costs more time than doing it first. Documentation-only changes need only `git`. On Windows, see the note under "Try it" in the README (the default toolchain needs the Visual Studio Build Tools).

## Workflow

1. Fork the repository and create a branch from `main`, named `<type>/<short-subject>` (for example `fix/duplicate-key-message`). Types: `fix`, `feat`, `docs`, `test`, `ci`, `deps`.
2. Make one focused change, with tests. Do not describe planned work as implemented.
3. Run locally:
   ```sh
   cargo fmt --all --check      # to fix formatting instead of checking it: cargo fmt --all
   cargo clippy --locked --workspace --all-targets --all-features -- -D warnings
   cargo test --locked --workspace --all-features
   ```
4. Commit with a sign-off: `git commit -s`.

   **The two most common failures** of the pull request checks, and the fix for both at once, from your branch:
   ```sh
   cargo fmt --all
   git add -u
   git commit --amend -s --no-edit     # formats, and adds the missing Signed-off-by line
   git push --force-with-lease
   ```
   (With more than one commit, use `git rebase --signoff HEAD~N` for the sign-off.) A sign-off is your own statement that you may submit the change, so a maintainer cannot add it for you.

5. Open a pull request against `main` and complete the template.
6. The maintainer reviews. `main` accepts only pull requests that pass the required checks. Contributors never merge or release their own changes.

How pull requests are classified and who must approve each class: [pull request governance](docs/security/PR_GOVERNANCE_POLICY.md). What contributors and reviewers must check: [contribution security standard](docs/security/CONTRIBUTION_SECURITY_STANDARD.md).

## Sign-off

Each commit needs a `Signed-off-by: Name <email>` line. It certifies the [Developer Certificate of Origin 1.1](https://developercertificate.org/): you wrote the change or have the right to submit it under the project license. There is no Contributor License Agreement. A sign-off records your statement; it does not verify your identity. Signed commits (GPG or SSH) are welcome and not required.

Contributions are licensed under the Apache License 2.0, and you keep your copyright. Automated code generation tools are allowed if you have reviewed the result, understand it, and can make the sign-off statement yourself.

## Rules for changes

- Expected results in tests come from the written rules or an independent source, never from running the tool and copying its output. Do not weaken or delete a test to make a change pass.
- One document per topic. Extend the existing one instead of adding a competing copy.
- No real customer data, personal data, secrets or confidential material anywhere, including tests and examples.
- Keep dependencies minimal. A new dependency needs a stated reason, a license and advisory check, and a lockfile update.
- State status precisely: Implemented, Experimental, Designed, Planned, Unsupported.

## Commit messages

Use `<Action> <specific subject>` in plain English, with no trailing period: `Add versioning policy`, `Fix schema validation`. Describe what the commit changes and nothing more. Avoid vague messages such as "Updates" or "Work in progress". Do not mention authoring tools or add automated attribution or co-author lines; the human contributor is the author and is responsible for the commit.

## Security

Report vulnerabilities privately as described in [SECURITY.md](SECURITY.md), not through issues or pull requests.
