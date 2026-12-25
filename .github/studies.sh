#!/usr/bin/env bash
# shellcheck disable=SC2016 # jq and bash -c expand the quoted variables
# Run the published studies with the installed nietslov CLI. Each study runs
# as `nietslov run NAME --output DIR` into a new folder outside the checkout.
# A study whose expectations no longer hold exits non-zero, and so does this
# script once every selected study has run.
#
# Usage: .github/studies.sh [base|lean|all|NAME]... [--skip NAME]...
#   base  the studies that `nietslov list` marks [base]
#   lean  the studies marked with the pinned Lean, which must be first on PATH
#   all   both (the default)
#   NAME  one of those studies
# The studies that need the research environment are left out. STUDY_JOBS
# sets how many studies run at once, by default one per processor.
set -euo pipefail

usage() {
  echo "usage: $0 [base|lean|all|NAME]... [--skip NAME]..." >&2
  exit 2
}
pick=() skip=()
while [ $# -gt 0 ]; do
  case $1 in
  --skip)
    [ $# -ge 2 ] || usage
    skip+=("$2")
    shift 2
    ;;
  -*) usage ;;
  *)
    pick+=("$1")
    shift
    ;;
  esac
done
[ ${#pick[@]} -gt 0 ] || pick=(all)

jobs=${STUDY_JOBS:-$(getconf _NPROCESSORS_ONLN)}
root=$(cd "$(dirname "$0")/.." && pwd)
lean="Lean $(sed 's/^.*:v//' "$root/lean/lean-toolchain")"
out=$(mktemp -d "${RUNNER_TEMP:-${TMPDIR:-/tmp}}/studies.XXXXXX")
cd "$out"
printf '{"operation":"list"}' | nietslov agent > catalog.json
# Every study must run somewhere. A requirement other than the pinned Lean or
# the research environment has no runner here, so it fails the check.
unknown=$(jq -r --arg lean "$lean" '.result[]
  | select(all(.requires[]; . != "research") and .requires - [$lean] != [])
  | "\(.name) [\(.requires | join(", "))]"' catalog.json)
if [ -n "$unknown" ]; then
  printf 'no runner for these studies:\n%s\n' "$unknown" >&2
  exit 1
fi
jq -r --arg lean "$lean" '
  [.result[] | select(.requires == [] or .requires == [$lean])
   | {name, group: (if .requires == [] then "base" else "lean" end)}] as $runnable
  | [$ARGS.positional[] | select(IN("all", "base", "lean", $runnable[].name) | not)] as $bad
  | if $bad != [] then error("not a group or a base or Lean study: \($bad | join(" "))") else . end
  | $runnable[]
  | select(.name as $n | .group as $g | any($ARGS.positional[]; . == "all" or . == $g or . == $n))
  | .name' --args "${pick[@]}" < catalog.json > picked
# A study to leave out must be among those picked, so a rename cannot hide one.
: > skipped
for name in ${skip[@]+"${skip[@]}"}; do
  if ! grep -qxF -- "$name" picked; then
    echo "--skip $name: not among the selected studies" >&2
    exit 2
  fi
  echo "$name" >> skipped
done
grep -vxF -f skipped picked > selected || true
total=$(wc -l < selected | tr -d ' ')

study() {
  local start=$SECONDS status=passed
  if ! nietslov run "$1" --output "$out/$1" < /dev/null > "$1.log" 2>&1; then
    status=FAILED
  fi
  printf '%-28s %5ds  %s\n' "$1" $((SECONDS - start)) "$status" | tee "$1.status"
}
export out
export -f study

echo "$total studies (${pick[*]}${skip:+ --skip ${skip[*]}}), $jobs at a time, into $out"
xargs -P "$jobs" -I{} bash -c 'study "$1"' _ {} < selected

echo "slowest:"
sort -k2 -nr ./*.status | head -n 5
# A study without a status line did not finish, which also fails.
failed=0
names=""
while IFS= read -r name; do
  if ! grep -q ' passed$' "$name.status" 2>/dev/null; then
    failed=$((failed + 1))
    names="$names $name"
    echo "--- $name"
    cat "$name.log" 2>/dev/null || true
    if [ -n "${GITHUB_ACTIONS:-}" ]; then
      echo "::error title=Study $name failed::$(tail -n 1 "$name.log" 2>/dev/null)"
    fi
  fi
done < selected
if [ "$failed" -gt 0 ]; then
  echo "$failed of $total studies failed in ${SECONDS}s:$names" >&2
  exit 1
fi
echo "all $total studies passed in ${SECONDS}s"
