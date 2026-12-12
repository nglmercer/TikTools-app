#!/usr/bin/env bash
# Legacy Pages does not automatically build pushes made by GITHUB_TOKEN.
# A dedicated release token already triggers a build on push.
# Run `bash tests/shell/verify-live-feed.sh` from the repo root with Bash and jq.
# CI runs that stubbed test in the selector job; it never publishes a feed.
set -euo pipefail
: "${RELEASE_REPO:?}" "${RELEASE_TAG:?}" "${HAS_RELEASE_TOKEN:?}"
if [[ "$HAS_RELEASE_TOKEN" == false ]]; then
  gh api --method POST "repos/$RELEASE_REPO/pages/builds" --jq '.status' ||
    echo "::warning::Could not request a Pages build. Checking the live feed anyway."
fi

base="$(gh api "repos/$RELEASE_REPO/pages" --jq .html_url)"
version="${RELEASE_TAG#v}"
channel=stable
if [[ "$version" == *-* ]]; then channel=beta; fi
url="${base%/}/updates/$channel.json"
for _ in {1..60}; do
  if curl -fsS --max-time 10 "$url" 2>/dev/null | jq -e --arg version "$version" '.version == $version' >/dev/null; then
    echo "Live $channel feed serves $version"
    exit 0
  fi
  sleep 10
done
echo "::error::$url did not serve $version after 60 attempts"
exit 1
