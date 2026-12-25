#!/bin/sh
# check_ci_limits.sh: every workflow that a pull request or a push starts ends within two minutes.
#
# In such a workflow each job sets timeout-minutes to 1 or 2, waits for no other job (needs) and calls no reusable
# workflow, so the run as a whole ends within two minutes of its runners' start. Longer checks belong in a workflow
# that starts on a schedule or by hand. No workflow of any kind names a macOS runner.
#
# Usage: sh ci/check_ci_limits.sh              checks .github/workflows/*.yml and *.yaml
#        sh ci/check_ci_limits.sh --self-test  judges known-good and known-bad workflows
# Exit: 0 every workflow passes; 1 a finding; 2 a usage error or no workflow to read.
set -eu

# judge NAME: read one workflow on standard input and print its findings; exit 1 when there is one.
judge() {
	awk -v name="$1" '
		function report(text) { print name ": " text; bad = 1 }
		# The trigger may follow the jobs, so the findings of a job wait until the whole file is read.
		function hold(text) { held[++holds] = text }
		function close_job() {
			if (job == "") return
			if (limit == "") hold("job " job " sets no timeout-minutes of its own")
			else if (limit !~ /^[12]$/) hold("job " job " may run " limit " minutes")
			if (waits) hold("job " job " waits for another job (needs)")
			if (calls) hold("job " job " calls a reusable workflow")
			job = ""
		}
		{ sub(/\r$/, "") }
		/^[ \t]*(#|$)/ { next }
		tolower($0) ~ /macos/ { report("line " NR " names macOS") }
		/^[^ \t]/ {
			close_job()
			section = tolower($0)
			sub(/[ \t]*:.*/, "", section)
			gsub(/["\047]/, "", section)
			# YAML 1.1 reads the bare key on as the boolean true.
			if (section == "true") section = "on"
			if (section == "on") triggers = 1
			if (section == "on" && $0 ~ /(push|pull_request|pull_request_target|merge_group)/) fast = 1
			next
		}
		section == "on" && /^ +(- +)?["\047]?(push|pull_request|pull_request_target|merge_group)["\047]?([ \t]*:|[ \t]*$)/ { fast = 1 }
		section == "jobs" && /^  [^ ]/ {
			close_job()
			job = $1
			sub(/:.*/, "", job)
			limit = ""; waits = 0; calls = 0; count++
			next
		}
		section == "jobs" && /^    timeout-minutes:/ { limit = $2; gsub(/["\047]/, "", limit) }
		section == "jobs" && /^    needs:/ { waits = 1 }
		section == "jobs" && /^    uses:/ { calls = 1 }
		END {
			close_job()
			if (!triggers) report("holds no trigger this check can read")
			if (!count) report("holds no job this check can read")
			if (fast) for (i = 1; i <= holds; i++) report(held[i])
			exit bad
		}'
}

self_test() {
	failed=0
	total=0
	# expect WANT LABEL WORKFLOW: WANT is pass or fail.
	expect() {
		total=$((total + 1))
		got=pass
		printf '%s\n' "$3" | judge "$2" >/dev/null || got=fail
		[ "$got" = "$1" ] || { echo "self-test: $2 gives $got, expected $1" >&2; failed=1; }
	}
	steps='    runs-on: ubuntu-24.04
    steps: []'
	expect pass "two short jobs" "on:
  pull_request:
jobs:
  a:
    timeout-minutes: 2
$steps
  b:
    timeout-minutes: 1
$steps"
	expect pass "a long nightly job" "on:
  schedule:
    - cron: '0 1 * * *'
  workflow_dispatch:
jobs:
  a:
    needs: b
    timeout-minutes: 90
$steps"
	expect fail "a job of three minutes" "on:
  push:
jobs:
  a:
    timeout-minutes: 3
$steps"
	expect fail "a job without a limit" "on: [push]
jobs:
  a:
$steps"
	expect fail "a limit on a step alone" "on:
  - pull_request
jobs:
  a:
    runs-on: ubuntu-24.04
    steps:
      - run: true
        timeout-minutes: 2"
	expect fail "the last of two jobs without a limit" "on: pull_request
jobs:
  a:
    timeout-minutes: 2
$steps
  b:
$steps"
	expect fail "a chain of two jobs" "on:
  pull_request:
jobs:
  a:
    timeout-minutes: 1
$steps
  b:
    needs: a
    timeout-minutes: 1
$steps"
	expect fail "a reusable workflow" "on:
  pull_request:
jobs:
  a:
    timeout-minutes: 2
    uses: ./.github/workflows/long.yml"
	expect fail "an expression as the limit" "on:
  pull_request:
jobs:
  a:
    timeout-minutes: \${{ matrix.limit }}
$steps"
	expect fail "a macOS runner in a nightly" "on:
  schedule:
    - cron: '0 1 * * *'
jobs:
  a:
    runs-on: macos-26
    steps: []"
	expect fail "jobs before the trigger" "jobs:
  a:
$steps
on:
  pull_request:"
	expect fail "the trigger key read as a boolean" "true:
  push:
jobs:
  a:
$steps"
	expect fail "a quoted trigger" "\"on\":
  'pull_request':
jobs:
  a:
$steps"
	expect pass "a quoted limit" "on:
  pull_request:
jobs:
  a:
    timeout-minutes: '2'
$steps"
	expect fail "a workflow without a trigger" "jobs:
  a:
    timeout-minutes: 2
$steps"
	expect fail "an empty file" ""
	[ "$failed" -eq 0 ] || return 1
	echo "check_ci_limits: self-test, $total of $total cases pass"
}

case ${1-} in
--self-test) self_test; exit ;;
'') ;;
*) echo "usage: check_ci_limits.sh [--self-test]" >&2; exit 2 ;;
esac

status=0
seen=0
for file in .github/workflows/*.yml .github/workflows/*.yaml; do
	[ -f "$file" ] || continue
	seen=$((seen + 1))
	judge "$file" <"$file" || status=1
done
[ "$seen" -gt 0 ] || { echo "check_ci_limits: .github/workflows holds no workflow" >&2; exit 2; }
[ "$status" -ne 0 ] || echo "check_ci_limits: $seen workflows pass"
exit "$status"
