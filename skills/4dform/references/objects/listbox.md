---
object: "listbox"
json_type: "listbox"
keywords: ["listbox", "list box", "column", "footer", "truncateMode", "withEllipsis", "resizingMode", "legacy", "rightToLeft", "column width", "minWidth", "rowHeight", "currentItemSource", "verticalAlign"]
summary: "List box display defaults: no truncate-with-ellipsis on columns and footers, legacy (last column grows) resizing, column width properties, rowHeight / selection binding / vertical alignment, audit script."
---

# 4D List Box -- Display Defaults

References:
- List box overview: https://developer.4d.com/docs/FormObjects/listboxOverview
- List box column properties: https://developer.4d.com/docs/FormObjects/listbox-column
- Truncate with ellipsis: https://developer.4d.com/docs/FormObjects/propertiesDisplay#truncate-with-ellipsis
- Resizing options: https://developer.4d.com/docs/FormObjects/propertiesResizingOptions
- `LISTBOX SET PROPERTY`: https://developer.4d.com/docs/commands/listbox-set-property

This file covers preferred display settings for list boxes written with this
skillset, subject to the documented exception and the task's design
requirements. Preserve intentional existing settings unless the user
authorizes changing them. Colours (`alternateFill`, odd-row
fill, meta-source colours) are in `skills/4dcss/references/dark-mode.md`.

| Where | Property | Value |
|---|---|---|
| each column (`columns[]`) and footer, unless intentionally excepted | `truncateMode` | `"none"` |
| the list box object itself, unless intentionally excepted | `resizingMode` | `"legacy"` |

Set both explicitly for new designs when applicable; do not silently replace
existing settings or documented exceptions.

## Structure

```json
"myListBox": {
	"type": "listbox",
	"resizingMode": "legacy",
	"columns": [
		{
			"name": "colName",
			"dataSource": "This.name",
			"width": 160,
			"minWidth": 80,
			"truncateMode": "none",
			"header": { "name": "hdrName", "text": "Name" },
			"footer": { "name": "ftrName", "truncateMode": "none" }
		}
	]
}
```

`columns` is always an **array** of column objects. List boxes can sit on
page 0 (shared by all pages) or on any numbered page -- check all pages.

## `truncateMode`: `"none"`

The default `"withEllipsis"` hides part of the text behind an ellipsis --
at the **right** on Windows and in the **middle** on macOS, which makes
short values unreadable. If text does not fit, the column is too narrow:
fix `width` / `minWidth` instead of truncating.

| Property | Type | Values | Default | Applies to |
|---|---|---|---|---|
| `truncateMode` | string | `"withEllipsis"`, `"none"` | `"withEllipsis"` | list box column, list box footer |

* With `wordwrap` on a Text column, `truncateMode` has no effect.
* Boolean columns shown as checkboxes are always clipped; as pop-up menus,
  `truncateMode` applies.
* Runtime equivalent (prefer the static JSON property):
  `LISTBOX SET PROPERTY(*; "colName"; lk truncate mode; lk without ellipsis)`.

## `resizingMode`: `"legacy"`

Set on the **list box object**, not on columns.

| Value | Behaviour |
|---|---|
| `"legacy"` | Last column grows: only the rightmost column follows the list box width; the other columns keep their `width`. |
| `"rightToLeft"` | Column auto-resizing: columns are redistributed proportionally, overriding widths chosen for their content. |

Use `"rightToLeft"` only as a deliberate design decision, never as a
side effect of a default. With `"legacy"`, the column properties `width`,
`minWidth`, `maxWidth` and `resizable` are respected; a sensible `minWidth`
keeps content visible.

**Check the `minWidth` sum, not only `width`.** Column `minWidth`s plus the
vertical scroll bar (≈ 15 px) must fit the list box width; otherwise a
permanent horizontal scroll bar appears and the last column is cut
(observed: `minWidth`s summing to 510 px in a 520 px list box). After
localisation, size name-like columns for the **widest language**
(Japanese, German) and widen the form (`windowMinWidth`) rather than
truncating. On a resizable form, a toolbar background rectangle above the
list box needs `sizingX: "grow"` and objects to its right `sizingX: "move"`.

With `"rightToLeft"`, column widths were observed to drift after repeated
window resizes. If that mode is required, subscribe the form to `onResize`
and restore the intended widths there with `LISTBOX SET COLUMN WIDTH`.

### Exception: fitted list box in a fixed-size window

When a list box in a fixed-size window must never show a horizontal scroll
bar (one appears whenever the column widths sum to more than the list box
width, e.g. after localisation or a scroll-bar width change), use this
deliberate, documented exception:

