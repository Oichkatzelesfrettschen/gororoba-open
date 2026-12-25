#!/bin/sh
# home_path_check.sh BASE: fail when a line added since BASE holds the home folder of an account.
# home_path_check.sh --self-test: planted lines that must fail and lines that must pass.
# A build or test log writes absolute paths. Record them with /home/worker in place of the home folder.
# Only names on the list below pass, so a new account fails without being named here: the neutral account, placeholders,
# the accounts of hosted runners and containers, and the folders that published third-party material cites.
# A path that follows a letter, a digit, a dot, a hyphen or an underscore belongs to a URL or a longer path and is not read.
# Exit: 0 clean; 1 a path was found; 2 the comparison could not be read.
set -eu

names='worker user username USER name NAME you example runner runneradmin vscode Shared Public Default baez sorce conda'

# Standard input: a unified diff without context. Prints FILE:LINE: PATH for each finding.
scan() {
  LC_ALL=C awk -v names="$names" '
    BEGIN { n = split(names, a, " "); for (i = 1; i <= n; i++) ok[a[i]] = 1 }
    /^diff --git / { header = 1; next }
    /^@@ / { header = 0; split($3, at, /[+,]/); line = at[2] - 1; next }
    header { if (/^\+\+\+ /) file = substr($0, 7); next }
    /^\+/ {
      line++
      rest = substr($0, 2)
      before = ""
      while (match(rest, /[\/\\]+(home|Users)[\/\\]+[A-Za-z0-9_][A-Za-z0-9_.-]*/)) {
        previous = RSTART > 1 ? substr(rest, RSTART - 1, 1) : before
        path = substr(rest, RSTART, RLENGTH)
        name = path
        sub(/^[\/\\]+(home|Users)[\/\\]+/, "", name)
        sub(/[.-]+$/, "", name)
        if (previous !~ /[A-Za-z0-9._-]/ && !(name in ok)) { print file ":" line ": " path; found = 1 }
        before = substr(path, length(path), 1)
        rest = substr(rest, RSTART + RLENGTH)
      }
    }
    END { exit found }
  '
}

if [ "${1:-}" = --self-test ]; then
  plant() { printf 'diff --git a/log b/log\n--- a/log\n+++ b/log\n@@ -0,0 +7 @@\n+%s\n' "$1"; }
  # Folder and name stand apart here, so this source passes the check and the commit guards that look for such paths.
  h=/home u=/Users p=planted
  for bad in "error at $h/$p/src/lib.rs" "cwd=$u/$p" "C:\\Users\\$p\\x" "\"C:\\\\Users\\\\$p\\\\x\"" \
    "$h/worker/a $h/$p/b" "file://$h/$p/a" "++ $h/$p"; do
    if out=$(plant "$bad" | scan); then echo "home_path_check: missed: $bad"; exit 1; fi
    case $out in log:7:\ *planted) ;; *) echo "home_path_check: wrong report: $out"; exit 1 ;; esac
  done
  for good in "$h/worker/src/lib.rs" "$h/baez/x" "$h/sorce/x" "$h/conda/feedstock" "$h/\$USER/x" "$h/<name>/x" \
    "https://example.org$h/$p" 'the home folder' "/homeless/$p" /var/home; do
    plant "$good" | scan || { echo "home_path_check: refused: $good"; exit 1; }
  done
  printf 'diff --git a/log b/log\n--- a/log\n+++ b/log\n@@ -3 +2,0 @@\n-%s/old\n' "$h/$p" | scan ||
    { echo "home_path_check: read a removed line"; exit 1; }
  echo "home_path_check: self-test passed"
  exit 0
fi

[ $# -eq 1 ] || { echo "usage: home_path_check.sh BASE | --self-test" >&2; exit 2; }
work=$(mktemp -d)
trap 'rm -f "$work/diff" "$work/found"; rmdir "$work"' EXIT
git -c core.quotePath=false diff --no-ext-diff --no-color --no-renames --src-prefix=a/ --dst-prefix=b/ --unified=0 \
  "$1" HEAD >"$work/diff" || { echo "home_path_check: cannot compare with $1" >&2; exit 2; }
if scan <"$work/diff" >"$work/found"; then
  echo "home_path_check: no home folder of an account in the added lines"
else
  cat "$work/found"
  echo "home_path_check: write /home/worker in place of each home folder above" >&2
  exit 1
fi
