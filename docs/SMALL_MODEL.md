# Generated small-model profile

This is an experimental 32K-context profile, not a measured model-quality
improvement. The canonical `4d-skills/` files remain authoritative. The
generator reads a committed snapshot and produces a reproducible ZIP with a
compact router, nine extracted scope cards, a short extracted pitfalls card,
and the complete canonical resources for on-demand retrieval. No generated
profile is maintained on main or published by this change.

```sh
python3 .github/scripts/build_small_model.py --revision HEAD --output /tmp/4d-small-model.zip
unzip /tmp/4d-small-model.zip -d /tmp/4d-small-model
```

Use the generated `AGENTS.md` as the entry point, not `canonical/AGENTS.md`
as an additional always-loaded prompt. Load only relevant cards and use
`small_model_read.py` to list headings or retrieve a section. `--start` and
`--lines` page line ranges, or heading lists with `--list`; output exceeding
8192 UTF-8 bytes fails instead of silently truncating. A single overlong line
cannot be returned by this reader. `--section` accepts the exact heading text,
optionally prefixed with its Markdown `#` markers. Listing prefixes are source
line numbers; `--start` is instead a 1-based offset within the selected
section or heading list. Canonical scripts, schemas and all skills
are included for specialized tasks and tool provisioning, including 4dref;
their presence does not mean they are loaded. Paths in the reader are relative
to `canonical/`. Consumers must explicitly configure their host to load this
router and invoke the reader: no host integration or automatic routing is
claimed. Fallback to the complete canonical router for tasks outside the nine
cards. Follow its owner and verification instructions.

`MANIFEST.json` records the source commit, generator and dependency hashes,
generator commit when its three scripts match that commit, configuration,
sizes, file modes and hashes. The manifest excludes itself to avoid a
self-hash. A null generator revision denotes uncommitted or differing
generator files; preserve those exact files to reproduce that output. Git
submodules and external binaries are not packaged. Do not equate ZIP size
with loaded knowledge.

The router aims for roughly 700 tokens, but no exact count is claimed without
the target tokenizer. Measure the actual ordered router, cards and retrieved
sections together using `.github/scripts/measure_skill_tokens.py` and a
locally available exact tokenizer; record its implementation, revision,
files, special-token setting and separator. Add the actual chat template,
system prompt, tool schemas, code, conversation and output reservation when
evaluating the 32K context limit. The bundled report labels token counts
unavailable; bytes are not tokens.

For canonical source `18120296220f377b512398415093eaf54ce92b8e`, an
experimental build's router SHA-256
`946b36a04c443f470e37a8f54cb1fb071bee6ed3d5fd5c2fbe3999c1cc8c54fb`
measured **745 tokens** with `llama-tokenize` 1.1.1, build 12977, commit
`1579b0254`. Its tokenizer came from local
`ggml-org/gemma-4-E4B-it-GGUF` `gemma-4-E4B-it-Q8_0.gguf`; local snapshot
directory revision `8903cb408c7df39cde2ed15fac397e6d7be92951` is not
independently verified. The GGUF SHA-256 was
`49008e7cc7edadf154c8748904a89ee86eb6905d220aac568f6b7b92ca6aa0c6`.
The tokenizer was run offline with `--stdin --no-bos --no-parse-special
--ids`; this excludes the chat template and any special tokens inserted by
the host. An example joined payload of router, `4dform` card, pitfalls card,
and the first 15 lines of the `4dform` Route Table, separated by one newline,
measured **1,539 tokens** (payload SHA-256
`cc95d942abda0f935e197da8e8ba3c64bbfeb7997548b19fef77da67fb46db59`).
These counts apply only to those exact bytes and tokenizer, not other models
or a complete prompt.

## Local tool-use experiment

**Historical scoring caveat:** the original harness did not verify that a
router section actually identified the expected owner, that a section
heading had appeared in the preceding listing, or that section requests
explicitly limited output to 15 lines. It also advanced the host-directed
phase after any successful retrieval. The historical table and comparison
below show the original scores, not the stricter results in the subsequent
audit.

