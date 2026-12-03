#!/bin/sh
# Runs the quick start of the README exactly as written, on a clean checkout, and
# checks the result the README promises: the unconverted net weight example must
# report FAIL with VALUE_MISMATCH for the rule net-weight, and the exit code 1.
#
# It takes the first ```sh block under the heading "## Try it" and runs it from the
# current directory (the repository root). If someone edits the README so that the
# commands no longer work, or the promised result changes, this fails.
#
# This tests that the commands work on a clean machine. It does not test that the
# README is easy to follow; only a person can judge that.
# Tests: scripts/test-scripts.sh
set -eu

readme="${1:-README.md}"
[ -f "$readme" ] || { echo "No such file: $readme" >&2; exit 1; }

block="$(awk '
  /^## Try it/ { in_section = 1; next }
  in_section && /^## / { exit }
  in_section && /^```sh/ { in_block = 1; next }
  in_block && /^```/ { exit }
  in_block { print }
' "$readme")"

if [ -z "$block" ]; then
  echo "No sh code block found under '## Try it' in $readme" >&2
  exit 1
fi

echo "Running the README quick start:"
echo "$block" | sed 's/^/    /'
echo

# The example is expected to FAIL, so the block is run without 'set -e' semantics
# of its own commands; its last line prints the exit code of the tool.
output="$(sh -c "$block" 2>&1)" || true
echo "$output"
echo

missing=0
expect_in_output() {
  if ! printf '%s\n' "$output" | grep -q -- "$1"; then
    echo "The README promises '$1' but the output does not contain it." >&2
    missing=1
  fi
}
expect_in_output '"outcome": "FAIL"'
expect_in_output 'VALUE_MISMATCH'
expect_in_output 'net-weight'
expect_in_output 'exit code: 1'

if [ "$missing" -ne 0 ]; then
  exit 1
fi
echo "The README quick start works and gives the result it promises."
