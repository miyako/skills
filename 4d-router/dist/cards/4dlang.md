## 4dlang
Look up correct 4D syntax before writing code, across both the classic 4D language and the 4D object (OOP) language, via 4d-language-classic and 4d-language-oop. The two corpora overlap (classic `File` vs OOP `4D.File`), so query both and compare rather than picking one language up front.
Rules (extracted):
- Both are deterministic, offline lookup tools over a compiler-verified IR -- not language models. The same query always returns the same result on any machine. Neither substitutes for `validate`/`check-syntax` (see the `4dlsp` skill) -- always still compile-check the code you write.
- See [documentation URLs](references/lookup-result-details.md#docpage-is-a-citable-permalink); do not invent missing URLs or anchors.
- A subclass member query can resolve to its declaring class. Abstract base classes can still be valid declared types even though instances must be obtained through concrete subclasses. See [inheritance and abstract classes](references/lookup-result-details.md#inherited-member-resolution-and-abstract-classes).
Routes (extracted):
- Task involves -> Open
- Looking up a command or class member -> this file
- File / Folder path types, platform paths, POSIX paths and 4D filesystem roots -> Paths, File and Folder
More: read_section("4dlang", id). Sections: scope, route-table, why-one-skill-not-two, tool-location, the-routing-heuristic-query-both-then-compare-by-content, the-mixed-array-result-shape-read-this-before-parsing-query-output, instantiation-recipes-the-highest-value-field-for-code-generation, the-placeholder-substitution-rule, two-corpus-subtleties, inherited-member-resolution-and-abstract-classes, workflow, when-the-lookup-tools-have-no-answer, windows. Reference files: references/lookup-result-details.md, references/pitfalls.md
