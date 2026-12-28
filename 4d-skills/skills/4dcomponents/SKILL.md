---
name: 4dcomponents
description: >
  Resolve and stage 4D project dependencies for tool4d using dependencies-cli.
  Use before tool4d runtime, compilation or LSP work on a project with
  dependencies.json, or when diagnosing missing component classes.
---

# 4D Components for tool4d

## When and why

Before every tool4d or LSP start, check the target project's
`Project/Sources/dependencies.json`. If it declares components, check
whether they are staged before starting.
Unlike full 4D or 4D Server, tool4d has no Dependency manager: it loads
components already in the project's `Components/` folder but does not
download the declarations. LSP's `install-components` notification only
reloads components already on disk; it is not an installer.

Use [4dproject](../4dproject/references/dependencies.md) for declaration
format, precedence and component compatibility; use
[4dtools](../4dtools/SKILL.md#dependencies-cli-provisioning) to provision
`dependencies-cli`. Skip this skill if no dependencies need staging. Do not
replace a full 4D dependency-manager workflow with this CLI unnecessarily.

**Experimental:** upstream describes the CLI as work in progress, not for
production projects; resolver parity is incomplete. Use a disposable project
copy when the project or its components cannot safely be changed. macOS and
Windows have upstream tool4d layout smoke coverage; Linux installation
requires explicit `--experimental-components-layout` and does not establish
tool4d compatibility.

## Stage and validate

Run from the working repository root. Set `PROJECT` to the project root (the
directory containing `Project/`), not necessarily the repository root.
Use the same tool4d build for dependency resolution and the subsequent LSP
or runtime operation; select it through [4dcli](../4dcli/SKILL.md).

```sh
PROJECT=./MyProject
TOOL4D=/absolute/path/to/tool4d
CLI=tools/4dcomponents/dependencies-cli
"$CLI" check --json --runtime-path "$TOOL4D" "$PROJECT"
```

Inspect the exit status and JSON before proceeding. If `complete` is false
or errors are reported, stop; do not install a partial resolution. Then run:

```sh
"$CLI" install --json --runtime-path "$TOOL4D" "$PROJECT"
```

Again, stop on a failed or incomplete result before verification:

```sh
"$CLI" verify --json "$PROJECT"
```

On Windows use `tools\4dcomponents\dependencies-cli.exe` and the selected
tool4d executable. Keep the variables in the same shell or set them again
for each command. Inspect verification's exit status and JSON as well.
Do not use `--no-fail-on-incomplete` to turn a partial result into success. `check`
resolves metadata without installing; `install` downloads remote components
into `Components/` and writes `Components/.dependencies-cli.json`.
`verify` checks receipt-owned trees, not a component call or tool4d's
ability to load them. `list` shows declarations; `list --resolved` resolves
metadata. `--dry-run` is read-only. Use `--offline` only when verified pins
and cached metadata exist; missing entries make resolution incomplete.

Preserve unmanaged components: do not use `--force` without explicit
authorization. Avoid `--update` unless intentionally changing pins, and
avoid `--no-lock` if future managed installs or verification are needed.
The CLI receipt is not 4D's dependency lock. Do not commit fetched components
or credentials; see the project's ignore policy. For private repositories,
use `DEPENDENCIES_GITHUB_TOKEN` or `DEPENDENCIES_GITLAB_TOKEN` in the
environment (or the CLI's explicit JSON token-file options); never print or
commit tokens.

After installation, start or restart the LSP and use [4dlsp](../4dlsp/SKILL.md)
to validate the actual project. For runtime, use [4dcli](../4dcli/SKILL.md):
verify that the component class resolves and exercise a real call. Check
interpreted and compiled modes separately if both matter. Some tool4d builds
still report package-manager errors for declarations or execute On Startup
before the requested method; follow the scratch-project workaround in
[4dcli](../4dcli/SKILL.md#compiling-with-a-component-dependency) when needed.
Do not silently edit the original declaration to suppress warnings.

Reference: [dependencies-cli](https://github.com/miyako/dependencies-cli).
