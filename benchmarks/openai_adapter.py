"""OpenAI Responses adapter for benchmarks/agent_ab.py.

Install the optional dependency with `python3 -m pip install openai` and set
OPENAI_API_KEY. The adapter reads one trial as JSON from stdin and writes one
JSON result to stdout. Only read-only commands in the trial workspace run.
"""

import json
import os
import shlex
import subprocess
import sys
from pathlib import Path


ALLOWED = {"auls", "ls", "cat", "rg", "grep", "head", "tail", "file", "stat", "wc", "jq", "pwd"}
OUTPUT_LIMIT = 65536
COMMAND_TIMEOUT = 20
TOOL = {
    "type": "function",
    "name": "run_command",
    "description": (
        "Run one read-only command in the fixture workspace. Available commands: "
        "auls, ls, cat, rg, grep, head, tail, file, stat, wc, jq, pwd. "
        "Quote names with spaces. Shell pipelines, redirects, substitutions, and "
        "multiple commands are unavailable. Use relative paths. Return exact "
        "command output, exit code, and a flag when the output limit is reached."
    ),
    "strict": True,
    "parameters": {
        "type": "object",
        "properties": {
            "command": {"type": "string", "description": "One command and its arguments, with shell quoting but no shell operators."},
            "resource": {"type": "string", "description": "Relative path of the primary file or directory inspected; use . for the workspace root."},
        },
        "required": ["command", "resource"],
        "additionalProperties": False,
    },
}


def run_command(command, resource, workspace, binary):
    """Execute a single read-only argv; never pass model text to a shell."""
    event = {"command": command, "resource": resource, "exit_code": 2, "stdout": "", "stderr": ""}
    try:
        argv = shlex.split(command)
        if not argv or argv[0] not in ALLOWED:
            raise ValueError("command is not in the read-only allowlist")
        if any(Path(arg).is_absolute() or ".." in Path(arg).parts for arg in argv[1:]):
            raise ValueError("use paths inside the workspace")
        if argv[0] == "rg" and any(arg.startswith(("--pre", "--search-zip")) for arg in argv[1:]):
            raise ValueError("rg preprocessors and archive search are unavailable")
        if argv[0] == "auls":
            argv[0] = str(binary)
        environment = {
            "PATH": str(binary.parent) + os.pathsep + os.environ.get("PATH", "/usr/bin:/bin"),
            "HOME": str(workspace),
            "LC_ALL": "C.UTF-8",
        }
        completed = subprocess.run(
            argv, cwd=workspace, env=environment, stdin=subprocess.DEVNULL,
            capture_output=True, timeout=COMMAND_TIMEOUT,
        )
        event["exit_code"] = completed.returncode
        event["stdout"] = completed.stdout[:OUTPUT_LIMIT].decode("utf-8", errors="replace")
        event["stderr"] = completed.stderr[:OUTPUT_LIMIT].decode("utf-8", errors="replace")
        event["output_truncated"] = len(completed.stdout) > OUTPUT_LIMIT or len(completed.stderr) > OUTPUT_LIMIT
    except (ValueError, OSError) as error:
        event["stderr"] = str(error)
        event["output_truncated"] = False
    except subprocess.TimeoutExpired:
        event["exit_code"] = 124
        event["stderr"] = f"command timed out after {COMMAND_TIMEOUT} seconds"
        event["output_truncated"] = False
    return event


def main():
    try:
        from openai import OpenAI
    except ImportError as error:
        raise SystemExit("install the optional OpenAI SDK: python3 -m pip install openai") from error

    trial = json.load(sys.stdin)
    workspace = Path(trial["workspace"]).resolve(strict=True)
    binary = Path(trial["auls_binary"]).resolve(strict=True)
    if not workspace.is_dir() or not binary.is_file():
        raise SystemExit("workspace or auls binary is invalid")
    model = trial["model"]
    if model.startswith("gpt-6") and trial.get("temperature") is not None:
        raise SystemExit("GPT-6 reasoning requests do not support temperature; omit --temperature")

    client = OpenAI()
    instruction = trial["system_prompt"]
    arm_instruction = trial["arm_instruction"]
    first_input = [
        {"role": "system", "content": instruction},
        {"role": "developer", "content": arm_instruction},
        {"role": "user", "content": trial["question"]},
    ]
    next_input = first_input
    previous_response_id = None
    usage = {"input_tokens": 0, "output_tokens": 0}
    events = []
    answer = ""
    for _ in range(trial["max_turns"]):
        params = dict(model=model, input=next_input, tools=[TOOL], tool_choice="auto", parallel_tool_calls=False)
        if previous_response_id is not None:
            params["previous_response_id"] = previous_response_id
        if trial.get("temperature") is not None:
            params["temperature"] = trial["temperature"]
        if model.startswith("gpt-6"):
            params["reasoning"] = {"effort": "medium"}
        response = client.responses.create(**params)
        usage["input_tokens"] += response.usage.input_tokens
        usage["output_tokens"] += response.usage.output_tokens
        calls = [item for item in response.output if item.type == "function_call"]
        if not calls:
            answer = response.output_text.strip()
            break
        next_input = []
        for call in calls:
            arguments = json.loads(call.arguments)
            event = run_command(arguments["command"], arguments["resource"], workspace, binary)
            events.append(event)
            next_input.append({"type": "function_call_output", "call_id": call.call_id, "output": json.dumps(event, ensure_ascii=False)})
        previous_response_id = response.id
    else:
        raise SystemExit("model exceeded max_turns without a final answer")

    json.dump({"answer": answer, "usage": usage, "events": events}, sys.stdout, ensure_ascii=False)


if __name__ == "__main__":
    main()
