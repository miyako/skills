# Stored enumerations: key in the data, label in the UI

A status, category or priority stored as English text ("To Do", "In Progress")
and shown as-is cannot be localised by replacing strings: the stored value is
both the data and the label. Keep the **key** in the data and show a **label**
that is looked up at display time. Changing the language then never touches the
data. This differs from `language-attributes.md`, which covers free text stored
per language (`nameEN` / `nameJA`).

## Pieces (all verified in a 4D 21 R5 demo)

| Piece | Implementation |
|---|---|
| Key list | `StatusKeys() : Collection` → `["To Do"; "Pending"; "In Progress"; "Completed"]` (the order used in drop-downs) |
| Label lookup | `StatusLabel($key) : Text` → `Localized string("Status_"+Replace string($key; " "; ""))`, returning `$key` for unknown keys or a missing entry |
| XLIFF | `Status_ToDo`, `Status_Pending`, `Status_InProgress`, `Status_Completed` in every `.lproj` |
| ORDA list boxes | entity class: `Function get statusLabel` → `StatusLabel(This.status)` and `Function orderBy statusLabel` → sorts by `status` (by key, so the label order differs per language; document it or sort by a key index) |
| Classic table forms (input/output/print) | the field object becomes an expression `StatusLabel([Task]status)` with `enterable: false` |
| Editable drop-downs | `StatusDropdown($key) : Object` returns `{values: labels; index; currentValue}` built from `StatusKeys()` + `StatusLabel`; on `On Data Change`, validate the index and write the corresponding key back to the entity or field |
| Search | match the typed text against the *labels*, collect the matching keys, then `query("status in :1"; $keys)` |
| Sample-data generation | keeps writing keys |

## Checklist

- [ ] Reviewed intended status displays and fallback behavior, including dynamically referenced code
- [ ] Reviewed `choiceList` / static `values` before any approved conversion; verified selection and stored-value semantics
- [ ] Search by label works in each language
- [ ] Rebuild drop-down `values` after a language switch (SKILL.md, "Switching Language at Runtime")

Handle placeholders, unknown existing keys and out-of-range or unset
indices without silently replacing stored values. Preserve the existing
save and cancellation behavior.

## Variant: a numeric key whose label lives only in the data

When the stored key is a number and the shipped data already carries a
label (e.g. a page table with a page number and a stored tab title), keep
the column as the **fallback** and prefer the XLIFF lookup. This preserves
the existing stored label; it does not make that fallback language-free:

```4d
$id:="Page_Tab"+String($page)
$title:=Localized string($id)
If ($title="")
	$title:=$storedTabTitle  // the ID is not in the XLIFF files
End if
```

`Localized string` returns `""` for a missing ID, not the ID itself
(verified on 21 R5 build 100189; `../SKILL.md`, "Referencing Strings"),
so the empty-string test is the fallback trigger. The shipped data then
needs no rebuild when a language is added: the `.lproj` files carry every label, and the stored labels
only matter for IDs that were never translated.
