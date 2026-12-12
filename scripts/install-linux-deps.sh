#!/usr/bin/env bash
set -euo pipefail

# Avoid hanging indefinitely on an unresponsive Ubuntu package mirror.
apt_opts=(
  -o Acquire::Retries=2
  -o Acquire::http::Timeout=30
  -o Acquire::https::Timeout=30
  -o APT::Keep-Downloaded-Packages=true
)

# Reuse packages restored from the cache, so the mirror is only hit for misses.
mkdir -p "$RUNNER_TEMP/apt-archives"
sudo cp -n "$RUNNER_TEMP/apt-archives/"*.deb /var/cache/apt/archives/ 2>/dev/null || true

echo "::group::Refresh APT indexes"
time sudo apt-get "${apt_opts[@]}" update
echo "::endgroup::"

echo "::group::Install native build dependencies"
time sudo DEBIAN_FRONTEND=noninteractive apt-get "${apt_opts[@]}" install --no-install-recommends -y \
  libasound2-dev \
  libappindicator3-dev \
  libgtk-3-dev \
  libwebkit2gtk-4.1-dev \
  libxdo-dev \
  mold \
  pkg-config
echo "::endgroup::"
# Persist the downloaded packages for the next run.
sudo cp -n /var/cache/apt/archives/*.deb "$RUNNER_TEMP/apt-archives/" 2>/dev/null || true
sudo chown -R "$(id -u):$(id -g)" "$RUNNER_TEMP/apt-archives"
