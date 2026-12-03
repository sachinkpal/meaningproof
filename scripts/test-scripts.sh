#!/bin/sh
# Tests for the shell scripts used by the workflows: check-dco.sh,
# check-release-tag.sh, ci-aggregate.sh and check-readme-quickstart.sh. POSIX sh and git only.
# Run from anywhere: sh scripts/test-scripts.sh
set -u

here="$(cd "$(dirname "$0")" && pwd)"
failures=0
checks=0

# expect <expected-exit> <description> <command...>
expect() {
  want="$1"; desc="$2"; shift 2
  checks=$((checks + 1))
  "$@" >/dev/null 2>&1
  got=$?
  if [ "$want" = "zero" ]; then
    [ "$got" -eq 0 ] && return 0
  else
    [ "$got" -ne 0 ] && return 0
  fi
  echo "FAIL: $desc (exit $got, wanted $want)"
  failures=$((failures + 1))
}

# A missing script exits non-zero and would make every "nonzero" check pass.
for name in check-release-tag.sh ci-aggregate.sh check-dco.sh check-readme-quickstart.sh; do
  if [ ! -f "$here/$name" ]; then
    echo "FAIL: scripts/$name does not exist"
    failures=$((failures + 1))
  fi
done

# ---- check-release-tag.sh: policy is vX.Y.Z, vX.Y.Z-alpha.N or vX.Y.Z-beta.N
tag="$here/check-release-tag.sh"
expect zero "v0.1.0" sh "$tag" v0.1.0 0.1.0
expect zero "v1.2.3" sh "$tag" v1.2.3 1.2.3
expect zero "v10.20.30" sh "$tag" v10.20.30 10.20.30
expect zero "v1.2.3-alpha.1" sh "$tag" v1.2.3-alpha.1 1.2.3-alpha.1
expect zero "v1.2.3-beta.2" sh "$tag" v1.2.3-beta.2 1.2.3-beta.2
expect nonzero "v1.2.3-rc.1 is not in the policy" sh "$tag" v1.2.3-rc.1 1.2.3-rc.1
expect nonzero "v1.2 has no patch" sh "$tag" v1.2 1.2
expect nonzero "v1.2.3abc" sh "$tag" v1.2.3abc 1.2.3abc
expect nonzero "v1.2.3.4" sh "$tag" v1.2.3.4 1.2.3.4
expect nonzero "leading zero v01.2.3" sh "$tag" v01.2.3 01.2.3
expect nonzero "leading zero v1.02.3" sh "$tag" v1.02.3 1.02.3
expect nonzero "v1.2.3-alpha has no number" sh "$tag" v1.2.3-alpha 1.2.3-alpha
expect nonzero "v1.2.3-alpha.0" sh "$tag" v1.2.3-alpha.0 1.2.3-alpha.0
expect nonzero "v1.2.3-alpha.01" sh "$tag" v1.2.3-alpha.01 1.2.3-alpha.01
expect nonzero "v1.2.3- trailing dash" sh "$tag" v1.2.3- 1.2.3-
expect nonzero "uppercase V1.2.3" sh "$tag" V1.2.3 1.2.3
expect nonzero "no v prefix" sh "$tag" 1.2.3 1.2.3
expect nonzero "empty tag" sh "$tag" "" 1.2.3
expect nonzero "tag with a space" sh "$tag" "v1.2.3 " 1.2.3
expect nonzero "tag with a path" sh "$tag" "v1.2.3/../x" 1.2.3
expect nonzero "tag does not match the workspace version" sh "$tag" v1.2.4 1.2.3
expect nonzero "pre-release tag but release version" sh "$tag" v1.2.3-alpha.1 1.2.3
expect nonzero "empty workspace version" sh "$tag" v1.2.3 ""
expect nonzero "missing arguments" sh "$tag"

# ---- ci-aggregate.sh <event> <lint> <test> <msrv> <dco>
agg="$here/ci-aggregate.sh"
expect zero "pull request, all success" sh "$agg" pull_request success success success success
expect nonzero "pull request, dco skipped" sh "$agg" pull_request success success success skipped
expect nonzero "pull request, lint skipped" sh "$agg" pull_request skipped success success success
expect zero "push, dco skipped" sh "$agg" push success success success skipped
expect zero "schedule, dco skipped" sh "$agg" schedule success success success skipped
expect zero "workflow_dispatch, dco skipped" sh "$agg" workflow_dispatch success success success skipped
expect nonzero "push, test skipped" sh "$agg" push success skipped success skipped
expect nonzero "push, msrv skipped" sh "$agg" push success success skipped skipped
expect nonzero "push, lint failure" sh "$agg" push failure success success skipped
expect nonzero "push, test cancelled" sh "$agg" push success cancelled success skipped
expect nonzero "pull request, msrv failure" sh "$agg" pull_request success success failure success
expect nonzero "pull request, dco cancelled" sh "$agg" pull_request success success success cancelled
expect nonzero "unknown result value" sh "$agg" push success abandoned success skipped
expect nonzero "empty result is not success" sh "$agg" push success "" success skipped
expect nonzero "empty event" sh "$agg" "" success success success skipped
expect nonzero "missing arguments" sh "$agg" push success

