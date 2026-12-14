#!/usr/bin/env bash
# Fail if any commit in the given range credits an AI agent, as author,
# committer, co-author trailer or "Generated with" banner.
#   scripts/check-no-ai-attribution.sh            # whole history
#   scripts/check-no-ai-attribution.sh A..B       # a range
set -euo pipefail

root="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
# shellcheck source=ai-attribution-patterns.sh
source "$root/scripts/ai-attribution-patterns.sh"

range="${1:-HEAD}"
bad=0
while IFS= read -r sha; do
  ids="$(git log -1 --format='%an <%ae>%n%cn <%ce>' "$sha")"
  body="$(git log -1 --format='%B' "$sha")"
  if printf '%s\n' "$ids" | grep -qiE "$AI_IDENTITY_RE"; then
    echo "✗ $sha: AI author/committer: $(printf '%s' "$ids" | tr '\n' ' ')"
    bad=1
  fi
  if hit="$(printf '%s\n' "$body" | grep -iE "$AI_TRAILER_RE|$AI_BANNER_RE")"; then
    echo "✗ $sha: AI attribution in message: $hit"
    bad=1
  fi
done < <(git rev-list "$range")

if [[ $bad -eq 1 ]]; then
  echo
  echo "AI agents must not appear as contributors. Rewrite these commits"
  echo "(git rebase -i / git commit --amend), dropping the lines above."
  exit 1
fi
echo "✓ no AI attribution in $(git rev-list --count "$range") commit(s)"
