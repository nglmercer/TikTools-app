#!/usr/bin/env python3
"""Build the #173 extraction in temporary checkouts and compare it to the pinned app."""

import json
import os
from pathlib import Path
import shutil
import statistics
import subprocess
import tempfile
import time


PILOT = Path(__file__).resolve().parent
REPO = PILOT.parents[3]
BASE = "e36ee1be307c54d00782d3a5dfb136358f94bb1a"
AGGREGATION = Path("crates/tiktools-aggregation")
CARGO = ["cargo", "--config", "build.jobs=2"]


def run(args, cwd, **kwargs):
    return subprocess.run(args, cwd=cwd, check=True, **kwargs)


def replace(text, before, after):
    if text.count(before) != 1:
        raise ValueError(f"Pilot source differed from the pinned revision: {before!r}")
    return text.replace(before, after)


def rewrite(path, edits):
    text = path.read_text()
    for before, after in edits:
        text = replace(text, before, after)
    path.write_text(text)


def extract(app, library):
    app_src = app / AGGREGATION / "src"
    lib_src = library / "src"
    lib_src.mkdir(parents=True)
    shutil.move(app_src / "ranking.rs", lib_src / "ranking.rs")
    path = app_src / "lib.rs"
    before, aggregate = path.read_text().split("/// In-memory state for a single scope.")
    aggregate, after = aggregate.split("impl Snapshot {")
    declaration, queries = aggregate.split("    /// Read one score")
    declaration, metadata = declaration.split("    fn update_metadata(")
    metadata, reassignment = metadata.split("    /// Atomically move")
    reassignment, expiry = reassignment.split("    fn expire(")
    _, expiry_body = expiry.split("        self.total -= amount;", 1)
    queries, snapshot = queries.split("    /// Copies at most", 1)

    # Preserve the original hot-path score and index operations. The wrapper
    # owns metadata and the projection into TikTools' published DTOs.
    core = """//! Bounded, incremental integer aggregation for one scope.
#![forbid(unsafe_code)]
pub mod ranking;
use std::collections::HashMap;

#[derive(Debug, PartialEq, Eq)]
pub enum Error {
    Capacity,
    Overflow,
    InvalidKey,
    InsufficientScore,
}

/// In-memory state for a single scope.""" + declaration
    core = replace(core, "    metadata: HashMap<String, EntryMetadata>,\n", "")
    core = replace(core, "            metadata: HashMap::new(),\n", "")
    core = replace(core, "struct Aggregation {", "struct AggregationCore {")
    core = replace(core, "impl Aggregation {", "impl AggregationCore {")
    core = replace(core, "    pub fn apply(", "    #[inline]\n    pub fn apply(")
    move_score = "    /// Atomically move" + reassignment
    move_score = replace(move_score, ") -> Result<(), Error>", ") -> Result<bool, Error>")
    move_score = replace(move_score, "            self.metadata.remove(from);\n", "")
    move_score = replace(move_score, "        Ok(())", "        Ok(new_source == 0)")
    remove = """    /// Remove accounted score and report whether the key left the ranking.
    pub fn remove(&mut self, key: &str, amount: u64) -> Result<bool, Error> {
        let revision = self.revision.checked_add(1).ok_or(Error::Overflow)?;
        let previous = self.score(key).ok_or(Error::InsufficientScore)?;
        let score = previous.checked_sub(amount).ok_or(Error::InsufficientScore)?;
        self.total -= amount;""" + expiry_body
    remove = replace(remove, "            self.metadata.remove(key);\n", "")
    remove = replace(remove, "        Ok(())", "        Ok(score == 0)")
    queries = replace("    /// Read one score" + queries, "        self.metadata.clear();\n", "")
    queries = replace(queries, "    /// labels, metadata, or snapshot entries.", "    /// the ordered scores.")
    (lib_src / "lib.rs").write_text(core + move_score + remove + queries + """    pub fn total(&self) -> u64 {
        self.total
    }

    pub fn participants(&self) -> usize {
        self.scores.len()
    }

    /// Borrow the top scores, ordered by descending score then ascending key.
    pub fn top(&self, limit: usize) -> impl Iterator<Item = (&str, u64)> {
        self.index.top(limit)
    }

    /// Assign the caller's revision to a fully rebuilt projection.
    #[must_use]
    pub fn with_revision(mut self, revision: u64) -> Self {
        self.revision = revision;
        self
    }
}
""")

    before = replace(
        before,
        "pub mod ranking;",
        "pub use aggregation_core::ranking;\nuse aggregation_core::AggregationCore;",
    )
    snapshot = replace(snapshot, "            .index", "            .core")
    snapshot = replace(snapshot, "revision: self.revision,", "revision: self.revision(),")
    snapshot = replace(snapshot, "total_score: self.total,", "total_score: self.core.total(),")
    snapshot = snapshot.replace("self.scores.len()", "self.core.participants()")
    wrapper = """impl From<aggregation_core::Error> for Error {
    fn from(error: aggregation_core::Error) -> Self {
        match error {
            aggregation_core::Error::Capacity => Self::Capacity,
            aggregation_core::Error::Overflow => Self::Overflow,
            aggregation_core::Error::InvalidKey => Self::InvalidKey,
            aggregation_core::Error::InsufficientScore => Self::InsufficientScore,
        }
    }
}

/// In-memory state and presentation data for a single scope.
pub struct Aggregation {
    core: AggregationCore,
    metadata: HashMap<String, EntryMetadata>,
}

impl Aggregation {
    pub fn new(capacity: usize) -> Self {
        Self {
            core: AggregationCore::new(capacity),
            metadata: HashMap::new(),
        }
    }

    #[inline]
    pub fn apply(&mut self, key: &str, delta: u64, weight: u64) -> Result<(), Error> {
        self.core.apply(key, delta, weight).map_err(Error::from)
    }

    fn update_metadata(""" + replace(metadata, "self.scores.contains_key(key)", "self.score(key).is_some()") + """    /// Move accounted score and discard metadata for a removed source key.
    pub fn reassign(&mut self, from: &str, to: &str, amount: u64, additional: u64) -> Result<(), Error> {
        if self.core.reassign(from, to, amount, additional)? {
            self.metadata.remove(from);
        }
        Ok(())
    }

    fn expire(&mut self, key: &str, amount: u64) -> Result<(), Error> {
        if self.core.remove(key, amount)? {
            self.metadata.remove(key);
        }
        Ok(())
    }

    pub fn score(&self, key: &str) -> Option<u64> {
        self.core.score(key)
    }

    pub fn is_in_top(&self, key: &str, limit: usize) -> bool {
        self.core.is_in_top(key, limit)
    }

    pub fn revision(&self) -> u64 {
        self.core.revision()
    }

    pub fn set_capacity(&mut self, capacity: usize) {
        self.core.set_capacity(capacity);
    }

    pub fn touch(&mut self) -> Result<(), Error> {
        self.core.touch().map_err(Error::from)
    }

    pub fn reset(&mut self) -> Result<(), Error> {
        self.core.reset()?;
        self.metadata.clear();
        Ok(())
    }

    /// Copies at most""" + snapshot
    path.write_text(before + wrapper + "impl Snapshot {" + after)
    engine = app_src / "engine"
    rewrite(engine / "snapshots.rs", [
        ("!ranking.state.scores.contains_key(key)", "ranking.state.score(key).is_none()"),
    ])
    rewrite(engine / "assignments.rs", [
        (
            "candidate.revision = revision;\n        ranking.state = candidate;",
            "candidate.core = candidate.core.with_revision(revision);\n        ranking.state = candidate;",
        ),
    ])
    rewrite(engine / "checkpoints.rs", [
        ("state.total !=", "state.core.total() !="),
        ("state.scores.len()", "state.core.participants()"),
        (
            """state
                        .scores
                        .iter()
                        .any(|(key, score)| totals.get(key.as_str()) != Some(score))""",
            "totals.iter().any(|(key, score)| state.score(key) != Some(*score))",
        ),
        ("!state.scores.is_empty()", "state.core.participants() > 0"),
        ("state.revision = snapshot.revision;", "state.core = state.core.with_revision(snapshot.revision);"),
    ])


