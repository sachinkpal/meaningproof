# Release Policy

## Authorization

No tag, public release, package publication or change of repository visibility occurs without explicit authorization from the repository owner. Repository visibility is recorded in [GOVERNANCE.md](GOVERNANCE.md); no release, tag or package exists.

## Release-readiness checklist

Before any release, each item must be verified and recorded in a release-readiness report:

1. All component versions validated against [VERSIONING.md](../VERSIONING.md) and the registry.
2. Schema and API compatibility verified against the previous version.
3. Required tests and validation executed, with results reported as passed, failed, skipped or not executed.
4. Documentation reviewed and consistent with actual implementation status.
5. Each affected component's `CHANGELOG.md` updated.
6. Security review completed and no unresolved critical vulnerabilities.
7. Licensing and dependency licenses reviewed.
8. Release notes written and version identifier confirmed immutable.

## Release process (designed; not yet exercised)

Defined by `.github/workflows/release.yml`. No release has been made, and the workflow has not been run.

1. The owner merges the version bump and changelog through a pull request, then pushes a signed tag. Tag creation is meant to be restricted to the owner by a repository tag ruleset, which is not configured yet.
2. The workflow's `verify` job checks the tag with `scripts/check-release-tag.sh` and that the tagged commit is on `main`, then runs the tests. Every later job needs `verify`, so a tag that fails the checks produces no build and no release.
3. It builds Linux and macOS binaries, writes SHA-256 checksums and requests build provenance attestations, then creates a **draft** release. The `release` environment pauses the publishing job until the owner approves.
4. The owner verifies the artifacts and publishes the draft manually.

Verification by a user: `shasum -a 256 -c SHA256SUMS` and, for public repositories, `gh attestation verify <file> --repo sachinkpal/meaningproof`. A provenance attestation shows which workflow built the file; it is not a claim of SLSA compliance or of reproducible builds, and no reproducibility test has been run. An SBOM is not generated yet. Windows binaries are not built or tested.
