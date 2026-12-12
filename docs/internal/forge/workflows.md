# Forge workflow baseline

Collected on 2026-12-12 UTC (2026-12-11 in Lima) for [Forge #159](https://github.com/RemakeLive/TikTools-app/issues/159) and [Rust and CI audit #161](https://github.com/RemakeLive/TikTools-app/issues/161). Workflow definitions are from `origin/remake` at `58fa6aa07`. Reproduce these measurements with the [workflow runs API](https://docs.github.com/en/rest/actions/workflow-runs), [workflow jobs API](https://docs.github.com/en/rest/actions/workflow-jobs), and run logs with `gh api`. Durations are the job's `completed_at - started_at`, rounded to whole seconds as reported by the API. Initial queueing is outside each job duration. The intervals include action post-steps such as cache uploads.

## Run coverage

| Workflow | Most recent available measurement | Remaining baseline |
| --- | --- | --- |
| [CI](https://github.com/RemakeLive/TikTools-app/actions/workflows/ci.yml) | Two full successful PR runs at 00:34 UTC, detailed below | A successful full default-branch run and comparable cold/warm samples |
| [CodeQL](https://github.com/RemakeLive/TikTools-app/actions/workflows/codeql.yml) | Gate ran for 1m 10s at 00:59 UTC and 1m 07s at 00:54 UTC. Both analyzers skipped. [Latest gate](https://github.com/RemakeLive/TikTools-app/actions/runs/48909688695), [previous gate](https://github.com/RemakeLive/TikTools-app/actions/runs/48909114039) | JavaScript/TypeScript and Rust analyze jobs and actual autobuild behavior |
| [Update feed](https://github.com/RemakeLive/TikTools-app/actions/workflows/feed.yml) | Run count 0 in API | Signed feed publication timing and packager cache |
| [Release](https://github.com/RemakeLive/TikTools-app/actions/workflows/release.yml) | Run count 0 in API | Version validation, Linux and Windows packages, publish job, and cache |
| [Recover immutable release](https://github.com/RemakeLive/TikTools-app/actions/workflows/release-recover.yml) | Run count 0 in API | Version validation, Linux and Windows packages, optional publish job, and cache |
| [Documentation and demo](https://github.com/RemakeLive/TikTools-app/actions/workflows/site.yml) | Run count 0 in API | Site build and optional publish job |

The [v4.7.0 release](https://github.com/RemakeLive/TikTools-app/releases/tag/v4.7.0) published on 2026-12-09, but GitHub's run list returns only Dependabot history before December 11. The v4.7.0 source commit's check runs also list only Dependabot. Missing metadata could reflect deleted or otherwise unavailable historical runs. The CodeQL gate explicitly logged that no successful Release existed for the triggering CI SHA during its roughly 60-second polling window. Timeouts and publication dates do not measure runner time. Future timed samples for publishing workflows can use authorized normal runs or a suitable non-publishing invocation where the workflow supports it. [CodeQL gate log](https://github.com/RemakeLive/TikTools-app/actions/runs/48909688695/job/150421608098)

## CI job wall times

Both samples ran all nine jobs and used the same CI workflow definition. They started five seconds apart and have different PR refs, source changes, and mixed per-job cache states. The latest successful runs therefore provide valid elapsed times but do not constitute a controlled speed comparison.

| Job | [#160 baseline](https://github.com/RemakeLive/TikTools-app/actions/runs/48906784550) at 00:34:47Z | [Second baseline](https://github.com/RemakeLive/TikTools-app/actions/runs/48906774543) at 00:34:42Z |
| --- | ---: | ---: |
| Select relevant checks (`changes`) | 0:07 | 0:15 |
| frontend | 5:44 | 5:16 |
| rust | 23:45 | 18:58 |
| msrv | 3:18 | 3:24 |
| plugin runtime (Ubuntu 24.04) | 3:56 | 3:44 |
| plugin runtime (Windows latest) | 6:02 | 4:24 |
| desktop (Ubuntu 24.04) | 3:41 | 1:30 |
| desktop (Windows latest) | 2:25 | 4:56 |
| CI checks (`result`) | 0:08 | 0:06 |
| Whole workflow from run start to final gate | 24:23 | 19:27 |

The Rust job determined completion in both runs. In the latest successful job, workspace testing took 10:08, Clippy 2:55, generated contracts 1:56, TikTok feature E2E 2:11, local browser adapter 1:43, control-surface verification 1:42, and Cargo cache upload 2:04. In the second job these took 8:12, 2:10, 1:33, 1:37, 1:15, 1:13, and 2:00. Within workspace testing, Cargo reported 6:17 and 5:16 preparing the test profile, while nextest reported 3:36 and 2:43 executing 2,727 and 2,728 passing tests across 90 binaries. Both skipped 17 and marked 8 slow. The second also marked one leaky test. Those timings separate compilation from test execution at the suite level. [Latest Rust job](https://github.com/RemakeLive/TikTools-app/actions/runs/48906784550/job/150411828704), [second Rust job](https://github.com/RemakeLive/TikTools-app/actions/runs/48906774543/job/150411744212)

## CI cache evidence

The following counts use the restore messages for explicit `actions/cache` steps. A hit means the log reports an exact primary-key restore. Cache metadata is a point-in-time inventory. It does not count prior hits. [GitHub cache API](https://docs.github.com/en/rest/actions/cache), [branch scope and restore rules](https://docs.github.com/en/actions/reference/workflows-and-actions/dependency-caching)

| Restore family | Latest successful | Second successful |
| --- | --- | --- |
| Cargo, six job lanes | 2 hits (MSRV and Windows desktop), 4 misses | 3 hits (MSRV, Linux desktop, and Windows plugin runtime), 3 misses |
| apt, Bun packages, utility CSS binary, and frontend assets | 0 hits, 8 misses | 0 hits, 8 misses |
| Total explicit restores | 2/14 exact hits | 3/14 exact hits |

- The Rust Cargo archive missed and uploaded in both samples for the same primary key on separate PR refs. MSRV restored roughly 2.23 GB in 45 s and 32 s. Windows desktop restored 1.93 GB in 44 s on the latest run, with a 2:25 job versus 4:56 on the other sample when it missed. Linux desktop restored in 18 s on the second run, with a 1:30 job versus 3:41 when it missed in the other sample. The comparisons show where to measure a controlled warm/cold pair. [Latest CI](https://github.com/RemakeLive/TikTools-app/actions/runs/48906784550), [second CI](https://github.com/RemakeLive/TikTools-app/actions/runs/48906774543)
- `frontend` and `rust` use the same Bun and `dist/web` keys within each run. Both restored before a cache was available and rebuilt the frontend. The Rust cache saves for those keys lost the reservation race in both runs. Bun setup's own cache emitted the same reservation message. The three apt restores also shared a key, all missed, and the Rust step spent 25–28 s installing Linux dependencies, of which apt logged 2 s fetching the package archives. [Latest Rust job](https://github.com/RemakeLive/TikTools-app/actions/runs/48906784550/job/150411828704), [latest frontend job](https://github.com/RemakeLive/TikTools-app/actions/runs/48906784550/job/150411828656)
- The cache list at about 02:53 UTC contained nine entries, 6.74 GB, scoped to `refs/pull/194/merge`. A subsequent sample showed the same nine entries plus one Bun entry under another PR ref. Those entries do not supply a historical hit rate. [Repository cache inventory](https://github.com/RemakeLive/TikTools-app/actions/caches)
- `rust` tests the workspace and Clippy checks all targets with all features. `msrv` checks the workspace and tests client/CLI on Rust 1.100.0. The plugin jobs exercise the plugin loader and Node-API on Linux and Windows. Desktop does a Linux crate check and a Windows release-profile CLI/desktop link plus PE verification. CI logs record overlapping internal crate builds, including `tiktools-plugin-loader` and `tiktools-desktop`. Job-specific Cargo keys separate artifacts by lane, OS, architecture, and toolchain. Feature and profile differences remain significant when comparing saved target output. [CI definition](https://github.com/RemakeLive/TikTools-app/blob/58fa6aa07/.github/workflows/ci.yml)
- Each sampled Rust job compiled `vize_atelier_sfc` and `utilitycss-compiler` twice, during workspace tests and the native TikTok feature test, and `ttl-live-proto` four times across CI phases. The frontend job compiled `utilitycss-compiler` separately for the generated CSS check, which took 70–90 s. Pinned Git revisions fetch stable source. Their compiled reuse still depends on cache availability and matching Cargo build fingerprints. The log lines show repeated compilation but cannot isolate the per-crate cost or establish a prebuilt artifact speedup. [Latest Rust job](https://github.com/RemakeLive/TikTools-app/actions/runs/48906784550/job/150411828704), [frontend job](https://github.com/RemakeLive/TikTools-app/actions/runs/48906784550/job/150411828656)

## Repeated setup and tool lifecycle

Static action occurrences in the audited definitions include conditional platform branches and omit implicit caching built into setup actions.

| Workflow | Checkout | Setup Bun | Actions cache |
| --- | ---: | ---: | ---: |
| CI | 7 | 2 | 14 |
| CodeQL | 1 | 0 | 0 |
| Update feed | 1 | 1 | 1 |
| Release | 3 | 3 | 3 |
| Recover immutable release | 3 | 3 | 3 |
| Documentation and demo | 2 | 2 | 0 |

- Checkout took approximately 2–7 s per CI invocation and setup Bun about 1–2 s before post-steps. Checkout v7.0.1, setup-bun v2.2.0 and actions/cache v6.1.0 are the current releases reported by their respective GitHub repos. A composite can consolidate repeated YAML, including the three apt setup blocks, and each isolated job still performs its setup. Changing cache design needs measured restore, save, and end-to-end times. [Checkout](https://github.com/actions/checkout/releases/tag/v7.0.1), [setup-bun](https://github.com/oven-sh/setup-bun/releases/tag/v2.2.0), [actions/cache](https://github.com/actions/cache/releases/tag/v6.1.0)
- `taiki-e/install-action` installs cargo-nextest in the Rust and plugin jobs in 0–3 recorded seconds per lane. The logs resolved cargo-nextest 0.9.152. The workflow pins install-action v2.90.14 (December 4) and upstream released v2.91.0 on December 11. The short install times give little measured headroom for a speed-driven installer replacement. [Pinned action](https://github.com/taiki-e/install-action/releases/tag/v2.90.14), [latest action](https://github.com/taiki-e/install-action/releases/tag/v2.91.0), [nextest release](https://github.com/nextest-rs/nextest/releases/tag/cargo-nextest-0.9.152)
- `TheMrMilchmann/setup-msvc-dev` configures the Windows toolchain environment for the Windows legs of plugin runtime, desktop, release, and recovery. The action took 4–5 s per measured Windows invocation. v4.1.1 (November 21) is the latest release reported by GitHub, and the repo was active on December 11. [MSVC action release](https://github.com/TheMrMilchmann/setup-msvc-dev/releases/tag/v4.1.1)
- `actions/setup-node` v7.2.0 (December 2, current release) sets Node 22 only for the Ubuntu 22.04 Linux packaging container in Release and Recovery. Both jobs explicitly run `node scripts/cargo-with-linker.mjs …` and `node scripts/ensure-cargo-packager.mjs`. The local task wrapper already runs the linker script through Bun, which gives a concrete comparison to try. Linux packaging parity and saved setup time have no run evidence yet. [Release setup](https://github.com/RemakeLive/TikTools-app/blob/58fa6aa07/.github/workflows/release.yml#L85-L106), [recovery setup](https://github.com/RemakeLive/TikTools-app/blob/58fa6aa07/.github/workflows/release-recover.yml#L100-L121), [task wrapper](https://github.com/RemakeLive/TikTools-app/blob/58fa6aa07/scripts/task.ts#L46), [setup-node release](https://github.com/actions/setup-node/releases/tag/v7.2.0)
- CodeQL pins v4.39.5 (November 24), with v4.39.6 available since December 9. Its Rust step calls the explicit Autobuild action. At the pinned SHA, that action only builds languages for which its CLI reports tracing. GitHub documents Rust with build mode `none`, where rust-analyzer can still compile build scripts and macros. The step name alone therefore cannot establish that it repeats CI's full Cargo build. Capture an actual run and analysis coverage before comparing the current configuration with explicit `none`. [Pinned action logic](https://github.com/github/codeql-action/blob/915412ff23e8b7659517e607487dbeae018f2934/src/autobuild.ts#L13-L40), [Rust build modes](https://docs.github.com/en/code-security/reference/code-scanning/codeql/build-options-for-compiled-languages#building-rust), [action release](https://github.com/github/codeql-action/releases/tag/v4.39.6)
- Frontend pins were `vize` and `oxlint-plugin-vize` 0.843.0, `oxlint` 1.96.0, and `typescript-vize` aliasing TypeScript 7.1.0-dev.20261130.1. npm metadata showed no deprecation flag on the pinned versions. Registry latests at collection were Vize and bridge 0.884.0, oxlint 1.97.0, and TypeScript's beta tag pointed to 7.1.0-beta. These observations establish that packages have advanced. Compatibility and parity require the project's paired lint and typechecker runs before any version bump. [Manifest](https://github.com/RemakeLive/TikTools-app/blob/58fa6aa07/package.json), [Vize registry](https://www.npmjs.com/package/vize), [bridge registry](https://www.npmjs.com/package/oxlint-plugin-vize), [oxlint release](https://github.com/oxc-project/oxc/releases/tag/oxlint_v1.97.0), [TypeScript registry](https://www.npmjs.com/package/typescript)

## Cargo cache follow-up after restore-only Rust PRs

[Forge #223](https://github.com/RemakeLive/TikTools-app/issues/223) compares
the main Rust lane, which no longer saves the full `target` archive from
PRs after [#229](https://github.com/RemakeLive/TikTools-app/pull/229), with
the separate minimum-supported-Rust (MSRV) lane. Times are whole runner
seconds from existing job steps (no extra workflow runs). The samples share
the same Cargo lockfile cache key within each lane, but not the same source
revision, base or warm state of unrelated caches.

| Lane and source | Cargo restore | Main workspace step | Focused client/CLI step | Total job |
| --- | ---: | ---: | ---: | ---: |
| [Rust PR, first cold target](https://github.com/RemakeLive/TikTools-app/actions/runs/48930584892/job/150491690176) | miss (1 s) | 415 s | n/a | 996 s |
| [Rust PR, repeat cold target](https://github.com/RemakeLive/TikTools-app/actions/runs/48932285231/job/150497277318) | miss (<1 s) | 379 s | n/a | 890 s |
| [Rust remake, warm target](https://github.com/RemakeLive/TikTools-app/actions/runs/48933750511/job/150502086055) | hit (199 s) | 287 s | n/a | 758 s |
| [Rust PR #239, warm target](https://github.com/RemakeLive/TikTools-app/actions/runs/48966332321/job/150607033117) | hit (197 s) | 264 s | n/a | 702 s |
| [Rust PR #242, warm target](https://github.com/RemakeLive/TikTools-app/actions/runs/48969522698/job/150616962350) | hit (167 s) | 208 s | n/a | 656 s |
| [MSRV remake, warm target](https://github.com/RemakeLive/TikTools-app/actions/runs/48933750511/job/150502086066) | hit (62 s) | 25 s | 68 s | 197 s |
| [MSRV PR #242, cold target](https://github.com/RemakeLive/TikTools-app/actions/runs/48969522698/job/150616962336) | miss (<1 s) | 167 s | 148 s | 390 s |

- The completed warm Rust jobs downloaded about 6.47 GB each. They spent
  167–199 seconds restoring it but were still shorter overall than the two
  cold Rust samples. Earlier uploads from PRs spent 124–146 seconds saving
  6.48–6.74 GB each. Those PR saves are gone from the main Rust lane; this
  is not a controlled estimate of how much faster the overall CI became.
- MSRV's warm job downloaded 2.23 GB. The cold #242 job uploaded its
  own MSRV archive (18 seconds), so restore-only for Rust does not mean
  every Cargo lane stopped saving on PRs. Keep the two policies distinct.
- On 2026-12-12 at 15:30 UTC the cache API showed 13 entries (17.98 GB
  decimal) split across `remake` and two open PR refs. This snapshot cannot
  explain evictions or provide a historical hit rate.
- Keep the main Rust policy for now. Compare future normal runs by matching
  runner, check set, toolchain, lockfile and cold/warm state before changing
  cache scope again. Track compile-unit overlap separately in
  [#232](https://github.com/RemakeLive/TikTools-app/issues/232) and
  [#234](https://github.com/RemakeLive/TikTools-app/issues/234).

For [Forge #234](https://github.com/RemakeLive/TikTools-app/issues/234), two
cold MSRV job logs ([remake](https://github.com/RemakeLive/TikTools-app/actions/runs/48935715778/job/150508568838)
and [#242](https://github.com/RemakeLive/TikTools-app/actions/runs/48969522698/job/150616962336))
list 211 and 212 matching package name/version pairs across the workspace
check and focused test steps. In each run 35 pairs are reported as
`Compiling` in both steps. The counts come from Cargo output segmented
by the job API step timestamps, not from Cargo unit IDs or fingerprints.
They do not establish that the features, profile or outputs match; the
workspace check and executable test steps serve different purposes.
Keep both checks until a matched unit-level measurement supports a change.

## Compare existing Rust and MSRV jobs locally

Use existing runs; this does not start or retry an Actions job. Download each
known run and the selected lane's logs to one scratch directory:

```bash
gh api repos/RemakeLive/TikTools-app/actions/runs/<run-id> > <dir>/run-<run-id>.json
gh api 'repos/RemakeLive/TikTools-app/actions/runs/<run-id>/jobs?per_page=100' > <dir>/jobs-<run-id>.json
gh api --allow-escape-sequences repos/RemakeLive/TikTools-app/actions/jobs/<job-id>/logs > <dir>/job-<job-id>.log
node docs/internal/forge/observe-ci.mjs <dir> rust <baseline-run-id> <candidate-run-id>
```

Use `msrv` to compare the minimum-supported-Rust lane instead. The helper reads
up to twelve runs per invocation and rejects snapshot files larger than 16 MiB.
Missing timing or cache data stays unknown. Fetch the run and jobs together
(the jobs API defaults to the latest attempt). If the metadata shows a job
carried over from an earlier attempt, the helper marks that sample unmatched.
The helper records cache-save outcomes separately from their durations.
It assigns Cargo summaries using the runner's command markers, or an
unambiguous API time window if a marker is absent. When two phases share
the same API second and the log cannot distinguish them, the summary is
left out of both phases and counted in `unassignedCargoTimings`.
Review the listed differences before comparing times. No listed difference means only
that the observed runner image, phase set and Cargo cache conditions agree;
the script cannot prove identical machine load, other caches, the PR merge
base, or compilation units. Use several matched samples and compare
compilation, required-check and total job duration separately.
