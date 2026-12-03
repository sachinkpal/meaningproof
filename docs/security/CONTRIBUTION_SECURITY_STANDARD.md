# Contribution security standard

Status: Designed. This standard states what contributors and reviewers must do so that outside contributions cannot weaken verification correctness, repository security or the release process. It complements [CONTRIBUTING.md](../../CONTRIBUTING.md) (workflow, sign-off, commit format) and the [PR governance policy](PR_GOVERNANCE_POLICY.md) (classes and approvals). The repository settings that enforce part of it (required pull requests, required checks, code-owner review) are recorded in [the settings checklist](../governance/GITHUB_SETTINGS_CHECKLIST.md); the rest is enforced by review. Normative words follow RFC 2119 and RFC 8174.

## Contributor requirements

1. Contributors MUST work in their own fork and open a pull request. They MUST NOT ask for or accept write, merge or release access as a result of contributing.
2. Contributions MUST contain no secrets, credentials, private keys, personal data, customer data or confidential material, including in tests, fixtures, logs, screenshots and commit history. If a secret is committed, rotate it first, then report it ([SECURITY.md](../../SECURITY.md)); removing it from a later commit does not remove it from history.
3. Test fixtures MUST be synthetic, or sanitized data the contributor is authorized to share, with the origin stated. A synthetic case MUST NOT be described as a customer incident.
4. Expected results in tests MUST follow from the written contract rules and aggregation policy, with the rule cited. They MUST NOT be produced by running the tool and copying its output.
5. A test MUST NOT be weakened, skipped or deleted to make a change pass. A change to an existing expectation is a Class D change.
6. Every commit MUST carry `Signed-off-by` (DCO). Signed commits are welcome and not required. The sign-off is a declaration by the contributor, not proof of identity. The CI check uses the validator from the base branch, so a pull request cannot change the script that judges it, and it fails when the commit range cannot be listed. A pull request can still edit the workflow file itself; code-owner review of `.github/` and `scripts/` covers that.
7. Contributors MUST state the status of what they add accurately (Implemented, Experimental, Designed, Planned, Unsupported) and MUST NOT claim conformance, certification or security properties that no test or review supports.
8. Use of automated code generation is allowed if the contributor has reviewed the result, understands it and can make the sign-off statement personally.

## Dependencies

A pull request that adds or changes a dependency MUST record: reason, maintenance state, advisories, license (it MUST fit the allowlist in `deny.toml`), the transitive tree it adds, and alternatives considered, and MUST update `docs/architecture/TECHNOLOGY_STACK.md`. `Cargo.lock` MUST change only as a consequence of the `Cargo.toml` change. New dependencies in the core crate are Class E and are accepted only when the standard library and existing dependencies cannot do the job. The core crate MUST NOT depend on I/O, network, clock or randomness crates, or on the CLI crate.

## Workflow and automation changes

A pull request that changes `.github/`, `scripts/` or release logic is Class F and MUST:

- be separate from code changes;
- use `pull_request` triggers only, never `pull_request_target`, `workflow_run` or comment-triggered workflows that check out contributor code with privileges;
- keep `permissions` at the minimum per job, and add no secrets;
- pin every third-party action to a full commit SHA with the version in a comment;
- pass untrusted values (branch names, titles, tag names, outputs) into scripts through `env:`, never by inline `${{ }}` in a `run:` block;
- not download and execute unverified code (`curl | sh`).

## Reviewer checklist

The reviewer MUST check each item before approving. Any "yes" to the first group blocks approval until explained.

Suspicious content:

- New or changed `build.rs`, procedural macros, `.cargo/config*`, `rust-toolchain*`, `clippy.toml`, `rustfmt.toml`.
- Network, file system, clock, environment or process access added to `crates/meaningproof-core`.
- `unsafe`, `unwrap`, `expect`, `panic!` or lint relaxations (`#[allow(...)]`, `[lints]` edits).
- Changes to `.github/`, `scripts/`, `deny.toml`, `Cargo.lock` that the description does not explain.
- Binary files, minified or generated files, very large diffs, or invisible and bidirectional Unicode characters in source or documentation.
- A new crate source other than crates.io, a git or path dependency, a version range widened or a crate renamed.

Correctness:

- The class in the description matches the paths changed.
- For Class D, the accepted issue exists and the format document, naming conventions, changelog, version registry and README status table are updated together.
- No expected result was changed without a written rule justifying it.
- Reason, error and outcome names are unchanged, or the change is recorded as breaking in `CHANGELOG.md`.

Process:

- The `Signed-off-by` line is present on every commit.
- All required checks are green and none was skipped by editing a workflow in the same pull request.
- The reviewer did not run the code outside a disposable environment and did not check it out with credentials available.

## Running contributor code safely

Maintainers reviewing a fork pull request SHOULD read the diff on GitHub first. If the code must be run, use a disposable container or virtual machine without credentials, network access limited to what the build needs, and no access to signing keys, `gh` tokens or the maintainer's home directory. CI runs fork code only on GitHub-hosted runners with a read-only token and no secrets; self-hosted runners MUST NOT be attached to this repository.

## Reporting

Vulnerabilities go through private vulnerability reporting ([SECURITY.md](../../SECURITY.md)), never through public issues or pull requests. Code of conduct concerns follow [CODE_OF_CONDUCT.md](../../CODE_OF_CONDUCT.md).
