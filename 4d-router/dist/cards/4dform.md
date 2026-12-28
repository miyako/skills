## 4dform
Design, modify, and validate 4D Form source files (.4DForm): form and object JSON structure, form methods and object-method wiring, per-object reference material (including list box display defaults), layout geo …
Rules (extracted):
- Do not treat a `.4DForm` as generic JSON. Generic JSON validity is necessary but is not sufficient to establish that the artifact is a valid 4D Form.
- Read the route table below. Name the reference file(s) the task needs. Do not open them yet. Do not list directories to "understand the structure" -- the structure is fixed and is given in this file.
- Select every reference required by the task, even if it needs more than three. Do not follow unrelated references. If you lose context, re-enter at PHASE: ROUTE and read the references the current work needs.
- Inspect the existing form and methods before writing. For a new form, use the skeleton below; for an existing form, preserve its structure and make the smallest necessary changes. Never overwrite a differing existing file with the skeleton.
- Do not modify the schema to make an invalid Form pass validation.
- Do not arbitrarily reorder properties.
Routes (extracted):
- Task involves -> Open
- Form structure: pages, events, window sizing, entry order, form class, data sources, fonts -> `references/form-concepts.md`
- Optional semantic Form-schema queries or deterministic geometry calculations -> 4dref provisioning; does not replace `boon` schema validation or a 4D runtime check
- Icons, icon states, picture paths and appearance variants -> `references/form-icons.md`
- Form method or object method: file placement, bindings and events -> Starting Skeleton, The form method, and Definition of Done; for project method attributes use 4dmethods
More: read_section("4dform", id). Sections: scope, authoring-protocol, stuck-detector, starting-skeleton, route-table, definition-of-done, schema, validation, modification, generic-json-tools, schema-errors, tool-dependencies, visual-assessment-quick-preview-first, output. Reference files: references/async-ui.md, references/ …
