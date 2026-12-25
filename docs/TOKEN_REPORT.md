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
and tokenizer identifiers, a revision label, and an explicit special-token
choice. The utility
records the implementation, library version, file hashes, and per-file
counts. It also hashes recognized local tokenizer configuration and vocabulary
files, without reading model weights. This list may omit other tokenizer
inputs; the supplied model, tokenizer identifier and revision remain operator claims and are not
verified against the local files. Per-file counts cannot simply be summed to assert
the cost of a combined chat prompt; separators and the chat template matter.
For a reproducible joined knowledge payload, pass an explicit `--separator`
and optionally `--knowledge-budget N`. The utility tokenizes the joined
text in argument order, records its hash, applies the special-token choice
once and exits 1 if it exceeds the budget. This is not a full chat-prompt
measurement: reserve space separately for the template, system and tool
instructions, conversation, code and output.
The router's 1,000-token and typical-task 6,000-token figures are design
targets, not measured outcomes or deletion thresholds.

The router is now 24,650 bytes, compared with 28,640 bytes at baseline.
This byte reduction is not a measured token or model-performance gain.
The `4dcli` entry point is now 56,499 bytes versus 115,799 at baseline;
startup-method contracts, specialized testing and runtime failure details were moved to
separately loaded references, not deleted. This is a byte comparison, not
a token measurement.
The `4dlang` entry point is 15,557 bytes, down from 25,240 bytes before
moving lookup-result examples and the class taxonomy to a reference.
The `4dform` entry point is 23,798 bytes, down from 27,114 bytes before
moving the starting skeleton and window examples to a reference.
The `4dlsp` entry point is 33,662 bytes, down from 42,249 bytes before
moving self-managed server and protocol details, followed by detailed
compiled-mode diagnostics, to references.
The `4dcatalog` entry point is 27,599 bytes, down from 30,372 bytes before
moving visualization guidance intact to a conditionally loaded reference.
Current entry points for `4dproject`, `4dorda`, `4dlocalise` and `4dmethods`
are 16,776, 21,690, 25,438 and 14,214 bytes respectively; detailed token
incidents, bulk-import guidance, tooltip migration and batch-attribute
operations are conditionally loaded references. Subsequent safety edits
mean these current sizes differ from the immediate before/after figures in
the implementation report.
`4dtools` is 23,484 bytes after moving per-tool launch-check examples to a
conditional reference.

For source revision `6ffdea8`, the ZIP generator and the six profile
configurations produced the following **byte counts**, not context costs.
File bytes exclude `MANIFEST.json`; ZIP bytes include it. Archives are
uncompressed so their contents and manifests can be reproduced without
depending on a compressor version.

| Bundle | Skills | Source files | File bytes | ZIP bytes |
|---|---:|---:|---:|---:|
| Complete | 47 | 180 | 2,272,719 | 2,343,121 |
| Application | 26 | 150 | 2,029,146 | 2,088,005 |
| Language | 19 | 109 | 1,287,472 | 1,328,773 |
| Database | 19 | 109 | 1,287,472 | 1,328,777 |
| Forms | 19 | 109 | 1,287,472 | 1,328,770 |
| Plugin | 20 | 110 | 1,296,853 | 1,338,514 |
| Maintenance | 24 | 136 | 1,977,067 | 2,029,573 |

These are package sizes, not content that an agent is instructed to load.
The conservative transitive link closure includes optional cross-links and
therefore can be substantially larger than the minimal task reading set.
