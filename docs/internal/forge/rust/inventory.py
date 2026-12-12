#!/usr/bin/env python3
"""Measure nextest cases from Actions logs and resolve them to Rust declarations.

Run inventory.py --help for inputs. Requires Python 3.11+ and offline Cargo
metadata (no compile). All emitted paths are relative to a source revision.
"""

import argparse
import csv
import json
import re
import subprocess
import zipfile
from collections import Counter, defaultdict
from dataclasses import dataclass
from decimal import Decimal
from pathlib import Path

TEST = re.compile(
    r"(?m)^[ \t]*#\[(?:tokio::)?test(?:\([^\]]*\))?\]"
    r"(?P<attrs>(?:\s*#\[[^\]]*\])*|)"
    r"\s*(?:pub(?:\([^)]*\))?\s+)?(?:async\s+)?fn\s+(?P<name>\w+)\s*\("
)
FN = re.compile(r"(?m)^\s*(?:pub(?:\([^)]*\))?\s+)?(?:async\s+)?fn\s+(\w+)\s*\(")
RESULT = re.compile(r"\s(PASS|LEAK|FAIL|TIMEOUT) \[\s*(\d+\.\d+)s\] \(\s*\d+/(\d+)\) (\S+) (\S+)$")
DOC_RESULT = re.compile(r" test ((?:crates/|tests/rust/)\S+\.rs) - (.*?)\(line (\d+)\).* \.\.\. (ok|ignored|FAILED)$")
LIBTEST_TARGET = re.compile(r" Running (?:unittests )?((?:src/|tests/)\S+\.rs) \(target/")
LIBTEST_CASE = re.compile(r" test (\S+) \.\.\. (ok|ignored|FAILED)$")
LIBTEST_SUMMARY = re.compile(r"test result: (?:ok|FAILED)\. (\d+) passed; (\d+) failed; (\d+) ignored;.*finished in (\d+\.\d+)s")
ANSI = re.compile(r"\x1b\[[0-?]*[ -/]*[@-~]")
MATRIX_MACROS = (
    "owner_approval_process_death",
    "owner_definition_process_death",
    "owner_library_process_death",
    "v2_auth_transition_cases",
)


@dataclass(frozen=True)
class Case:
    package: str
    path: str
    name: str
    line: int
    ignored: bool = False
    generated: bool = False


