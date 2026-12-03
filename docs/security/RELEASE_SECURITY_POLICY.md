# Release security policy

Status: Designed. No release, tag or package exists, and the release workflow has never run. This policy adds security controls to the release process in [docs/RELEASE_POLICY.md](../RELEASE_POLICY.md), which remains the source for the checklist, authorization and consumer verification commands. Findings behind it are in the [audit](../archive/CI_CD_FORENSIC_AUDIT.md). Normative words follow RFC 2119 and RFC 8174.

## Authority

Only the founder creates tags, approves the `release` environment and publishes a release ([GOVERNANCE.md](../../GOVERNANCE.md)). A tag, release, package publication or visibility change without explicit authorization in the current conversation or issue is not permitted ([docs/GOVERNANCE.md](../GOVERNANCE.md)). Untrusted contributors cannot start the release workflow: it triggers only on a pushed version tag, and pushing a tag requires write access, which external contributors do not have. Today this holds because the founder is the only collaborator; it is not yet backed by a tag ruleset.

## Preconditions

An official release MUST NOT be made until all of the following are verified and recorded. Status on 2026-12-02: items 1, 2, 4 and 6 are not met; item 3 is met for CI, cargo-audit, cargo-deny and CodeQL on `main` (it must be re-verified on the commit to be tagged); item 5 is met (`crates/meaningproof-core/tests/report_format.rs`). The tag policy is checked by `scripts/check-release-tag.sh`, on `main` since `ac90f7c` and tested on GitHub; the release workflow itself has never run (see the [risk register](SECURITY_RISK_REGISTER.md)).

1. The `release` environment exists with the founder as required reviewer and deployment limited to `v*` tags (audit R-04).
2. A tag ruleset restricts creation, update and deletion of `v*` tags to the founder (R-05).
3. A verified green run of CI, security jobs and code scanning exists on the commit to be tagged (R-02, R-07, R-08).
4. The release toolchain is pinned and the decision on SBOM generation is recorded (R-06).
5. The golden report and format-version test exists and passes (R-09).
6. The release-readiness checklist in `docs/RELEASE_POLICY.md` is complete, including the independent review of rule semantics decision.

## Controls for each release

| Control | Requirement |
|---|---|
| Version | The tag equals the workspace version; `CHANGELOG.md` and `VERSIONING.md` are updated in the same merged pull request. A published version is never re-tagged or edited; corrections use a new version. |
| Source | The tagged commit MUST be on `main` and MUST be the reviewed, merged commit. The workflow checks reachability from `main`; the ruleset enforces who may tag. |
| Tag signature | The founder SHOULD create annotated, GPG-signed tags (`git tag -s`) and verify them (`git tag -v`) before pushing. A signature shows the holder of the key created the tag; it does not prove legal identity. The workflow does not verify tag signatures today. |
| Build | Built by the workflow on GitHub-hosted runners from the tagged commit with `--locked`. The toolchain version MUST be recorded in the release notes. A reproducible-build claim MUST NOT be made until a reproduction has been run and its method and result recorded. |
| Checksums | `SHA256SUMS` for every archive, published with the release. |
| Provenance | Build provenance attestation for every archive (`actions/attest-build-provenance`). An attestation states which workflow and commit built a file. It is not a statement that the source is correct, that the build is reproducible or that any SLSA level is met. |
| SBOM | Designed: generate an SBOM (SPDX or CycloneDX) from `Cargo.lock` and attach it to the release. Not implemented; no tool has been chosen or evaluated. |
| Approval | The publishing job MUST pause at the `release` environment until the founder approves. The release is created as a draft; the founder verifies artifacts, notes and attestations, then publishes manually. |
| Permissions | `contents: write`, `id-token: write` and `attestations: write` only on the publishing job. No other job writes. |
| Secrets | No long-lived secrets in the repository. The workflow uses the job token only. |

## The `release` environment: configured, required and verified

| Question | Answer |
|---|---|
| What does `release.yml` configure? | The publishing job names `environment: release`. That is all the file does. |
| What must exist in GitHub settings? | An environment called `release` with the founder as the only required reviewer, and deployment limited to `v*` tags. |
| What happens if it does not exist? | GitHub creates a missing environment, without reviewers, the first time a job uses it. The job then runs with no approval pause. The workflow declaration alone proves nothing about protection. |
| What was verified? | `GET /repos/sachinkpal/meaningproof/environments` returned 0 environments on 2026-12-02 18:30 UTC. The environment does not exist, and no reviewer enforcement is verified. |
| What remains manual? | Creating the environment, setting the required reviewer and the tag restriction, then reading them back before the first tag. A tag ruleset is also manual. |

No release or tag was created, and no setting was changed, while preparing this table.

## Package registries

No package is published and none is authorized. If crates.io publication is ever authorized, it MUST use an environment-protected workflow with short-lived credentials (trusted publishing) rather than a stored token, and requires its own decision record.

## Consumer verification

Consumers verify downloads with the commands in [docs/RELEASE_POLICY.md](../RELEASE_POLICY.md): checksum comparison and `gh attestation verify` against the repository. Release notes MUST state what has and has not been verified, including that no independent security audit has occurred, until that changes.

## Incident response

| Event | Action |
|---|---|
| Suspected malicious or wrong artifact in a draft | Delete the draft release and the artifacts; investigate the workflow run; do not publish. |
| Published artifact found defective or compromised | Mark the release as superseded or pre-release in its notes, publish a fixed new version, and publish a GitHub security advisory describing affected versions. Do not delete history or re-tag. |
| Signing key suspected compromised | Revoke with the stored revocation certificate, remove the key from the GitHub account, publish a new key, and state which tags were signed with the old key. The revocation certificate and an offline key backup MUST exist before the first signed tag. |
| Workflow or runner compromise suspected | Disable Actions for the repository, rotate any credential that could have been exposed (none are stored today), review recent runs, and re-enable after the cause is fixed. |
| Account compromise | Follow the account recovery path; review repository settings, collaborators, deploy keys, tokens and workflows. |

## Review of this policy

This policy changes only through a Class G pull request ([PR governance policy](PR_GOVERNANCE_POLICY.md)). Re-read it before the first release and after any change to `release.yml`.