The generated router at source commit
`df5d3de2a17a9fd1baaf3f47dadd008c29248ebd` hashes to
`69fc30effc2d9667727331b1f84bd1e4f71a28346b8d4bf60a47c929aef1402e`
and measured **752 tokens** using the same GGUF tokenizer and settings above.
The SHA-256 of its manifest is
`9762aba04e9462e0f3dc1c5645a90eb4c04e735b0ff8857f94c7313ddd1e95f7`.

The loopback-only harness exercises 15 routing fixtures with seeds 41, 42,
and 43 against that GGUF using `llama-server` 1.1.1 build 12977, commit
`1579b0254`, 32,768 context, temperature 0.2, top-p 1, top-k 40, and at most
256 generated tokens per initial request. Tool outputs are hash-checked and
capped at 8192 bytes. A historical pass required the correct owner or fallback, a
successful card read, a heading listing and a section read from the same
appropriate canonical file, and a successful follow-up replay.

| Mode | Strict passes | Passes after recovery | Correct final owner/fallback | Replay agrees with prior answer |
|---|---:|---:|---:|---:|
| Voluntary tool choice | 0/45 | 0/45 | 36/45 | 39/45 |
| Host-directed tool choice | 35/45 | 38/45 | 38/45 | 44/45 |

In voluntary mode the model used no tools in any run. In host-directed mode,
four runs initially failed section retrieval; three recovered after receiving
candidate headings, while one did not finish. Six selected an incorrect owner
for localization or settings. Strict passes exclude any tool error even if a
later retry succeeds; recovery is bounded to eight model turns. Host-directed
means the harness requests a specific tool per phase and rejects unexpected
calls; it does not prove that the server always honors `tool_choice`. The
longest initial conversation request was 2,010 prompt tokens and the longest
replay request was 2,083, as reported by
the server with its actual chat template and tool schemas; output tokens are
recorded separately. These are maximum individual request sizes, not sums of
successive requests, and are not a full application-task context budget.

The replay serializes the full conversation to a temporary file and reloads
it for one follow-up; it tests this local harness, not durable restart,
compaction, concurrent sessions, or support in another agent host. No 4D
project was changed, compiled or executed. The CSS and methods fallback
examples informed router changes, so these fixtures are not a held-out
benchmark. A correct final answer or replay can still follow an incorrect
route. The profile therefore needs host-controlled retrieval and further
model and task evaluation before reliability can be claimed.

Per-run evidence is preserved as
[`small-model-auto.json`](evidence/small-model-auto.json) (SHA-256
`b11891fa2c23c19c952c405826c49962d4f58adfb0d3fd76fc23c8ba67dd003d`)
and [`small-model-enforced.json`](evidence/small-model-enforced.json)
(SHA-256 `4230b17460b90a8d1a64d66081aa991bb8134e7bdfa1a6ee6d9412670402a1f3`).
The reports identify the source, fixture, harness, manifest, model and router
hashes, each tool event, request token usage and result. The harness verifies
the local model hash and checks the server's self-reported model path and
context; that report is not an independent attestation of what the server
actually loaded.

### Router-cue comparison

The candidate at `8b83fd777e3304de2de0f207739511fd2c0a117a` adds
localization and settings cues extracted from canonical router rows. Its
router SHA-256 is
`55d5eb9d3fea6847a3c462ef05c9e6d422f7f9bd00e0683e7bd07f1486444785`;
its manifest SHA-256 is
`61ab6771f44c31407531c45fc85d0aa0f3aec58f91166041e38c21ad0f6aa0b4`.
The original Gemma tokenizer and flags measured the candidate at **783
tokens**. The baseline and candidate use the same fixtures, harness, server
flags and sampling parameters. Gemma host-directed trials yielded **39/45**
strict passes and **42/45** after bounded recovery, versus 35 and 38 for
the baseline. Voluntary trials yielded **0/45** for both: neither used tools.

