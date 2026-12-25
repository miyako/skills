# Skill architecture

The canonical source is `4d-skills/`: `AGENTS.md` routes to an owning
skill, each `skills/<name>/SKILL.md` describes an operational workflow, and
its references, assets, scripts and the shared schemas provide task-specific
detail. Consumer repositories normally mount the generated `dist` branch at
`.agents`; this change does not alter that publishing mechanism.

Start with the artifact and primary owner, then follow a cross-skill route
only when the task needs it. A reference link is not necessarily a mandatory
dependency: links may describe an exclusion, an optional operation, or a
reverse relationship. Consequently the link report's cycles are evidence for
review, not proof of dependency cycles.

Some cross-links have been reviewed in context:

* `4dconversion` routes specific diagnostics to `4dmandatory`,
  `4dmissingpicture`, `4denablebutton` or `4dscrollablearea`; each focused
  skill points back to the conversion backup and lifecycle workflow. These
  are conditional handoffs, not a requirement to repeatedly load the skills.
* `technote-review-figures` delegates screenshot localization to
  `technote-localise-screenshots`, which points back for contact sheets,
  diagram overlays and PDF review. The handoff depends on the artifact.
* `4dproject` points to `4dcli` when choosing a runtime; `4dcli` points
  back for project compatibility and misplaced-anchor diagnosis. These
  describe task-specific ownership handoffs, not a requirement to keep
  reloading both skills.
* `4dlsp` directs projects with unstaged declared dependencies to
  `4dcomponents`; after staging, `4dcomponents` routes validation back to
  `4dlsp`. This is a staged workflow with a clear order, not an instruction
  to repeat staging and validation indefinitely.
* `4dform` delegates opening and sequencing windows to `4dstartup`, which
  directs form JSON, object methods and events back to `4dform`. Load the
  additional owner when the task crosses that boundary, not for every form.
* `demo-vector-search` delegates vector query syntax and brute-force
  comparison to `4dorda`; the ORDA reference points to the demo for
  workload-specific threshold calibration. Neither handoff is a mandatory
  loop for unrelated queries.
* `demo-localise` owns the end-to-end demo workflow, while `4dlocalise` owns
  implementation details. The latter's browser reference points back for
  the demo-specific language-source decision.
* `4dcatalog` owns tables, fields, relations and indexes; `4dorda` owns
  queries and entity behavior. References in both directions connect
  catalog prerequisites to the specific ORDA operations that need them.
* `4dform` owns form structures, object properties and layout, while
  `4dcss` owns stylesheet behavior and theming. A form task needs the CSS
  owner when styling crosses that boundary, not simply because a form exists.

The conversion routes now form part of a 25-skill mutually reachable group
in the lexical graph, which has not been semantically audited as a whole.
Conservative transitive closure can therefore include many conditional
handoffs; a task bundle is not necessarily a small context window.

The inventory and bundle generator use the same explicit skill-path matching
rule; neither interprets every mention as a mandatory dependency. Missing-skill
detection in the inventory covers explicit `SKILL.md` paths only.
`skill_links.py --check` reports these missing targets and exits nonzero when
any are found; its cycles remain lexical links, not proven dependencies.

`skill_bundle.py` produces a complete canonical ZIP or a task-specific ZIP
from a committed Git revision. Profiles and their root skills are defined in
`.github/skills/bundles.json`. A task bundle includes the full resources of
each selected skill, all schemas, and the transitive closure of explicit
skill-path mentions in their Markdown. It retains the canonical router's
non-table text and filters table rows referencing excluded skills; the full
`MIGRATION.json` still describes the canonical skillset. The generated
router is not an independently maintained source.

The manifest records the source revision, configuration, selected skills,
explicit link graph, and each included path, mode, byte count and hash.
Snapshots do not include uncommitted source changes or external binaries and
do not replace the existing dist publisher. The profile configuration comes
from that same committed revision; its source and selected roots are recorded
in the manifest. A revision without the profile configuration cannot produce
a profile bundle; the full bundle remains available.
Optional links are included in the conservative closure, which may package
many skills; inclusion does not mean they should all be loaded into context.
Explicit dependency declarations have not been implemented.

The inventory records tracked repository entries, working-tree file hashes
and executable bits, submodule commit IDs, and missing or symlinked entries;
it excludes untracked files, submodule contents and its own content hash.
Its skill and link analysis is lexical, not proof of ownership, completeness
or technical correctness. In particular, textual backreferences and runtime
requirements may not appear in the graph.
`reference_reachability.py` separately follows literal local Markdown links
relative to the containing file and backticked paths relative to the file or
skill root from each skill entry point. Its unreached Markdown
references are candidates for review, not proof of orphaned knowledge; it
also reports unresolved paths and possible cross-skill owners without
claiming a semantic match. It does not analyze non-Markdown resources or
dynamically constructed paths. It inspects the current tracked files by default;
`--inventory` selects paths from a saved inventory but still reads current
working-tree contents; `--check` exits nonzero for any review candidate, not
just confirmed broken links. The separate integrity checker approximates
ATX heading fragments, including literal underscores in code spans, but does
not implement the complete GitHub Markdown renderer or all HTML anchors.
