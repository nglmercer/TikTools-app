# Forge Rust test inventory

This inventory covers the workspace at `f09890f92ebd170797477bb4791c0b063377213b` and two successful Linux Rust CI jobs on December 12 UTC (December 11 in Lima). It records the behavior named by each Rust test, and links measured nextest cases to their source file and line. The focused review below follows [Forge #159](https://github.com/RemakeLive/TikTools-app/issues/159) and [Rust audit #161](https://github.com/RemakeLive/TikTools-app/issues/161).

| Inventory | Contents |
| --- | --- |
| [crates.csv](crates.csv) | All 27 current workspace crates and the four historical crates moved to the SDK repository. Reports source counts, each run's measured count, summed case time, longest case, and proposed disposition. |
| [files.csv](files.csv) | All 347 current files with test declarations or generated cases. Reports source counts, observations from each run, representative behavior names, and proposed disposition. |
| [current-declarations.csv](current-declarations.csv) | All 2,649 individual source cases with their full behavior name and source line, including 178 expanded macro cases. Flags explicit ignores and matches from nextest and feature runs. |
| [nextest-cases.csv](nextest-cases.csv) | All 5,455 historical case observations. Each row has the duration, result, nextest binary, exact historical declaration, and corresponding current source when present. |
| [historical-files.csv](historical-files.csv) | Historical file-level rollups, including source files moved to the standalone SDK. |
| [feature-cases.csv](feature-cases.csv), [feature-groups.csv](feature-groups.csv) | Additional observations and executable-level duration for the non-nextest `native-tiktok` and `local-web` tests. |
| [doctests.csv](doctests.csv) | All five observed historical doctests per run. |
| [support-files.csv](support-files.csv), [fixture-crates.csv](fixture-crates.csv) | Rust files under test paths without their own detected cases and the two separate native fixture crates. |
| [samples.csv](samples.csv), [inventory.py](inventory.py) | Exact run and source IDs, and a parser to regenerate the CSVs. |

## Measurements

| Metric | [Run 48906784550](https://github.com/RemakeLive/TikTools-app/actions/runs/48906784550/job/150411828704) | [Run 48906774543](https://github.com/RemakeLive/TikTools-app/actions/runs/48906774543/job/150411744212) |
| --- | ---: | ---: |
| Rust job wall time | 23:45 | 18:58 |
| Workspace test step, including compile and doctests | 10:08 | 8:12 |
| Cargo test profile preparation | 6:17 | 5:16 |
| nextest runner wall time | 216.325 s | 163.333 s |
| Passing nextest cases | 2,727 | 2,728 |
| Runner-reported skips | 17 | 17 |
| Sum of nextest case durations | 1,585.547 s | 1,194.560 s |
| Cases matched to this workspace revision | 2,584 | 2,585 |

Summed case time adds elapsed durations from parallel processes. It includes per-case setup, waiting, and any nested work. It cannot be read as CPU time or subtracted from the job wall time to predict a speedup. The two runs used separate PR refs and runner/cache conditions.

All 5,455 terminal nextest results map to the historical source files. The current source has 64 cases without a default nextest timing. The separate `local-web` test executable supplies execution evidence for 29 of those and reports 70 cases in 0.56 s and 0.46 s as a group. Its Rust job step took 1:43 and 1:15 including compilation and other CLI executables. The selected native TikTok E2E ran in 0.15 s and 0.14 s as a single libtest case. The step took 2:11 and 1:37. The feature logs provide group timing only where multiple cases share an executable. Among the remaining 35 current declarations with no observed result, 17 have explicit `#[ignore]` and 18 are configuration-dependent or absent from the sampled revisions. The five documented examples per historical run lack individual durations.

Each sample includes 143 cases in `tiktools-plugin-api`, `tiktools-plugin-sdk`, `tiktools-plugin-store`, and `tiktools-route-stub`. The current workspace consumes those from the standalone SDK. Their baseline durations are preserved in the historical tables. An equivalent result from the SDK repo is outside these samples. [Current SDK dependency pins](https://github.com/RemakeLive/TikTools-app/blob/f09890f92/Cargo.toml#L71-L74)

## Review priorities

1. **Edit the native fixture build and keep the independent behavior cases.** `napi_vm_native.rs` accounts for 715.335 s and 542.994 s of summed case time. Its seven threshold-crossing cases took 84.562–89.353 s in the first run and 62.469–68.273 s in the second. Ten cases call a shared staging path that compiles the pinned native-tsfn fixture. Its `OnceLock` is process-local and the Cargo target path contains the process ID, so isolated nextest cases compile to separate targets. The eleventh case uses a separate musl probe and can return early when the target is missing. Build the native-tsfn fixture once per job and pass the verified artifact path to the independent cases, while retaining a usable standalone test invocation. Keep the selection, successful load, callback, reload, and rejection assertions. Measure actual wall time in both the workspace and the dedicated Linux/Windows plugin jobs. The dedicated jobs independently reported 119 Linux cases in 76.199 s and 74.731 s and 117 Windows cases in 118.715 s and 158.707 s. [Fixture build](https://github.com/RemakeLive/TikTools-app/blob/f09890f92/crates/tiktools-plugin-loader/tests/napi_vm_native.rs#L96-L127), [first Linux job](https://github.com/RemakeLive/TikTools-app/actions/runs/48906784550/job/150411828819), [first Windows job](https://github.com/RemakeLive/TikTools-app/actions/runs/48906784550/job/150411828697)
2. **Keep and profile the desktop action history test.** The test took 99.384 s and 70.779 s, the longest in both samples. It submits 10,000 real actions sequentially, checks that an independent subscriber sees every completion, and verifies that the UI receives a coalesced snapshot matching persisted order and the last result. The fixed 300 ms settling allowance explains very little of the runtime. Separate submission, snapshot settling, and shutdown timings to identify where the workload spends time. [Desktop test](https://github.com/RemakeLive/TikTools-app/blob/f09890f92/crates/tiktools-desktop/src/window/tests.rs#L1007-L1070)
3. **Edit the cloud-client boundary test only with both protections intact.** `entry_and_value_capacity_failures_leave_every_prior_edit_intact` took 41.565 s and 28.902 s. It independently fills the entry limit and builds near-capacity large settings records, then verifies atomic failure and preservation of all staged records. Time the two independent phases separately and use that evidence to improve fixture setup while preserving checks at the real entry and byte limits. [Capacity test](https://github.com/RemakeLive/TikTools-app/blob/f09890f92/crates/cloud-client/src/workspace_state/tests.rs#L611-L659)
4. **Give each Owner library transport its own fixture.** The historical shared case took 19.802 s and 14.761 s, and a later CI run timed out after 155.393 s. On the AMD BC-250 with Rust 1.100.1, temporary phase timers and the runner's tmpfs and SQLite settings, a fresh IPC database cut the submit from 1.90 s to 1.22 s and the IPC transaction from 4.84 s to 1.91 s. With the process pinned to one CPU, the IPC submit went from 1.98 s to 1.26 s. Both configurations passed locally. The cause of the hosted timeout remains unverified. Each transport still tests the oversized mutation and snapshot, exact integer encoding, metadata-only recovery of the original command, and preservation of a newer edit. [Timeout investigation #225](https://github.com/RemakeLive/TikTools-app/issues/225)
5. **Keep the existing generated crash and auth-transition matrices.** The approval, definition, and library crash matrices already share fixture logic and preserve distinct process-death boundaries. The 70-case definition matrix and the 70-case library matrix consumed 56.980 s and 59.908 s of summed case time in the first run, with longest individual cases of 1.099 s and 1.266 s. The 24 auth-transition cases protect separate status/session combinations and summed to 7.641 s and 6.488 s across the two runs. There is evidence to share expensive setup in native fixture tests. Merging these already parallel cases into one serial test has no demonstrated speed benefit. [Crash matrix](https://github.com/RemakeLive/TikTools-app/blob/f09890f92/crates/tiktools-core/src/control/owner_library/tests.rs#L733-L785), [auth matrix](https://github.com/RemakeLive/TikTools-app/blob/f09890f92/crates/tiktools-cloud-sync/src/sync_tests/v2_product_tests.rs#L1538-L1585)
6. **Investigate the subprocess fixture leaks while preserving both behaviors.** Nextest marked `terminated_child_can_be_reaped_after_failure` leaky in the second Linux Rust run. Both dedicated Windows plugin jobs flagged `timed_out_call_fails_open_and_leaves_the_child_for_reclaim`. These fixtures start a shell around child commands on the affected platforms. Test direct child processes or a portable child helper while preserving separate assertions for child reaping and timeouts that keep the child available for reclaim. Repeat on both operating systems to establish the cause. [Reaping test source](https://github.com/RemakeLive/TikTools-app/blob/f09890f92/crates/tiktools-plugin-loader/src/process.rs#L1008-L1034), [timeout test source](https://github.com/RemakeLive/TikTools-app/blob/f09890f92/crates/tiktools-plugin-loader/src/process.rs#L1072-L1122), [Linux log](https://github.com/RemakeLive/TikTools-app/actions/runs/48906774543/job/150411744212), [Windows log](https://github.com/RemakeLive/TikTools-app/actions/runs/48906784550/job/150411828697)

The measured edit candidates preserve coverage. No deletion or new extraction has a demonstrated equivalent survivor or isolated compile-time saving in these samples. The file recommendations default to keeping the recorded cases. Behavior labels come from test identifiers and serve as a review index. They do not alone establish whether two assertions are semantically equivalent. There is no per-crate compile time or platform resampling in this audit. The compiler/signing dependency rebuild observations are recorded in the workflow baseline.

## Reproduce

Download both Actions log ZIPs with `gh api`, use an exact checkout for each source SHA, and run the parser from this directory or pass absolute paths.

```sh
gh api repos/RemakeLive/TikTools-app/actions/runs/48906784550/logs > 48906784550.zip
gh api repos/RemakeLive/TikTools-app/actions/runs/48906774543/logs > 48906774543.zip
git worktree add --detach source  f09890f92ebd170797477bb4791c0b063377213b
git worktree add --detach first   695d4118a4ee50fbc1337152f080ebaae7c19b5e
git worktree add --detach second  11aef13dc50fdd827cd397f501534857cd79eb37
python3 inventory.py --source source --out generated \
  --sample 48906784550.zip first \
  --sample 48906774543.zip second
```

The parser runs offline Cargo metadata with no dependency traversal or compilation. It validates that every nextest terminal result is present exactly once. Explicit test attributes and the four known case-matrix macros make up the source count. A future macro can require a parser update. Blank times represent missing observations. Historical file paths are scoped to the sample SHA, and matching the current file and function name does not imply its body is unchanged.
