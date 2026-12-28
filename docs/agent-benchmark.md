# Agent A/B benchmark for `auls`

This benchmark tests whether an agent completes file inspection tasks more efficiently when its directory listing instruction names [`auls`](auls.md) instead of GNU `ls`. The implemented `aucat` and `aufind` commands are outside this comparison. The reading tasks deliberately give both arms the same ordinary shell commands; they are controls for effects outside directory listing.

The runner is [`benchmarks/agent_ab.py`](../benchmarks/agent_ab.py). It generates eight deterministic fixtures in four families, gives every trial a fresh copy, randomizes arm order with a fixed seed, checks exact answers, stores raw JSONL, and prints grouped summaries. It does not bundle a model provider or fabricate token counts. Supply an adapter for the model and shell tool you want to test.

## Controlled comparison

Both arms receive the same base system prompt, question, workspace snapshot, shell tool, model identifier, supported sampling settings, turn limit, and time limit. The only prompt difference is the directory listing instruction. The GNU arm says to use `ls`; the treatment says to use `auls PATH --format json --cache off` and check `complete`, `truncated`, and `warnings`. Cache is disabled in all `auls` arms so stale or warm cache state cannot affect the comparison. Keep `auls` available in the shell for both arms so the tool capability is identical, and audit command traces for instruction compliance. Do not expose this repository's `AGENTS.md` to the fixture agent: it already instructs use of `auls` and would contaminate the GNU arm.

Run at least five independent trials per task and model, preferably with a large model and a smaller model. The adapter must start each trial with fresh model context and no cross-trial memory. If the provider supports a seed, pass the supplied seed; log actual model revision, tool schema, API settings, tokenizer or usage accounting, and any prompt caching outside the JSONL. The two arms must use the same provider settings. If a provider cannot fix a seed, the repetitions still sample its variance.

The fixture families are:

| Family | Tasks | What they exercise |
| --- | --- | --- |
| Exploration | `explore_monorepo`, `explore_generated` | Nested packages and generated `node_modules` noise |
| Reading | `read_long_log`, `read_minified_json` | Long lines and compact structured data, with shared reading tools |
| Edge | `edge_utf8_spaces`, `edge_binary_link` | UTF-8 names with spaces, a binary file, a broken symlink |
| Recovery | `recover_missing`, `recover_ambiguous` | A misspelled path and two files with the same basename; the missing-path task requires a recorded failed command before the correct answer counts |

These are synthetic microtasks, not representative evidence for coding tasks or very large repositories. A second study should use pinned real repository snapshots and predefined, independently checked answer keys. Permission denied behavior needs a dedicated fixture run under a non-privileged identity; this portable set does not include that condition.

## Adapter contract

Build the release binary, then run an adapter command that accepts one JSON object on standard input and returns one JSON object on standard output. The benchmark passes `AULS_BENCH_BINARY` in the environment and `auls_binary` in the input; the adapter should add the binary's directory to `PATH` for both arms. The input includes `model`, `temperature`, `seed`, `system_prompt`, `arm_instruction`, `question`, `workspace`, and `max_turns`. Use a shell tool whose working directory is `workspace`. Do not include the expected answer in the model context. Keep standard output strictly JSON; diagnostics belong on standard error.

Example response shape:

```json
{
  "answer": "packages/module-27/src/owner.txt",
  "usage": {"input_tokens": 2400, "output_tokens": 145},
  "events": [
    {"command": "auls packages --format json", "resource": "packages", "exit_code": 0, "stdout": "{...}", "stderr": ""}
  ]
}
```

`usage` must include **all** model input and output tokens for the trial, including discovery, tool responses sent back to the model, and the final answer. If the API reports cache read/write tokens separately, include them in the provider's input total consistently and record the accounting policy. Each shell invocation should have one event, with the exact command, primary resource path, exit code, stdout, and stderr. `resource` should be normalized to a relative fixture path, and use the same convention in every arm. The runner counts `--help` calls and adjacent calls on the same resource from these events. A missing event list makes those metrics unusable; an adapter should report all calls. Avoid silently clipping event output: it is needed to audit truncation and errors. Keep the raw trace private if it contains sensitive data when using real repositories.

```bash
cargo build --release
python3 benchmarks/agent_ab.py run \
  --adapter python3 path/to/your_agent_adapter.py \
  --model LARGE_MODEL --model SMALL_MODEL \
  --repetitions 5 \
  --ablations auls_text auls_low_budget auls_project \
  --output benchmarks/results/agent_ab.jsonl
python3 benchmarks/agent_ab.py report benchmarks/results/agent_ab.jsonl
```

The adapter command is a local executable supplied by the experimenter; no model credentials or vendor SDK are required by the benchmark script itself. The JSONL output includes one record per task, arm, model, and repetition. An adapter failure or timeout is recorded as a failed trial with an error. Inspect those records before interpreting summary statistics.

The runner prints `START` before each trial and a waiting notice every 10 seconds. A single `Ctrl+C` stops the current adapter and leaves completed JSONL rows intact. Running again with the same `--output` path starts a new experiment and overwrites that file; use a new path when preserving partial results.

## Run with GPT-6 Sol

