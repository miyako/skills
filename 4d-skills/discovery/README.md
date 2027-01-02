# ARD discovery catalog

This directory describes how the 4D Development Agent Skills are published as an
additive [Agentic Resource Discovery (ARD)](https://agenticresourcediscovery.org/spec/)
catalog. ARD lets registries index resources by natural-language intent. It does
not replace the repository's existing skill routing or the canonical
[`AGENTS.md`](../AGENTS.md).

## Catalog model

The generated [AI Catalog](../.well-known/ai-catalog.json) contains one
`application/agent-skills+md` entry per `skills/*/SKILL.md`. Each entry copies
the skill's canonical `name` and `description` from YAML frontmatter, and
references the raw Markdown file. Skill instructions are not duplicated.
The `specVersion` value is `"0.9"` because ARD 1.0 pins AI Catalog v0.9 (the
release candidate); it is not the ARD version.

**Discovery is not installation.** Each entry describes one skill, but its raw
`SKILL.md` URL alone is not a complete installation: skills can refer to
other skills, references, scripts, schemas and the shared routing document.
For frontier models, install the complete [`dist` skillset](../../README.md#using-the-skills-in-a-4d-repository),
which supplies these shared files. Helper binaries are provisioned separately
as described by `4dtools`; they are not bundled in `dist`. For locally run
small models, use the separate [`dist-local` router distribution](../../README.md#local-models),
not the frontier distribution installed directly.

`gh skill install` installs selected skill directories, not the collection
root. Even `--all` does not supply the shared `AGENTS.md`, `schemas/`, or
`VERSION`; use the complete distribution instead. Without a version, `gh skill`
resolves the latest tagged release before default-branch HEAD, so an evolving
collection may be newer than the selected release.

Identifiers use the publisher-scoped form
`urn:air:miyako.github.io:4d-skills/<skill-name>:skill`. The
`miyako.github.io` account site is the publisher namespace; GitHub is only the
repository and hosting platform. An identifier is based on the stable skill
name, not its description, representative queries, or current file URL.

Curated natural-language queries live in
[`queries.json`](queries.json), outside the skill definitions. Every current
skill has two to three tailored queries. New skills without an override receive
two generic queries derived from their name and canonical description, so an
override is not required for discovery. Override names must match actual skill
frontmatter names. Demo queries are attendee/demo-specific; technote queries
state their technote-localisation repository restriction.

## Generate and validate

Run these commands from the repository root:

```bash
python3 4d-skills/scripts/generate_ai_catalog.py
python3 -m unittest discover -s 4d-skills/scripts -p 'test_discovery_catalog.py' -v
python3 4d-skills/scripts/validate_ai_catalog.py
python3 4d-skills/scripts/generate_ai_catalog.py --check
```

The generator resolves its own directory, uses the repository's existing
PyYAML dependency for YAML frontmatter (including folded and literal block
scalars), orders entries by skill name, and writes UTF-8 JSON. The local
validator checks duplicate JSON keys, exact source/query consistency, and
deterministic output. The official schema and ARD conformance check are run
separately:

```bash
python3 -m pip install pyyaml jsonschema
ARD_SPEC_DIR="$(mktemp -d)"
git init "$ARD_SPEC_DIR"
git -C "$ARD_SPEC_DIR" fetch --depth 1 \
  https://github.com/ards-project/ard-spec.git \
  eccc8851c00bb764dee452c013f48d3f420a935a
git -C "$ARD_SPEC_DIR" checkout --detach FETCH_HEAD
python3 "$ARD_SPEC_DIR/conformance/bin/conformance-test" manifest \
  4d-skills/.well-known/ai-catalog.json
python3 "$ARD_SPEC_DIR/conformance/bin/conformance-test" publisher miyako.github.io
```

The conformance tool and authoritative Draft 2020-12 schema are from
[`ards-project/ard-spec`](https://github.com/ards-project/ard-spec), revision
[`eccc8851c00bb764dee452c013f48d3f420a935a`](https://github.com/ards-project/ard-spec/tree/eccc8851c00bb764dee452c013f48d3f420a935a).
That revision's schema is
[`ard-entry.schema.json`](https://github.com/ards-project/ard-spec/blob/eccc8851c00bb764dee452c013f48d3f420a935a/spec/schemas/ard-entry.schema.json).
The ARD v1.0 definition pins AI Catalog v0.9 at
[`579333fa30f843e7573deab9e2b2aa6b1b28f2a2`](https://github.com/Agent-Card/ai-catalog/tree/579333fa30f843e7573deab9e2b2aa6b1b28f2a2).
The official conformance tool checks manifest structure, identifier convention,
value-or-reference delivery, query counts, and other ARD discovery rules; with
`jsonschema` installed, it also validates against the authoritative schema.

To add a skill, add its normal `skills/<name>/SKILL.md`, then add two to five
natural-language examples under that exact frontmatter name in `queries.json`.
Run the commands above and commit the regenerated catalog. If the skill does
not yet have curated examples, the generator's fallback still emits queries.
Do not edit generated catalog entries by hand.

## Hosting and public endpoint

ARD's recommended publisher endpoint is
`https://miyako.github.io/.well-known/ai-catalog.json`, served over HTTPS as
`application/ai-catalog+json`. Consumers must also check `/.well-known/ard.json`,
but a publisher may serve only one of these paths. The endpoint must be at the
publisher domain root: placing the file at
`https://miyako.github.io/skills/.well-known/ai-catalog.json` is not equivalent.

The generated source is
[`../.well-known/ai-catalog.json`](../.well-known/ai-catalog.json). The separate
[publisher site deployment workflow](https://github.com/miyako/miyako.github.io/blob/master/.github/workflows/deploy.yml)
checks out `miyako/skills` on `main`, generates and validates the catalog,
syncs it into the site, builds the Pages artifact, and deploys it. This repo's
existing skills-integrity workflow dispatches that deployment on `master` when
a push to this repo's `main` changes a skill `SKILL.md`, curated queries, or the
catalog generator. It compares the full push range, including deletions, and
requests a refresh if the previous commit is unavailable. The workflow runs on
every push to avoid the 300-file path-filter limit; only the `main`-branch job
can dispatch. Pull requests and pushes to other branches do not dispatch.

The site deployment also has a daily scheduled run at `16:17 UTC` (nominally
`01:17 JST` the following day), in addition to pushes to the site's `master`
branch and `workflow_dispatch`. That scheduled run independently re-reads the
current skills `main` branch, providing a daily recovery path if a source-push
dispatch is missed. GitHub may delay scheduled workflow starts.

The source dispatch job uses the `PUBLISHER_PAGES_DISPATCH_TOKEN` Actions
secret to dispatch the site workflow; the source repository's
`GITHUB_TOKEN` cannot dispatch workflows in another repository. A successful
dispatch and deployment were verified for the catalog update merged on
2027-01-02 ([source run](https://github.com/miyako/skills/actions/runs/53172574897),
[Pages deployment](https://github.com/miyako/miyako.github.io/actions/runs/53172587596)).

The public root endpoint was verified on 2027-01-02: HTTPS returned HTTP 200
with all 50 catalog entries. The observed response headers included
`Content-Type: application/json; charset=utf-8` and `Cache-Control:
max-age=600`. The endpoint is live, but its content type is not the
recommended `application/ai-catalog+json`. The raw skill URLs resolve and
currently return `text/plain; charset=utf-8`, rather than
`application/agent-skills+md`; these media-type differences remain hosting
limitations, not claims that the resources are unavailable.

## External discovery status

The following checks were run on 2027-01-02. Search results can change; a
limited or empty result set does not establish whether a registry has indexed
the catalog. Scores are relevance indicators, not trust or safety ratings.

### Hugging Face Discover

The Hugging Face announcement describes Discover as a semantic registry and
publisher catalogs as crawlable inputs, but neither catalog availability nor
that announcement confirms this repository has been indexed. The documented
standalone CLI is the `hf-discover` package, or the Hugging Face CLI extension:

```bash
uv tool run --from hf-discover hf-discover search \
  "Design and validate a 4D form" --kind skill --json
```

Test direct publisher navigation and validation with the standalone client:

```bash
uv tool run --from hf-discover==3.0.0 hf-discover navigate \
  https://miyako.github.io/ 4dform --kind skill --limit 5 --json
uv tool run --from hf-discover==3.0.0 hf-discover navigate \
  https://miyako.github.io/ "How do I design and validate a 4D Form?" \
  --kind skill --limit 5 --json
uv tool run --from hf-discover==3.0.0 hf-discover navigate \
  https://miyako.github.io/ "How do I design and validate a 4D Form?" \
  --kind skill --limit 50 --max-per-source 50 --json
uv tool run --from hf-discover==3.0.0 hf-discover validate miyako.github.io --json
uv tool run --from hf-discover==3.0.0 hf-discover search \
  "How do I design and validate a 4D Form?" --kind skill --json
```

Navigation found the live catalog and returned `4dform` first for the exact
name. For the natural-language query, the default per-source limit of three
returned other entries; with `--limit 50 --max-per-source 50`, `4dform` was
14th, tied at score 50 with the earlier results. Navigation directly reads
the publisher catalog; it is **not** evidence of registry indexing. Domain
validation accepted all 50 entries, with a warning that `ard.json` returned
404 and the client fell back to `ai-catalog.json`. The hosted registry search
returned HTTP 500, so indexing cannot be determined from that search.

### GitHub Agent Finder and Neuronto

These are separate registry searches, not publisher-domain navigation:

```bash
curl -sS https://agentfinder.github.com/api/v1/search \
  -H 'Content-Type: application/json' \
  -d '{"query":{"text":"miyako 4dform","filter":{"type":["application/agent-skills+md"]}},"pageSize":10}'
curl -sS https://neuronto.com/search \
  -H 'Content-Type: application/json' \
  -d '{"query":{"text":"miyako 4dform","filter":{"type":["application/agent-skills+md"]}},"federation":"none","pageSize":5}'
```

Both returned HTTP 200 and empty results for that exact query. This does not
prove that either registry has or has not indexed the catalog. A separate
GitHub Agent Finder search for `4D form` returned three other skills, with no
`miyako` entry; the endpoint is functional but that query is not proof of
catalog indexing.

### Banyan

The ARD 1.0 announcement says Banyan exposes an ARD search service and is
federated with Hugging Face Discover. Its current documentation and catalog
focus on Open Knowledge Format (OKF) data resources; OKF records are not
substitutes for Agent Skills. This typed search returned HTTP 200 and an empty
result set:

```bash
curl -sS https://huggingface-banyan-search.hf.space/search \
  -H 'Content-Type: application/json' \
  -d '{"query":{"text":"How do I design and validate a 4D Form?","filter":{"type":["application/agent-skills+md"]}},"pageSize":5}'
```

No successful Banyan indexing or publisher registration for this catalog has
been verified.

## Scope and limitations

This repository publishes Agent Skills only. The orchestration document
[`AGENTS.md`](../AGENTS.md) remains the routing authority and is not represented
as an individual skill. The catalog does not advertise any helper executable as
an MCP server or remote service. Registry indexing, federation, trust
verification, and invocation remain external concerns.

The ARD 1.0 specification and official schema define the entry contract. This
catalog's generated JSON is checked in CI. A separate check on 2027-01-02 found
all 50 raw skill URLs returned HTTP 200 and matched the source files. The live
endpoint is published, but currently uses `application/json`, not the
ARD-recommended catalog media type; third-party registry indexing remains
unverified.