| Property | Value |
|---|---|
| column `width`s | sum = list box width − vertical scroll bar (≈ 15 px) |
| `resizingMode` | `"rightToLeft"` |
| `scrollbarHorizontal` | `"hidden"` |
| long-text column `truncateMode` | `"withEllipsis"` (the full text is shown elsewhere, e.g. a detail pane) |

The window is fixed, so the `rightToLeft` width drift on resize (above)
does not arise. Record the reason (e.g. in the PR). Keep the defaults for every
other list box.

Variant measured in a keyboard/touch-first POS port (21.2 LTS 100695): set
the column `width` sum **equal** to the list box width and hide the vertical
scroll bar too (`"scrollbarVertical": "hidden"`) — no reserve, no margins.
Scrolling still works through the arrow keys and the mouse wheel; a fixed
row count that fits the height makes the hidden bar a non-issue. In the
same project every button carried `"focusable": false` so the list box was
the only tab stop and the arrow keys drove row selection.

## Other Properties Often Written Wrong

| Property | Rule |
|---|---|
| `rowHeight` | A **string**, normally with a unit: `"32px"` or `"2em"` (schema pattern `^(\d+)(px\|em)?$`). A bare JSON number (`32`) fails schema validation. |
| `listboxType` | Set `"collection"` on every list box whose `dataSource` is a collection or an entity selection (the schema has no `"entitySelection"` value). It is not inferred: without it the list box is array-based, `Form.rows` is never read as a collection, and the list stays **empty with no error**, even though the data is there. Schema validation passes either way. |
| `selectionMode` | Set `"single"` (or `"multiple"`) explicitly for a click-to-select grid instead of relying on the default. Pair it with `currentItemSource` and `onSelectionChange`. When testing clicks by hand or with OS-level automation (`POST CLICK` does not reach object methods: `skills/4dcli/SKILL.md`), target the **row centre**, not a header or row boundary: a missed row looks exactly like "selection does not work". See also `list.md`. |
| `currentItemSource` | Collection / entity-selection list boxes: expression receiving the clicked element, e.g. `"Form.selected"`. `currentItemPositionSource` receives its position, `selectedItemsSource` all selected elements. Programmatic selection is **not** a substitute for a click when testing: `LISTBOX SELECT ROW(*; "lb"; 3; lk replace selection)` from a `CALL FORM` handler left `Form.selected` unchanged and never fired the object method's `On Selection Change` (a `LOG EVENT` at the top of the method logged nothing), so a "select a row, read the detail pane" handler cannot be covered by headless `test_all`-style assertions as written. Pattern that is testable: keep the object method to one line calling a project method, and resolve the record by ID instead of trusting what `currentItemSource` handed over (`ds.Records.get(Num(String($form.selectedItem.ID)))`); a `tool4d` run can then call that project method with `Form.selectedItem:={ID: $id}`. Measured on 21.2 LTS (100695). |
| Replacing the collection | Assigning a new collection to the `dataSource` (`Form.rows:=...`) resets the position bound to `currentItemPositionSource` to 0 and drops the highlight, even though your own code just selected a row and a detail pane still shows it. A button that reads `Form.selectedPos` then reports "no selection". Keep the selected element in a property of its own and fall back to it, and re-select with `LISTBOX SELECT ROW(*; "lb"; $pos; lk replace selection)` from code that runs in the form's process (a `CALL FORM` handler); it needs a form window, so guard the call when the same code also runs before the dialog opens. Seen on 21.2 LTS (100695) by clicking the live form; a headless `tool4d` run cannot show it. |
| `verticalAlign` | Default `automatic` aligns text to the **bottom** of the row; set `"middle"` explicitly (`skills/4dcss/SKILL.md`, "Limits"). |
| `events` | Handle `onSelectionChange` (`On Selection Change`); `onClick` alone leaves keyboard users with a stale detail pane. A click on a row also fires `onSelectionChange`, as do the arrow keys, Page Up/Down and Home/End. If the target runtime requires an additional `onClick` check for binding timing, as discussed in `references/form-concepts.md`, make any shared update idempotent so a click cannot repeat a side effect. Verify the actual event sequence. |
| `dragging` / `dropping` / `events` | For custom drag-and-drop between collection list boxes set `"dragging": "custom"`, `"dropping": "custom"` and add `onBeginDragOver`, `onDragOver`, `onDrop` to `events`. Carry the dragged element's id on the pasteboard (`SET TEXT TO PASTEBOARD` in `On Begin Drag Over`; `GET TEXT FROM PASTEBOARD` in `On Drag Over` / `On Drop`), accept or reject by returning `0` / `-1`, and route the drop by `FORM Event.objectName`. `On Drop` fires only after `On Drag Over` accepts; see `objects/input-interaction.md` "Drag and Drop" for the pasteboard/return protocol. |
| `metaSource` / `hideSystemHighlight` | Follow the documented Meta Info Expression and selection properties for the list-box type and 4D version in use. The behavior of expressions, returned values, and selection styling must be verified in the target runtime. See 4D's [`This` command documentation](https://developer.4d.com/docs/21/commands/this) for its documented list-box context. |
| `enterable` (columns) | Columns are **enterable by default** (official docs, properties_Entry) -- including collection and entity-selection list boxes. In a display grid whose cells show computed properties of detached row objects (`This.label`, per-cell `rowFillSource` slots), an edit writes into the in-memory row only: never saved, silently discarded by the next rebuild, and a double-click starts cell editing instead of firing the `On Double Clicked` flow. Set `"enterable": false` on every display-only column; `On Double Clicked` still fires on non-enterable columns (properties_Entry). Measured on 21.2 LTS (100694). |
| `pictureFormat` (picture columns) | A column whose expression is a picture (`dataSourceTypeHint: "picture"`) displays with the **default truncation**, not scaled to the cell: a thumbnail shows a crop, not the image. Set `"pictureFormat"` explicitly -- `"scaled"` fills the cell (may distort), `"proportionalCenter"` / `"proportionalTopLeft"` keep the aspect ratio; the vocabulary is the input's (see `objects/input.md`, picture row). Pair it with a generous `rowHeight` (e.g. `"76px"`), or the scaled picture has no room to show anything. Observed on 21.2 LTS (100711): a thumbnail column with no `pictureFormat` rendered crops; `form_audit.py` flags it. |

