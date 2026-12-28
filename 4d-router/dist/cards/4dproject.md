## 4dproject
Work with a 4D project as a whole: the .4DProject file (compatibilityVersion, tokenizedText), detecting the 4D version a project targets, the rules for command/constant token suffixes (:C123, :K12:34) in .4dm co …
Rules (extracted):
- Never invent, guess or recall a token number.** A wrong token silently resolves to a *different, real* command or constant -- not to an error. A confidently remembered token is exactly as dangerous as a random one. For recorded mapping and parsing failures, see `references/token-incidents.md`.
- `var`, `#DECLARE`, `Function`, `Class`, `property` and other keywords never take tokens.
- Do not "fix" a deprecated command by changing only its token -- see the `4dmodernise` skill.
- To check what an unfamiliar command really is, use the `4dlang` skill (lookup) or `hover` in the `4dlsp` skill -- never a remembered token.
- Ignore only the provisioned tool directories**, never the whole `tools/` folder: some repositories commit their own scripts under `tools/` (the technote-localisation template does).
- Do not remove unknown properties or fields.
- Do not assume that valid JSON implies a valid 4DProject.
Routes (extracted):
- Task involves -> Open
- Creating a project, the folder tree, `folders.json`, `roles.json`, `catalog_editor.json`, default `menus.json` -> `references/layout.md`
- Adding/changing menu items, replacing `m_Quit`-style wrappers with `"action"` -> `references/menus.md`
- Component release/version/tag, Dependency manager compatibility, GitHub preview/prerelease -> `references/component-releases.md`
- Declaring a dependency, local `Components/` staging, compiled vs source component, headless `tool4d` without a Dependency manager -> `references/dependencies.md`
More: read_section("4dproject", id). Sections: scope, route-table, file-format, 4d-version-detection, token-suffixes, gitignore, surveying-an-inherited-project, modification. Reference files: references/component-releases.md, references/dependencies.md, references/hosted-ci-failures.md, references/layout.md, references/menus.md, references/token-incidents.md
