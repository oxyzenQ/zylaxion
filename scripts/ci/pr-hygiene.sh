#!/usr/bin/env bash
# SPDX-FileCopyrightText: 2025-2026 rezky_nightky (oxyzenQ)
# SPDX-License-Identifier: AGPL-3.0-only OR Commercial
# OS: Linux only — zylaxion is a Linux keyboard-sound tool; no other OS is supported.
#
# ZYLAXION PR-HYGIENE SWEEP (night-independent-8)
#
# The un-blessed weekly PR expiry law, the queue the owner asked
# for: a bot-authored weekly dependency pull request that has sat
# un-merged past its expiry window is noise, and a queue of them is
# spam (the exact multi-month pile the owner refuses to curate by
# hand). This sweep walks the open pull-request queue once, finds
# the lane's own namespace (chore/deps-YYYY-MM-DD - the weekly
# bot ship), and closes
# every expired one with a dated comment that states the law, then
# deletes its branch. Human work (night-* research heads, every
# other head) is never touched; the next Sunday lane re-opens a
# fresh PR with fresh drift, so expiry costs nothing but the stale
# entry - the queue stays the live review queue.
#
# Zero-secret by construction: REST + curl + jq only, no gh, no
# standing PAT - the caller's GITHUB_TOKEN (CI) or any token with
# pull-requests:write (the owner's seat) is the only credential in
# play, and the API version header rides every read and write.
#
# Honesty rules (the zelynic lineage, same law the actions-pin
# engine carries): a verdict that cannot be reached - offline,
# rate-limited, unparsable - is an honest SKIP and a hard stop:
# a hygiene lane that cannot see the queue must never guess at
# it, and one that cannot prove a close must report and continue
# (the next sweep retries). Expiry is computed from the PR's own
# created_at (a UTC API fact, never the runner clock).
#
# The dry lane (default) reads and reports; --apply performs the
# closes; PR_HYGIENE_EXPIRY_HOURS tunes the window (default 24).
#
# Usage:
#   bash scripts/ci/pr-hygiene.sh                # read the verdict
#   bash scripts/ci/pr-hygiene.sh --apply        # close the expired
#   PR_HYGIENE_EXPIRY_HOURS=0 bash scripts/ci/pr-hygiene.sh --apply
# Tunables (env, optional):
#   PR_HYGIENE_EXPIRY_HOURS   default 24
#   GITHUB_TOKEN              REST credential (required)

set -euo pipefail

# The root-owned __pycache__ wall, shell layer: no repo-local
# bytecode at any privilege level.
export PYTHONDONTWRITEBYTECODE=1

REPO_ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/../.." && pwd)"
cd "$REPO_ROOT"

API_ROOT="https://api.github.com"
DEFAULT_EXPIRY_HOURS=24

MODE="read"
for arg in "$@"; do
    case "${arg}" in
    --apply) MODE="apply" ;;
    -h | --help)
        sed -n '2,40p' "${BASH_SOURCE[0]}" | sed 's/^# \{0,1\}//'
        exit 0
        ;;
    *)
        echo "pr-hygiene: unknown argument '${arg}' (--apply is the one seat)" >&2
        exit 2
        ;;
    esac
done

if [ -z "${GITHUB_TOKEN:-}" ]; then
    echo "pr-hygiene: GITHUB_TOKEN is empty - the sweep refuses to read anonymously" >&2
    exit 2
fi
AUTH=(-H "Authorization: Bearer ${GITHUB_TOKEN}")
COMMON=(-H "Accept: application/vnd.github+json" -H "X-GitHub-Api-Version: 2022-11-28")

# The color tiers land inline (the same bytes the actions-pin
# engine renders): red close, yellow skip, green keep.
readonly C_RED=$'\033[0;31m'
readonly C_GREEN=$'\033[0;32m'
readonly C_YELLOW=$'\033[0;33m'
readonly C_NC=$'\033[0m'

api() {
    # api <method> <path> [data] -> sets API_STATUS / API_BODY.
    local method="$1" path="$2" data="${3:-}"
    local args=("${AUTH[@]}" "${COMMON[@]}" -sS --max-time 15 \
        -X "$method" -w $'\n%{http_code}' "${API_ROOT}${path}")
    [ -n "$data" ] && args+=(-H "Content-Type: application/json" -d "$data")
    local out
    out="$(curl "${args[@]}" 2> /dev/null)" || { API_STATUS=000; API_BODY=""; return 1; }
    API_STATUS="${out##*$'\n'}"
    API_BODY="${out%$'\n'*}"
    return 0
}

# ── read the queue (the one list call) ────────────────────────────────────
if ! api GET "/repos/${GITHUB_REPOSITORY:-oxyzenQ-systems/zylaxion}/pulls?state=open&per_page=100"; then
    echo -e "pr-hygiene: the queue is unreachable - honest skip, nothing touched" >&2
    exit 0
fi
if [ "$API_STATUS" != "200" ]; then
    echo -e "pr-hygiene: the queue answered HTTP ${API_STATUS} - honest skip, nothing touched" >&2
    exit 0
fi
if ! printf '%s' "$API_BODY" | jq -e 'type == "array"' > /dev/null 2>&1; then
    echo -e "pr-hygiene: the queue's answer did not parse - honest skip, nothing touched" >&2
    exit 0
fi

