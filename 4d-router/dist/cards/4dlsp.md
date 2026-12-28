## 4dlsp
Validate and explore 4D source code (.4dm files) using tool4d-lsp-stdio. One-shot validation via CLI, or persistent MCP server for completions, hover, goto-definition, and more. Look up correct 4D command and OOP class member syntax via the 4dlang skill before writing code.
Rules (extracted):
- Use this skill after generating or modifying `.4dm` files. The validation gives feedback from the real 4D engine -- do not rely on pattern matching or guesswork to verify 4D code. Note that the LSP does not run the compiled-mode type checker; see "Compiled-mode errors the LSP does not catch" below.
- error** -- code will not compile. Must fix before reporting success.
- warning** -- code compiles but may have issues. Report to user but do not block on warnings.
- Non-JSON output mirrors `validate`'s per-file `got N diagnostic(s) for <path>` logging style, plus a `previously opened: true/false` note per file in the report -- useful because the response may include diagnostics for files that were never explicitly `didOpen`'d by this process.
- The validator uses the real 4D compiler. Its diagnostics are authoritative. Do not second-guess them.
More: read_section("4dlsp", id). Sections: scope, when-to-use, when-to-skip, tool-location, prerequisites, command-lookup-before-writing-code, validate-command, check-syntax-command-project-wide, diagnostics-scope, install-components-command, workflow, windows, linux, important-notes, when-to-use-code-intelligence, syntax-checking-vs-running-code, mcp-server. Reference files: references/compiled-mode-diagnostics.md, references/host-mcp.md, references/self-managed-lsp.md
