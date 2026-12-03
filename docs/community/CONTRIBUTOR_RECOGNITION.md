# Contributor recognition

How contributions are credited. The rule is simple: credit is accurate, public and tied to what was actually done. The project makes no offer of payment, employment, equity, grants or titles.

## What is recognized

| Contribution | How it is credited |
|---|---|
| Code, tests and fixtures | The author's name stays on the commit in the Git history. The `Signed-off-by` line records the contributor's own statement. |
| Documentation | Same as code. |
| Test cases and challenges accepted from the [testing program](TESTING_PROGRAM.md) or the [challenges](VERIFICATION_CHALLENGES.md) | Named in the case file and in the release notes for the release that includes them. |
| Reviews and expected-result reviews | Named in the release notes. A review that changes a rule or a test expectation is also named in the pull request that makes the change. |
| Research and standards analyses | Named in the document, in a line that says who wrote it and when. |
| A disagreement that proves a documented behavior wrong | Named in the changelog entry that records the fix. |
| An independent implementation | Listed in the documentation under "Independent implementations" once it passes the shared test vectors (which do not exist yet). Listing states what was tested and by whom. It is not a certification or an endorsement. |
| Significant technical contributions over time | Mentioned in release notes with a short description of the work. |

## Where credit appears

- The Git history and GitHub's contributor graph. The history is never rewritten to add or remove credit.
- `CHANGELOG.md` and the release notes: a line such as "Thanks to @handle for ...", only for a contribution that is in the release.
- The file or document the person wrote, where a byline is useful.

There is no file listing contributors by name today, because there are no outside contributors yet. A contributors file is added only when it would list real contributions, and it is generated from the history rather than typed by hand.

## What is not offered

- Money, jobs, equity, grants, bounties or other compensation.
- Titles. Maintainer authority is not an award: maintainers are appointed by the founder in a public note, as set out in [GOVERNANCE.md](../../GOVERNANCE.md). There are no honorary maintainers.
- Endorsements or testimonials written on someone's behalf.

## Rules

- Credit is never invented, inflated or backdated. If a name or handle is wrong, tell the maintainer and it is corrected in the documents. The Git history is not rewritten.
- A contributor can ask not to be named. The maintainer then omits the name from release notes and documents, and the Git history keeps the commit author as it was committed.
- Automated tools are not credited as authors. The human contributor who reviewed and submitted the change is the author and is responsible for it.
- Credit for security reports follows the disclosure agreed with the reporter in [SECURITY.md](../../SECURITY.md).
