---
name: 4dscrollablearea
description: >
  Review and migrate grouped single-column list boxes created from legacy
  scrollable areas during 4DB-to-project conversion. Preserve unrelated form
  content, report ambiguous cases and verify behavior in 4D.
---

# Legacy scrollable areas

Use this focused sub-skill from [4dconversion](../4dconversion/SKILL.md) for
an unsupported **scrollable area** or **scrollable area compatibility mode**
diagnostic. Preserve the full exporter result and investigate each named form
and object. A partial project or a successful project edit does not change a
failed binary export into a successful one.

The bundled helper adapts the fixerupper approach for an editor group of
single-column list boxes: it proposes one list box with the group's combined
bounds and columns in group order. It updates that page's entry order and
removes the original group and member objects. This changes object identities
and can change styling, selection, resizing and event behavior; it is a
reviewed candidate, not an automatic equivalence proof.

## Plan, review, apply

1. Back up the binary, project, log, resources and data. Work on an isolated
   project copy that is not open in 4D. Use Python 3.9 or later.
2. Set `SKILL_DIR` to this skill's directory and write a fresh plan outside
   the source tree:

   ```sh
   python3 "$SKILL_DIR/scripts/merge_scrollable_area.py" \
     --root "$COPIED_PROJECT/Project/Sources" \
     --log "$CONVERSION_LOG_JSON" > "$PLAN_JSON"
   ```

   `--log` is optional, but supplying it correlates named scrollable-area
   diagnostics with candidate groups. The helper scans project forms and
   table forms. It never writes a form during planning. Check every
   diagnostic, `skipped` item and candidate, including
   `discardedProperties`. A diagnostic with `no supported group` or
   `ambiguous` requires further investigation, not a guessed merge.
3. Inspect the binary and project forms, group membership, columns, object
   methods, references, selection bindings, layout and entry order. In a
   separate reviewed copy of the plan, set `"approved": true` only for
   candidates whose changed identities and behavior are acceptable and whose
   references have a verified migration plan. Do not approve solely to remove
   a diagnostic. Preserve any object-level properties listed as discarded
   where needed.
4. Apply the reviewed plan to the same isolated copy:

   ```sh
   python3 "$SKILL_DIR/scripts/merge_scrollable_area.py" \
     --root "$COPIED_PROJECT/Project/Sources" \
     --apply-reviewed "$REVIEWED_JSON" --confirm-isolated-copy
   ```

   Stale or modified approved candidates are rejected. No approvals means no
   edits. Changed JSON forms are reformatted; unrelated form values, the
   original BOM and newline convention are retained.
5. Inspect the form diff and any methods referring to the removed object
   names. A headless `FORM LOAD` can check whether 4D accepts the definition,
   but cannot validate its behavior. Compile and test the actual form in full
   4D: compare row alignment, scrolling, selection, editing, events, sizing,
   styles and simultaneous windows. Record what was not verified. If a clean
   binary export is needed, address the corresponding binary form on a
   separate copy and re-export; preserve and inspect the new result rather
   than rewriting the old one.

The helper only proposes groups with at least two uniquely named one-column
list boxes on the same page. It skips groups with conflicting names, shared
members, cross-page or overlapping objects, noncontiguous entry order,
object-level methods, events or data bindings, and other unsafe or
unrecognized cases. It does not rewrite method references or prove that no
dynamic references exist.

The original macro uses 4D `Bool` on `scrollbarVertical`: booleans and numbers
are converted by value, while the strings `"hidden"`, `"visible"` and
`"automatic"` evaluate false. Accordingly, a true value proposes column width
zero and these strings propose the original width. This mirrors that rule; it
does **not** establish correct scrollbar or layout behavior. Inspect and test
each case.

## Evidence and attribution

On an isolated Encyclopedia project, both `Doc_Interface` diagnostics
(`KeyList`, `KeyList1`) had **no supported editor group**. The helper left the
form unchanged. The two list boxes have different positions and data sources;
do not combine them merely because both produced the same diagnostic. Their
binary conversion errors and runtime behavior remain unresolved.

The conversion approach is adapted from the user-provided
[fixerupper macro](https://github.com/miyako/fixerupper/blob/main/FixerUpper/Project/Sources/Methods/scrollable_area_to_listbox.4dm)
under MIT; see [THIRD_PARTY_LICENSE](THIRD_PARTY_LICENSE).
