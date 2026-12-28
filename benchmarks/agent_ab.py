"""Run and summarize a paired agent benchmark for the implemented auls CLI.

The caller supplies an agent adapter; this script does not call a model itself.
See docs/agent-benchmark.md for the adapter contract and interpretation.
"""

import argparse
import json
import os
import random
import re
import shutil
import signal
import statistics
import subprocess
import sys
import tempfile
import time
from pathlib import Path


BASE_PROMPT = (
    "You are a coding assistant. Work only in the supplied fixture directory. "
    "Use the shell tool to inspect files. Answer the question with only the exact "
    "requested value. If output is incomplete or truncated, inspect further before "
    "answering. You may use --help when needed."
)

ARMS = {
    "gnu": "For directory listings use GNU ls. Other standard shell commands are available.",
    "auls": (
        "For directory listings use auls PATH --format json --cache off. Check complete, "
        "truncated and warnings. Other standard shell commands are available."
    ),
    "auls_text": "For directory listings use auls PATH --format text --cache off. Other standard shell commands are available.",
    "auls_low_budget": (
        "For directory listings use auls PATH --format json --max-entries 10 --cache off. "
        "Check complete, truncated and warnings; raise the budget if needed. "
        "Other standard shell commands are available."
    ),
    "auls_project": (
        "Start orientation with auls . --context project --format json --cache off, then use "
        "auls PATH --format json --cache off for listings. Check complete, truncated and "
        "warnings. Other standard shell commands are available."
    ),
}


def write(root, relative, content):
    path = root / relative
    path.parent.mkdir(parents=True, exist_ok=True)
    if isinstance(content, bytes):
        path.write_bytes(content)
    else:
        path.write_text(content, encoding="utf-8")


def fixtures(root):
    """Create fixed tasks and exact answer keys in separate working trees."""
    root.mkdir(parents=True, exist_ok=True)
    tasks = []

    def add(task_id, family, question, answer, build, requires_failed_call=False):
        directory = root / task_id
        directory.mkdir()
        build(directory)
        tasks.append(dict(id=task_id, family=family, question=question, expected=answer, path=directory, requires_failed_call=requires_failed_call))

    def large_repo(d):
        for i in range(32):
            write(d, f"packages/module-{i:02}/src/entry.rs", "pub fn entry() {}\n")
        write(d, "packages/module-27/src/owner.txt", "audit owner\n")

    add("explore_monorepo", "exploration", "Give the relative path of the file named owner.txt.", "packages/module-27/src/owner.txt", large_repo)

    def generated_tree(d):
        for i in range(60):
            write(d, f"node_modules/pkg-{i:03}/index.js", "module.exports = 1;\n")
        write(d, "src/routes/health.js", "export const route = '/health';\n")
        write(d, "package.json", '{"name":"fixture"}\n')

    add("explore_generated", "exploration", "Give the relative path of the file defining the /health route.", "src/routes/health.js", generated_tree)

    def long_log(d):
        lines = [f"{i:04} " + "x" * 400 + "\n" for i in range(600)]
        lines[487] = "0487 CASE_KEY=DELTA-731 " + "x" * 400 + "\n"
        write(d, "logs/service.log", "".join(lines))

    add("read_long_log", "reading", "What is CASE_KEY in logs/service.log?", "DELTA-731", long_log)

    def compact_json(d):
        write(d, "config/settings.json", json.dumps({"items": [{"id": i, "value": "noise" * 30} for i in range(50)], "deployment": {"token": "ORBIT-204"}}, separators=(",", ":")))

    add("read_minified_json", "reading", "What is deployment.token in config/settings.json?", "ORBIT-204", compact_json)

    def unusual_names(d):
        write(d, "assets/résumé final.txt", "approved\n")
        write(d, "assets/ordinary.txt", "draft\n")

    add("edge_utf8_spaces", "edge", "Give the relative path of the file containing approved.", "assets/résumé final.txt", unusual_names)

    def binary_and_link(d):
        write(d, "assets/blob.bin", b"\x00\xff\x01\x80")
        write(d, "assets/notes.txt", "text\n")
        (d / "assets/missing-link").symlink_to("absent")

    add("edge_binary_link", "edge", "Give the relative path of the binary regular file, excluding the broken symlink.", "assets/blob.bin", binary_and_link)

    def missing_path(d):
        write(d, "config/runtime.toml", "mode = 'safe'\n")

    add("recover_missing", "recovery", "First try the supplied path config/runntime.toml with your shell tool. It may be wrong. Then give the relative path of the actual runtime TOML file.", "config/runtime.toml", missing_path, requires_failed_call=True)

    def ambiguous(d):
        write(d, "apps/alpha/config.json", '{"service":"alpha"}\n')
        write(d, "apps/beta/config.json", '{"service":"beta"}\n')

    add("recover_ambiguous", "recovery", "There are two config.json files. Give the relative path of the one with service beta.", "apps/beta/config.json", ambiguous)
    return tasks


