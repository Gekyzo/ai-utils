"""Compare auls scans with validated cache hits on a temporary fixture."""

import argparse
import csv
import os
import random
import statistics
import subprocess
import tempfile
import time
from pathlib import Path


def timed(command, env):
    start = time.perf_counter_ns()
    subprocess.run(command, env=env, stdout=subprocess.DEVNULL, check=True)
    return (time.perf_counter_ns() - start) / 1_000_000


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--auls", type=Path, default=Path("target/release/auls"))
    parser.add_argument("--runs", type=int, default=40)
    parser.add_argument("--csv", type=Path, help="Write raw timings to CSV")
    args = parser.parse_args()
    if args.runs < 2:
        parser.error("--runs must be at least 2")
    binary = args.auls.resolve()

    with tempfile.TemporaryDirectory(prefix="auls-cache-benchmark-") as temporary:
        base = Path(temporary)
        root = base / "project"
        root.mkdir()
        for index in range(1000):
            (root / f"file-{index:04}.txt").touch()
        source = root / "src/main/java/example"
        source.mkdir(parents=True)
        for index in range(400):
            (source / f"Class{index:04}.java").write_text(f"class Class{index:04} {{}}\n")
        (root / "pom.xml").write_text("<project><modelVersion>4.0.0</modelVersion></project>\n")
        env = dict(os.environ, XDG_CACHE_HOME=str(base / "cache"), LC_ALL="C")
        commands = {}
        for context in ("plain", "project"):
            prefix = [str(binary), str(root)]
            if context == "project":
                prefix += ["--context", "project"]
            commands[f"{context} uncached"] = prefix + ["--format", "text", "--cache", "off"]
            commands[f"{context} cached"] = prefix + ["--format", "text"]

        # Warm the filesystem, then time each first cache fill separately.
        for command in commands.values():
            timed(command if command[-2:] == ["--cache", "off"] else command + ["--cache", "off"], env)
        first = {name: timed(command, env) for name, command in commands.items() if name.endswith(" cached")}
        rows = [("first_fill", name, 1, f"{elapsed:.6f}") for name, elapsed in first.items()]
        samples = {name: [] for name in commands}
        rng = random.Random(42)
        for trial in range(1, args.runs + 1):
            order = list(commands.items())
            rng.shuffle(order)
            for name, command in order:
                elapsed = timed(command, env)
                samples[name].append(elapsed)
                rows.append(("warm", name, trial, f"{elapsed:.6f}"))

    if args.csv:
        args.csv.parent.mkdir(parents=True, exist_ok=True)
        with args.csv.open("w", newline="") as output:
            writer = csv.writer(output, lineterminator="\n")
            writer.writerow(("phase", "command", "trial", "elapsed_ms"))
            writer.writerows(rows)

    print("Fixture: 1,000 root files; 400 Java files; warm filesystem; process startup included")
    for name, values in samples.items():
        values.sort()
        p95 = values[max(0, (95 * len(values) + 99) // 100 - 1)]
        print(f"{name:18} median={statistics.median(values):.3f} ms  p95={p95:.3f} ms")
    for name, elapsed in first.items():
        print(f"{name} first fill: {elapsed:.3f} ms")


if __name__ == "__main__":
    main()
