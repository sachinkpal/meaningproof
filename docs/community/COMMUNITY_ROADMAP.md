# Community roadmap

A 90-day plan for building the community in the open. It has no calendar dates: day 1 is the day the founder approves phase 1. Every step that is visible outside the repository (enabling Discussions, publishing issues, announcing anything, contacting a community) needs the founder's approval first. Nothing here is a promise of growth, and success is not measured by attention ([metrics](COMMUNITY_METRICS.md)).

## Where things stand

| Item | State |
|---|---|
| Issue forms (bug, feature, protocol or research, verification case, documentation, integration) and the security link | Written |
| Label taxonomy | Applied on GitHub on 2026-12-02 (31 labels) |
| Contributor journey, RFC process, recognition, metrics, this roadmap | Written |
| Good first issues | Published as GitHub issues with the label `good first issue` ([how to choose one](GOOD_FIRST_ISSUES.md)) |
| Three verification challenges with fixtures and tests | Prepared, not announced ([challenges](VERIFICATION_CHALLENGES.md)) |
| GitHub Discussions | Disabled. Needs a founder decision |
| Project board | Not created. Needs a token with the `project` scope, or the web interface |
| Outreach and welcome drafts | Local drafts for the founder; not in this repository |
| Outside contributors | None |

## Phase 1: foundation (days 1 to 30)

1. Merge the documentation and templates (pull request, normal review).
2. Decide on Discussions. Recommended categories, kept few because there is no community yet to fill many: Announcements (maintainer only), Technical questions, Ideas and proposals (includes architecture and protocol), Research and use cases. Add "Community showcase" only when there is something to show. Discussion categories cannot be created through the GitHub API; they are set up in the web interface.
3. Publish the six good first issues, one at a time, and be ready to review the pull requests that follow. A published issue is a promise of attention; do not publish more than can be reviewed.
4. Create the project board (columns: Backlog, Ready, In Progress, In Review, Done) with public items only. No founder tasks, no confidential research, no commercial information.
5. Finish the pending settings from the [checklist](../governance/GITHUB_SETTINGS_CHECKLIST.md).

Check at day 30: the templates work on a fork, someone other than the maintainer can build and run the tests from the contributor journey alone, and no private information is published.

## Phase 2: discovery (days 31 to 60)

Make the project findable by the people it could help, in a way each community accepts.

- Candidate communities: Rust developers, data engineering, open-source forums, academic and research groups, supply-chain technology and enterprise integration.
- Read each community's rules before posting; many forbid or limit self-promotion. Post once, in the right place, in the community's own style, with something concrete to try (the example and the three challenges). No mass messaging, no repeated posts, no unsolicited direct messages.
- Say what the project is and is not: experimental alpha, one maintainer, no known users, the need is a hypothesis. Ask for criticism.
- No claims of adoption, endorsement or partnership. None exist.
- Drafts are prepared for the founder and kept outside the repository; nothing is posted without approval.

Check at day 60: report who arrived and what they did, from the [metrics](COMMUNITY_METRICS.md), including when the number is zero.

## Phase 3: participation (days 61 to 90)

- Announce the verification challenges and handle the disagreements they surface.
- Run the first RFC discussions if proposals arrive, following the [RFC process](RFC_PROCESS.md).
- Seek independent review of the rule semantics. This is the largest open gap.
- Show contributions that exist, with permission. Do not invent them.

## After day 90: adoption evidence

These depend on outside people and on work that does not exist yet, so no schedule is given.

- Integration experiments: someone connects a pipeline or tool and writes it up.
- An independent implementation. It needs a written specification and shared test vectors first, which are planned in the [roadmap](../ROADMAP.md) only if validation supports them.
- Reproducible use cases from real practice, sanitized.
- Community-reviewed improvements to rules and documentation.

## Project board

| Column | Meaning |
|---|---|
| Backlog | Accepted idea, not yet scoped |
| Ready | Scoped, labelled `status:accepted`, can be picked up |
| In Progress | Someone is working on it (`status:in-progress`) |
| In Review | A pull request is open (`status:needs-review`) |
| Done | Merged or closed with a reason |

## Automation evaluated

The goal is to use features GitHub already has and to avoid bots. Workflows must keep read-only tokens and must not run contributor code with privileges.

| Candidate | Decision | Reason |
|---|---|---|
| Issue labels | Done with issue forms | The forms apply `type:` and `status:triage` without any workflow |
| Pull request labels by path | Not now | Labelling pull requests from forks needs a privileged trigger, which the project avoids ([contribution security](../security/CONTRIBUTION_SECURITY_STANDARD.md)). The maintainer labels by hand |
| Welcome message for first-time contributors | Not now | The pull request template and the journey already say what happens; a bot adds permissions for little value |
| Stale issue handling | Not now | There are no issues. Revisit when stale items cause real noise; use a GitHub-owned action pinned by commit SHA with minimal permissions |
| Pull request status | Already provided | Required checks and the template |
| Release notes | At the first release | GitHub's generated release notes with categories from the labels, reviewed by the maintainer before publishing |
| Contributor acknowledgements | Later | Generated from the Git history when there are outside contributors |
| Discussion organization | Manual | A handful of categories |
| Project board updates | Built-in project workflows, when the board exists | No third-party bot |
| Automatic approval or merging | Never | Sensitive changes need a human reviewer |

No workflow was added by this plan, so the passing CI is unchanged.

## Founder decisions needed

1. Enable Discussions, and with which categories.
2. Publish the good first issues, and when.
3. Create the project board (a token with the `project` scope, or the web interface).
4. Announce the challenges.
5. Approve any outreach, community by community.
6. Whether the contributor recognition policy is accepted as written.
