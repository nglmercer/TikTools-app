#!/usr/bin/env bash
# Run from the repository root with Bash and jq. Never contact GitHub or Pages.
set -euo pipefail
export RELEASE_REPO=example/test
export RELEASE_TAG=v4.2.2
export HAS_RELEASE_TOKEN=false
export expected=stable

gh() {
  if [[ $* == 'api --method POST repos/example/test/pages/builds --jq .status' ]]; then
    echo requested
    return 0
  fi
  [[ $* == 'api repos/example/test/pages --jq .html_url' ]] || return 1
  echo https://example.test/root/
}

curl() {
  [[ "${!#}" == "https://example.test/root/updates/$expected.json" ]] || return 1
  echo "{\"version\":\"${served:-${RELEASE_TAG#v}}\"}"
}

sleep() { :; }
export -f gh curl sleep

out=$(bash scripts/verify-live-feed.sh)
[[ "$out" == $'requested\nLive stable feed serves 4.2.2' ]]

export RELEASE_TAG=v4.2.2-rc.1
export HAS_RELEASE_TOKEN=true
export expected=beta
out=$(bash scripts/verify-live-feed.sh)
[[ "$out" == 'Live beta feed serves 4.2.2-rc.1' ]]

if out=$(served=4.2.1 bash scripts/verify-live-feed.sh); then
  echo 'Accepted a stale beta feed' >&2
  exit 1
fi
[[ "$out" == *'did not serve 4.2.2-rc.1'* ]]
