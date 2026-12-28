## demo-hdi
Conventions for 4D "How do I" (HDI) example repositories: the HDI splash form (options object with title, info, blog, minimum version and license; title-less card window; Demo / Close button and version or license error state; splash XLIFF keys), chaining to the demo form, an optional "English | 日本語" switch on the splash, and the HDI README intro and modernisation-branches table.
Rules (extracted):
- If shipping data is approved, regenerate only an authorized disposable copy after preserving verified independent backups, then run available checks against that output. Do not overwrite or commit existing data without approval (`demo-sample-data`).
- One row per branch **that exists on the remote** (`git branch -r`), oldest first; no transient branches (README-only, merge); every Guidance link must resolve. Fabricated history is worse than none.
More: read_section("demo-hdi", id). Sections: related, branches, splash-form-hdi, repository, readme, checklist
