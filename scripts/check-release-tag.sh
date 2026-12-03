#!/bin/sh
# Validates a release tag against the release version policy and the workspace
# version. Policy: vMAJOR.MINOR.PATCH, or vMAJOR.MINOR.PATCH-alpha.N or
# -beta.N, with numbers written without leading zeros and N at least 1.
# The tag filter in release.yml is only a coarse glob; this check decides.
# Tests: scripts/test-scripts.sh
set -eu

tag="${1:?usage: check-release-tag.sh <tag> <workspace-version>}"
declared="${2-}"

pattern='^v(0|[1-9][0-9]*)\.(0|[1-9][0-9]*)\.(0|[1-9][0-9]*)(-(alpha|beta)\.[1-9][0-9]*)?$'
if ! printf '%s\n' "$tag" | grep -Eq "$pattern"; then
  echo "Tag '$tag' does not follow the release policy (vX.Y.Z, vX.Y.Z-alpha.N or vX.Y.Z-beta.N)." >&2
  exit 1
fi
if [ -z "$declared" ]; then
  echo "The workspace version is empty; refusing to pass." >&2
  exit 1
fi
if [ "${tag#v}" != "$declared" ]; then
  echo "Tag '$tag' does not match the workspace version '$declared'." >&2
  exit 1
fi
echo "Tag $tag matches the release policy and the workspace version."