# ---- check-dco.sh <base> <head> in a throwaway repository
dco="$here/check-dco.sh"
tmp="$(mktemp -d)"
trap 'rm -rf "$tmp"' EXIT
cd "$tmp" || exit 2
export GIT_CONFIG_GLOBAL=/dev/null GIT_CONFIG_SYSTEM=/dev/null
git init -q .
git config user.name "Test Author"
git config user.email "author@example.com"
git config commit.gpgsign false

commit() { # commit <message>
  echo "$1" >> file
  git add file
  git commit -q -m "$1"
}

commit "history before the range, unsigned"
base="$(git rev-parse HEAD)"

commit "signed

Signed-off-by: Test Author <author@example.com>"
expect zero "signed commit" sh "$dco" "$base" HEAD

commit "unsigned"
expect nonzero "unsigned commit in range" sh "$dco" "$base" HEAD

git reset -q --hard "$base"
commit "malformed

Signed-off-by: Test Author"
expect nonzero "sign-off without an email" sh "$dco" "$base" HEAD

git reset -q --hard "$base"
commit "malformed

Signed-off-by: <author@example.com>"
expect nonzero "sign-off without a name" sh "$dco" "$base" HEAD

git reset -q --hard "$base"
commit "malformed

Signed-off-by: Test Author <not-an-email>"
expect nonzero "sign-off whose email has no at sign" sh "$dco" "$base" HEAD

git reset -q --hard "$base"
printf 'with CRLF\n\nSigned-off-by: Test Author <author@example.com>\r\n' > "$tmp/msg"
echo crlf >> file; git add file; git commit -q -F "$tmp/msg"
expect zero "sign-off line ending in CRLF" sh "$dco" "$base" HEAD

git reset -q --hard "$base"
commit "signed

Signed-off-by: Test Author <author@example.com>"
commit "second commit, unsigned"
expect nonzero "one signed and one unsigned commit" sh "$dco" "$base" HEAD

# A merge commit has no sign-off of its own and is not checked; its parents are.
git reset -q --hard "$base"
git checkout -q -b side
commit "side branch, signed

Signed-off-by: Test Author <author@example.com>"
git checkout -q -
commit "main branch, signed

Signed-off-by: Test Author <author@example.com>"
git merge -q --no-ff side -m "merge without a sign-off" >/dev/null 2>&1
expect zero "merge commit without sign-off, parents signed" sh "$dco" "$base" HEAD

# Failing to list the range must never pass.
expect nonzero "unknown base revision" sh "$dco" deadbeefdeadbeefdeadbeefdeadbeefdeadbeef HEAD
expect nonzero "unknown head revision" sh "$dco" "$base" deadbeefdeadbeefdeadbeefdeadbeefdeadbeef
expect nonzero "missing arguments" sh "$dco"

# Older history outside the range is not judged.
git reset -q --hard "$base"
commit "signed

Signed-off-by: Test Author <author@example.com>"
expect zero "unsigned history before the base is ignored" sh "$dco" "$base" HEAD

# ---- check-readme-quickstart.sh <readme>, with throwaway READMEs
qs="$here/check-readme-quickstart.sh"
qdir="$tmp/quickstart"   # inside the throwaway directory removed by the trap above
mkdir -p "$qdir"
good_readme() {
  printf '# T\n\n## Try it\n\n```sh\n%s\n```\n\n## Next\n' "$1" > "$qdir/README.md"
}
PROMISE='echo "{ \"outcome\": \"FAIL\" }"; echo "net-weight VALUE_MISMATCH"; echo "exit code: 1"'
good_readme "$PROMISE"
expect zero "a README whose block gives the promised result passes" sh "$qs" "$qdir/README.md"
good_readme 'echo "{ \"outcome\": \"PASS\" }"; echo "net-weight VALUE_MISMATCH"; echo "exit code: 1"'
expect nonzero "a block whose outcome is not FAIL fails" sh "$qs" "$qdir/README.md"
good_readme 'echo "{ \"outcome\": \"FAIL\" }"; echo "net-weight VALUE_MISMATCH"; echo "exit code: 0"'
expect nonzero "a block with another exit code fails" sh "$qs" "$qdir/README.md"
good_readme 'echo "{ \"outcome\": \"FAIL\" }"; echo "VALUE_MISMATCH"; echo "exit code: 1"'
expect nonzero "a block that no longer mentions the rule fails" sh "$qs" "$qdir/README.md"
good_readme 'nonexistent-command-for-the-test'
expect nonzero "a block whose command does not exist fails" sh "$qs" "$qdir/README.md"
printf '# T\n\n## Other\n\n```sh\n%s\n```\n' "$PROMISE" > "$qdir/README.md"
expect nonzero "a README without a Try it section fails" sh "$qs" "$qdir/README.md"
printf '# T\n\n## Try it\n\nNo code here.\n\n## Next\n\n```sh\n%s\n```\n' "$PROMISE" > "$qdir/README.md"
expect nonzero "a block outside the Try it section is not used" sh "$qs" "$qdir/README.md"
expect nonzero "a missing README fails" sh "$qs" "$qdir/missing.md"

echo "$checks checks, $failures failed"
[ "$failures" -eq 0 ]