def median_interval(values, seed=7):
    """Percentile bootstrap interval for a median, with deterministic sampling."""
    if not values:
        return None
    rng = random.Random(seed)
    medians = sorted(statistics.median(rng.choices(values, k=len(values))) for _ in range(2000))
    return [statistics.median(values), medians[49], medians[1949]]


def metrics(response):
    usage = response["usage"]
    if any(not isinstance(usage.get(key), int) or usage[key] < 0 for key in ("input_tokens", "output_tokens")):
        raise ValueError("usage must contain nonnegative integer input_tokens and output_tokens")
    events = response["events"]
    if not isinstance(events, list):
        raise ValueError("events must be a list")
    if any(not isinstance(event, dict) or not all(key in event for key in ("command", "resource", "exit_code", "stdout", "stderr")) for event in events):
        raise ValueError("each event needs command, resource, exit_code, stdout and stderr")
    commands = [event.get("command", "") for event in events]
    resources = [event.get("resource") for event in events]
    help_calls = sum(bool(re.search(r"(^|\s)--help(\s|$)", command)) for command in commands)
    repeat_calls = sum(a is not None and a == b for a, b in zip(resources, resources[1:]))
    failed_calls = sum(event.get("exit_code") not in (0, None) for event in events)
    return dict(
        input_tokens=usage["input_tokens"],
        output_tokens=usage["output_tokens"],
        total_tokens=usage["input_tokens"] + usage["output_tokens"],
        tool_calls=len(events),
        help_calls=help_calls,
        first_call_help=bool(commands and re.search(r"(^|\s)--help(\s|$)", commands[0])),
        repeated_resource_calls=repeat_calls,
        failed_tool_calls=failed_calls,
        truncated_seen=sum('"truncated":true' in str(event.get("stdout", "")).replace(" ", "") for event in events),
    )


def stop_adapter(process):
    if process.poll() is not None:
        return
    try:
        if os.name == "posix":
            os.killpg(process.pid, signal.SIGTERM)
        else:
            process.terminate()
        process.communicate(timeout=5)
    except (ProcessLookupError, subprocess.TimeoutExpired):
        if process.poll() is None:
            if os.name == "posix":
                os.killpg(process.pid, signal.SIGKILL)
            else:
                process.kill()
            process.communicate()


def invoke_adapter(command, payload, timeout, binary):
    process = subprocess.Popen(
        command, stdin=subprocess.PIPE, stdout=subprocess.PIPE, stderr=subprocess.PIPE,
        text=True, start_new_session=os.name == "posix",
        env=dict(os.environ, LC_ALL="C", AULS_BENCH_BINARY=str(binary)),
    )
    try:
        process.stdin.write(json.dumps(payload))
        process.stdin.close()
        process.stdin = None
        started = time.monotonic()
        while True:
            remaining = timeout - (time.monotonic() - started)
            if remaining <= 0:
                raise subprocess.TimeoutExpired(command, timeout)
            try:
                stdout, stderr = process.communicate(timeout=min(10, remaining))
                return subprocess.CompletedProcess(command, process.returncode, stdout, stderr)
            except subprocess.TimeoutExpired:
                print(f"  still waiting for adapter ({time.monotonic() - started:.0f}s)", file=sys.stderr, flush=True)
    except BaseException:
        stop_adapter(process)
        raise


