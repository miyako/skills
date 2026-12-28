---
name: 4denablebutton
description: >
  Review and migrate obsolete 4D ENABLE BUTTON and DISABLE BUTTON calls
  during project conversion, without assuming current-form behavior matches
  their legacy all-instances scope.
---

# Obsolete enable and disable button calls

Use this focused sub-skill from [4dconversion](../4dconversion/SKILL.md) when
converted code contains `_O_ENABLE BUTTON` or `_O_DISABLE BUTTON`, or when
a runtime error identifies either command. PR #246 reports one 4D 21.3 macOS
project where compilation succeeded but `_O_DISABLE BUTTON` raised error 33
at runtime.
A compiler warning is not evidence that an obsolete command still works.

The direct replacements are:

```4d
OBJECT SET ENABLED(<>button; True)
OBJECT SET ENABLED(<>button; False)
```

**Review scope first.** The old commands can affect all instances of a
variable; `OBJECT SET ENABLED` operates on the current form. These are not
universally equivalent, especially with several open forms or windows.
Determine all bindings, call sites, current-form contexts and simultaneous
instances. Also check standard actions: they can control enabled state
independently. If the wider legacy scope is needed, design and test an
explicit multi-form solution rather than approving a direct replacement.

## Plan, review, apply

The separately released [fixerupper CLI](../4dconversion/references/fixerupper-cli.md)
offers an optional native reviewed-plan workflow. The Python helper below
remains available; do not assume plans are interchangeable.

1. Preserve and verify the original, conversion log and project; work on an
   isolated project copy that is not open in 4D. Use Python 3.9 or later.
2. Set `SKILL_DIR` to this skill's directory and create a fresh plan outside
   the source tree. Do not overwrite an existing report:

   ```sh
   ( set -C; python3 "$SKILL_DIR/scripts/replace_enable_button.py" \
     --root "$COPIED_PROJECT/Project/Sources" > "$PLAN_JSON" )
   ```

   The command is read-only. Each candidate contains the file, line, exact
   call, proposed replacement, file hash and `"approved": false`. Inspect
   every occurrence and the `skipped` list; trace project methods to their
   form callers rather than assuming a project method has a current form.
3. In a separate reviewed copy of the JSON plan, set `"approved": true` only
   on occurrences for which the current-form behavior is appropriate.
   Leave ambiguous or wider-scope cases unapproved and record their required
   follow-up. For named objects, check the selected form and any wildcard
   matching. Do not approve a change just to suppress a compiler warning.
4. Apply only that reviewed plan to the same isolated copy:

   ```sh
   python3 "$SKILL_DIR/scripts/replace_enable_button.py" \
     --root "$COPIED_PROJECT/Project/Sources" \
     --apply-reviewed "$REVIEWED_JSON" --confirm-isolated-copy
   ```

   The helper rejects stale or altered approved candidates and stages edits
   before replacing files. Replacement is not atomic across multiple files:
   if it fails, inspect the diff before retrying. No approvals means no edits. It does not verify
   that a copy is isolated or that a scope decision is correct.
5. Inspect the diff, compile, and run affected enabled and disabled states
   from every relevant form and event. Compare simultaneous windows and
   variable instances where applicable. Record skipped and unapproved calls,
   any intentional scope change, and tests not run. Return the findings to
   [4dconversion](../4dconversion/SKILL.md); do not change the recorded
   exporter result.

The helper handles `_O_ENABLE BUTTON` and `_O_DISABLE BUTTON`, and English
spellings with matching `:C192`/`:C193` identifiers, for simple variable
targets or `*; "literal object name"`. It reports bare unnumbered
`ENABLE BUTTON` and `DISABLE BUTTON` as skipped: those spellings can be project
method calls, not identified legacy commands. In one reported 4D 21.2 project,
`DISABLE BUTTON(*; "name")` was an unknown project method; this does not
establish how every historical version parsed it. Verify identity against the
original before any manual change. See [4dlang pitfalls](../4dlang/references/pitfalls.md).
It ignores quoted text and comments and skips complex, dynamic or multiline
targets for manual review. Non-English spellings carrying `:C192` or `:C193`
are reported as skipped; other localized or unusual spellings may not be
detected, so inspect the actual methods and diagnostics too. It does not scan
compiled methods.

## Evidence and attribution

The replacement approach is adapted from the user-provided
[fixerupper macro](https://github.com/miyako/fixerupper/blob/main/FixerUpper/Project/Sources/Methods/macro_replace_enable_button.4dm)
under MIT; see [THIRD_PARTY_LICENSE](THIRD_PARTY_LICENSE). The syntax and
current-form behavior are documented by
[OBJECT SET ENABLED](https://developer.4d.com/docs/commands/object-set-enabled).
