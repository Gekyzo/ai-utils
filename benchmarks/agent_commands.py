"""Measure warm subprocess latency for aucat, aufind, and audiff on a fixed fixture.

Run with: python3 benchmarks/agent_commands.py --bin-dir target/release \
  --csv benchmarks/results/agent_commands.csv
"""

import argparse
import csv
import os
import random
import statistics
import subprocess
import tempfile
import time
from pathlib import Path


def git(root: Path, *args: str, env: dict[str, str]) -> None:
    subprocess.run(["git", "-C", str(root), *args], env=env, check=True, stdout=subprocess.DEVNULL)


def fixture(root: Path, env: dict[str, str]) -> Path:
    source = root / "src"
    source.mkdir()
    for index in range(300):
        name = f"module_{index:03}.rs"
        lines = [f"pub fn operation_{index}_{n}() {{}}\n" for n in range(20)]
        if index % 30 == 0:
            lines[0] = f"pub fn authenticate_request_{index}() {{}}\n"
        (source / name).write_text("".join(lines))
    large = source / "service.rs"
    large.write_text("".join(
        f"pub fn service_{n}() {{\n" + "    let _value = 0;\n" * 38 + "}\n"
        for n in range(20)
    ))

    git(root, "init", "-q", env=env)
    git(root, "add", "src", env=env)
    git(
        root, "-c", "user.name=Benchmark", "-c", "user.email=benchmark@example.invalid",
        "commit", "-qm", "Baseline", env=env,
    )
    for index in range(5):
        path = source / f"module_{index:03}.rs"
        body = path.read_text().replace(
            f"pub fn operation_{index}_1() {{}}",
            f"pub fn operation_{index}_1(value: usize) {{ let _ = value; }}",
        )
        path.write_text(body)
    return large


def validate(commands: dict[str, list[str]], large: Path, env: dict[str, str]) -> dict[str, int]:
    import json

    sizes = {}
    for name, command in commands.items():
        output = subprocess.run(command, env=env, capture_output=True, check=True)
        data = json.loads(output.stdout)
        if name == "aucat outline":
            assert len(data["items"]) == 20
        elif name == "aucat lines":
            assert data["start_line"] == 400 and data["end_line"] == 450
            assert data["content"] == "".join(large.read_text().splitlines(keepends=True)[399:450])
        elif name == "aufind":
            assert len(data["results"]) == 10 and data["files_inspected"] == 301
            assert data["complete"] is True and data["truncated"] is False
        elif name == "audiff":
            assert len(data["files"]) == 5
            assert all(len(entry["declarations"]) == 1 for entry in data["files"])
        sizes[name] = len(output.stdout)
    return sizes


def timed(command: list[str], env: dict[str, str]) -> float:
    start = time.perf_counter_ns()
    subprocess.run(command, env=env, stdout=subprocess.DEVNULL, check=True)
    return (time.perf_counter_ns() - start) / 1_000_000


def main() -> None:
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--bin-dir", type=Path, default=Path("target/release"))
    parser.add_argument("--runs", type=int, default=40)
    parser.add_argument("--csv", type=Path, help="Write raw timings to CSV")
    args = parser.parse_args()
    if args.runs < 2:
        parser.error("--runs must be at least 2")
    binaries = args.bin_dir.resolve()
    for name in ("aucat", "aufind", "audiff"):
        if not (binaries / name).is_file():
            parser.error(f"missing {binaries / name}; run cargo build --release first")

    env = dict(os.environ, LC_ALL="C", GIT_CONFIG_NOSYSTEM="1", GIT_CONFIG_GLOBAL="/dev/null")
    with tempfile.TemporaryDirectory(prefix="au-commands-benchmark-") as temporary:
        root = Path(temporary)
        large = fixture(root, env)
        commands = {
            "aucat outline": [str(binaries / "aucat"), str(large), "--outline"],
            "aucat lines": [str(binaries / "aucat"), str(large), "--lines", "400:450"],
            "aufind": [str(binaries / "aufind"), "authenticate request", "--root", str(root), "--max-results", "10"],
            "audiff": [str(binaries / "audiff"), "--root", str(root)],
        }
        output_bytes = validate(commands, large, env)
        for _ in range(5):
            for command in commands.values():
                timed(command, env)

        samples = {name: [] for name in commands}
        rows = []
        rng = random.Random(42)
        for trial in range(1, args.runs + 1):
            order = list(commands.items())
            rng.shuffle(order)
            for position, (name, command) in enumerate(order, start=1):
                elapsed = timed(command, env)
                samples[name].append(elapsed)
                rows.append((trial, position, name, f"{elapsed:.6f}"))

    if args.csv:
        args.csv.parent.mkdir(parents=True, exist_ok=True)
        with args.csv.open("w", newline="") as output:
            writer = csv.writer(output, lineterminator="\n")
            writer.writerow(("trial", "position", "command", "elapsed_ms"))
            writer.writerows(rows)

    print("Fixture: 301 Rust files; 6,020 functions; 5 tracked files changed")
    print(f"Warm-up: 5 per command; timed: {args.runs} per command; seed: 42; subprocess startup included")
    for name, values in samples.items():
        sorted_values = sorted(values)
        p95 = sorted_values[(95 * len(values) + 99) // 100 - 1]
        print(f"{name:14} median={statistics.median(values):.3f} ms  p95={p95:.3f} ms  output={output_bytes[name]} bytes")


if __name__ == "__main__":
    main()
