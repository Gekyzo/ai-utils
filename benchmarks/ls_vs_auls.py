"""Measure warm directory-listing latency for ls and auls.

Run with: python3 benchmarks/ls_vs_auls.py --auls target/release/auls --csv benchmarks/results/ls_vs_auls.csv
"""

import argparse
import csv
import os
import random
import shutil
import statistics
import subprocess
import tempfile
import time
from pathlib import Path


def create_fixture(root: Path) -> None:
    for index in range(1000):
        (root / f"file-{index:04}.txt").touch()
    for directory_index in range(40):
        directory = root / f"dir-{directory_index:02}"
        directory.mkdir()
        for nested_index in range(10):
            nested = directory / f"nested-{nested_index:02}"
            nested.mkdir()
            for file_index in range(10):
                (nested / f"file-{file_index:02}.txt").touch()


def main() -> None:
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--auls", type=Path, help="Path to the auls binary (defaults to PATH)")
    parser.add_argument("--csv", type=Path, help="Write each timed run to CSV")
    args = parser.parse_args()

    ls = shutil.which("ls")
    auls = str(args.auls) if args.auls else shutil.which("auls")
    if not ls or not auls:
        parser.error("both ls and auls must be on PATH")

    environment = dict(os.environ, LC_ALL="C")
    with tempfile.TemporaryDirectory(prefix="auls-benchmark-") as temporary:
        root = Path(temporary)
        create_fixture(root)
        commands = {
            "ls -A1": [ls, "-A1", "--color=never", str(root)],
            "ls -Al": [ls, "-Al", "--color=never", str(root)],
            "auls text": [auls, str(root), "--format", "text", "--cache", "off"],
        }
        for _ in range(5):
            for command in commands.values():
                subprocess.run(command, env=environment, stdout=subprocess.DEVNULL, check=True)

        samples = {name: [] for name in commands}
        rows = []
        randomizer = random.Random(42)
        for trial in range(1, 41):
            ordered = list(commands.items())
            randomizer.shuffle(ordered)
            for position, (name, command) in enumerate(ordered, start=1):
                start = time.perf_counter_ns()
                subprocess.run(command, env=environment, stdout=subprocess.DEVNULL, check=True)
                milliseconds = (time.perf_counter_ns() - start) / 1_000_000
                samples[name].append(milliseconds)
                rows.append((trial, position, name, f"{milliseconds:.6f}"))

    if args.csv:
        args.csv.parent.mkdir(parents=True, exist_ok=True)
        with args.csv.open("w", newline="") as output:
            writer = csv.writer(output, lineterminator="\n")
            writer.writerow(("trial", "position", "command", "elapsed_ms"))
            writer.writerows(rows)

    print("Fixture: 1,000 root files; 40 root directories; 400 nested directories; 4,000 nested files")
    print("Warm-up: 5 per command; timed: 40 per command; output: /dev/null")
    for name, values in samples.items():
        values.sort()
        print(f"{name:10} median={statistics.median(values):.3f} ms  p95={values[37]:.3f} ms")


if __name__ == "__main__":
    main()