total_open="$(printf '%s' "$API_BODY" | jq 'length')"
echo "pr-hygiene (mode: ${MODE}, expiry: ${PR_HYGIENE_EXPIRY_HOURS:-$DEFAULT_EXPIRY_HOURS}h): ${total_open} open pull request(s)"
[ "$total_open" = "0" ] && { echo -e "  ${C_GREEN}queue empty - nothing to sweep${C_NC}"; exit 0; }

# ── classify: the lane namespace, the age, the expiry ───────────────────
# The filter is one jq pass over the queue: a PR matches when its
# head ref name is the dated weekly namespace AND its age exceeds
# the window. created_at is the PR's own UTC fact; "now" comes
# from date -u at classification time (same sweep, one clock read).
NOW="$(date -u +%s)"
EXPIRY_SECONDS=$(( ${PR_HYGIENE_EXPIRY_HOURS:-$DEFAULT_EXPIRY_HOURS} * 3600 ))

candidates_json="$(printf '%s' "$API_BODY" | jq --argjson now "$NOW" --argjson exp "$EXPIRY_SECONDS" '
    [.[] | select(
        (.head.ref | test("^chore/(rust-)?deps-[0-9]{4}-[0-9]{2}-[0-9]{2}$"))
        and (($now - (.created_at | sub("\\.[0-9]+Z$"; "Z") | fromdate)) > $exp)
    ) | {number, head_ref: .head.ref, created_at, age_hours: (($now - (.created_at | sub("\\.[0-9]+Z$"; "Z") | fromdate)) / 3600 | floor)}]')"

count="$(printf '%s' "$candidates_json" | jq 'length')"
if [ "$count" = "0" ]; then
    echo -e "  ${C_GREEN}no expired weekly PRs - ${total_open} open, all inside the window or outside the namespace${C_NC}"
    exit 0
fi

printf '%s' "$candidates_json" | jq -r '.[] | "  \(.number)\t\(.head_ref)\tage \(.age_hours)h"'

# ── the apply seat ───────────────────────────────────────────────────────
if [ "$MODE" = "read" ]; then
    echo -e "  ${C_YELLOW}${count} expired weekly PR(s) - close with: bash scripts/ci/pr-hygiene.sh --apply${C_NC}"
    exit 0
fi

closed=0
failed=0
while IFS=$'\t' read -r number head_ref age_hours; do
    [ -n "$number" ] || continue
    comment="The weekly PR expiry law (night-independent-8): this pull request sat un-merged for ${age_hours}h past its opening (the window is ${PR_HYGIENE_EXPIRY_HOURS:-$DEFAULT_EXPIRY_HOURS}h), so the hygiene sweep closes it and deletes its branch. Nothing is lost: the next Sunday lane re-opens a fresh pull request carrying the week's fresh drift - the open queue stays the live review queue. The law is the method, never the actor."
    body="$(printf '%s' "{\"body\": $(printf '%s' "$comment" | jq -Rs .)}")"
    if ! api POST "/repos/${GITHUB_REPOSITORY:-oxyzenQ-systems/zylaxion}/issues/${number}/comments" "$body" \
        || [ "$API_STATUS" != "201" ]; then
        echo -e "  ${C_YELLOW}skip #${number}${C_NC} - the comment answered HTTP ${API_STATUS}, nothing written"
        failed=$((failed + 1))
        continue
    fi
    # The close itself is PATCH state=closed (the REST shape the
    # first live proof corrected: DELETE /pulls/:number answers
    # 404 - there is no delete-a-pull-request endpoint, closing is
    # a state transition).
    if ! api PATCH "/repos/${GITHUB_REPOSITORY:-oxyzenQ-systems/zylaxion}/pulls/${number}" '{"state":"closed"}' \
        || [ "$API_STATUS" != "200" ]; then
        # The close failed: the comment already landed, the PR stays
        # open for the next sweep (or the owner's own merge).
        echo -e "  ${C_YELLOW}skip #${number}${C_NC} - the close answered HTTP ${API_STATUS} (comment landed, PR stays for the next sweep)"
        failed=$((failed + 1))
        continue
    fi
    # The branch delete rides its own endpoint, the ref spelled
    # URL-encoded (the slash in the branch name must survive the
    # path). A missing branch (already deleted by hand) is a win,
    # not a failure - the queue entry is gone either way.
    ref_path="/repos/${GITHUB_REPOSITORY:-oxyzenQ-systems/zylaxion}/git/refs/heads/$(printf '%s' "$head_ref" | sed 's[/[%2F[g')"
    if api DELETE "$ref_path" && { [ "$API_STATUS" = "204" ] || [ "$API_STATUS" = "200" ]; }; then
        echo -e "  ${C_RED}closed #${number}${C_NC} (${head_ref}, age ${age_hours}h) - branch deleted"
    else
        echo -e "  ${C_RED}closed #${number}${C_NC} (${head_ref}, age ${age_hours}h) - branch delete answered HTTP ${API_STATUS} (already gone or protected; the queue entry is closed)"
    fi
    closed=$((closed + 1))
done < <(printf '%s' "$candidates_json" | jq -r '.[] | [.number, .head_ref, .age_hours] | @tsv')

echo "pr-hygiene: ${closed} closed, ${failed} skipped (see above)"
# The sweep reports; even a fully failed close set is a reported,
# honest state - the queue's own next sweep retries. But a sweep
# that closed NOTHING while candidates existed leaves the queue
# in the exact spam state this lane exists to prevent, so that
# shape fails the lane and names itself.
if [ "$closed" = "0" ]; then
    exit 1
fi
exit 0
