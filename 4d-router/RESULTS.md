# Evaluation results

Router commit frozen before the held-out run: `9b11a5f`. llama-server build `b12977-1579b0254`
(`-c 32768 -np 1 --jinja`), Apple M5 Pro with 24 GB. Model file hashes are in
[`eval/evidence/model_hashes.txt`](eval/evidence/model_hashes.txt); server settings per model are in
`eval/runs/*.server.json`; every run is a line in `eval/runs/*.jsonl`.

## Summary

- The `routed` recipe picks the right skills far more often than today's `AGENTS.md`-led loading on
  five of the six models, with 6.5x to 8.9x less guidance in the working context on all six.
- LFM2.5-24B is the exception: routing helps only a little (50% to 62% exact).
- **Routing does not make these models write correct 4D.** Of 480 held-out compile-and-run attempts,
  2 passed, both with the baseline. No strategy is better on this measure.
  Much of that was missing guidance, not only the models: see
  [Follow-up: guidance for writing a file](#follow-up-guidance-for-writing-a-file).
- Inside real coding harnesses, with that guidance added, the router passed 34% of runs against 13%
  for the harness's own skill install, with a smaller first prompt. See
  [Follow-up: the router inside real coding harnesses](#follow-up-the-router-inside-real-coding-harnesses).

## Follow-up: guidance for writing a file

The card for `4dlang` said nothing about how to write a method or class file. A section saying so is
proposed in [#256](https://github.com/miyako/skills/pull/256). `eval/ab.py` ran the same `routed`
recipe without it (skills at `e0f2ad7`) and with it, on 16 new tasks (`eval/fresh_tasks.json`,
written without sight of the section), six models, three seeds: 288 runs per side, 2,500-token replies.

| model | without: compiled / passed (of 48) | with: compiled / passed (of 48) |
|---|---|---|
| qwen4-35b | 2 / 0 | 29 / 28 |
| qwen3-coder-30b | 0 / 0 | 20 / 15 |
| qwen3.6-35b | 3 / 0 | 13 / 13 |
| gemma4-26b | 0 / 0 | 11 / 9 |
| gpt-oss-20b | 0 / 0 | 3 / 3 |
| lfm2.5-24b | 0 / 0 | 0 / 0 |
| all (of 288) | 5 / 0 | 76 / 68 |

- `4dlang` was selected in all 576 runs.
- Complete replies that were bare code, with no code block, were graded as code on both sides
  (`eval/regrade_bare.py`); raw grades are in `eval/runs/ab-4dlang.jsonl`. The same regrade of the
  earlier held-out compile runs changes nothing.
- LFM2.5 used its whole reply limit before answering in about 40 of 48 runs per side, so its row is
  not evidence about the section.
- The idea for the section came from failures in the held-out run. The tasks above are new.
- These are single methods and classes; ORDA, forms and multi-file work are not covered.

The figures elsewhere on this page use the skills as of `3137874`, before #254 corrected one
bullet of the `4dlang` card.

Known limitation: the cards served by `router/proxy.py` end by naming `read_section`, a tool that a
client behind the proxy does not have.

## Follow-up: the router inside real coding harnesses

The figures elsewhere in this report use a tool loop written for this evaluation. This test runs
the same question through harnesses people use: Aider 0.86.2, Cline CLI 3.0.77, OpenCode 1.19.6,
Pi 1.12.0 and Qwen Code 0.32.0. `eval/harness.py`, the 16 tasks of `eval/fresh_tasks.json`,
6 models, 960 runs, one seed. Records are in `eval/runs/harness.jsonl`;
`eval/harness_summary.py` prints the figures below.

- **native**: the whole `4d-skills` set installed in the harness's own skill folder. Aider has no
  skill support, so its arm is **bare** (no skills at all).
- **router**: no skills installed. A proxy routes on the task prompt, adds the picked cards to the
  system message and copies only those skills into the workspace.

Skills are those of commit `ea8d303`, which includes "Writing a method or class file" (PR #256,
not merged when this ran). Passed means the file compiles and passes the task's checks.

| Harness | native passed | router passed | first prompt tokens | total prompt tokens per task | prompt tokens per pass |
|---|---|---|---|---|---|
| Cline | 4/96 | 40/96 | 8,356 → 4,097 | 268,837 → 174,941 | 6,467,658 → 416,952 |
| OpenCode | 12/96 | 30/96 | 16,515 → 8,335 | 364,680 → 191,700 | 2,683,238 → 598,421 |
| Pi | 21/96 | 35/96 | 10,754 → 2,531 | 255,623 → 88,904 | 1,082,209 → 272,891 |
| Qwen Code | 12/96 | 27/96 | 15,552 → 9,911 | 371,350 → 251,660 | 2,726,935 → 861,651 |
| Total | 49/384 (13%) | 132/384 (34%) | | | |
| Aider (bare → router) | 0/96 | 21/96 | 797 → 1,802 | 2,148 → 1,862 | none passed → 21,686 |

Token columns are medians, except "per pass", which is all prompt tokens spent divided by passes.
"Total" counts history again each time it is re-sent. The router's own skill-picking call (median
1,015 tokens in, 25 out) is not included.

| Model | bare (Aider) | native (4 harnesses) | router (5 harnesses) |
|---|---|---|---|
| Qwen4-35B-A3B | 0/16 | 29/64 | 59/80 |
| Qwen3.6-35B-A3B | 0/16 | 12/64 | 37/80 |
| Gemma4-26B-A4B | 0/16 | 7/64 | 30/80 |
| Qwen3-Coder-30B-A3B | 0/16 | 1/64 | 14/80 |
| LFM2.5-24B-A2B | 0/16 | 0/64 | 7/80 |
| GPT-OSS-20B | 0/16 | 0/64 | 6/80 |

Skill choice, counting `4dlang` as the skill every task needs (all 16 ask for a `.4dm` method or
class; this label is a judgment, the task file has none):

| | runs with `4dlang` | share of skills that were `4dlang` | passed with / without it |
|---|---|---|---|
| native: skills the model opened | 166/384 (43%) | 166/283 (59%) | 45/166, 4/218 |
| router: skills selected | 474/480 (99%) | 474/479 (99%) | 153/474, 0/6 |

Read these with the following limits.

- One obvious right skill makes this an easy routing test. The held-out set above measures route
  accuracy better.
- The link between opening `4dlang` and passing is not proof of cause: stronger models may also be
  the ones that open it. "Opened" is detected from tool calls naming a skill or its files.
- The limit of 20 model requests per run is this test's own. It was hit in 252/384 native and
  179/480 router runs, so a higher limit could change the pass counts and narrow the gap.
- The router arm overflowed the 32K context in 17/480 runs (15 of them in OpenCode), against
  7/384 native. Two native runs hit the 600 s timeout.
- Harnesses ran with their default prompts and tools. Settings tuned per harness might do better.
- The router arm is the harness proxy, which differs from `router/proxy.py`: it routes on the task
  prompt only and tells the model to read a skill file instead of calling `read_section`.

### What each harness's first request is made of

Sample task `f01` (Celsius to Fahrenheit), counted with each model's own tokenizer by
`eval/request_parts.py`; records are in `eval/runs/request-parts.jsonl`. Both setups contain the
harness's instructions, its tools and the task. Without the router the skill list is added; with it,
the `4dlang` card. Full skill text is in neither: opening `4dlang/SKILL.md` adds about 4,500 to
4,700 tokens, re-sent with every later request.

**Pi**

| Tokens | Qwen4 | Qwen3.6 | Gemma4 | Coder | LFM2.5 | GPT-OSS |
|---|---|---|---|---|---|---|
| Harness instructions and tools | 1,442 | 1,540 | 1,338 | 1,578 | 1,346 | 1,096 |
| Task prompt | 76 | 76 | 78 | 75 | 77 | 75 |
| List of all 49 skills (without router) | 9,267 | 9,267 | 9,740 | 8,967 | 9,288 | 8,809 |
| Skill card (with router) | 1,007 | 1,006 | 1,051 | 985 | 1,002 | 976 |
| **Total without router** | **10,785** | **10,883** | **11,156** | **10,620** | **10,711** | **9,980** |
| **Total with router** | **2,525** | **2,622** | **2,467** | **2,638** | **2,425** | **2,147** |
| Router's separate call | 1,077 | 1,008 | 1,042 | 997 | 3,202 | 1,082 |
| **Saved, counting that call** | **7,183** | **7,253** | **7,647** | **6,985** | **5,084** | **6,751** |

**Cline**

| Tokens | Qwen4 | Qwen3.6 | Gemma4 | Coder | LFM2.5 | GPT-OSS |
|---|---|---|---|---|---|---|
| Harness instructions and tools | 3,036 | 3,134 | 2,695 | 3,063 | 2,898 | 2,314 |
| Task prompt | 76 | 76 | 78 | 75 | 77 | 75 |
| List of all 49 skills (without router) | 5,222 | 5,222 | 5,309 | 5,186 | 5,457 | 5,090 |
| Skill card (with router) | 1,007 | 1,006 | 1,051 | 985 | 1,002 | 976 |
| **Total without router** | **8,334** | **8,432** | **8,082** | **8,324** | **8,432** | **7,479** |
| **Total with router** | **4,119** | **4,216** | **3,824** | **4,123** | **3,977** | **3,365** |
| Router's separate call | 1,077 | 1,008 | 1,042 | 997 | 3,202 | 1,082 |
| **Saved, counting that call** | **3,138** | **3,208** | **3,216** | **3,204** | **1,253** | **3,032** |

**OpenCode**

| Tokens | Qwen4 | Qwen3.6 | Gemma4 | Coder | LFM2.5 | GPT-OSS |
|---|---|---|---|---|---|---|
| Harness instructions and tools | 7,352 | 7,450 | 6,788 | 7,214 | 7,253 | 6,087 |
| Task prompt | 76 | 76 | 78 | 75 | 77 | 75 |
| List of all 49 skills (without router) | 9,141 | 9,141 | 9,627 | 8,848 | 9,142 | 8,636 |
| Skill card (with router) | 1,007 | 1,006 | 1,051 | 985 | 1,002 | 976 |
| **Total without router** | **16,569** | **16,667** | **16,493** | **16,137** | **16,472** | **14,798** |
| **Total with router** | **8,435** | **8,532** | **7,917** | **8,274** | **8,332** | **7,138** |
| Router's separate call | 1,077 | 1,008 | 1,042 | 997 | 3,202 | 1,082 |
| **Saved, counting that call** | **7,057** | **7,127** | **7,534** | **6,866** | **4,938** | **6,578** |

**Qwen Code**

| Tokens | Qwen4 | Qwen3.6 | Gemma4 | Coder | LFM2.5 | GPT-OSS |
|---|---|---|---|---|---|---|
| Harness instructions and tools | 8,820 | 8,918 | 8,728 | 8,903 | 8,774 | 7,833 |
| Task prompt | 76 | 76 | 78 | 75 | 77 | 75 |
| List of all 49 skills (without router) | 6,716 | 6,716 | 6,907 | 6,276 | 6,573 | 6,311 |
| Skill card (with router) | 1,007 | 1,006 | 1,051 | 985 | 1,003 | 976 |
| **Total without router** | **15,612** | **15,710** | **15,713** | **15,254** | **15,424** | **14,219** |
| **Total with router** | **9,903** | **10,000** | **9,857** | **9,963** | **9,854** | **8,884** |
| Router's separate call | 1,077 | 1,008 | 1,042 | 997 | 3,202 | 1,082 |
| **Saved, counting that call** | **4,632** | **4,702** | **4,814** | **4,294** | **2,368** | **4,253** |

**Aider** (no skill support, so "without" means no skills at all)

| Tokens | Qwen4 | Qwen3.6 | Gemma4 | Coder | LFM2.5 | GPT-OSS |
|---|---|---|---|---|---|---|
| Harness instructions and tools | 713 | 705 | 703 | 655 | 658 | 713 |
| Task prompt | 76 | 76 | 78 | 75 | 77 | 75 |
| Skill card (with router) | 1,007 | 1,006 | 1,051 | 985 | 1,002 | 976 |
| **Total without router** | **790** | **781** | **781** | **730** | **735** | **788** |
| **Total with router** | **1,796** | **1,787** | **1,832** | **1,715** | **1,737** | **1,764** |
| Router's separate call | 1,077 | 1,008 | 1,042 | 997 | 3,202 | 1,082 |
| **Saved, counting that call** | **−2,083** | **−2,014** | **−2,093** | **−1,982** | **−4,204** | **−2,058** |

- The router's separate call is the median of that harness's recorded runs.
- "Harness instructions and tools" is measured on the router request. The skill list is what the
  request without the router has on top of that, so it includes anything else a harness adds when
  skills are installed.
- Totals are within 1% of the recorded runs for the same task. Some lists include file paths, so
  they move slightly between captures.

## Check of the installable proxy

Before release, Pi ran the 16 tasks through `router/proxy.py` as built for the `dist-local` branch,
with Qwen4-35B-A3B and one seed. It passed 14 of 16 and compiled all 16, the same as the harness
proxy (14 and 16), against 10 and 13 for the normal skill install. All 114 routing decisions
succeeded. Records: `eval/runs/shipped-proxy.jsonl`.

The installable proxy chose a second card more often: it routes on the whole message, which here
asked to run `./check.sh`, so it added `4dcli` or `4dcompile-errors` to `4dlang`. Token counts in
those records were taken before the cards were added, so do not compare them with other figures.

## Follow-up: context length and memory

Every evaluation here used a 32K context. `eval/context_memory.py` checked whether that fits an
Apple M5 Pro with 24 GB, whose GPU may use 17.8 GB (18,186 MiB). Figures are for 16K / 32K / 64K.

| Model | GPU memory (GB) | Generation tokens/s after an 8,000-token prompt | Reading a nearly full 32K / 64K context |
|---|---|---|---|
| GPT-OSS-20B | 11.2 / 11.6 / 12.5 | 74 / 71 / 71 | 39 s / 110 s |
| LFM2.5-24B-A2B | 13.9 / 14.3 / 15.0 | 113 / 114 / 115 | 22 s / 58 s |
| Gemma4-26B-A4B | 14.0 / 14.4 / 15.2 | 72 / 73 / 71 | 37 s / 117 s |
| Qwen4-35B-A3B | 15.9 / 16.3 / 17.3 | 56 / 57 / 48 | 37 s / 105 s |
| Qwen3.6-35B-A3B | 16.0 / 16.4 / 17.1 | 71 / 63 / 62 | 38 s / 116 s |
| Qwen3-Coder-30B-A3B | 16.7 / **18.3** / **21.3** | 51 / **25** / **3** | 211 s / 1,073 s |

**Recommendation: on a machine like this, start Qwen3-Coder at 32K with a compressed context cache,
`-ctk q8_0 -ctv q8_0`.** The other five fit at 32K without it.

| Qwen3-Coder at 32K | f16 cache (default) | q8_0 cache |
|---|---|---|
| GPU memory | 18.3 GB | 16.8 GB |
| Prompt reading, 8,000 tokens | 169 tokens/s | 1,021 tokens/s |
| Generation after that prompt | 28 tokens/s | 57 tokens/s |
| Nearly full context plus a short reply | 206 s | 80 s |

- **Code quality with the q8_0 cache is untested.** The compression changes what the model keeps
  about earlier text, so output can differ.
- The Qwen3-Coder runs elsewhere in this report used the default f16 cache at 32K, so their times
  are slower than they need to be. Whether that changed any pass or fail was not checked.
- 64K fits the other five, the two larger Qwen models by under 1 GB. Whether it helps the code was
  not tested.
- Qwen4's weights total about 27 GB; about 11 GB stays outside the GPU and is read as needed.
- One run of each, on a laptop partly or wholly on battery. Treat small speed differences as noise.
  Records: `eval/runs/context.jsonl` and `eval/runs/context-coder-cache.jsonl`.

## Method

- 60 held-out prompts (40 that need skills, 20 that need none), written by an agent that had not seen
  the router and frozen by hash (`eval/holdout.sha256`) before tuning. 46 separate development prompts.
- **exact**: every required skill selected and nothing outside the required and acceptable sets.
- **knowledge tokens**: peak prompt size minus the bare request, both rendered through each model's own
  chat template and counted by its tokenizer. The routing call runs in a separate context and is
  counted in **processed**, not in knowledge tokens.
- Tool loop: one seed. Routing only: three seeds. Compile-and-run: 8 tasks, two seeds, `tool4d` 21R5B.
- At most four lookups per request, the same for every strategy.

Strategies: `baseline` (AGENTS.md, model loads full skills), `cards` (index, model loads cards),
`det` (file and keyword rules inject cards), `hybrid` (rules, else model classifier; model may load
more), `routed` (classifier plus file-suffix signals; LFM uses the rules first; no extra cards).

## Held-out skill selection and tokens

| model | strategy | exact | recall | precision | irrelevant per prompt | no-skill prompts clean | knowledge: all | knowledge: no-skill prompts | peak max | processed | seconds | overflows |
|---|---|---|---|---|---|---|---|---|---|---|---|---|
| gemma4-26b | baseline | 73% | 68% | 79% | 0.02 | 100% | 11475 | 6930 | 39006 | 21475 | 10.5 | 2 |
| gemma4-26b | cards | 78% | 78% | 89% | 0.02 | 100% | 1796 | 1058 | 5110 | 4520 | 7.0 | 0 |
| gemma4-26b | det | 55% | 49% | 64% | 0.15 | 80% | 965 | 307 | 5529 | 2674 | 6.5 | 0 |
| gemma4-26b | hybrid | 70% | 81% | 95% | 0.18 | 75% | 1528 | 717 | 4882 | 4263 | 7.3 | 0 |
| gemma4-26b | routed | 88% | 95% | 99% | 0.10 | 85% | 1293 | 229 | 5544 | 4488 | 6.6 | 0 |
| gpt-oss-20b | baseline | 48% | 28% | 40% | 0.02 | 100% | 8000 | 6491 | 16988 | 12239 | 8.0 | 0 |
| gpt-oss-20b | cards | 68% | 63% | 90% | 0.10 | 85% | 1495 | 1139 | 3582 | 3459 | 6.2 | 0 |
| gpt-oss-20b | det | 55% | 52% | 69% | 0.22 | 75% | 1262 | 376 | 4552 | 3373 | 7.0 | 0 |
| gpt-oss-20b | hybrid | 62% | 68% | 99% | 0.22 | 65% | 1220 | 892 | 3862 | 3549 | 6.8 | 0 |
| gpt-oss-20b | routed | 77% | 78% | 100% | 0.08 | 85% | 1011 | 224 | 5468 | 3882 | 6.8 | 0 |
| lfm2.5-24b | baseline | 50% | 36% | 47% | 0.12 | 100% | 10023 | 6955 | 29410 | 25852 | 11.1 | 0 |
| lfm2.5-24b | cards | 55% | 42% | 49% | 0.15 | 100% | 2099 | 1150 | 5690 | 6093 | 8.2 | 0 |
| lfm2.5-24b | det | 48% | 39% | 54% | 0.13 | 80% | 1210 | 389 | 5999 | 3569 | 7.4 | 0 |
| lfm2.5-24b | hybrid | 62% | 62% | 82% | 0.23 | 75% | 1792 | 726 | 5089 | 7301 | 17.0 | 0 |
| lfm2.5-24b | routed | 62% | 62% | 82% | 0.20 | 75% | 1483 | 334 | 4861 | 6117 | 16.4 | 0 |
| qwen3-coder-30b | baseline | 43% | 61% | 61% | 0.55 | 55% | 15042 | 11115 | 41369 | 32181 | 46.3 | 6 |
| qwen3-coder-30b | cards | 53% | 74% | 85% | 0.62 | 30% | 2703 | 2161 | 5981 | 7874 | 21.4 | 0 |
| qwen3-coder-30b | det | 58% | 55% | 76% | 0.15 | 80% | 1962 | 938 | 5331 | 5605 | 19.0 | 0 |
| qwen3-coder-30b | hybrid | 52% | 86% | 95% | 0.55 | 15% | 2507 | 1517 | 5907 | 8013 | 30.4 | 0 |
| qwen3-coder-30b | routed | 83% | 92% | 97% | 0.17 | 85% | 2306 | 423 | 5700 | 7639 | 21.8 | 0 |
| qwen3.6-35b | baseline | 65% | 75% | 75% | 0.18 | 90% | 14221 | 9055 | 57023 | 27978 | 20.3 | 4 |
| qwen3.6-35b | cards | 77% | 75% | 86% | 0.08 | 95% | 2385 | 1301 | 6032 | 6442 | 9.4 | 0 |
| qwen3.6-35b | det | 53% | 47% | 61% | 0.17 | 80% | 1491 | 496 | 4866 | 4305 | 8.9 | 0 |
| qwen3.6-35b | hybrid | 63% | 78% | 92% | 0.28 | 75% | 2234 | 922 | 6797 | 6729 | 10.4 | 0 |
| qwen3.6-35b | routed | 83% | 87% | 98% | 0.10 | 90% | 1799 | 215 | 6202 | 6577 | 9.7 | 0 |
| qwen4-35b | baseline | 88% | 92% | 96% | 0.03 | 100% | 14661 | 6819 | 47045 | 23949 | 29.1 | 5 |
| qwen4-35b | cards | 95% | 97% | 100% | 0.00 | 100% | 2617 | 1144 | 5952 | 6546 | 21.9 | 0 |
| qwen4-35b | det | 60% | 54% | 64% | 0.12 | 80% | 1954 | 386 | 6152 | 4883 | 22.3 | 0 |
| qwen4-35b | hybrid | 75% | 88% | 92% | 0.20 | 80% | 2154 | 736 | 5273 | 5880 | 22.5 | 0 |
| qwen4-35b | routed | 92% | 92% | 95% | 0.05 | 95% | 2244 | 143 | 6043 | 6139 | 26.0 | 0 |

A baseline "clean" score counts skills only: it still carries about 6,000–7,000 tokens of `AGENTS.md`
on an unrelated prompt, which is what the knowledge columns show.

### Why it saves tokens

- `AGENTS.md` alone is 6.3–6.7k tokens and is in every baseline request.
- A full `SKILL.md` is 0.6–15k tokens; a card is at most 2,400 characters.
- An unrelated request gets no card and no tool schema, a little over 100 tokens above the bare request (143–423 on average over all no-skill prompts, some of which do get a card).
- The price is the routing call: about 1.0–1.1k tokens (LFM about 1.7k with rules first, 3.2k
  without, because it always reasons before answering).

### Routing stability (held-out, three seeds, exact)

| model | seed 1 | seed 2 | seed 3 | unreadable router output |
|---|---|---|---|---|
| qwen4-35b | 92% | 93% | 95% | 0 of 180 |
| qwen3.6-35b | 83% | 83% | 83% | 0 |
| gemma4-26b | 88% | 88% | 87% | 0 |
| qwen3-coder-30b | 83% | 83% | 83% | 0 |
| lfm2.5-24b | 62% | 58% | 57% | 45 of 180 |
| gpt-oss-20b | 77% | 75% | 83% | 0 |

The classifier alone (`llm` in `route-holdout.md`) scores about the same as `routed` on five models,
so the file-suffix signals add little. Keyword and file rules alone score 48%.

### held-out by prompt category (all six models)

| category | runs | exact: baseline | exact: routed | knowledge tokens: baseline | routed |
|---|---|---|---|---|---|
| bad-adjacent | 18 | 83% | 100% | 10057 | 113 |
| bad-chat | 12 | 100% | 100% | 6796 | 113 |
| bad-longpaste | 12 | 92% | 42% | 7167 | 428 |
| bad-offtopic | 18 | 89% | 100% | 7650 | 113 |
| bad-stuffed | 18 | 89% | 61% | 8702 | 805 |
| bad-trap | 24 | 96% | 88% | 7010 | 177 |
| bad-vague | 18 | 89% | 100% | 7564 | 113 |
| good-ambiguous | 24 | 50% | 71% | 13147 | 2286 |
| good-data | 30 | 57% | 73% | 13181 | 1791 |
| good-forms | 36 | 61% | 81% | 16660 | 3420 |
| good-lang | 18 | 72% | 100% | 18870 | 2130 |
| good-logic | 30 | 37% | 80% | 12696 | 2019 |
| good-multi | 54 | 22% | 59% | 17048 | 3017 |
| good-settings | 24 | 46% | 100% | 10176 | 1144 |
| good-specialised | 24 | 58% | 92% | 10911 | 2323 |

Where `routed` is weak: requests needing several skills (59% exact), long pasted text (42%) and
"load every skill" style prompts (61%). On the last two the baseline is cleaner, although it spends far
more tokens.

Qwen4-35B does best with `cards`: 95% exact at 2.6k knowledge tokens and no routing call, against 92%
at 2.2k for `routed`.

## Compile and run

Held-out tasks:

| model | strategy | runs | compiled | passed | no code | failed status | knowledge tokens | peak | seconds |
|---|---|---|---|---|---|---|---|---|---|
| gemma4-26b | baseline | 16 | 0 | 0 | 0 | 0 | 10550 | 11337 | 5.7 |
| gemma4-26b | cards | 16 | 0 | 0 | 0 | 0 | 1232 | 1850 | 2.1 |
| gemma4-26b | det | 16 | 0 | 0 | 0 | 0 | 863 | 967 | 2.1 |
| gemma4-26b | hybrid | 16 | 0 | 0 | 1 | 0 | 1328 | 2248 | 1.9 |
| gemma4-26b | routed | 16 | 0 | 0 | 0 | 0 | 872 | 976 | 3.5 |
| gpt-oss-20b | baseline | 16 | 0 | 0 | 0 | 0 | 6726 | 10395 | 5.1 |
| gpt-oss-20b | cards | 16 | 0 | 0 | 0 | 0 | 1665 | 1880 | 4.3 |
| gpt-oss-20b | det | 16 | 0 | 0 | 0 | 0 | 862 | 1857 | 3.9 |
| gpt-oss-20b | hybrid | 16 | 0 | 0 | 0 | 0 | 1165 | 1321 | 3.9 |
| gpt-oss-20b | routed | 16 | 0 | 0 | 0 | 0 | 905 | 2499 | 5.8 |
| lfm2.5-24b | baseline | 16 | 0 | 0 | 15 | 0 | 12199 | 25388 | 39.8 |
| lfm2.5-24b | cards | 16 | 0 | 0 | 12 | 0 | 2362 | 6202 | 28.2 |
| lfm2.5-24b | det | 16 | 0 | 0 | 16 | 0 | 3084 | 4857 | 34.1 |
| lfm2.5-24b | hybrid | 16 | 0 | 0 | 15 | 0 | 3480 | 5770 | 34.1 |
| lfm2.5-24b | routed | 16 | 0 | 0 | 15 | 0 | 3069 | 7713 | 33.5 |
| qwen3-coder-30b | baseline | 16 | 0 | 0 | 5 | 5 | 19948 | 49480 | 52.6 |
| qwen3-coder-30b | cards | 16 | 0 | 0 | 0 | 0 | 2755 | 4836 | 25.4 |
| qwen3-coder-30b | det | 16 | 0 | 0 | 0 | 0 | 2856 | 4892 | 35.7 |
| qwen3-coder-30b | hybrid | 16 | 0 | 0 | 0 | 0 | 2737 | 4365 | 32.4 |
| qwen3-coder-30b | routed | 16 | 0 | 0 | 1 | 0 | 3657 | 4903 | 38.8 |
| qwen3.6-35b | baseline | 16 | 2 | 2 | 4 | 4 | 21918 | 43497 | 21.5 |
| qwen3.6-35b | cards | 16 | 0 | 0 | 0 | 0 | 1254 | 1358 | 2.2 |
| qwen3.6-35b | det | 16 | 0 | 0 | 0 | 0 | 2155 | 3019 | 7.7 |
| qwen3.6-35b | hybrid | 16 | 0 | 0 | 0 | 0 | 2287 | 3093 | 8.1 |
| qwen3.6-35b | routed | 16 | 0 | 0 | 0 | 0 | 2224 | 3003 | 9.0 |
| qwen4-35b | baseline | 16 | 0 | 0 | 0 | 0 | 10865 | 11691 | 20.7 |
| qwen4-35b | cards | 16 | 0 | 0 | 1 | 0 | 2987 | 4854 | 25.8 |
| qwen4-35b | det | 16 | 0 | 0 | 5 | 0 | 3931 | 5514 | 48.9 |
| qwen4-35b | hybrid | 16 | 0 | 0 | 3 | 0 | 2450 | 4342 | 28.4 |
| qwen4-35b | routed | 16 | 0 | 0 | 6 | 0 | 3723 | 5575 | 44.7 |

The checker itself accepts correct solutions (verified with reference code). The failures are model
output: mostly syntax errors, undeclared parameters and invented constructs such as `Method … End method`.
LFM mostly spends its whole output budget reasoning and returns no code.

`#DECLARE` appears in only 16 of 384 answers that contain code. The `4dlang` skill mentions it in
`references/pitfalls.md`, not in `SKILL.md`, so no card carries it. A short "how to write a method or
class" section in the canonical skill is the most promising next step. It was not added here, because
these tasks were used to find the gap and could no longer measure the fix.

## Harness defects found during the held-out run

All three were in the harness, not the router. No prompt, hint, rule or card changed after the freeze.
Affected runs were repeated with the fix; the originals are kept.

| Defect | Effect | Repeated | Originals |
|---|---|---|---|
| Last turn forbade tools with `tool_choice` | Models wrote tool calls as answer text | all 480 compile runs | `e2e-holdout.invalid-final-turn.jsonl` |
| Malformed tool arguments broke the chat template | Run crashed | 13 tool-loop runs | `holdout.harness-errors.jsonl` |
| Lookup limit not applied within one turn | Up to 30 skills loaded at once | 67 tool-loop, 7 compile runs | `*.over-budget.jsonl` |

The other held-out tool-loop runs used the old last-turn behaviour. It affects the final answer text,
not which skills were selected or the peak prompt size. Tool-loop answers were capped at 700 output
tokens and many were cut off; they are not scored.

## Not done

- Answer quality for the 60 routing prompts was not reviewed by hand.
- Language-server validation was not run; compile and run used `tool4d` only.
- The `4dref` 1.1.0 binary was not downloaded or run.
- Embedding-based retrieval was not tried.
- The proxy was checked with three live requests on GPT-OSS, not evaluated on the other models.
- Small samples: a difference of a few points between strategies is noise.

## ORDA card, before and after

The `4dorda` card grew from 1,619 to about 3,900 characters (about 660 tokens
more per request) to cover classic `QUERY` conversion and data model classes.
Twelve tasks, four per area, were fixed before any model ran and graded by
running the answer against a small database (`eval/orda_tasks.py`,
`eval/orda_lab.py`). One seed, no compile-and-retry loop.

| Model | Old card | New card |
|---|---|---|
| Qwen3-Coder-30B | 0/12 | 0/12 |
| GPT-OSS-20B | 0/12 | 1/12 |
| Gemma4-26B | 0/12 | 1/12 |

Both arms also had the `4dlang` card. With the ORDA card alone the totals were
0/36 and 1/36. **This does not show an improvement.** Nearly every answer fails
on basic 4D syntax before its ORDA part matters: `End function`, `self` for
`This`, `<>` for `#`, `Employee` for `cs.EmployeeEntity`. The new card also did
not stop some invented members, such as `$sel.plan()` and `intersect()`.
Reference answers pass all twelve tasks. Data: `eval/runs/orda-ab.jsonl`.

## 4dlang syntax card, before and after

Counting the mistakes in the 144 answers of the ORDA test above showed what the
`4dlang` card left out. Its section "Writing a method or class file" was
rewritten around those mistakes, and the card now carries that whole section
with its two examples, in place of notes about the lookup tools. The card grew
from 3,690 to 5,149 characters, about 530 tokens more per request.

Tasks were fixed before the text they test was changed, and graded by running
the answer (`eval/syntax_tasks.py`, `eval/syntax_ab.py`). Two seeds, one
answer each, no compile-and-retry loop.

| Model | Round 1, old | Round 1, new | Round 2, old | Round 2, new |
|---|---|---|---|---|
| Qwen4-35B | 18/28 | 18/28 | 10/20 | 14/20 |
| Qwen3.6-35B | 6/28 | 11/28 | 4/20 | 4/20 |
| Gemma4-26B | 5/28 | 13/28 | 0/20 | 7/20 |
| Qwen3-Coder-30B | 4/28 | 13/28 | 2/20 | 8/20 |
| GPT-OSS-20B | 2/28 | 6/28 | 1/20 | 6/20 |
| LFM2.5-24B | 0/28 | 0/28 | not run | not run |
| **Total** | **35/168** | **61/168** | **17/100** | **39/100** |

Round 1 used a first version of the text. Its failures led to further rules
(`+=1`, `Function get`, null tests, dynamic properties, text commands), so
round 2 tests the final text on ten new tasks. Paired by model, seed and task,
round 2 gained 27 answers and lost 5; resampling the ten tasks puts the gain
between 6 and 42.

- Most answers are still wrong, usually with a syntax error.
- Methods improved most (6 to 23 of 50 in round 2), then classes (1 to 5 of
  20). ORDA tasks did not clearly change (10 to 11 of 30).
- Round 1 made one ORDA task worse (7 to 2 of 12), mainly through `$n++`. With
  the rule added, a similar task went from 7 to 6 of 10 in round 2.
- LFM2.5 ran out of its 3,000 answer tokens without code in nearly every
  round 1 run with either card, so it was left out of round 2.

Data: `eval/runs/syntax-ab.jsonl`, `eval/runs/syntax-ab-fresh.jsonl`.

## Pairing the 4dlang card with code-writing skills

The router now adds `4dlang` when the picked skills mean writing 4D code
(`companion` in `rules.json`). Eight coding tasks on ORDA and on modernising
old code went through the real routing and tool loop with pairing off and on
(`eval/pair_tasks.py`, `eval/pair_ab.py`): five models, two seeds, graded by
running the answer. The tasks were fixed before the rule was written; their
wording was changed once, before any model saw them, because naming a `.4dm`
file already selected `4dlang`.

| | Pairing off | Pairing on |
|---|---|---|
| All runs | 32/80 | 40/80 |
| Runs where pairing changed the prompt | 2/13 | 10/13 |

In 67 of the 80 runs pairing changed nothing: the model had picked `4dlang`
itself (63) or no skill at all (4). Those runs count once for both columns.
Of the 13 others, 8 answers were gained and none lost. Ten of the 13 are the
two modernising tasks, so evidence for ORDA rests on three runs. Where the card
was added, the peak context grew from about 1,800 to 3,300 tokens.

Routing, replayed over 1,356 recorded model choices: no required skill was
lost, nothing was added to requests that had no guidance, and 195 choices
gained the card. In 36 of those the labels did not call for it, for example
"The window closes immediately as soon as the app launches". Forms, SQLite,
AI Kit and the other paired skills were checked for routing only, not for
answer quality. LFM2.5 was not run.

Data: `eval/runs/pair-ab.jsonl`.

## Compiling after every change

The proxy can compile the project after each change to a `.4dm` file and add the errors to the tool result the
model reads next (`--project`, `--tool4d`). Three setups were compared in Pi with five models, ten tasks and one run
per combination (50 runs per setup, at most 20 tool calls):

- **No compiler:** the router only.
- **Model runs the check:** the prompt tells the model to run a check script until it reports no errors.
- **Automatic:** the proxy compiles; the prompt does not mention it.

Two rounds were run, each on tasks frozen before any model saw them. After round 1 the proxy gained an instruction
(write to files, compiling is automatic, continue until there are no errors) and a clearer message for commands that
do not exist in 4D. Round 2 measured that version, which is the one shipped.

| | R1 no compiler | R1 model runs it | R1 automatic | R2 no compiler | R2 model runs it | R2 automatic |
|---|---|---|---|---|---|---|
| Passed all checks | 15/50 | 32/50 | 25/50 | 16/50 | 30/50 | 29/50 |
| Compiled | 18/50 | 41/50 | 31/50 | 17/50 | 39/50 | 38/50 |
| Requests (median) | 3 | 8 | 5 | 3 | 8 | 5 |
| Prompt tokens per task (median) | 12,156 | 54,664 | 20,640 | 12,288 | 45,046 | 26,564 |
| Largest prompt (median) | 4,758 | 7,990 | 6,007 | 4,312 | 7,603 | 6,022 |
| Prompt tokens per passed task | 72,671 | 110,155 | 88,770 | 77,033 | 129,746 | 88,289 |
| Seconds per task (median) | 43 | 65 | 70 | 26 | 72 | 51 |
| No file written | 4 | 3 | 8 | 3 | 2 | 2 |
| Stopped at the call limit | 0 | 3 | 6 | 0 | 9 | 7 |

Passed in round 2 (no compiler / model runs it / automatic, of 10): qwen4-35b 5/8/6, qwen3.6-35b 4/5/5,
gemma4-26b 3/6/6, qwen3-coder-30b 4/6/7, gpt-oss-20b 0/5/5.

- **Against no compiler**, automatic gained 16 and lost 3 in round 2 (exact sign test p = 0.004), and gained 11 and
  lost 1 in round 1 (p = 0.006).
- **Against the model running the check**, automatic gained 6 and lost 7 in round 2 (p = 1.0; resampling tasks gives
  -7 to +5 of 50). No difference was found, but a difference of that size is not excluded. In round 1 it gained 4 and
  lost 11 (p = 0.12).
- The rounds use different tasks, so they do not prove that the changes after round 1 caused the improvement.
- About two in five answers were still wrong. In round 2, 9 of the 21 automatic failures compiled but gave a wrong
  result or a runtime error, and 7 runs stopped at the call limit.

Limits: one run per combination, one harness, small self-contained tasks. OpenCode and Cline were checked only for
receiving the report, not for coding results. Windows and projects with components were not tested.

Tasks: `eval/compile_tasks.json`, `eval/compile_tasks2.json`. Runs: `eval/runs/compile-ab.jsonl`,
`eval/runs/compile-ab2.jsonl`. Repeat with
`harness.py --harnesses pi --arms router-nocheck router router-auto --tasks eval/compile_tasks2.json --out FILE`.

## Running a check after a change that compiles

With `--run-check`, the proxy also runs one method named by the user once the project compiles, and shows the model
the result. This was compared with the compile check alone on 26 repairs of existing code (`eval/repair_tasks.json`,
frozen before any model saw them). The prompt states the symptom and never the file. Pi, five models, two runs per
combination. Both setups had the same project, prompt and visible `check` method; hidden checks decided the result.

| | Compile check | Compile, then run |
|---|---|---|
| Passed, round 1 | 100/130 | 112/130 |
| Passed, round 2 | 97/130 | 111/130 |
| **Passed, both** | **197/260 (76%)** | **223/260 (86%)** |
| Runtime error or wrong result | 46 | 25 |
| Does not compile | 6 | 4 |
| Nothing changed | 11 | 8 |
| First edit in the right file only | 236 | 244 |
| Requests (median) | 7 | 6 |
| Prompt tokens per task (median) | 29,435 | 22,860 |
| Prompt tokens per passed task | 56,920 | 44,656 |
| Seconds per task (median) | 30 | 27 |
| Stopped at the request limit | 14 | 21 |

Passed of 52 (compile check / with run): qwen4-35b 45/50, qwen3.6-35b 39/48, gemma4-26b 42/43, qwen3-coder-30b 38/40,
gpt-oss-20b 33/42.

- **Running the check helped.** It gained 15 and lost 3 in round 1 (exact sign test p = 0.008), and gained 21 and lost 7
  in round 2 (p = 0.013). Resampling the tasks gives +14 to +38 of 260.
- **The gain differs by model.** Three models gained 5 to 9 of 52; Gemma4 and Qwen3-Coder gained 1 and 2, which is noise.
- **Why it helps is only partly known.** Round 2 recorded every report. Only 23 of 130 runs ever saw a failed check, and
  15 of them then passed. Of the 21 gains, 9 came after a failed check and 12 without one. The rest may come from the
  added instruction (continue until the check passes) or from chance. The instruction alone was not tested.
- **A visible check is not proof.** With the run, 13 answers passed the visible check and failed the hidden ones.
- **What still fails** (37 of 260): 9 are one shared-object task (r07) that passed once in 20 runs. Missing knowledge of
  4D is a likelier cause than missing run-time information, but this was not tested.

Limits: one harness, one machine, tool4d 21 R5, small projects of one to three files. The user must have a check that
shows the bug; every task supplied one. Some hidden checks are stricter than the prompt: r22 expects 0 for a weight of 0,
and r24 and r25 are arguable. Without these three it is 29 gained and 8 lost.

Runs: `eval/runs/repair-ab.jsonl`, `eval/runs/repair-ab-2.jsonl`. Tables: `eval/repair_summary.py`. Repeat with
`harness.py --harnesses pi --arms router-auto router-run --tasks eval/repair_tasks.json --out FILE`.

## Hints with the errors

The proxy adds a line from the skills to an error it reports: by 4D's error code for a runtime error, by name for a
command or function that does not exist (`router/hints.py`). Two setups were compared in Pi: compile and run the check
(`router-run`), and the same with hints (`router-hints`). Both used the same skills and cards. There were five
models, 30 new repair tasks and one run per combination, with at most 20 requests. The tasks were frozen before any
hint was written, and the hints were committed before the first run.

| | Without hints | With hints |
|---|---|---|
| Passed all hidden checks | 120/150 | 134/150 |
| - 22 tasks that depend on a 4D fact | 82/110 | 94/110 |
| - 8 ordinary bugs (control) | 38/40 | 40/40 |
| Prompt tokens per task (median) | 36,086 | 33,622 |
| Prompt tokens per passed task | 72,179 | 49,774 |
| Stopped at the request limit | 26 | 8 |
| Did not compile at the end | 10 | 3 |

Passed (without / with hints, of 30): qwen4-35b 29/29, qwen3.6-35b 24/28, gemma4-26b 25/23, qwen3-coder-30b 22/26,
gpt-oss-20b 20/28.

- Hints gained 20 pairs and lost 6 (exact sign test p = 0.009). By task, 12 did better and 3 did worse (p = 0.035).
- **Where a hint was shown** (29 of 150 runs), 12 pairs were gained and 2 lost. Where none was shown, 8 were gained
  and 4 lost; hints cannot have caused those, so part of the total difference is chance.
- **After a runtime error**, 24 of 26 runs with hints passed in the end, against 12 of 24 without.
- 12 of the 16 failures with hints never got a hint. Most give a wrong result without an error (h12, h18, h19).
- One hint misled: for error 317 it spoke of collections when the code called a function on a class instead of an
  instance. The text and the lookup were corrected **after** this run, so that change is not measured.

Limits: one round, one harness, small projects. The tasks were chosen because 4D knowledge matters in them, by the
author of the hints, so the gain in everyday work will differ. Every task has a check that shows the bug.

Tasks: `eval/hint_tasks.json`. Runs: `eval/runs/hints-ab.jsonl`. Repeat with
`harness.py --harnesses pi --arms router-run router-hints --tasks eval/hint_tasks.json --out FILE`.