The included [OpenAI adapter](../benchmarks/openai_adapter.py) uses the Responses API and one read-only command tool for both arms. It executes commands directly in each temporary fixture, with no shell operators, and accepts only `auls`, `ls`, `cat`, `rg`, `grep`, `head`, `tail`, `file`, `stat`, `wc`, `jq`, and `pwd`. Run the benchmark in an isolated environment if you extend this command set or replace the fixtures with untrusted repositories.

First measure native command latency. Use a new CSV path so the checked-in sample stays intact:

```bash
cargo build --release
python3 benchmarks/ls_vs_auls.py \
  --auls target/release/auls \
  --csv benchmarks/results/ls_vs_auls-local.csv
```

Then install the optional Python SDK in a virtual environment and provide an API key through the environment:

```bash
python3 -m venv /tmp/ai-utils-bench-venv
source /tmp/ai-utils-bench-venv/bin/activate
python -m pip install openai
read -r -s -p 'OpenAI API key: ' OPENAI_API_KEY
echo
export OPENAI_API_KEY
```

Run the model experiment and generate the summary:

```bash
python benchmarks/agent_ab.py run \
  --adapter python benchmarks/openai_adapter.py \
  --model gpt-6-sol \
  --repetitions 5 \
  --timeout 300 \
  --output benchmarks/results/agent_ab-gpt-6-sol.jsonl
python benchmarks/agent_ab.py report \
  benchmarks/results/agent_ab-gpt-6-sol.jsonl \
  > benchmarks/results/agent_ab-gpt-6-sol-summary.csv
```

This command runs 80 agent trials: eight tasks, two arms, five repetitions. Start with `--repetitions 3` if you want to check API access and cost before a full run. GPT-6 Sol uses `gpt-6-sol` as its API model ID. The adapter fixes reasoning effort at `medium`; omit `--temperature` because GPT-6 reasoning requests do not support it. If the API key lacks access to that model, the JSONL records adapter errors; inspect them before trusting the summary. No valid model comparison results are included in this repository yet.

## Run with Gemini

The [Gemini adapter](../benchmarks/gemini_adapter.py) uses the Google Gen AI SDK and the same local command executor as the OpenAI adapter. It preserves complete model function-call content when returning tool results, including thought signatures. It reads `GEMINI_API_KEY` from the environment. The example uses `gemini-3.8-flash`; replace that ID with a Gemini model available to your API key if needed.

```bash
python3 -m venv /tmp/ai-utils-gemini-venv
source /tmp/ai-utils-gemini-venv/bin/activate
python -m pip install google-genai
read -r -s -p 'Gemini API key: ' GEMINI_API_KEY
echo
export GEMINI_API_KEY

cargo build --release
python benchmarks/agent_ab.py run \
  --adapter python benchmarks/gemini_adapter.py \
  --model gemini-3.8-flash \
  --repetitions 5 \
  --timeout 300 \
  --output benchmarks/results/agent_ab-gemini.jsonl
python benchmarks/agent_ab.py report \
  benchmarks/results/agent_ab-gemini.jsonl \
  > benchmarks/results/agent_ab-gemini-summary.csv
```

Gemini token accounting adds prompt and tool-context tokens to `input_tokens`, and visible candidate and thought tokens to `output_tokens`. These are provider-reported totals for each model request, summed over the trial. The adapter uses a 30-second timeout per API request, retries transient HTTP 408, 429, and 5xx responses up to twice, and records `api_retries`. Compare arms within the same model; different providers tokenize and report usage differently. The adapter accepts `--temperature` through the benchmark runner when the selected Gemini model supports it. The benchmark seed controls trial order; this adapter does not send it as a model sampling parameter.

## Measures and decisions

The report groups by model, family, and arm. `pass_at_1` is the fraction of valid independent trials with the exact answer on the agent's first final response; there are no harness retries. Adapter errors and timeouts are counted separately and excluded from this fraction. Token medians and percentile bootstrap 95% intervals are computed **only over successful trials**. The report also shows median tool calls among successes, `--help` calls, adjacent same-resource calls, and elapsed time. With only three to five repetitions per task, intervals are unstable; treat them as descriptive and retain raw records. Compare paired task and repetition records when investigating a difference. A family aggregate can mask a regression in an individual task.

Count session discovery cost in total tokens. Inspect help calls on the first tool turn separately in the raw trace if that distinction matters. An apparent token saving is useful only if success is maintained or improved and total tokens per solved task decrease. Report failures and their token use separately; do not compare a cheap failed run to a successful run. Inspect `truncated_seen` and the raw stdout when `auls_low_budget` fails, including whether the agent raised `--max-entries` or used another route to get the missing data. Text output omits reliability metadata, so its ablation can expose a correctness cost.

The optional ablations change one listing behavior at a time: `auls_text` changes output format, `auls_low_budget` lowers the path budget, and `auls_project` adds a project summary instruction. They do **not** isolate default filtering or flag complexity; those need a future implementation switch or a separate, controlled interface. Do not interpret these ablations as complete attribution of any improvement.

The checked-in Gemini JSONL attempts contain adapter errors and no valid trials. They do not establish an agent-task result. The [command latency benchmarks](command-benchmarks.md) measure subprocess time on a different fixture and do not establish agent benefit.