The historical scorer reported localization improving from 0/3 to 3/3 and
settings from 0/3 to 2/3 strict passes. These cases informed the cues and
are **not held out**. Those reported passes do not all satisfy the stricter
audit below.
The remaining settings failure chose the correct owner but read its Scope
twice without listing headings. Three ORDA runs selected a non-heading
description before recovering from the exact-heading error. Two plugin runs
failed: one listed two files without reading a section and one did not
produce a valid final answer. Passing only checks that a section came from
the permitted file, not that it was semantically relevant or sufficient.
The cues are retained for the observed routing improvement, not as evidence
of general task accuracy.

For comparison, the same server and harness were run with
`Qwen/Qwen3-4B-GGUF` `Qwen3-4B-Q4_K_M.gguf`, upstream revision
`bc640142c66e1fdd12af0bd68f40445458f3869b`, SHA-256
`7485fe6f11af29433bc51cab58009521f205840f5b4ae3a32fa7f92e8534fdf5`.
The Qwen GGUF tokenizer measured the baseline router at **718 tokens** and
the candidate at **750 tokens**, using the same offline `llama-tokenize`
revision and options as above. Counts exclude BOS, special-token parsing,
and the model-specific chat template. Different model chat templates remain
an inherent difference in this otherwise identical local setup.

On the baseline, Qwen passed **0/45** in both modes, strictly and after
recovery; voluntary runs did invoke tools, but none completed the protocol
and replay. The candidate also passed **0/45** in both modes. Voluntary
correct-owner and replay counts each rose from 0/45 to 2/45, without any
complete protocol pass. In host-directed mode,
correct final owners increased from 28/45 to 32/45, but replay agreement
fell from 1/45 to 0/45. All three localization trials selected `4dlocalise`
instead of `4dlang`, but read Scope twice without listing headings; all
three settings trials selected `4dsettings` for the first card but failed to
produce a valid final answer. In host-directed mode Qwen often read sections
without listing headings and repeatedly produced malformed or nonterminating
replay output.
Forcing a tool name did not enforce the required tool arguments or sequence.
These failures do not establish that Qwen cannot work with a different host,
prompt, template or settings.

The raw, per-seed records for this comparison are under `docs/evidence/`,
named `small-model-{baseline,candidate}-{gemma,qwen}-{auto,enforced}.json`
where available; the original Gemma baseline uses the shorter names linked
above. The offline test verifies their source revisions, harness and fixture
hashes, full case/seed matrix and recorded tool output caps.

### Scoring audit and frozen holdout

The router has separate native-plugin and settings cues, but the
`canonical-router` card returns the first 30 lines of the canonical router,
before its route tables. In the Gemma plugin trials, one run listed two
different files without reading a section; two read `UI polish` instead of a
plugin route and one of those was previously counted as a pass. The three
candidate localization passes read the unrelated technote-only section.
For settings, the remaining Gemma failure read `Scope` twice without first
listing headings. Qwen3 selected the correct first card for settings but
failed to finish. These observations identify host protocol and scoring
failures, not proof that the cues are unambiguous for every task.

The revised harness requires an earlier listing to contain the exact
heading, an explicit section request of at most 15 lines, and the same file.
For a canonical-router section it also requires the returned page to contain
the expected owner's canonical skill path. Host-directed mode rejects
out-of-phase calls and provides bounded feedback. A subsequent harness
revision permits listing a different file before reading a section; that
extra successful call can only qualify for recovery, not a strict pass.
This is still not a
semantic judgment of an owner skill's section or task correctness.

Filtering the original reported Gemma host-directed passes through the new
heading, owner-path and explicit-line-request checks leaves **18/45**
strict and recovered for the baseline, and **16/45** strict and recovered
for the candidate. Many previously accepted calls omitted `lines`,
selecting the reader's 40-line default rather than explicitly requesting at
most 15. This filter does not rerun the model, simulate the revised host's
feedback, or add cases newly eligible under the relisting recovery rule.

With the original harness, fixtures and server settings, a third model,
`Qwen/Qwen2.5-3B-Instruct-GGUF` revision
`7dabda4d13d513e3e842b20f0d435c732f172cbe`, file
`qwen2.5-3b-instruct-q4_k_m.gguf`, SHA-256
`626b4a6678b86442240e33df819e00132d3ba7dddfe1cdc4fbb18e0a9615c62d`,
gave 0/45 strict passes in both modes; host-directed recovery was 1/45
under the original scorer and 0/45 under the retrospective audit.
The GGUF tokenizer measured the candidate router at 750 tokens with the
same `llama-tokenize` revision and flags. As before, chat templates differ
by model.