def add_benchmark_check(app):
    path = app / AGGREGATION / "examples/throughput.rs"
    # Observe all ranked scores and counters after the existing timed region.
    rewrite(path, [("\n    }\n}", """
        use std::hash::{DefaultHasher, Hash, Hasher};
        let full = engine.selection_snapshot("mixed").unwrap();
        let mut hash = DefaultHasher::new();
        (full.total_score, full.total_participants, full.revision, full.rejected).hash(&mut hash);
        for row in [&snapshot.entries, &full.entries] {
            row.len().hash(&mut hash);
            for entry in row {
                (&entry.key, entry.rank, entry.score).hash(&mut hash);
            }
        }
        println!("result={:x} total={} revision={}", hash.finish(), full.total_score, full.revision);
    }
}""")])


def cargo_environment(target):
    return {
        **os.environ,
        "CARGO_TARGET_DIR": str(target),
        "CARGO_BUILD_BUILD_DIR": str(target / "build-artifacts"),
        "RUSTC_WRAPPER": "",
        "RUSTC_WORKSPACE_WRAPPER": "",
        "RUSTDOC": "rustdoc",
    }


def build(label, cwd, target, args, *, example=None):
    command = CARGO + args
    if example is not None:
        command.append("--message-format=json-render-diagnostics")
    start = time.monotonic()
    with (target.parent / f"{label}.log").open("w") as log:
        stdout = subprocess.PIPE if example is not None else log
        result = run(command, cwd, env=cargo_environment(target), stdout=stdout, stderr=log, text=True)
    print(f"{label} seconds={time.monotonic() - start:.3f}", flush=True)
    if example is None:
        return None
    for line in result.stdout.splitlines():
        message = json.loads(line)
        if message["reason"] == "compiler-artifact" and message["executable"]:
            artifact = message["target"]
            if artifact["kind"] == ["example"] and artifact["name"] == example:
                return Path(message["executable"])
    raise RuntimeError(f"Cargo did not report an executable for example {example!r}")


