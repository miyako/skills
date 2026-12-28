## demo-sample-data
Sample data for a 4D demo that is presented and shared: per-language Resources/<lang>.lproj/sampleData.json loaded with Localized document path, a generator method and a "regenerate data" button, realistic names per audience (e.g. Japanese person and project names), stored keys rather than labels, unique values, a sentence separator per language, and whether to commit Data/.
Rules (extracted):
- `separator` joins generated sentences: `" "` in English, `""` in Japanese. Never hard-code a space between fragments.
- Regenerate the authorized disposable copy with the final generator before the handoff; do not overwrite existing data or commit it without approval.
More: read_section("demo-sample-data", id). Sections: scope, files, generator, in-the-demo-ui, audience-realism, shipping-data, checklist