class Source:
    def __init__(self, root):
        self.root = root.resolve()
        self.revision = subprocess.check_output(
            ["git", "rev-parse", "HEAD"], cwd=self.root, text=True
        ).strip()
        metadata = subprocess.check_output(
            ["cargo", "metadata", "--offline", "--no-deps", "--format-version", "1"],
            cwd=self.root,
        )
        self.targets = {}
        self.crates = {}
        self.cases = defaultdict(list)
        self.cases_by_path = defaultdict(list)
        self.fns = defaultdict(set)
        self.support = {}
        self.fixture_crates = {}
        for package in json.loads(metadata)["packages"]:
            name = package["name"]
            package_root = Path(package["manifest_path"]).parent
            self.crates[name] = self.relative(package_root)
            for target in package["targets"]:
                target_path = self.relative(Path(target["src_path"]))
                kind = target["kind"][0]
                if kind == "test":
                    self.targets[f"{name}::{target['name']}"] = target_path
                elif kind == "bin":
                    self.targets[f"{name}::bin/{target['name']}"] = target_path
                elif kind in {"lib", "proc-macro", "rlib"}:
                    self.targets[name] = target_path
            files = sorted(package_root.rglob("*.rs"))
            standalone_tests = self.root / "tests/rust" / package_root.name
            files += sorted(standalone_tests.glob("**/*.rs"))
            for path in files:
                self.scan(name, path)
            for path in package_root.glob("tests/**/Cargo.toml"):
                self.fixture_crates[self.relative(path.parent)] = name

    def relative(self, path):
        return path.resolve().relative_to(self.root).as_posix()

    def scan(self, package, path):
        relative = self.relative(path)
        parts = Path(relative).parts
        if "target" in parts:
            return
        source = path.read_text(errors="replace")
        for match in FN.finditer(source):
            self.fns[package, match[1]].add(relative)
        for match in TEST.finditer(source):
            # An ignore attribute may be on either side of the test attribute.
            previous = source[max(0, match.start() - 300):match.start()]
            previous = re.search(r"(?:^|\n)([ \t]*#\[[^\]]*\]\s*)+$", previous)
            attrs = (previous[0] if previous else "") + match["attrs"]
            case = Case(package, relative, match["name"], source.count("\n", 0, match.start("name")) + 1,
                        bool(re.search(r"#\[ignore(?:\s*=|\])", attrs)))
            self.record(case)
        for macro in MATRIX_MACROS:
            definition = re.search(rf"^macro_rules! {macro} \{{(.*?)^\}}", source, re.M | re.S)
            invocation = re.search(rf"^{macro}! \{{(.*?)^\}}", source, re.M | re.S)
            if not definition or not invocation:
                continue
            suffixes = re.findall(r"fn \[<\$name (_\w+)>", definition[1])
            if not suffixes and "fn $name(" in definition[1]:
                suffixes = [""]
            if not suffixes:
                raise ValueError(f"{relative}: test matrix macro {macro} has no recognized declarations")
            for row in re.finditer(r"^\s*(\w+) =>", invocation[1], re.M):
                line = source.count("\n", 0, invocation.start(1) + row.start(1)) + 1
                for suffix in suffixes:
                    self.record(Case(package, relative, row[1] + suffix, line, generated=True))
        if "tests" in parts or Path(relative).stem in {"test", "tests"}:
            outside_workspace_target = relative not in self.targets.values()
            self.support[relative] = (package, outside_workspace_target)

    def record(self, case):
        self.cases[case.package, case.name].append(case)
        self.cases_by_path[case.path].append(case)

    def mapping(self, binary, name):
        package = binary.split("::")[0]
        leaf = name.split("::")[-1]
        candidates = self.cases[package, leaf]
        if len(candidates) == 1:
            return candidates[0], "matrix macro case" if candidates[0].generated else "declaration"
        target = self.targets.get(binary)
        target_matches = [case for case in candidates if case.path == target]
        if len(target_matches) == 1:
            return target_matches[0], "target declaration"
        if len(candidates) > 1:
            scored = [(module_score(case.path, name), case) for case in candidates]
            best = max(score for score, _ in scored)
            matches = [case for score, case in scored if score == best]
            if best > 0 and len(matches) == 1:
                return matches[0], "module declaration"
            return None, "ambiguous declaration"
        if target and (target in self.fns[package, leaf] or "::" in binary and "::" not in name):
            return Case(package, target, leaf, 0), "target fallback"
        return None, "unresolved"


def module_score(path, name):
    parts = Path(path).with_suffix("").parts[3:]
    if parts and parts[-1] in {"lib", "main", "mod"}:
        parts = parts[:-1]
    modules = name.split("::")[:-1]
    for size in range(len(parts), 0, -1):
        if tuple(modules[:size]) == parts[:size]:
            return size
    return 0


def results(path):
    with zipfile.ZipFile(path) as archive:
        member, = (item for item in archive.namelist() if re.fullmatch(r"\d+_rust\.txt", item))
        text = ANSI.sub("", archive.read(member).decode(errors="replace"))
    rows = [match.groups() for line in text.splitlines() if (match := RESULT.search(line))]
    expected = {int(row[2]) for row in rows}
    if expected != {len(rows)}:
        raise ValueError(f"{path}: parsed {len(rows)} rows with expected counts {expected}")
    identities = {(row[3], row[4]) for row in rows}
    if len(identities) != len(rows):
        raise ValueError(f"{path}: duplicate terminal test results")
    docs = [match.groups() for line in text.splitlines() if (match := DOC_RESULT.search(line))]
    features = []
    groups = []
    feature = None
    binary = None
    for line in text.splitlines():
        if "node scripts/cargo-with-linker.mjs test -p tiktools-core --locked --features native-tiktok --lib" in line:
            feature = "native-tiktok"
        elif "##[group]Run node scripts/cargo-with-linker.mjs test -p tiktools-cli --features local-web" in line:
            feature = "local-web"
        elif "##[group]Run" in line:
            feature = None
        if not feature:
            continue
        if match := LIBTEST_TARGET.search(line):
            target = match[1]
            if feature == "native-tiktok":
                binary = "tiktools-core"
            elif target == "src/main.rs":
                binary = "tiktools-cli::bin/tiktools"
            else:
                binary = f"tiktools-cli::{Path(target).stem}"
        if not binary:
            continue
        if match := LIBTEST_CASE.search(line):
            features.append([feature, binary, *match.groups()])
        if match := LIBTEST_SUMMARY.search(line):
            groups.append([feature, binary, *match.groups()])
            binary = None
    return rows, docs, features, groups


