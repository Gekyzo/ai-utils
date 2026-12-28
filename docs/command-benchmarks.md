# Command latency benchmark

The [benchmark script](../benchmarks/agent_commands.py) measures warm subprocess latency for the implemented `aucat`, `aufind`, and `audiff` CLIs. It creates a temporary Git repository with 301 Rust files and 6,020 functions. One 800-line file has 20 functions for source reading; 10 other files contain an authentication query match. Five tracked files have changed function signatures relative to the fixture commit. The script checks command results before timing them.

```bash
cargo build --release --offline
python3 benchmarks/agent_commands.py \
  --bin-dir target/release \
  --csv benchmarks/results/agent_commands.csv
```

The script performs five warm-up calls per command, then 40 timed calls in randomized order with seed 42. It discards timed standard output and measures `perf_counter_ns` around each subprocess, including process startup and Git work. The table uses the median and nearest-rank 95th percentile of the [160 raw timing samples](../benchmarks/results/agent_commands.csv). Output bytes were measured from one untimed JSON call per command.

Measured on 28 December 2026 in Linux WSL2 (kernel 6.18.54.1, x86_64, Intel Core Ultra 7 255H), with Rust 1.100.1, Python 3.12.3, and Git 2.43.0. The release binaries were built from this repository's working tree.

| Command | Fixture operation | Median | 95th percentile | JSON output |
| --- | --- | ---: | ---: | ---: |
| `aucat --outline` | Outline 800 lines and 20 functions | 0.876 ms | 1.140 ms | 2,276 bytes |
| `aucat --lines 400:450` | Read 51 exact source lines | 0.794 ms | 1.188 ms | 1,214 bytes |
| `aufind "authenticate request"` | Scan 301 files, return 10 matches | 2.370 ms | 2.810 ms | 1,659 bytes |
| `audiff --base HEAD` | Inspect 5 tracked signature changes | 9.491 ms | 10.676 ms | 1,663 bytes |

The outlined source file contains 15,670 bytes. Output size alone does not measure usefulness or token cost. These timings describe one warm local fixture and are not comparisons with `cat`, `find`, `diff`, or model-driven agent tasks. No agent success or token improvement follows from this benchmark. Run the script on other projects and machines before drawing performance conclusions.
