## 4dcatalog
Work with 4D Catalog source files (.4DCatalog), including understanding, modifying, and validating their XML structure against the 4D Catalog DTD, and visualizing the schema they describe as a diagram.
Rules (extracted):
- Do not treat a `.4DCatalog` as generic XML. XML well-formedness is necessary but is not sufficient to establish that the artifact is a valid 4D Catalog.
- The file name must be `catalog.4DCatalog`.
- The file path must be `Project/Sources/catalog.4DCatalog`.
- Do NOT use `--valid` or `--postvalid` -- they will attempt remote fetch.
- Do NOT try Python lxml, catalog files, or other workarounds. The command above is the correct and complete validation method.
- When a port must preserve external UUID strings (e.g. FileMaker 主キー), use a longint autosequence primary key plus a plain Text column holding the original UUID verbatim (without the `unique` attribute), and resolve foreign keys against that column while importing the data.
- Use this DTD when validating a `.4DCatalog` file. It pulls in `base_core.dtd` and `common.dtd` from the same folder; always pass `base.dtd` to `--dtdvalid`.
More: read_section("4dcatalog", id). Sections: scope, creating-a-new-catalog, validation-read-this-first, schema, basic-structure, element-ordering, uuids, naming-rules-for-tables-and-fields, field-types, field-attributes, primary-keys, journaling-and-disposable-probes, tables, indexes, relations, comments-on-tables-and-fields, modifying-an-existing-catalog, visualizing-a-catalog, dtd-errors, complete-example. Reference files: references/visualizing.md