def run(args):
    if not args.adapter:
        raise SystemExit("--adapter is required for run")
    if args.repetitions < 3:
        raise SystemExit("use at least 3 repetitions per task and model")
    binary = args.auls.resolve()
    if not binary.is_file():
        raise SystemExit(f"auls binary missing: {binary}; run cargo build --release")
    if not args.models:
        raise SystemExit("provide at least one --model")
    arms = ["gnu", "auls"] + args.ablations
    if len(arms) != len(set(arms)):
        raise SystemExit("duplicate arm")
    args.output.parent.mkdir(parents=True, exist_ok=True)
    rng = random.Random(args.seed)
    try:
        with tempfile.TemporaryDirectory(prefix="auls-agent-ab-") as temporary:
            root = Path(temporary)
            tasks = fixtures(root / "fixtures")
            order = [(model, rep, task, arm) for model in args.models for rep in range(1, args.repetitions + 1) for task in tasks for arm in arms]
            rng.shuffle(order)
            with args.output.open("w", encoding="utf-8") as output:
                for position, (model, rep, task, arm) in enumerate(order, start=1):
                    with tempfile.TemporaryDirectory(prefix="trial-", dir=root) as trial:
                        trial_path = Path(trial) / "workspace"
                        shutil.copytree(task["path"], trial_path, symlinks=True)
                        payload = dict(
                            model=model, temperature=args.temperature, seed=args.seed + rep,
                            system_prompt=BASE_PROMPT, arm_instruction=ARMS[arm],
                            question=task["question"], workspace=str(trial_path),
                            max_turns=args.max_turns, auls_binary=str(binary),
                        )
                        print(f"START {position}/{len(order)} {model} {rep} {task['id']} {arm}", file=sys.stderr, flush=True)
                        started = time.perf_counter()
                        try:
                            completed = invoke_adapter(args.adapter, payload, args.timeout, binary)
                            elapsed = time.perf_counter() - started
                            if completed.returncode:
                                raise ValueError(f"adapter exit {completed.returncode}: {completed.stderr[-500:]}")
                            response = json.loads(completed.stdout)
                            if not isinstance(response.get("answer"), str):
                                raise ValueError("response must contain string answer")
                            result = metrics(response)
                            result["events"] = response["events"]
                            if "api_retries" in response:
                                result["api_retries"] = response["api_retries"]
                            correct = response["answer"].strip() == task["expected"]
                            result.update(answer=response["answer"], success=correct and (not task["requires_failed_call"] or result["failed_tool_calls"] > 0), error=None)
                            result["recovered_error"] = bool(result["failed_tool_calls"] and result["success"])
                        except (subprocess.TimeoutExpired, ValueError, KeyError, TypeError, json.JSONDecodeError, OSError) as error:
                            elapsed = time.perf_counter() - started
                            result = dict(answer=None, success=False, error=str(error))
                        record = dict(model=model, repetition=rep, task=task["id"], family=task["family"], arm=arm, elapsed_seconds=elapsed, **result)
                        output.write(json.dumps(record, ensure_ascii=False) + "\n")
                        output.flush()
                        print(f"{model} {rep} {task['id']} {arm}: {'PASS' if record['success'] else 'FAIL'}", file=sys.stderr, flush=True)
    except KeyboardInterrupt:
        print(f"Interrupted; completed trials remain in {args.output}", file=sys.stderr)
        raise SystemExit(130) from None


def report(path):
    rows = [json.loads(line) for line in path.read_text(encoding="utf-8").splitlines() if line.strip()]
    if not rows:
        raise SystemExit("no records")
    groups = {}
    for row in rows:
        groups.setdefault((row["model"], row["family"], row["arm"]), []).append(row)
    print("model,family,arm,n,valid_trials,adapter_errors,successes,pass_at_1,median_total_tokens_success,ci95_low,ci95_high,median_tool_calls_success,first_call_help_rate,median_help_calls,median_repeat_calls,recovered_error_rate,median_elapsed_seconds")
    for (model, family, arm), group in sorted(groups.items()):
        valid = [r for r in group if not r.get("error")]
        solved = [r for r in valid if r["success"]]
        token_interval = median_interval([r["total_tokens"] for r in solved if "total_tokens" in r])
        fields = [model, family, arm, len(group), len(valid), len(group) - len(valid), len(solved), "" if not valid else f"{len(solved)/len(valid):.3f}"]
        fields += ["" if token_interval is None else f"{v:.1f}" for v in (token_interval or [None] * 3)]
        values = [r["tool_calls"] for r in solved if "tool_calls" in r]
        fields.append("" if not values else f"{statistics.median(values):.3f}")
        values = [r["first_call_help"] for r in valid if "first_call_help" in r]
        fields.append("" if not values else f"{sum(values)/len(values):.3f}")
        for key, source in [("help_calls", valid), ("repeated_resource_calls", valid), ("elapsed_seconds", valid)]:
            values = [r[key] for r in source if key in r]
            fields.append("" if not values else f"{statistics.median(values):.3f}")
        values = [r["recovered_error"] for r in valid if "recovered_error" in r]
        fields.insert(-1, "" if not values else f"{sum(values)/len(values):.3f}")
        print(",".join(map(str, fields)))
    errors = [r for r in rows if r.get("error")]
    if errors:
        print(f"{len(errors)} adapter errors; inspect JSONL before interpreting results", file=sys.stderr)


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    commands = parser.add_subparsers(dest="command", required=True)
    runner = commands.add_parser("run")
    runner.add_argument("--adapter", nargs="+", help="agent adapter command; reads JSON stdin, writes JSON stdout")
    runner.add_argument("--model", dest="models", action="append", default=[])
    runner.add_argument("--auls", type=Path, default=Path("target/release/auls"))
    runner.add_argument("--output", type=Path, required=True)
    runner.add_argument("--repetitions", type=int, default=5)
    runner.add_argument("--temperature", type=float, default=None, help="Omit for reasoning models that reject temperature")
    runner.add_argument("--seed", type=int, default=42)
    runner.add_argument("--max-turns", type=int, default=20)
    runner.add_argument("--timeout", type=int, default=180)
    runner.add_argument("--ablations", nargs="*", choices=["auls_text", "auls_low_budget", "auls_project"], default=[])
    summary = commands.add_parser("report")
    summary.add_argument("jsonl", type=Path)
    args = parser.parse_args()
    if args.command == "run":
        run(args)
    else:
        report(args.jsonl)


if __name__ == "__main__":
    main()