```json
"lbEmployees": {
	"type": "listbox",
	"listboxType": "collection",
	"dataSource": "Form.employees",
	"currentItemSource": "Form.selected",
	"rowHeight": "28px",
	"verticalAlign": "middle"
}
```


## Audit

1. Find every form: `Project/Sources/Forms/*/form.4DForm` and
   `Project/Sources/TableForms/*/*/form.4DForm`.
2. In every page, find objects with `"type": "listbox"`.
3. Review `resizingMode` on each list box and `truncateMode` on each column
   and footer against the intended design. Propose changes individually;
   preserve intentional exceptions.

Read-only candidate scan (stdlib Python; reports differences without editing
the form or assuming that a candidate is incorrect):

```python
import json, pathlib

def review_listboxes(form_path):
    path = pathlib.Path(form_path)
    data = json.loads(path.read_text(encoding="utf-8-sig"))
    candidates = []
    pages = data.get("pages", [])
    if not isinstance(pages, list):
        raise ValueError(f"{path}: invalid pages")
    for page_index, page in enumerate(pages):
        if page is None:
            continue
        if not isinstance(page, dict):
            raise ValueError(f"{path}: invalid page {page_index}")
        objects = page.get("objects", {})
        if not isinstance(objects, dict):
            raise ValueError(f"{path}: invalid objects on page {page_index}")
        for name, obj in objects.items():
            if not isinstance(obj, dict):
                raise ValueError(f"{path}: invalid object {name}")
            if obj.get("type") != "listbox":
                continue
            if obj.get("resizingMode") != "legacy":
                candidates.append((page_index, name, "resizingMode", obj.get("resizingMode"), "legacy"))
            columns = obj.get("columns", [])
            if not isinstance(columns, list):
                raise ValueError(f"{path}: invalid columns in {name}")
            for index, col in enumerate(columns):
                if not isinstance(col, dict):
                    raise ValueError(f"{path}: invalid column {index} in {name}")
                if col.get("footer") is not None and not isinstance(col["footer"], dict):
                    raise ValueError(f"{path}: invalid footer {index} in {name}")
                for label, target in (("column", col), ("footer", col.get("footer"))):
                    if isinstance(target, dict) and target.get("truncateMode") != "none":
                        candidates.append((page_index, name, f"{label}[{index}].truncateMode",
                                           target.get("truncateMode"), "none"))
    return candidates
```

Review each candidate against the task's design and make only authorized changes. Preserve
unrelated formatting and intentional settings; a whole-file JSON reserialization
may also change line endings, numeric formatting or spacing.

Validate changed forms against the schema as described in
`skills/4dform/SKILL.md`.

## Checklist

- [ ] Every form scanned, page 0 and numbered pages
- [ ] Every list box has `"resizingMode": "legacy"` (or a documented reason for `"rightToLeft"`)
- [ ] Columns and footers use `"truncateMode": "none"` or a documented exception
- [ ] Column `minWidth` values reviewed so content stays visible
