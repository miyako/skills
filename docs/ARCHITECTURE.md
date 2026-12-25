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

`skill_bundle.py` produces a complete canonical ZIP from a committed Git
revision. Its manifest records each included path, mode, byte count and hash.
It is a derived snapshot, not another source of truth; uncommitted changes
are not included. It is not a replacement for the existing dist publisher.
Task-specific bundles and dependency declarations have not been implemented.

The inventory and link report are lexical, not proof of ownership,
completeness or technical correctness. In particular, textual backreferences
and runtime requirements may not appear in the graph.
