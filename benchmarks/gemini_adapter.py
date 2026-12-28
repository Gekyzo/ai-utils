"""Gemini Developer API adapter for benchmarks/agent_ab.py.

Install the optional dependency with `python3 -m pip install google-genai` and
set GEMINI_API_KEY. The adapter reads one trial as JSON from stdin and writes
one JSON result to stdout.
"""

import json
import sys
import time
from pathlib import Path

from openai_adapter import TOOL, run_command


def add_usage(totals, metadata):
    """Count Gemini prompt, tool context, visible output, and thought tokens."""
    if metadata is None or metadata.prompt_token_count is None or metadata.total_token_count is None:
        raise ValueError("Gemini response is missing token usage metadata")
    tool_tokens = metadata.tool_use_prompt_token_count or 0
    output_tokens = metadata.total_token_count - metadata.prompt_token_count - tool_tokens
    if output_tokens < 0:
        raise ValueError("Gemini token usage metadata is inconsistent")
    totals["input_tokens"] += metadata.prompt_token_count + tool_tokens
    totals["output_tokens"] += output_tokens


def main():
    try:
        from google import genai
        from google.genai import errors, types
    except ImportError as error:
        raise SystemExit("install the optional Gemini SDK: python3 -m pip install google-genai") from error

    trial = json.load(sys.stdin)
    workspace = Path(trial["workspace"]).resolve(strict=True)
    binary = Path(trial["auls_binary"]).resolve(strict=True)
    if not workspace.is_dir() or not binary.is_file():
        raise SystemExit("workspace or auls binary is invalid")

    declaration = types.FunctionDeclaration(
        name=TOOL["name"],
        description=TOOL["description"],
        parameters_json_schema=TOOL["parameters"],
    )
    tool = types.Tool(function_declarations=[declaration])
    config_args = dict(
        system_instruction=trial["system_prompt"] + "\n" + trial["arm_instruction"],
        tools=[tool],
        automatic_function_calling=types.AutomaticFunctionCallingConfig(disable=True),
    )
    if trial.get("temperature") is not None:
        config_args["temperature"] = trial["temperature"]
    config = types.GenerateContentConfig(**config_args)
    history = [types.Content(role="user", parts=[types.Part.from_text(text=trial["question"])])]
    usage = {"input_tokens": 0, "output_tokens": 0}
    events = []
    answer = ""
    api_retries = 0
    with genai.Client(http_options={"timeout": 30000, "retry_options": {"attempts": 1}}) as client:
        for _ in range(trial["max_turns"]):
            for attempt in range(3):
                try:
                    response = client.models.generate_content(model=trial["model"], contents=history, config=config)
                    break
                except errors.APIError as error:
                    if error.code not in (408, 429, 500, 502, 503, 504, 529) or attempt == 2:
                        raise
                    api_retries += 1
                    print(f"Gemini API {error.code}; retry {attempt + 1}/2", file=sys.stderr, flush=True)
                    time.sleep(2**attempt)
            add_usage(usage, response.usage_metadata)
            calls = response.function_calls or []
            if not calls:
                answer = (response.text or "").strip()
                break
            if not response.candidates or response.candidates[0].content is None:
                raise ValueError("Gemini function call has no model content to preserve")
            history.append(response.candidates[0].content)
            results = []
            for call in calls:
                if call.name != TOOL["name"]:
                    raise ValueError(f"unexpected Gemini function call: {call.name}")
                args = call.args or {}
                event = run_command(args["command"], args["resource"], workspace, binary)
                events.append(event)
                response_args = {"name": call.name, "response": event}
                if getattr(call, "id", None) is not None:
                    response_args["id"] = call.id
                results.append(types.Part.from_function_response(**response_args))
            history.append(types.Content(role="user", parts=results))
        else:
            raise SystemExit("model exceeded max_turns without a final answer")

    json.dump({"answer": answer, "usage": usage, "events": events, "api_retries": api_retries}, sys.stdout, ensure_ascii=False)


if __name__ == "__main__":
    main()
