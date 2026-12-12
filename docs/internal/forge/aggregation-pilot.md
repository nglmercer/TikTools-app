# Aggregation and rankings extraction pilot

Keep aggregation in the TikTools workspace for now. A dependency-free score core worked as a revision-pinned dependency in two separate Cargo workspaces. The pilot has one simulated consumer, no identified external maintainer, and no measured CI savings that justify a separate release. This records the pilot for [aggregation extraction #173](https://github.com/RemakeLive/TikTools-app/issues/173) and the publishing decision for [Rust and CI audit #161](https://github.com/RemakeLive/TikTools-app/issues/161).

## Library boundary

| Layer | Candidate API and responsibilities |
| --- | --- |
| Standalone score core | `AggregationCore::new`, `apply`, `reassign`, `remove`, `score`, `top`, `is_in_top`, `total`, `participants`, `revision`, `touch`, `reset`, `set_capacity` and `with_revision`. Four arithmetic and admission errors cover capacity, overflow, invalid keys and insufficient score. The existing `ranking::RankingIndex` is re-exported through TikTools for compatibility. |
| TikTools | Keep the existing `Aggregation`, `Entry`, `EntryMetadata`, `Snapshot`, and `Engine` interfaces. Keep source normalization and deduplication, presentation fields, serialization and schemas, source rules, time windows, limits, integrity diagnostics, and durable checkpoints and assignments. The wrapper maps errors, drops metadata for keys removed by reassignment or expiry, and maps ordered scores into the existing DTOs. |

The library accepts UTF-8 keys of 1–512 bytes and checked weighted `u64` changes. The index sorts by descending score, then ascending key. `top` borrows the ordered prefix. A caller can materialize a snapshot with `top`, `total`, `participants` and `revision` under the same read lock. `reassign` and `remove` return whether the source key left the ranking. Checkpoint and assignment rebuilds validate data in TikTools and use `with_revision` to set the revision on a staged replacement. Assignment rebuilds count as one logical change regardless of how many rows they import.

The independent consumer is a warehouse scan fixture. It translates boxes and units per box into weighted SKU counts, then tests deterministic ties, a full ranking, invalid identities, multiplication and total overflow, zero updates, reassignment at capacity, and full and partial score changes. Both the app and fixture resolve the exact same local Git commit through Cargo. A production consumer would need an owner to test its integration and coordinate upgrades. Maintaining a release would require an API and compatibility policy, separate CI across supported toolchains, pinned app upgrades and a rollback pin, and maintenance of both repos' release and security processes.

## Correctness and build cost

Measured on an AMD BC-250 with Linux x86-64, Rust 1.100.1, two Cargo jobs, cached dependency sources and compiler wrappers disabled. Both copies start at `e36ee1be307c54d00782d3a5dfb136358f94bb1a`. Each of three paired test trials used an empty target directory and then reran the same command against its populated target. Both copies passed all 16 existing aggregation tests, including capacity, atomic overflow and reassignment, rolling expiry, metadata and checkpoints. The warehouse fixture passed in its separate workspace.

| Focused cost | Workspace crate | Extracted core and TikTools wrapper |
| --- | ---: | ---: |
| Cold focused tests, median wall time | 11.571 s (10.954–11.666) | 11.660 s (11.174–11.950) |
| Warm focused tests, median wall time | 1.515 s (1.468–1.532) | 1.771 s (1.306–1.785) |
| Main app library unit in cold Cargo timing reports, median | 1.76 s | 1.53 s |
| New core library unit in cold Cargo timing reports, median | — | 0.23 s |
| Cold release build of the throughput example, one observation | 16.536 s | 16.700 s |

The install and runner costs of a new GitHub workflow were outside this local run. The [existing Rust CI inventory](rust/README.md) reports 0.241 s and 0.175 s of summed case time for this crate across two Linux samples. The [workflow baseline](workflows.md) records 10:08 and 8:12 for the full workspace-test step. Local build timings show where the compilation moved. A Git pin shares source identity, while compiled reuse still requires a matching cache for each target, profile, toolchain and build configuration.

## Throughput

The existing `examples/throughput.rs` ran seven times per variant in alternating order. The harness checks the results after the timed section. Across every run, both variants retained 4,096 participants and zero rejected events per batch. They agreed on the total score and revision and produced matching digests of the ordered keys, ranks and scores for both the visible top 10 and the complete ranking.

| Events | Baseline update median and range | Extracted update median and range | Median top-10 snapshot, baseline and extracted |
| ---: | ---: | ---: | ---: |
| 10,000 | 5.41 ms (5.36–6.09) | 5.43 ms (5.26–6.21) | 2.9 µs / 3.1 µs |
| 100,000 | 53.27 ms (52.90–53.89) | 52.63 ms (50.71–55.80) | 4.0 µs / 3.9 µs |
| 1,000,000 | 554.70 ms (525.40–581.80) | 525.96 ms (519.38–537.57) | 4.6 µs / 4.1 µs |

The million-event batch favored the split in this run and its ranges overlapped. An earlier seven-pair run with the machine's compiler cache enabled yielded 544.01 ms and 548.76 ms. Treat the measured throughput as comparable until a larger controlled comparison establishes a repeatable difference.

## Reproduce

Use Linux, Python 3, GNU tar, Git, Rust with `rustfmt`, and the pinned app checkout's Cargo dependencies in the local registry and Git caches. Verify that your checkout contains the pinned baseline commit.

```sh
git cat-file -e 'e36ee1be307c54d00782d3a5dfb136358f94bb1a^{commit}'
```

If Git cannot find the baseline, fetch that commit or deepen the checkout before running the pilot. `cargo fetch --locked` at the pinned app source can populate missing Cargo dependencies.

Run `python3 docs/internal/forge/aggregation-pilot/reproduce.py` from this checkout. The harness lives alongside the [warehouse fixture](aggregation-pilot/consumer.rs). It disables compiler wrappers, runs Cargo with two build jobs and isolates both target output and intermediate artifacts for each trial. It prints the directory containing temporary source, test logs and Cargo timing reports. It uses a private local Git repository for the library and resolves its revision before any measured build.
