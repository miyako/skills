# Migration

No existing skill identifier or schema has been removed. Some detailed
sections moved to linked references; release workflows and the published
distribution are unchanged. Existing consumers can continue to mount the
`dist` branch.
The pilot clarifies routing and avoids unsafe process cleanup; it does not
change 4D version assumptions. The existing `4d-skills/MIGRATION.json`
continues to describe legacy instruction migrations.

Two additive conversion sub-skills, `4denablebutton` and `4dscrollablearea`,
provide review-first, isolated-copy helpers. Existing conversion tasks route
to them only when relevant. The optional `set_mandatory` macro remains gated
by explicit approval of every affected field; it is not a universal baseline.

Host MCP setup details now live in `4dlsp/references/host-mcp.md`. The
router and skill prefer one-shot or self-managed LSP and no longer suggest
host registration; setup details are for user-initiated requests.

The localization form converter now defaults to a dry run. Applying changes
requires explicit approval and the mapping and form digests printed by that
reviewed run; follow the backup and metadata precautions in `4dlocalise`.
The XLIFF generator no longer replaces differing existing files; generate
into a new directory and review replacements.

`4dform/scripts/fake_buttons.py` no longer modifies one or more forms in
place. Run it on one form to preview candidates, then use `--output` with a
new path to create a review copy. Inspect and approve each removal before
adopting it; geometric matching cannot establish that an object is unused.

The new source-repository utilities are optional and require Python 3 and
PyYAML, already required by the existing skill validator:

```sh
python3 .github/scripts/skill_inventory.py > inventory.json
python3 .github/scripts/inventory_summary.py inventory.json > inventory.md
python3 .github/scripts/skill_links.py --check
python3 .github/scripts/reference_reachability.py --check
python3 .github/scripts/knowledge_guard.py --base cecb2bb --check-ledger docs/rule-ledger.csv
python3 .github/scripts/routing_fixture.py
python3 .github/scripts/skill_bundle.py --revision HEAD --output /tmp/skills-snapshot.zip
python3 .github/scripts/skill_bundle.py --revision HEAD --profile language --output /tmp/skills-language.zip
```

For repeatable inventory provenance after making a commit, pass
`--base-revision <recorded-base>`; content is still read from the working
tree and its hashes must be checked against the intended source. Stage new
tracked files first. The tracked-entry list includes index object IDs, except
for the inventory's own entry, and distinguishes missing files, symlinks and
submodules without following them.

`docs/INVENTORY.md` is a generated skill and reference size summary. Stage its
final version before regenerating `docs/INVENTORY.json`, so the JSON records
the summary's current hash; rerendering from that JSON must leave it unchanged.
The reference reachability report inspects current tracked files by default;
pass `--inventory docs/INVENTORY.json` to select the saved inventory instead.
It still reads the selected paths from the current working tree, not from a
historical snapshot. It follows literal Markdown links and backticked paths
outside fenced code.
Unreached Markdown references, unresolved paths and possible cross-skill
owners are review candidates, not proof that content is unused or a path is
missing. `--check` returns nonzero when any candidate needs review.

The knowledge guard fails for every removed baseline file, even if it has a
ledger entry, and for changed files without a source entry. This conservative
check does not verify a documented removal or move automatically.
Its ledger output also lists baseline Markdown paths
without any source entry. This is an audit queue, not a semantic coverage
measurement: a mentioned file may still contain unreviewed rules, and
non-Markdown sources are excluded.
For a narrower manual audit queue, add `--section-candidates` to
`knowledge_guard.py --base REV --check-ledger docs/rule-ledger.csv`. It lists
baseline ATX headings whose normalized text has no exact ledger heading
match, with source line numbers. Grouped or differently named entries may
already cover a candidate; a matched heading does not prove its rules were
reviewed. Setext headings, preambles and non-Markdown files are not included.

Choose a new bundle output path: the generator refuses to overwrite an
existing file. The ZIP is built from committed content, not the working
tree. The six task profiles are `application`, `language`, `database`,
`forms`, `plugin`, and `maintenance`; profile roots come from the selected
revision's `.github/skills/bundles.json` and are recorded in the manifest.
The optional tokenizer utility additionally requires a compatible
locally installed `transformers` package and local tokenizer files; it
never downloads a model. Run `python3 .github/scripts/measure_skill_tokens.py
--help` for the required provenance and special-token arguments.
The output hashes recognized tokenizer configuration and vocabulary files;
it does not assert that every tokenizer input or the claimed model,
tokenizer identifier or revision was verified.
To check a specific knowledge payload, pass the ordered files with
`--separator` set to the exact text between files, and optionally
`--knowledge-budget N`. An exceeded budget exits 1. This checks only that
joined payload, not the remaining context or a model's chat template.

The catalog skill's `scripts/check_catalog_uuids.py` reports duplicate UUID
definitions using exit codes 0 (none), 1 (duplicates), and 2 (unable to
check). It does not replace DTD or runtime validation and rejects internal
DTD subsets rather than resolving external resources.
