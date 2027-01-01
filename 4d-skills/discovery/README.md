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

### Hugging Face Discover

The Hugging Face announcement describes Discover as a semantic registry and
publisher catalogs as crawlable inputs, but neither catalog availability nor
that announcement confirms this repository has been indexed. The documented
standalone CLI is the `hf-discover` package, or the Hugging Face CLI extension:

```bash
uv tool run --from hf-discover hf-discover search \
  "Design and validate a 4D form" --kind skill --json
```

The extension installation documented by the project is
`hf extensions install huggingface/hf-discover`; it changes local CLI
configuration and is not run by this project. Before the catalog was published,
the public `/search` endpoint returned HTTP 500 for each of the five tested
queries (“Develop a 4D application”, “Design and validate a 4D form”, “Find the
correct syntax for a 4D command”, “Implement a 4D ORDA query”, and “Modernise
legacy 4D code”). That earlier failure does not establish current indexing
status. No explicit third-party publisher submission/registration procedure
has been verified. Indexing has not been independently confirmed; re-test
Discover against the now-public catalog and ask its maintainers about external
catalog ingestion if the skills do not appear.

### Banyan

The ARD 1.0 announcement says Banyan exposes an ARD search service and is
federated with Hugging Face Discover. Its current documentation and catalog
focus on Open Knowledge Format (OKF) data resources; OKF records are not
substitutes for Agent Skills. A direct `POST /search` with
`type=application/agent-skills+md` returned HTTP 200 and an empty result set
before this catalog was published; both well-known paths on the Banyan host
returned HTTP 404 at that time. These earlier responses do not establish
current indexing status. No successful Banyan indexing or publisher
registration for this catalog has been verified.

## Scope and limitations

This repository publishes Agent Skills only. The orchestration document
[`AGENTS.md`](../AGENTS.md) remains the routing authority and is not represented
as an individual skill. The catalog does not advertise any helper executable as
an MCP server or remote service. Registry indexing, federation, trust
verification, and invocation remain external concerns.

The ARD 1.0 specification and official schema define the entry contract. This
catalog's generated JSON and source skill URLs are checked in CI. The live
endpoint is published, while its ARD-recommended catalog media type and
third-party registry indexing remain unverified.
