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

The catalog source in this repository is
[`../.well-known/ai-catalog.json`](../.well-known/ai-catalog.json). The current
GitHub Pages site for this repository is project-scoped at
`https://miyako.github.io/skills/`; a check of that project path and the domain
root well-known path returned HTTP 404. The root `miyako.github.io` site
repository exists, but this change does not modify it or any GitHub Pages
settings. A request to the root endpoint over HTTP returned 301 to HTTPS; the
HTTPS endpoint returned 404. Since no catalog is served there, its MIME type
and cache behavior cannot yet be verified. **The catalog is therefore
implemented but not published at the ARD endpoint.**

To publish, the site owner must arrange for the generated catalog to be copied
to the root site's `.well-known/ai-catalog.json` (or use another publisher-
controlled HTTPS host with that exact root path), and verify its response.
Configure the catalog media type as `application/ai-catalog+json` where the
host permits it. The raw skill URLs currently resolve, but GitHub serves them
as `text/plain; charset=utf-8`, not
`application/agent-skills+md`; a host supporting custom media types is needed
to meet AI Catalog's SHOULD for artifact response types. No redirect, caching,
or root endpoint behavior is claimed beyond the checks described above.

The existing skills-integrity workflow requests the root site's `deploy.yml`
workflow on `master` when a push to this repository's `main` changes a skill
definition, query overrides, or the generator. It compares the full push range,
including deletions, and requests a refresh conservatively if the previous
commit is unavailable. The existing integrity workflow runs on every push to
avoid GitHub's 300-file path-filter limit; its dispatch job is restricted to
`main`. Pull requests and pushes to other branches do not dispatch. The site
workflow must be configured to generate and publish the catalog; dispatching it
alone does not establish publication.

The dispatch requires a repository Actions secret named
`PUBLISHER_PAGES_DISPATCH_TOKEN` in `miyako/skills`. Use a fine-grained personal
access token limited to `miyako/miyako.github.io` with repository **Actions:
read and write** permission; the source repository's `GITHUB_TOKEN` cannot
dispatch a workflow in another repository. The job fails visibly if the
secret is missing or the API request is rejected. Configure or rotate the
secret in GitHub settings without sharing its value in chat.

## External discovery status

### Hugging Face Discover

The Hugging Face announcement describes Discover as a semantic registry and
describes publisher catalogs as crawlable inputs; it does not establish that
this repository has been indexed. The documented standalone CLI is the
`hf-discover` package, or the Hugging Face CLI extension:

```bash
uv tool run --from hf-discover hf-discover search \
  "Design and validate a 4D form" --kind skill --json
```

The extension installation documented by the project is
`hf extensions install huggingface/hf-discover`; it changes local CLI
configuration and is not run by this project. At implementation time, the
public `/search` endpoint returned HTTP 500 for each of the five requested
queries (“Develop a 4D application”, “Design and validate a 4D form”, “Find the
correct syntax for a 4D command”, “Implement a 4D ORDA query”, and “Modernise
legacy 4D code”). This is an unavailable test, not evidence that the catalog
was indexed or that it was not indexed. No explicit third-party publisher
submission/registration procedure was verified. Re-test after the catalog is
publicly hosted and ask the Discover maintainers about external catalog
ingestion if indexing does not occur.

### Banyan

The ARD 1.0 announcement says Banyan exposes an ARD search service and is
federated with Hugging Face Discover. Its current documentation and catalog
focus on Open Knowledge Format (OKF) data resources; OKF records are not
substitutes for Agent Skills. A direct `POST /search` with
`type=application/agent-skills+md` returned HTTP 200 and an empty result set.
Both well-known catalog paths on the Banyan host returned HTTP 404. No evidence
was found that Banyan currently indexes third-party Agent Skills or accepts a
publisher registration. This catalog is not registered with Banyan.

## Scope and limitations

This repository publishes Agent Skills only. The orchestration document
[`AGENTS.md`](../AGENTS.md) remains the routing authority and is not represented
as an individual skill. The catalog does not advertise any helper executable as
an MCP server or remote service. Registry indexing, federation, trust
verification, and invocation remain external concerns.

The ARD 1.0 specification and official schema define the entry contract. This
catalog's raw artifact URLs and generated JSON are checked in CI; the public
root endpoint, content negotiation, external indexing, and federation require
separate hosting or registry actions described above.
