#!/usr/bin/env bash
# Only the signed Ubuntu archives supply these build and browser dependencies.
# Keep third-party indexes out of apt-get update, including Playwright's sudo
# subprocess (RemakeLive/TikTools-app#211). Restore the runner on exit.
set -euo pipefail
sources=/etc/apt/sources.list.d/ubuntu.sources
if [[ ! -s "$sources" ]]; then
  echo 'No Ubuntu deb822 file found. Using the configured APT sources.' >&2
  exec "$@"
fi
config=$(sudo mktemp /etc/apt/apt.conf.d/99tiktoolsXXXXXXXX)
trap 'sudo rm -f -- "$config"' EXIT
printf 'Dir::Etc::sourcelist "%s";\nDir::Etc::sourceparts "-";\n' "$sources" | sudo tee "$config" >/dev/null
sudo chmod 644 "$config"
"$@"
