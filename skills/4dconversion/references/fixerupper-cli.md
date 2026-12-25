# Optional fixerupper CLI

The separately released [fixerupper-cli v0.1.0](https://github.com/miyako/fixerupper-cli/releases/tag/v0.1.0)
provides native migration helpers. Provisioning, supported platforms,
checksums and license preservation belong to [4dtools](../../4dtools/SKILL.md).
The existing Python helpers in [4denablebutton](../../4denablebutton/SKILL.md)
and [4dscrollablearea](../../4dscrollablearea/SKILL.md) remain available.
Use a plan with the executable that generated it; do not assume plan formats
or coverage are interchangeable.

All commands below target `Project/Sources` in an isolated project copy. Keep
independently verified backups, close 4D on the copy, and preserve the original
log. Planning is read-only. Write reports to new files outside the source tree
without overwriting previous evidence; `--confirm-isolated-copy` is an
operator assertion, not a verification that the copy is isolated.

| Operation | Plan and review | Applying |
|---|---|---|
| `enable-button` | Inspect each candidate, skipped call and current-form scope under [4denablebutton](../../4denablebutton/SKILL.md). | `--apply-reviewed` accepts individually approved candidates. |
| `scrollable-area` | Inspect each candidate and discarded property, and correlate the conversion log, under [4dscrollablearea](../../4dscrollablearea/SKILL.md). | `--apply-reviewed` accepts individually approved candidates. |
| `object-set-color` | Inspect each proposed replacement and skipped case. It requires a locally installed 4D SVG component's 256-entry `colors.json`; its license prohibits distributing true copies, so do not redistribute the palette. | `--apply-reviewed` accepts individually approved candidates and checks the palette. |
| `mandatory` | Follow the per-field decisions and existing-NULL and non-UI cautions in [4dmandatory](../../4dmandatory/SKILL.md). | `--apply` rescans and applies **all** supported candidates. Use only after explicit approval for every affected field; it is not per-field selection. |
| `radio-group`, `dark-mode`, `highlight-button` | Review the full candidate and skipped lists and affected form, CSS and method behavior. `highlight-button` uses a conversion log. | `--apply` rescans and applies all supported candidates, not an individually approved plan. Do not apply unless every affected change is explicitly approved. |

For example, on a POSIX shell, create a new button plan with the safely
provisioned binary, then review a separate copy of the JSON:

```sh
( set -C; "$FIXERUPPER" enable-button --root "$COPIED_PROJECT/Project/Sources" > "$PLAN_JSON" )
```

Set `approved` to `true` only for individually approved candidates, then:

```sh
"$FIXERUPPER" enable-button --root "$COPIED_PROJECT/Project/Sources" \
  --apply-reviewed "$REVIEWED_JSON" --confirm-isolated-copy
```

Use the equivalent `scrollable-area` operation and its optional `--log` to
associate diagnostics with candidates. For `object-set-color`, consult
`--help` for its required palette argument. Approved plans are checked against
current inputs; keep unapproved or skipped work visible. Multi-file replacement
is not transactional: if applying fails, inspect written files and the diff
before retrying.

For bulk `--apply` operations, the CLI does not bind the operation to an
individually approved plan. Review the complete fresh plan and its input
identity, obtain approval for every affected change, and prevent concurrent
edits; if that cannot be established, do not apply. In particular,
`mandatory` sets `not_null="true"` and `never_null="false"` on its supported
candidates while retaining `mandatory`. This can affect existing NULL records
and saves outside the UI; it is not proof of legacy behavior or a repair of
the original binary export.

Inspect diffs and validate affected artifacts with their owning skills. Compile
and test actual behavior in the target 4D version as appropriate; a completed
CLI operation, like a successful export, is not behavioral equivalence.
