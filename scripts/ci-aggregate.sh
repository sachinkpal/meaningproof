#!/bin/sh
# Decides the result of the CI success check from the results of the jobs it
# depends on. lint, test and msrv must have succeeded. dco runs only for pull
# requests: it must succeed there, and may be skipped for any other event.
# Failed, cancelled, abandoned, empty or unknown results never pass.
# Tests: scripts/test-scripts.sh
set -eu

event="${1:?usage: ci-aggregate.sh <event> <lint> <test> <msrv> <dco>}"
lint="${2?missing lint result}"
test_result="${3?missing test result}"
msrv="${4?missing msrv result}"
dco="${5?missing dco result}"

bad=0
require_success() {
  if [ "$2" != "success" ]; then
    echo "Required job '$1' finished with: ${2:-<empty>}" >&2
    bad=1
  fi
}

require_success lint "$lint"
require_success test "$test_result"
require_success msrv "$msrv"

case "$event" in
  pull_request) require_success dco "$dco" ;;
  "") echo "The event name is empty; refusing to pass." >&2; bad=1 ;;
  *)
    if [ "$dco" != "success" ] && [ "$dco" != "skipped" ]; then
      echo "Job 'dco' finished with: ${dco:-<empty>}" >&2
      bad=1
    fi
    ;;
esac

if [ "$bad" -ne 0 ]; then
  exit 1
fi
echo "All required jobs passed for the '$event' event."