Eight additional routing prompts were frozen in
`.github/tests/small-model-heldout.json` at commit
`ff9f2b58b52777f2cf6e43efb84ef36a2ea8f0c1`, before their model runs.
They are new examples of already known domains, not independently collected
tasks or a blind benchmark. The profile was not tuned on these cases.
For these reports, check out source commit
`8b83fd777e3304de2de0f207739511fd2c0a117a` and build the profile there;
then check out the report's recorded harness revision and run it against the
saved profile with `--fixtures .github/tests/small-model-heldout.json`.
Reports record and hash the profile, harness and fixture revisions
independently. The offline evidence tests verify the complete fixture/seed
matrix against those revisions. Qwen2.5 had 0/24 strict and recovered
passes in both modes. Gemma had 0/24 in voluntary mode and 5/24 strict,
6/24 recovered in host-directed mode. Neither of the two plugin or two
settings holdout prompts passed in any of their three host-directed runs:
the correct card was read and headings were listed, but section calls
omitted `lines`, selecting the 40-line default. Two other Gemma runs
encountered llama.cpp HTTP 500 tool-argument parsing errors; these are
recorded as failed cases rather than discarded.

The original Gemma host-directed batch aborted on such an HTTP error, so it
was rerun after the harness was changed to record the error and continue.
The Gemma voluntary and Qwen2.5 holdout reports use the immediately prior
harness revision; the change preserves the prompt and successful-call
protocol but makes the runs not byte-identical harness executions.

The harness subsequently clarified the `lines` argument in its tool schema
and retry feedback. On the original, tuned plugin and settings fixtures,
Gemma passed 0/3 and 1/3 respectively with this changed host. Several
plugin retries used source line numbers from the heading list as `start`,
which is a selection-relative offset. The generated router, reader help,
and host schema now state this distinction explicitly. The clarified
router at source commit `844c0b58bc90425ef7eed222cf5ccca7b949dd4a`
hashes to `81d73d2b0031caa33ce7d507121138a74f402613baa4a26debb1d5b6fee28c97`
and measured 799 Gemma tokens and 766 Qwen3 tokens with the previously
specified exact tokenizers and flags. In the same three-seed diagnostic,
the changed profile and host still passed 0/3 plugin and 1/3 settings
strictly; both changed, so the trial cannot attribute causation. These
diagnostics are not held-out evidence. After allowing an extra heading
listing, the same plugin case recovered in 3/3 runs, while strict passes
remained 0/3: each listed components first, then the plugin file. Each
read the first 15 lines of the plugin's top-level section; this does not
demonstrate retrieval of the ownership rule needed for the task.

To repeat, use a checkout at the recorded source commit and build/unpack the
profile as above. Start the server in a separate terminal with the same GGUF:

```sh
llama-server --offline --model /path/to/model.gguf --host 127.0.0.1 \
  --port 18933 --ctx-size 32768 --parallel 1 --no-webui --reasoning off --seed 41
python3 .github/scripts/small_model_harness.py --profile /tmp/4d-small-model \
  --model /path/to/model.gguf --model-sha256 49008e7cc7edadf154c8748904a89ee86eb6905d220aac568f6b7b92ca6aa0c6 \
  --mode enforced --output /tmp/enforced-results.json
```

Use `--mode auto` and a different output path for the voluntary run. The
harness exits 1 if any trial fails, 2 for setup errors, and never overwrites a
report. Repeated seeds are controlled runs, not evidence that sampling is
statistically independent or that results generalize to other models.
Follow `BENCHMARK.md` for eventual task-level evaluation.

After explicit publication approval, publish a ZIP built from a reviewed
main commit to a dedicated distribution branch or release, with its manifest;
do not write to the existing `dist` branch. No publication workflow is enabled
by this change.
