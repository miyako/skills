## 4dmethods
4D project method attributes and visibility: the //%attributes = {...} first line of .4dm method files (invisible, preemptive, shared, publishedWeb/Soap/Wsdl/Sql, executedOnServer), METHOD GET/SET ATTRIBUTES, and when to hide subroutines, Form-dependent and callback methods from the Run Method dialog. Use when creating project methods or auditing which methods should be invisible.
Rules (extracted):
- A method that needs `#DECLARE` parameters is almost always a subroutine. When migrating `C_*($1)` to `#DECLARE` (`4dmodernise` skill), audit its visibility at the same time, and vice versa.
- Methods that serve as helpers, utilities, or callbacks — never intended to be run directly by the developer.
- Never appears as a menu method in `menus.json`
- When creating new methods programmatically or manually, always include the attributes line. Omitting it uses defaults (visible), which may not be appropriate for subroutines.
- The format is strict. The prefix must be exactly `//%attributes = ` followed by valid JSON.
- Do not use `invisible` as a security or access-control mechanism.
More: read_section("4dmethods", id). Sections: scope, when-to-make-a-method-invisible, when-to-keep-a-method-visible, how-method-attributes-work-in-project-mode, audit-procedure, anti-patterns-to-avoid, relationship-to-other-method-properties, batch-operations, checklist. Reference files: references/batch-attributes.md
