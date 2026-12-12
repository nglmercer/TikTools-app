#!/usr/bin/env bash
set -euo pipefail

report="${RUNNER_TEMP:?}/rust-profile-report"
mkdir -p "$report"
printf 'sample\tplan\ttarget\tstep\twall_ms\n' > "$report/wall.tsv"
readable() { sed -E $'s/\x1b\\[[0-9;]*m//g'; }

measure() {
  local step="$1" begin end
  shift
  begin="$(date +%s%3N)"
  "$@" 2>&1 | readable | tee "$report/$plan-$state-$step.log"
  end="$(date +%s%3N)"
  printf '%s\t%s\t%s\t%s\t%s\n' "$SAMPLE" "$plan" "$state" "$step" "$((end-begin))" >> "$report/wall.tsv"
}

cargo_ci() { node scripts/cargo-with-linker.mjs "$@"; }
native_likes() {
  local test=e2e_batched_likes_trigger_saved_150_goals_without_breaking_old_templates
  cargo_ci test -p tiktools-core --locked --features native-tiktok --lib -- --list | grep -F "$test"
  cargo_ci test -p tiktools-core --locked --features native-tiktok --lib "$test" -- --nocapture
}
verify_cli() {
  local profile=()
  if [[ "$plan" == test-profile ]]; then
    profile=(--profile test)
  fi
  cargo_ci build -p tiktools-cli --locked "${profile[@]}"
  "$CARGO_TARGET_DIR/debug/tiktools" api verify --sandbox
}

plans=(baseline test-profile)
if [[ "$SAMPLE" == 2 ]]; then plans=(test-profile baseline); fi
for plan in "${plans[@]}"; do
  export CARGO_TARGET_DIR
  CARGO_TARGET_DIR=$(mktemp -d "$RUNNER_TEMP/target-$plan.XXXXXX")
  for state in cold warm; do
    begin="$(date +%s%3N)"
    measure clippy cargo_ci clippy --workspace --all-targets --all-features --locked -- -D warnings
    measure workspace bun scripts/task.ts rust-test-sharded
    measure native-likes native_likes
    measure local-web cargo_ci test -p tiktools-cli --features local-web --locked
    measure verify-cli verify_cli
    end="$(date +%s%3N)"
    printf '%s\t%s\t%s\ttotal\t%s\n' "$SAMPLE" "$plan" "$state" "$((end-begin))" >> "$report/wall.tsv"
  done
  du -sh "$CARGO_TARGET_DIR"
  rm -rf -- "$CARGO_TARGET_DIR"
done
cat "$report/wall.tsv" >> "${GITHUB_STEP_SUMMARY:?}"
