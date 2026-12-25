#!/bin/sh
# nightly_gate.sh: hold a pull request while the scheduled checks on main are red or have stopped.
#
# A pull request runs the checks that end within two minutes (.github/workflows/pr.yml); the longer ones run in ci.yml
# on a schedule. The newest ci.yml run on main with a verdict decides, and a verdict older than three days means that
# the schedule no longer runs. A pull request whose own head is green in a dispatched ci.yml run passes, so the repair
# of a red main can merge: gh workflow run ci.yml --ref BRANCH -f full=true. The run-name of ci.yml states the scope of
# a run, and a partial run, which covers what differs from main, clears nothing.
#
# The nightly run skips the benchmarks and the unsafe survey, so it cannot clear a red Monday run or a red dispatch,
# which cover both: the newest of those must be green too, and at most eight days old.
#
# Usage: REPOSITORY=OWNER/NAME HEAD_SHA=SHA sh ci/nightly_gate.sh
#        sh ci/nightly_gate.sh --self-test
# NIGHTLY_GATE_GH names the gh command (the self-test sets a stub).
# Exit: 0 the pull request may merge; 1 main is red or stale, or a read failed; 2 a usage error.
set -eu

# runs QUERY: TIME CONCLUSION SHA SCOPE of the completed runs with a verdict, newest first.
runs() {
	"${NIGHTLY_GATE_GH:-gh}" api "repos/$REPOSITORY/actions/workflows/ci.yml/runs?$1&status=completed&per_page=50" \
		--jq '.workflow_runs[] | select(.conclusion != "cancelled" and .conclusion != "skipped") | "\(.created_at) \(.conclusion) \(.head_sha) \({"ci nightly": "nightly", "ci partial": "partial"}[.display_title] // "full")"'
}

# decide CUTOFF FULL_CUTOFF: the oldest creation times, in ISO 8601 UTC, that still count for the newest verdict and
# for the newest full one.
decide() {
	own=$(runs "head_sha=$HEAD_SHA") || { echo "nightly_gate: reading the runs of $HEAD_SHA failed" >&2; return 1; }
	own=$(printf '%s\n' "$own" | awk '$4 == "full"')
	case $own in
	*" success "*)
		if [ "$(printf '%s\n' "$own" | sed -n '1s/^[^ ]* \([^ ]*\) .*/\1/p')" = success ]; then
			echo "nightly_gate: this head is green in ci.yml"
			return 0
		fi
		;;
	esac
	main=$(runs "branch=main") || { echo "nightly_gate: reading the runs of main failed" >&2; return 1; }
	[ -n "$main" ] || { echo "nightly_gate: main has no ci.yml verdict; run: gh workflow run ci.yml --ref main" >&2; return 1; }
	newest=$(printf '%s\n' "$main" | sed -n 1p)
	time=${newest%% *}
	verdict=$(printf '%s\n' "$newest" | cut -d ' ' -f 2)
	full=$(printf '%s\n' "$main" | awk '$4 == "full" { print; exit }')
	case $full in
	'') echo "nightly_gate: main has no full ci.yml verdict; run: gh workflow run ci.yml --ref main" >&2; return 1 ;;
	*" success "*) ;;
	*) newest=$full; time=${full%% *}; verdict=$(printf '%s\n' "$full" | cut -d ' ' -f 2) ;;
	esac
	head=$(printf '%s\n' "$newest" | cut -d ' ' -f 3)
	if [ "$verdict" != success ]; then
		green=$(printf '%s\n' "$main" | awk '$2 == "success" { print $3; exit }')
		echo "nightly_gate: ci.yml on main reads $verdict at $head ($time)" >&2
		echo "nightly_gate: last green commit ${green:-unknown}; git log --oneline ${green:-?}..$head lists what landed since" >&2
		return 1
	fi
	if awk -v time="$time" -v cutoff="$1" 'BEGIN { exit !((time "") < (cutoff "")) }'; then
		echo "nightly_gate: the newest verdict of main is from $time, before $1; the schedule of ci.yml has stopped" >&2
		return 1
	fi
	if awk -v time="${full%% *}" -v cutoff="$2" 'BEGIN { exit !((time "") < (cutoff "")) }'; then
		echo "nightly_gate: the newest full verdict of main is from ${full%% *}, before $2; the Monday run has stopped" >&2
		return 1
	fi
	echo "nightly_gate: ci.yml on main is green since $time"
}

