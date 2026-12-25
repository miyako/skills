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
cannot be returned by this reader. Canonical scripts, schemas and all skills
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
or a complete prompt; no model inference was performed.

The automated routing fixtures check static generated rows, not an agent's
decisions. No repeatable target-model agent harness, pinned model/tokenizer,
or supported durable session-state protocol has been established here, so
repeated model trials and session-state features are not claimed. Follow
`BENCHMARK.md` when those prerequisites are available.

After explicit publication approval, publish a ZIP built from a reviewed
main commit to a dedicated distribution branch or release, with its manifest;
do not write to the existing `dist` branch. No publication workflow is enabled
by this change.
