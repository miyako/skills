## demo-localise
Ordered route for localising an attendee-shared 4D demo end to end (for example English source plus Japanese): the decisions to ask first, strings out of forms, code and the data file into XLIFF, the language switch, companion browser pages with their own language selection, Japanese review, per-language verification and the bilingual README. Routes each step to the owning skill.
Rules (extracted):
- Native UI language and browser-page language are separate choices. Do not assume changing 4D's localization changes a page already open in a browser (`references/browser-localisation.md`).
More: read_section("demo-localise", id). Sections: ask-first, order, chokepoints-seen, checklist. Reference files: references/browser-localisation.md
