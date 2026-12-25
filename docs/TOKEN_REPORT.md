# Token and size report

No exact tokenizer measurements or model inference runs were performed.
`transformers` was unavailable in the local Python environment. The
optional measurement utility exits with an explicit error when it cannot
load a local tokenizer; it does not infer tokens from bytes or words.

Baseline byte and word counts are in [BASELINE.md](BASELINE.md); current
working-tree entry-point metrics are in [INVENTORY.json](INVENTORY.json).
These are not token counts. The current inventory records the Git base
revision and content hashes because the working tree may differ from that
revision. Its tracked-file totals exclude the generated inventory itself.

For an actual measurement, provide locally available tokenizer files, model
and revision labels, and an explicit special-token choice. The utility
records the implementation, library version, file hashes, and per-file
counts. The supplied model and revision are operator claims, not verified
against the local files. Per-file counts cannot simply be summed to assert
the cost of a combined chat prompt; separators and the chat template matter.
The router's 1,000-token and typical-task 6,000-token figures are design
targets, not measured outcomes or deletion thresholds.
