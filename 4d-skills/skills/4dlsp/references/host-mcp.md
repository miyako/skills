# User-requested host MCP setup

Prefer one-shot LSP commands or a self-managed server. Never suggest that
the user register a host-level MCP server.

If the user independently requests host registration, most agent hosts
provide an "Add MCP Server" setting with a command, arguments, environment
variables and timeout. Use the actual absolute paths for this project:

* **Command:** absolute path to `tool4d-lsp-stdio`.
* **Arguments:** `["mcp", "--foreground", "--project", "<absolute path to the .4DProject file>"]`.
* **Environment:** none unless tool4d is not auto-discoverable; then set
  `TOOL4D_PATH` to its absolute path.
* **Timeout:** 30–60 seconds.

Resolve the paths before presenting them; do not leave placeholders in the
message to the user. `--foreground` is required because the host spawns
the server and attaches to its stdio; the default daemonizing mode would
leave the host without a transport. The user must restart the session
after adding the server. Continue using CLI `validate` regardless of
whether registration is completed.
