#!/bin/sh
# nightly_gate.sh: hold a pull request while the scheduled checks on main are red or have stopped.
#
# A pull request runs the checks that end within two minutes (.github/workflows/pr.yml); the longer ones run in ci.yml
# on a schedule. The newest ci.yml run on main with a verdict decides, and a verdict older than three days means that
# the schedule no longer runs. A pull request whose own head is green in a dispatched ci.yml run passes, so the repair
# of a red main can merge: gh workflow run ci.yml --ref BRANCH.
#
# Usage: REPOSITORY=OWNER/NAME HEAD_SHA=SHA sh ci/nightly_gate.sh
#        sh ci/nightly_gate.sh --self-test
# NIGHTLY_GATE_GH names the gh command (the self-test sets a stub).
# Exit: 0 the pull request may merge; 1 main is red or stale, or a read failed; 2 a usage error.
set -eu

# runs QUERY: TIME CONCLUSION SHA of the completed runs with a verdict, newest first.
runs() {
	"${NIGHTLY_GATE_GH:-gh}" api "repos/$REPOSITORY/actions/workflows/ci.yml/runs?$1&status=completed&per_page=50" \
		--jq '.workflow_runs[] | select(.conclusion != "cancelled" and .conclusion != "skipped") | "\(.created_at) \(.conclusion) \(.head_sha)"'
}

# decide CUTOFF: CUTOFF is the oldest creation time, in ISO 8601 UTC, that still counts.
decide() {
	own=$(runs "head_sha=$HEAD_SHA") || { echo "nightly_gate: reading the runs of $HEAD_SHA failed" >&2; return 1; }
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
	rest=${newest#* }
	verdict=${rest%% *}
	if [ "$verdict" != success ]; then
		green=$(printf '%s\n' "$main" | sed -n 's/^[^ ]* success //p' | sed -n 1p)
		echo "nightly_gate: ci.yml on main reads $verdict at ${rest#* } ($time)" >&2
		echo "nightly_gate: last green commit ${green:-unknown}; git log --oneline ${green:-?}..${rest#* } lists what landed since" >&2
		return 1
	fi
	if awk -v time="$time" -v cutoff="$1" 'BEGIN { exit !((time "") < (cutoff "")) }'; then
		echo "nightly_gate: the newest verdict of main is from $time, before $1; the schedule of ci.yml has stopped" >&2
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
		decide 2026-01-10T00:00:00Z >/dev/null 2>&1 || got=fail
		[ "$got" = "$1" ] || { echo "self-test: $2 gives $got, expected $1" >&2; failed=1; }
	}
	red='2026-01-12T06:00:00Z failure b'
	green='2026-01-11T06:00:00Z success a'
	expect pass "a green main" '' "$green"
	expect fail "a red main" '' "$red
$green"
	expect pass "a red main repaired by this head" '2026-01-12T09:00:00Z success head' "$red
$green"
	expect fail "a head that turned red after a green run" '2026-01-12T09:00:00Z failure head
2026-01-12T08:00:00Z success head' "$red"
	expect fail "a schedule that stopped" '' '2026-01-09T23:59:59Z success a'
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
decide "$(date -u -d '3 days ago' +%Y-%m-%dT%H:%M:%SZ)"
