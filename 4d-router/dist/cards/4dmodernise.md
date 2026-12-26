## 4dmodernise
Modernise legacy 4D code: replace C_* declarations (C_LONGINT, C_TEXT, C_OBJECT...) with var and #DECLARE, clean Compiler_Methods / Compiler_Variables, and replace deprecated or compatibility-layer commands (_o_ / _O_ prefixes, _O_PLATFORM PROPERTIES, OBJECT SET ACTION with _o_Object Accept action) with their modern equivalents. Use when upgrading or auditing an older 4D project.
Rules (extracted):
- 3. Replace the **command name and call pattern**, never only the token. Write replacement commands without token suffixes; if considering an existing `Name:Cnnn`, follow `skills/4dproject/SKILL.md` for project settings and mapping verification. An occurrence alone is not proof.
Routes (extracted):
- Task involves -> Open
- `C_LONGINT`, `C_TEXT`, ... `C_*($1)`, `$0`, `Compiler_*` methods -> `references/declarations.md`
- `_o_` / `_O_` commands, `_O_PLATFORM PROPERTIES`, `OBJECT SET ACTION` with `_o_` constants, other deprecated commands -> `references/deprecated-commands.md`
More: read_section("4dmodernise", id). Sections: scope, route-table, workflow. Reference files: references/declarations.md, references/deprecated-commands.md
