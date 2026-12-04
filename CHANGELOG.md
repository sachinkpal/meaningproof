# Changelog: meaningproof (platform)

Format follows [Keep a Changelog](https://keepachangelog.com/en/1.1.0/). Versioning follows [VERSIONING.md](VERSIONING.md).

## [0.1.0] - Unreleased

### Added
- Repository foundation: README, LICENSE (Apache-2.0), .gitignore, CONTRIBUTING, SECURITY, ROADMAP.
- Versioning policy, component version registry and release policy.
- Commit message policy and repository governance rules.

- Rust workspace with `meaningproof-core` and `meaningproof-cli`: strict JSON parsing, exact decimals, identity, monetary and quantity rules, PASS/FAIL/INDETERMINATE/ERROR report, finance examples and tests.
- Design note, competitive capability matrix, acceptance and pilot criteria, interview guide.

- Supply-chain examples, use-case document, hand-written SQL and dbt-audit-helper comparison artifacts, interview findings template.

### Added (public alpha preparation)
- GitHub workflows (CI, security, CodeQL, release), Dependabot configuration, `deny.toml`, CODEOWNERS, issue and pull request templates, DCO check script.
- GOVERNANCE.md, CODE_OF_CONDUCT.md, updated CONTRIBUTING.md and SECURITY.md, community guide, public testing program, AI research scope, architecture overview, GitHub settings checklist, release process in the release policy.
- Rewritten README with explicit status tiers and limitations.

### Added (architecture and documentation audit)
- Pull request template with impact, test and compatibility declarations; labels `needs-triage`, `protocol`, `test-case`; the Discussions contact link was removed because Discussions are disabled.
- `crates/meaningproof-core/tests/report_format.rs`: tests that pin format identifiers and versions, code spellings, report field order, headline outcome shapes, identity presence semantics and quantity sign change. No behavior change.
- `docs/architecture/`: technology stack register, naming conventions, architecture diagrams, verification case catalogue, source-of-truth map and decision records ADR-0001 to ADR-0005 (newly adopted records of existing behavior, not historical decisions).
- `docs/research/USE_CASE_CATALOG.md`.
- `docs/security/`: public repository audit, CI/CD audit (workflow findings, recommended CI design, implementation plan), security risk register, pull request governance policy (approval matrix, proposed template), contribution security standard and release security policy. These are audit findings and proposals; no workflow or setting was changed.
- Two rulesets on the default branch: `main-checks` (no deletion or force push, four required status checks, no bypass) and `main-protection` (pull request required, maintainer bypass of the review only); see the settings checklist and the risk register remediation log.
- Repository made public on 2026-12-02 (see docs/GOVERNANCE.md); no release or tag exists.
- `NOTICE` with the copyright notice; conduct reporting route in CODE_OF_CONDUCT.md.

### Added (specification and conformance design, drafts)
- `docs/specification/` (protocol specification draft with numbered requirements, gap resolution register, observed behavior classification, contract strictness review, traceability matrix), ADR-0006 (decimal semantics) and ADR-0007 (JSON input profile, proposed), `docs/standards/STANDARDS_REGISTER.md`, RFC 0002 (conformance framework, draft), `docs/design/CONFORMANCE_READINESS.md`, `docs/governance/SPECIFICATION_LICENSING_AND_REVIEW.md` (proposal; no license selected), community introduction pages and challenges C-004 to C-006. Drafts only; no document is normative until accepted.
- Tests: `decimal_boundaries.rs` (decimal model and exact products, with a property test against independent exact arithmetic), `strict_contract.rs`, `stages.rs`, `nesting.rs`, `rounding_and_exponent.rs` (ties for both modes with positive and negative values, scale 0 to 28 and 29, minor-unit exponent 0 to 18 and 19); the envelope paths of the default report are tested not to echo contract text.

### Added (Windows CI job)
- `ci.yml`: an informational job `Test (windows-latest, stable)` that runs `cargo test --locked` with the default MSVC toolchain and the README quick start (in Git Bash) on a clean Windows runner. It is not part of `CI success` until it has passed on several runs. Its first run passed (125 tests on MSVC, and the quick start in Git Bash); the README and the Windows good first issue now say Windows is covered only by this informational job.

### Changed (Windows note)
- README: a Windows note under "Try it" (the commands are for a POSIX shell; the MSVC toolchain needs the Visual Studio Build Tools; the GNU toolchain worked in one external run with all 125 tests passing; PowerShell changes untested by the maintainer). Windows remains outside CI. Source: a tester's report on Windows 11; not independently verified.

### Added (README quick start check)
- `scripts/check-readme-quickstart.sh` and a step in the Ubuntu test job of `ci.yml`: the commands of the README "Try it" section are run as written on a clean runner and the promised result (FAIL, `VALUE_MISMATCH` for `net-weight`, exit code 1) is checked on every pull request and push. `scripts/test-scripts.sh` gains 8 checks (60 in total). It shows the commands work; it does not show the README is easy to follow.

### Changed (contributor guidance)
- CONTRIBUTING.md: a "Before you start: tools" section (Rust 1.88 or newer is needed for any code or test change; do not submit code you have not compiled), the `cargo fmt --all` command to fix formatting, and the one-command fix for the two most common pull request check failures (formatting and the missing sign-off). The good first issues page repeats the requirement. Prompted by the first outside pull requests, which were sent without Rust installed.

### Added (public participation)
- `examples/challenges/cases.json`: public challenge cases in eight themes with the files, the question, the author's reading of the rule and the result the reference reports today; tests keep it in step with the reference. Experimental; not a conformance suite; no independent review.
- `docs/community/INDEPENDENT_IMPLEMENTATIONS.md` (how to implement in any language and compare), `docs/community/FAQ.md`; two issue forms (independent implementation submission, protocol clarification); the README gains a "Challenge it" section; good first issues re-verified (issue 4 replaced, four technical issues added).

### Fixed (decisions D-3, D-4, D-14, D-17, D-21, D-22; incompatible changes under the 0.x policy)
- **Exact multiplication (D-22).** A quantity product is refused (`NUMERIC_OVERFLOW`) only when the exact product is not representable: after removing as many trailing zeros of the fraction as needed, its scale exceeds 28 or its coefficient exceeds 2^96 - 1. Before, some representable products were refused because of the size of an intermediate value (two classes: a 127-bit intermediate, and a coefficient checked before trailing zeros were removed). Examples now accepted: `7922816251426433759354395033.5 x 10`, `0.0001208925819614629174706176 x 0.0002910383045673370361328125`, `2 x 7.9228162514264337593543950335`. The written form of every product that was accepted before is unchanged. Nothing is rounded.
- **Unknown members (D-17).** `{"type":"decimal", ...}` in a monetary `representation` and `{"mode":"none", ...}` in `rounding` previously accepted and ignored any further member; they now reject it with `INVALID_CONTRACT`. A contract that carried such a member, valid before, is now invalid. No example, fixture or test used one.
- **Reserved rules (D-21).** `currency_conversion` and `relationship` rules previously ignored every member except `id`; they now accept exactly `kind` and `id`. A reserved rule with another member, valid before, is now `INVALID_CONTRACT`. No example, fixture or test used one.
- **Error precedence (D-4).** The contract envelope (`format`, then `version`) is checked before the structure of the contract. A contract with an unsupported `version` and other defects (unknown members, a missing `id`, empty `rules`) is now `UNSUPPORTED_CONTRACT_VERSION` (before: `INVALID_CONTRACT` when the structure was wrong); a contract whose `format` is wrong and whose `version` is unsupported is now `INVALID_CONTRACT` (before: `UNSUPPORTED_CONTRACT_VERSION`). Contracts and inputs with a single defect are unaffected.

### Changed
- Documentation corrected after decision D-3 and D-14: decimals are limited by a scale of at most 28 and a coefficient of at most 2^96 - 1 (not "28 significant digits"); the deepest accepted nesting is 127 (the documents said 128). No behavior change for either.
- Default reports no longer carry text from the contract in `error.message`: messages are fixed per cause and the quoted text is in `error.detail` (full disclosure only). A syntax error message shows the line and column. Error codes are unchanged.
- A quantity product that needs more than 28 decimal places is now an ERROR (`NUMERIC_OVERFLOW`) instead of being rounded silently before the comparison.
- Workflows: the DCO validator runs from the base branch and fails closed; `CI success` is decided by `scripts/ci-aggregate.sh` (the `dco` job may be skipped only outside pull requests); the release tag is validated by `scripts/check-release-tag.sh` (policy in `docs/RELEASE_POLICY.md`); `scripts/test-scripts.sh` tests the three scripts in the lint job.
- Community: issue forms for documentation improvements and integration proposals; the other forms use the new label taxonomy; community guide rewritten; added contributor journey, RFC process, good first issues, verification challenges (fixtures in `examples/challenges/` with tests), recognition, roadmap and metrics documents. The label taxonomy was applied on GitHub.
- Documentation: rewrote the README, CONTRIBUTING and the roadmap in plainer language; the reason and error code registry moved into the contract and report format document, and the naming conventions link to it; corrected stale statements about CI, rulesets and test counts; added the `error` module to the architecture overview.
- CI: the macOS test no longer runs on pull requests or in the required `CI success` check; it runs on every push to `main`, weekly and on demand (reason: GitHub-hosted macOS runner capacity, decision D-06). `ci.yml` gained `schedule` and `workflow_dispatch` triggers.
- Workspace crates are marked `publish = false` (no package publication is authorized). `deny.toml` allows workspace path dependencies without a version requirement (`allow-wildcard-paths`, which cargo-deny applies only to non-publishable crates), and two license allowances that cargo-deny reported as not encountered were removed. Wildcard requirements on registry dependencies stay denied.
- Aggregation precedence is now FAIL, ERROR, INDETERMINATE, PASS (previously ERROR outranked FAIL). Reports gain `disclosure` and `summary`. Exit codes are unchanged.
- Reports are redacted by default; `--include-values` discloses source, expected and target values.
- Minimum supported Rust version is 1.88 (previously declared 1.80, which does not build).
- Interview guide, pilot design and decision criteria rewritten for supply-chain product data.

No specification has been published; no release exists.