self_test() {
	REPOSITORY=owner/name
	HEAD_SHA="head"
	NIGHTLY_GATE_GH=stub
	failed=0
	total=0
	stub() {
		case $2 in
		*head_sha=head*) [ "$own_runs" != error ] || return 1; [ -z "$own_runs" ] || printf '%s\n' "$own_runs" ;;
		*branch=main*) [ "$main_runs" != error ] || return 1; [ -z "$main_runs" ] || printf '%s\n' "$main_runs" ;;
		*) return 1 ;;
		esac
	}
	# expect WANT LABEL OWN MAIN
	expect() {
		total=$((total + 1))
		own_runs=$3
		main_runs=$4
		got=pass
		decide 2026-01-10T00:00:00Z 2026-01-05T00:00:00Z >/dev/null 2>&1 || got=fail
		[ "$got" = "$1" ] || { echo "self-test: $2 gives $got, expected $1" >&2; failed=1; }
	}
	red='2026-01-12T06:00:00Z failure b full'
	green='2026-01-11T06:00:00Z success a full'
	expect pass "a green main" '' "$green"
	expect fail "a red main" '' "$red
$green"
	expect pass "a red main repaired by this head" '2026-01-12T09:00:00Z success head full' "$red
$green"
	expect fail "a red main and a partial green run of this head" '2026-01-12T09:00:00Z success head partial' "$red"
	expect fail "a head that turned red after a green run" '2026-01-12T09:00:00Z failure head full
2026-01-12T08:00:00Z success head full' "$red"
	expect fail "a red Monday run behind a green nightly run" '' '2026-01-13T06:00:00Z success c nightly
2026-01-12T05:00:00Z failure b full'
	expect pass "a red Monday run repaired by a dispatch" '' '2026-01-13T06:00:00Z success c full
2026-01-12T05:00:00Z failure b full'
	expect fail "a red nightly run after a green Monday run" '' '2026-01-13T06:00:00Z failure c nightly
2026-01-12T05:00:00Z success b full'
	expect fail "a schedule that stopped" '' '2026-01-09T23:59:59Z success a full'
	expect pass "a green nightly run and a full verdict of the week" '' '2026-01-12T06:00:00Z success c nightly
2026-01-05T05:23:00Z success b full'
	expect fail "a Monday run that stopped" '' '2026-01-12T06:00:00Z success c nightly
2026-01-04T23:59:59Z success b full'
	expect fail "a red full run between green ones" '' '2026-01-13T06:00:00Z success c nightly
2026-01-12T05:00:00Z failure b full
2026-01-11T05:00:00Z success a full'
	expect pass "verdicts exactly at both cutoffs" '' '2026-01-10T00:00:00Z success c nightly
2026-01-05T00:00:00Z success b full'
	expect fail "a main without a full verdict" '' '2026-01-12T06:00:00Z success c nightly'
	expect fail "a main without a verdict" '' ''
	expect fail "an unreadable main" '' error
	expect fail "an unreadable head" error "$green"
	[ "$failed" -eq 0 ] || return 1
	echo "nightly_gate: self-test, $total of $total cases pass"
}

case ${1-} in
--self-test) self_test; exit ;;
'') ;;
*) echo "usage: nightly_gate.sh [--self-test]" >&2; exit 2 ;;
esac
: "${REPOSITORY:?REPOSITORY is not set}" "${HEAD_SHA:?HEAD_SHA is not set}"
decide "$(date -u -d '3 days ago' +%Y-%m-%dT%H:%M:%SZ)" "$(date -u -d '8 days ago' +%Y-%m-%dT%H:%M:%SZ)"