def benchmark(binaries):
    timings = {}
    snapshots = {}
    checks = {}
    for round_index in range(7):
        order = list(binaries) if round_index % 2 == 0 else list(reversed(binaries))
        for label in order:
            result = run([binaries[label]], binaries[label].parent, capture_output=True, text=True)
            rows = result.stdout.splitlines()
            print(f"{label} repetition={round_index + 1}\n{result.stdout}", end="", flush=True)
            for row in rows[::2]:
                measures = dict(part.split("=") for part in row.split())
                key = label, int(measures["events"])
                timings.setdefault(key, []).append(float(measures["elapsed_ms"]))
                snapshots.setdefault(key, []).append(float(measures["snapshot_us"]))
            checks.setdefault(label, set()).add(tuple(rows[1::2]))
    if len(checks["baseline"]) != 1 or checks["baseline"] != checks["extracted"]:
        raise RuntimeError(f"Benchmark results diverged: {checks}")
    for (label, events), values in timings.items():
        print(
            f"{label} events={events} median_elapsed_ms={statistics.median(values):.2f} "
            f"range={min(values):.2f}–{max(values):.2f} "
            f"median_snapshot_us={statistics.median(snapshots[label, events]):.1f}"
        )


def main():
    work = Path(tempfile.mkdtemp(prefix="tiktools-aggregation-pilot-"))
    print(f"Pilot files and logs: {work}", flush=True)
    baseline = work / "baseline"
    baseline.mkdir()
    archive = work / "source.tar"
    run(["git", "archive", "--output", archive, BASE], REPO)
    run(["tar", "xf", archive], baseline)
    archive.unlink()
    extracted = work / "extracted"
    shutil.copytree(baseline, extracted, symlinks=True)
    library = work / "aggregation-core"
    extract(extracted, library)
    (library / "Cargo.toml").write_text("""[package]
name = "aggregation-core"
version = "0.1.0"
edition = "2021"
rust-version = "1.100"
license = "MIT"
publish = false
""")
    shutil.copyfile(baseline / "LICENSE", library / "LICENSE")
    run(["rustfmt", "--edition", "2021", library / "src/lib.rs"], work)
    run(["git", "init", "--quiet", "--template="], library)
    run(["git", "add", "."], library)
    run([
        "git", "-c", "user.name=Forge pilot", "-c", "user.email=forge@example.invalid",
        "-c", "commit.gpgsign=false", "commit", "--quiet", "-m", "Extract bounded aggregation",
    ], library)
    revision = run(["git", "rev-parse", "HEAD"], library, capture_output=True, text=True).stdout.strip()
    dependency = f'aggregation-core = {{ git = "{library.as_uri()}", rev = "{revision}" }}'
    consumer = work / "warehouse"
    consumer.mkdir()
    (consumer / "Cargo.toml").write_text(f"""[package]
name = "warehouse"
version = "0.1.0"
edition = "2021"
publish = false

[dependencies]
{dependency}

[[test]]
name = "scans"
path = "scans.rs"
""")
    shutil.copyfile(PILOT / "consumer.rs", consumer / "scans.rs")
    # Cargo must fetch the pinned file:// repository once. This manifest has
    # zero registry dependencies, so the fetch stays entirely local.
    setup_env = cargo_environment(work / "setup-target")
    run(CARGO + ["generate-lockfile"], consumer, env=setup_env)
    rewrite(extracted / AGGREGATION / "Cargo.toml", [
        ("[dependencies]\n", f"[dependencies]\n{dependency}\n"),
    ])
    run(CARGO + ["update", "--workspace", "--offline"], extracted, env=setup_env)

    test_args = ["test", "-p", "tiktools-aggregation", "--locked", "--offline", "--timings"]
    for trial in range(1, 4):
        order = [baseline, extracted] if trial % 2 else [extracted, baseline]
        for app in order:
            target = work / f"{app.name}-trial-{trial}-target"
            build(f"{app.name}-cold-test-{trial}", app, target, test_args)
            build(f"{app.name}-warm-test-{trial}", app, target, test_args)

    binaries = {}
    for app in [baseline, extracted]:
        add_benchmark_check(app)
        target = work / f"{app.name}-release-target"
        binaries[app.name] = build(f"{app.name}-release-example", app, target, [
            "build", "-p", "tiktools-aggregation", "--example", "throughput", "--release", "--locked", "--offline",
        ], example="throughput")
    build("warehouse-test", consumer, work / "warehouse-target", ["test", "--locked", "--offline"])
    benchmark(binaries)


if __name__ == "__main__":
    main()
