# GitHub settings checklist

Files in the repository do not enable these controls. Each item is a manual setting for the repository owner. Record the date and the person who verified each item in an issue or pull request. Status at the time of writing: **not verified as enabled**, except the items listed under "Verified on 2026-12-02" below.

Plan dependency: while the repository was private on a free personal account, GitHub reported that rulesets require GitHub Pro or a public repository (visibility: see [GOVERNANCE.md](../GOVERNANCE.md)). Rulesets and branch protection can now be configured. They are not configured yet (items 4 to 6, 10 and 18 are open). Required check names must be taken from a workflow run that has actually executed, so configure item 4 after the first CI run.

| # | Setting | Recommended value | Why | Verify |
|---|---|---|---|---|
| 1 | Account security (owner) | Two-factor authentication with a passkey or hardware key; recovery codes stored offline; verified primary email | Account takeover defeats every other control | Settings > Password and authentication |
| 2 | Commit signing | Upload the signing key (GPG or SSH); keep signing on locally | Shows commits as Verified; does not prove legal identity | A commit page shows "Verified" |
| 3 | Visibility | Public only after explicit owner approval and the pre-publication checklist | Publication is hard to reverse | Settings > General |
| 4 | Ruleset for `main` | Require pull request; 1 approval; require code-owner review; dismiss stale approvals; require conversation resolution; require status check `CI success` and `DCO`; block force pushes and deletion; require branch up to date | Keeps `main` reviewable and unchanged by direct pushes | Settings > Rules; try a direct push from a non-admin account |
| 5 | Solo-maintainer bypass | Add the owner as the only bypass actor, "pull request only" mode; use only for recovery and log each use | With one maintainer a required approval cannot be given on the owner's own pull requests | Ruleset bypass list shows one actor |
| 6 | Tag ruleset | Restrict creation of `v*` tags to the owner; block deletion and updates | Prevents unauthorized releases | Settings > Rules |
| 7 | Actions permissions | Allow GitHub-owned and verified-creator actions only; require actions pinned to full SHA if the option is available | Limits supply-chain exposure | Settings > Actions > General |
| 8 | Workflow token | Default `GITHUB_TOKEN` permissions: read-only; disable "allow Actions to create and approve pull requests" | Least privilege | Settings > Actions > General |
| 9 | Fork pull requests | Require approval for first-time contributors (or all outside collaborators) before workflows run | Stops abuse of CI by drive-by pull requests | Settings > Actions > General |
| 10 | Environment `release` | Create before the first tag; required reviewers = owner; deployment branches and tags restricted to `v*` | The release workflow references it; an environment created implicitly has no protection. Not configured: 0 environments on 2026-12-02 (see the [release security policy](../security/RELEASE_SECURITY_POLICY.md#the-release-environment-configured-required-and-verified)) | Settings > Environments |
| 11 | Private vulnerability reporting | Enable | Required by SECURITY.md | Security tab shows the report form |
| 12 | Secret scanning and push protection | Enable (free for public repositories) | Blocks credential commits | Settings > Code security |
| 13 | Dependency graph, Dependabot alerts and updates | Enable; `dependabot.yml` is already in the repository | Advisory visibility; dependency review needs the graph | Settings > Code security |
| 14 | Code scanning | Enable CodeQL default setup or keep the workflow; not both | Avoid duplicate scans | Security > Code scanning |
| 15 | Issues and Discussions | Enable Issues; enable Discussions only when someone will answer them | Matches issue template links | Settings > General |
| 16 | Merge options | Squash or rebase merge; disallow merge commits if linear history is wanted; delete head branches on merge | Readable history | Settings > General |
| 17 | Release attestations | Public repository (or a plan that supports them) | The release workflow's provenance step needs it | Release shows attestation; `gh attestation verify <file> --repo sachinkpal/meaningproof` |
| 18 | Protected release reviewers | Owner only | No contributor can publish | Environment settings |
| 19 | Label taxonomy | `type:*`, `area:*`, `priority:*`, `status:*`, `good first issue`, `help wanted`, `community contribution`; every label named in `.github/ISSUE_TEMPLATE/*.yml` must exist (see the community guide) | Triage and issue forms depend on them | Settings > Labels |
| 20 | Discussions and the issue template link | Either enable Discussions or remove the Discussions contact link from `.github/ISSUE_TEMPLATE/config.yml`; Discussions are disabled on 2026-12-02 | The contact link is broken otherwise | Issue chooser page |
| 21 | Repository description and topics | Description must not claim a published protocol while none exists; add topics deliberately | Public statements must match the README | Repository home page |
| 22 | Require actions pinned to full SHA; allowed actions set to selected | Enable after confirming current pins pass | Prevents unpinned actions entering through a pull request | Settings > Actions > General |
| 23 | GitHub Discussions | Founder decision. If enabled, start with Announcements, Technical questions, Ideas and proposals, Research and use cases; categories are created in the web interface, not through the API | Questions have a place; the issue tracker stays for work | Settings > General, Discussions tab |
| 24 | Project board | Created in the web interface, or with a token that has the `project` scope; public items only; columns Backlog, Ready, In Progress, In Review, Done | Contributors can see what is ready to work on | Projects tab |

CODEOWNERS (`.github/CODEOWNERS`) requests review automatically; it becomes mandatory only with item 4.

## Verified on 2026-12-02 (GitHub API reads)

- Item 8: default workflow token permission is read-only; Actions cannot approve pull requests.
- Item 9: approval required for all external contributors.
- Item 11: private vulnerability reporting enabled.
- Item 12: secret scanning and push protection enabled.
- Item 13: Dependabot security updates enabled (dependency graph and alerts: not verified, the token lacks a required scope).
- Items 4 and 5: two rulesets are active on the default branch (changed 2026-12-02). `main-checks` (id 28581291) blocks deletion and non-fast-forward updates and requires the status checks `CI success`, `Dependency advisories (cargo-audit)`, `Licenses, sources and bans (cargo-deny)` and `Dependency review` (GitHub Actions app); it has **no bypass actor**. `main-protection` (id 28565700) requires a pull request with 1 approval, code-owner review, dismissal of stale approvals, resolved conversations and squash merge; the repository admin role is its only bypass actor, in pull-request-only mode, so the maintainer can merge their own pull request without an approval but cannot merge with a failing required check or push directly. Verified by reading both rulesets, the rules GitHub applies to `main`, `current_user_can_bypass` (`never` and `pull_requests_only`) and a direct push, which GitHub rejected. Not part of the rulesets: CodeQL (`Analyze (rust)`), because its behavior on pull requests from forks is unverified, and the branch-up-to-date requirement.
- Item 16 (partly): the ruleset allows squash merge only for pull requests into `main`. "Delete head branches after merge" was enabled on 2026-12-02 (read back through the API: `delete_branch_on_merge: true`). The repository-level merge-commit and rebase options are unchanged.
- Item 19: label taxonomy applied on 2026-12-02: six existing labels renamed (`bug` to `type:bug`, `enhancement` to `type:feature`, `documentation` to `type:documentation`, `test-case` to `type:testing`, `protocol` to `area:protocol`, `needs-triage` to `status:triage`) and 18 created; 31 labels read back through the API. Until the pull request carrying the updated issue forms is merged, the forms on `main` name the old label names and would create issues without labels.
- Item 20: the Discussions contact link was removed from `.github/ISSUE_TEMPLATE/config.yml` instead of enabling Discussions (Discussions remain disabled).
- Items 6, 7, 10, 14, 18, 21, 22: confirmed not configured or not matching the recommendation (no tag ruleset, 0 tags, 0 environments, allowed actions "all", code scanning default setup not configured, merge commits allowed at repository level). See [the audit](../security/CI_CD_FORENSIC_AUDIT.md).

Not verified: the other items. No workflow run result could be read through the API on 2026-12-02.

## Emergency path

The owner keeps repository admin access and the bypass in item 5 for recovery (for example a broken required check). Every use is recorded in an issue. Admin credentials, signing keys and recovery codes never go into the repository.