def write_csv(out, name, header, rows):
    with (out / name).open("w", newline="") as file:
        writer = csv.writer(file, lineterminator="\n")
        writer.writerow(header)
        writer.writerows(rows)


def aggregate(rows):
    if not rows:
        return [0, "", ""]
    durations = [row["seconds"] for row in rows]
    return [len(durations), sum(durations), max(durations)]


def current_mapping(current, historical, binary, name):
    direct, confidence = current.mapping(binary, name)
    if not historical or historical.line == 0:
        return direct, f"current {confidence}" if direct else confidence
    candidates = current.cases[historical.package, historical.name]
    aligned = [case for case in candidates if case.path == historical.path]
    if len(aligned) == 1:
        return aligned[0], "same path and function"
    if direct and direct.line and len(candidates) == 1:
        return direct, "relocated function"
    if historical.package not in current.crates:
        return None, "package absent from current workspace"
    return None, "no current same-name mapping"


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--source", type=Path, required=True, help="current source worktree")
    parser.add_argument("--out", type=Path, required=True)
    parser.add_argument("--sample", nargs=2, action="append", metavar=("RUN_LOG_ZIP", "EXACT_SOURCE_WORKTREE"),
                        required=True, help="repeat for each CI run")
    args = parser.parse_args()
    runs = set()
    for log, _ in args.sample:
        run = Path(log).stem
        if run in runs:
            parser.error(f"duplicate sample identifier {run!r}, use unique archive names")
        runs.add(run)
    current = Source(args.source)
    args.out.mkdir(parents=True, exist_ok=True)
    samples = []
    measured = []
    docs = []
    feature_cases = []
    feature_groups = []
    for log, source in args.sample:
        run = Path(log).stem
        historical = Source(Path(source))
        timings, doctests, libtest_cases, libtest_groups = results(log)
        samples.append((run, historical.revision, len(timings)))
        for status, seconds, _, binary, name in timings:
            before, baseline_match = historical.mapping(binary, name)
            now, current_match = current_mapping(current, before, binary, name)
            measured.append(dict(run=run, status=status, seconds=Decimal(seconds), binary=binary, name=name,
                                 package=binary.split("::")[0], baseline_path=before.path if before else "",
                                 baseline_line=before.line if before and before.line else "",
                                 baseline_match=baseline_match, current_path=now.path if now else "",
                                 current_line=now.line if now and now.line else "", current_match=current_match))
        for path, name, line, outcome in doctests:
            docs.append([run, path, name.strip(), line, outcome])
        for feature, binary, name, outcome in libtest_cases:
            before, _ = historical.mapping(binary, name)
            now, _ = current_mapping(current, before, binary, name)
            feature_cases.append([run, feature, binary, name, outcome,
                                  before.path if before else "", now.path if now else ""])
        feature_groups.extend([run, *group] for group in libtest_groups)

    write_csv(args.out, "nextest-cases.csv", measured[0].keys(),
              [list(row.values()) for row in sorted(measured, key=lambda row: (row["package"], row["binary"], row["name"], row["run"]))])
    write_csv(args.out, "doctests.csv", ["run", "baseline_path", "test", "line", "result"], docs)
    write_csv(args.out, "feature-cases.csv",
              ["run", "feature", "binary", "test", "result", "baseline_path", "current_path"], feature_cases)
    write_csv(args.out, "feature-groups.csv",
              ["run", "feature", "binary", "passed", "failed", "ignored", "runner_seconds"], feature_groups)
    write_csv(args.out, "samples.csv", ["run", "baseline_source_sha", "measured_test_count"], samples)
    ordered_runs = [sample[0] for sample in samples]
    totals_header = [f"{run}_{field}" for run in ordered_runs for field in ("cases", "sum_s", "max_s")]

    observations = defaultdict(list)
    package_observations = defaultdict(list)
    current_case_keys = set()
    historical_file_observations = defaultdict(list)
    for row in measured:
        path = row["current_path"]
        run = row["run"]
        historical_path = row["baseline_path"] or "<unresolved>"
        historical_file_observations[row["package"], historical_path, run].append(row)
        package_observations[row["package"], run].append(row)
        if path:
            observations[path, run].append(row)
            current_case_keys.add((path, row["name"].split("::")[-1]))
    feature_case_keys = {(row[-1], row[3].split("::")[-1]) for row in feature_cases}
    file_rows = []
    case_rows = []
    per_package = Counter()
    paths = sorted(set(current.cases_by_path) | {path for path, _ in observations})
    for path in paths:
        cases = current.cases_by_path[path]
        path_observations = [observations[path, run] for run in ordered_runs]
        package = cases[0].package if cases else next(row["package"] for rows in path_observations for row in rows)
        per_package[package] += len(cases)
        unmeasured = 0
        ignored = 0
        for case in sorted(cases, key=lambda case: case.line):
            has_observation = (case.path, case.name) in current_case_keys
            unmeasured += not has_observation
            ignored += case.ignored
            case_rows.append([package, case.path, case.line, case.name, case.ignored, case.generated, has_observation,
                              (case.path, case.name) in feature_case_keys])
        recommendations = {
            "crates/tiktools-plugin-loader/tests/napi_vm_native.rs": "Edit fixture build placement, keep independent test cases",
            "crates/tiktools-plugin-loader/src/process.rs": "Review reported descriptor leak, keep child-reaping assertion",
            "crates/tiktools-desktop/src/window/tests.rs": "Keep exact-history coverage, profile synchronization and workload",
            "crates/cloud-client/src/workspace_state/tests.rs": "Keep capacity atomicity, profile setup and tight-limit testability",
            "crates/tiktools-client/tests/owner_library.rs": "Keep end-to-end IPC contract, profile large fixture construction",
        }
        recommendation = recommendations.get(path, "Keep, record configuration coverage" if unmeasured == len(cases) and not any(path_observations) else "Keep")
        examples = sorted({case.name for case in cases} | {row["name"].split("::")[-1] for rows in path_observations for row in rows})
        longest = sorted([row for rows in path_observations for row in rows], key=lambda row: -row["seconds"])
        prioritized = list(dict.fromkeys(row["name"].split("::")[-1] for row in longest[:3]))
        coverage = " | ".join(list(dict.fromkeys(prioritized + examples))[:6])
        file_rows.append([package, path, len(cases), ignored, unmeasured,
                          *[value for rows in path_observations for value in aggregate(rows)], coverage, recommendation])
    write_csv(args.out, "files.csv",
              ["package", "current_path", "declared_tests", "explicit_ignored", "declared_without_timing",
               *totals_header, "representative_test_behaviors", "audit_recommendation"],
              sorted(file_rows))
    write_csv(args.out, "current-declarations.csv",
              ["package", "current_path", "line", "behavior_test_name", "explicit_ignored", "macro_generated", "baseline_timing_mapped", "feature_libtest_observed"], case_rows)
    historical_paths = {(pkg, path) for pkg, path, _ in historical_file_observations}
    write_csv(args.out, "historical-files.csv", ["package", "baseline_path", *totals_header],
              [[pkg, path, *[value for run in ordered_runs for value in aggregate(historical_file_observations[pkg, path, run])]]
               for pkg, path in sorted(historical_paths)])
    support_files = sorted((package, path, not outside) for path, (package, outside) in current.support.items() if path not in paths)
    write_csv(args.out, "support-files.csv", ["package", "current_path", "cargo_target", "audit_recommendation"],
              [[package, path, target, "Keep fixture or inspect unmeasured target"] for package, path, target in support_files])
    packages = sorted(set(current.crates) | {package for package, _ in package_observations})
    package_rows = []
    for package in packages:
        current_files = sum(row[0] == package for row in file_rows)
        recommendation = "Keep and profile test hot spots" if package in {"tiktools-core", "tiktools-desktop", "tiktools-plugin-loader", "cloud-client", "tiktools-client"} else "Keep"
        if package not in current.crates:
            recommendation = "Measure in owning standalone repository"
        package_rows.append([package, current.crates.get(package, ""), current_files, per_package[package],
                             *[value for run in ordered_runs for value in aggregate(package_observations[package, run])], recommendation])
    write_csv(args.out, "crates.csv",
              ["package", "current_workspace_path", "current_test_files", "declared_tests", *totals_header, "audit_recommendation"],
              package_rows)
    write_csv(args.out, "fixture-crates.csv", ["parent_package", "fixture_path"],
              [[parent, path] for path, parent in sorted(current.fixture_crates.items())])
    (args.out / "current-source-sha.txt").write_text(current.revision + "\n")
    for run in ordered_runs:
        rows = [row for row in measured if row["run"] == run]
        print(run, dict(Counter(row["baseline_match"] for row in rows)))
        print("  current", dict(Counter(row["current_match"] for row in rows)))


if __name__ == "__main__":
    main()
