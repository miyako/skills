# Demo README Conventions

The README is for the **developer or attendee** who opens the repository
after the talk. It is not a maintainer log.

## Structure

Bilingual when the audience is Japanese: one file with a language switch
near the top, the Japanese section first, then English with the same
headings.

```markdown
![version](https://img.shields.io/badge/version-21%20R5-3B69E9)
![platform](https://img.shields.io/static/v1?label=platform&message=mac-arm%20|%20mac-intel%20|%20win-64&color=blue)

# <RepoName>

[日本語](#日本語) | [English](#english)

---

## 日本語
### このデモでわかること / はじめかた / デモの進めかた / しくみ / データを作り直すには

---

## English
### What it demonstrates
### Key commands           (optional)
### Requirements
### Getting started
### Running the demo
### How it works
### Points of interest     (optional)
### Rebuilding the data

## References
## Screenshots            (optional; or inline under each section)
## Modernisation notes    (converted legacy demos only)
```

| Section | Content |
|---|---|
| Badges | optional (owner's choice): state a verified or explicitly qualified 4D release in that release's icon colour (see below), and platforms actually supported. Without badges, state the version in Requirements; `compatibilityVersion` alone does not prove support |
| Intro | one paragraph: the feature, the data, what runs locally |
| What it demonstrates | 4-8 bullets, each backed by code in the repo, naming the 4D API |
| Key commands | optional: table of the 4D commands/classes the demo is built on, each linked to the 4D docs (HDI baseline) |
| Requirements | 4D version, first-launch network, **disk space** (data + models) |
| Getting started | clone, download `Data.zip` from Releases and where to put it, open, what happens on first launch |
| Running the demo | the live script: which sample to pick, what to toggle, what to compare; quote real numbers (hit counts, ms) |
| How it works | real method/form names and the flow; the one piece of code worth reading |
| Points of interest | optional: the few files worth reading, one line each |
| Rebuilding the data | which language the shipped data is in (when it depends on the UI language); generator script + headless command line, or the in-app "regenerate" button (`demo-sample-data`); how to regenerate it in the other language |
| References | 4D docs, components; for a model, its model card **and** the exact GGUF repository used |
| Modernisation notes | only for converted legacy demos: one row per branch **that exists on the remote**, linking the guiding skill |

### Version badge colours

Use the colour of the release's product icon, not a generic accent:

| Version | Colour |
|---|---|
| 15 | `D74635` |
| 16 | `8331AE` |
| 17 | `3E8B93` |
| 18 | `EB8E5F` |
| 19 | `5682DF` |
| 20 | `E23089` |
| 21 | `3B69E9` |

For an R release, use the colour of the major version (`21 R5` → `3B69E9`).

## Rules

* Every claim comes from the code. Read the methods and forms before
  writing. Never invent command names.
* No Copilot, model-selection, token or session content.
* English: terse, British spelling, ASCII punctuation (`--`, straight
  quotes). Japanese: natural です/ます prose, full-width punctuation;
  keep 4D API names in backticks untranslated (`4dlocalise`).
* Numbers (sizes, timings, hit counts) are measured on the shipped data.
  Re-measure them when the data or the model changes.
* State that demo data is fictitious when it is generated.
* Screenshots are **runtime** captures (`4dcli`), one per language when
  the UI is localised, stored under `docs/images/` and linked by relative
  path. Never a static preview (`fourdform`) for a feature it cannot draw.
  The Japanese section shows the Japanese captures.
