## 4dplugin
Native 4D plugin string ownership and maintenance: PA_Unistring lifetimes, PA_SetStringInArray transfer, borrowed getters, scalar/callback aliases, ownership regressions, and non-release build validation. Use when developing or auditing C/C++ 4D plugins, investigating text-array crashes, or reviewing PA_* string allocation, assignment and cleanup.
Rules (extracted):
- Inspect the SDK headers and implementation actually compiled by the plugin, including wrappers and platform-specific copies, before changing cleanup. Record the repository revision and SDK provenance; identical API names do not prove identical ownership across versions.
- The setters `PA_SetStringVariable` and `PA_SetObjectVariable` write `fType` and the value, but not `fFiller`. A `PA_Variable` declared without an initializer therefore reaches 4D with a random byte. Always write `PA_Variable v = {0};`.
More: read_section("4dplugin", id). Sections: scope-and-evidence, classify-each-allocation-and-alias, audit-and-regression-procedure, non-release-validation
