---
object: "input"
json_type: "input"
keywords: ["context menu", "password", "styled text", "selection", "picker", "drag", "drop"]
summary: "Input context menus, password copying, styled text, system pickers and drag and drop."
---

# Input Interaction

## Context Menu Behavior

Reference: https://developer.4d.com/docs/FormObjects/propertiesEntry#context-menu, https://developer.4d.com/docs/commands/object-set-context-menu, https://developer.4d.com/docs/commands/object-get-context-menu

The built-in contextual menu (`contextMenu: "automatic"`, the default) appears on Control+click or right-click. It works on both enterable and non-enterable inputs. However, the **`%password` pseudo-font suppresses the Copy standard action** — when `fontFamily: "%password"` is applied, the Copy menu item is not permitted (neither in the built-in context menu nor as a standard action bound to a custom popup menu), which prevents the user from copying the masked value.

This is why a non-enterable password-masked input may appear to have no context menu at all — the menu itself still exists, but its primary useful action (Copy) is disabled by the password font's security restriction.

The exact contents of the menu depend on the data source's expression type (plain text vs. picture vs. multi-style/styled text) and on the current Clipboard/pasteboard content. A picture-type input's menu adds **Import...** and **Save as...** commands (plus temporary picture-format overrides); a multi-style text input's menu adds font/size/style/color commands, generating `On After Edit` when a style attribute is changed through the menu.

## Password Pseudo-Font

```json
{ "fontFamily": "%password", "fontSize": 13 }
```

Reference: https://developer.4d.com/docs/commands/object-set-font, https://developer.4d.com/docs/commands/object-get-font

`%password` is a pseudo-font in 4D (not a real typeface) that replaces every character with `*` in inputs and combo boxes. It is set via the `fontFamily` JSON property (or `OBJECT SET FONT` / `OBJECT GET FONT` at runtime).

Key behaviors:
- Applies to inputs and combo boxes
- The Copy standard action is **suppressed** while `%password` is active — the value cannot be copied to the pasteboard through any standard mechanism (built-in context menu or custom menu with `ak copy`)
- The underlying data source value is **not** masked — it holds the real text; only the display is obfuscated
- The IME (input method editor / FEP) is **disabled** for the field — keystrokes go straight to the input, which is what a password field wants on CJK systems (no kana conversion mid-password)
- `fontSize` should be set explicitly (the `*` character renders differently from normal text at the default font size)

### Custom Context Menu with Standard Actions

For a fully customized context menu, set `contextMenu: "none"` to suppress the built-in menu, then implement a custom popup in the object method. Use `SET MENU ITEM PROPERTY` to associate a **standard action** with each menu item — this lets 4D handle the action natively:

Reference: https://developer.4d.com/docs/commands/set-menu-item-property, https://developer.4d.com/docs/commands/get-menu-item-property

```4d
var $event : Object
$event:=FORM Event

Case of 
  : (($event.code=On Clicked) && (Contextual click))
    var $menu : Text
    $menu:=Create menu
    APPEND MENU ITEM($menu; ak standard action title)
    SET MENU ITEM PROPERTY($menu; -1; Associated standard action; ak copy)
    var $parameter : Text
    $parameter:=Dynamic pop up menu($menu)
    RELEASE MENU($menu)

End case 
```

Key points:
- `ak standard action title` automatically names the menu item from the standard action (e.g. "Copy"), including localization
- `SET MENU ITEM PROPERTY($menu; -1; Associated standard action; ak copy)` binds the Copy standard action to the last appended item — no manual pasteboard code needed
- The object must have `method` pointing to its `.4dm` file, `events: ["onClick"]`, and `contextMenu: "none"`

**However**, when `%password` is active, the `ak copy` standard action is
blocked. Manual pasteboard access can provide a different behavior, but it
deliberately exposes the selected value outside the application. Use it only
when the product explicitly requires copying and the user invokes it; respect
the application's credential-handling policy. Clipboard history and other
applications may retain or access the copied value. Never log the selection or
automatically clear clipboard content that may belong to another application.

### Copying Selected Text from a Password-Masked Input

Reference: https://developer.4d.com/docs/commands/get-highlight, https://developer.4d.com/docs/commands/get-edited-text

When the `%password` font blocks the Copy standard action, implement copy manually using:

- **`Get edited text`** — returns the text currently being edited (pre-validation), not the committed/stored data source value. This is important because during an edit session the displayed content may differ from the stored value.
- **`GET HIGHLIGHT`** — returns the selection start and end character positions in the focused object
- **`HIGHLIGHT TEXT`** — sets the selection range programmatically (same coordinate system as `GET HIGHLIGHT`)
- **`Substring`** — extracts only the selected portion

```4d
var $event : Object
$event:=FORM Event

Case of 
  : (($event.code=On Clicked) && (Contextual click))
    var $focusObjectName : Text
    $focusObjectName:=OBJECT Get name(Object with focus)
    var $start; $end : Integer
    GET HIGHLIGHT(*; $focusObjectName; $start; $end)
    var $selectedValue : Text
    $selectedValue:=Substring(Get edited text; $start; $end-$start)

    If ($selectedValue#"")
      var $menu : Text
      $menu:=Create menu
      APPEND MENU ITEM($menu; "Copy")
      SET MENU ITEM PARAMETER($menu; -1; "copy")
      var $parameter : Text
      $parameter:=Dynamic pop up menu($menu)
      RELEASE MENU($menu)

      If ($parameter="copy")
        SET TEXT TO PASTEBOARD($selectedValue)
      End If 
    End If 

End case 
```

Key differences from the naive approach (using `OBJECT Get pointer` / `OBJECT Get value`):
- **Only copies the selected text**, not the entire value — respects user intent
- **Uses `Get edited text`**, not the stored data source — captures the current edit state
- **Only shows the menu when text is selected** (`$selectedValue#""`) — no misleading empty-copy option
- **Works despite `%password`** because it bypasses the standard action system entirely

### Retrieving an Object's Value: `OBJECT Get pointer` vs `OBJECT Get value` vs `Get edited text`

Reference: https://developer.4d.com/docs/commands/object-get-pointer, https://developer.4d.com/docs/commands/object-get-value, https://developer.4d.com/docs/commands/get-edited-text

Three ways to access an input's value, each with different semantics:

| Command | Returns | Works with expressions (`Form.xxx`)? | Notes |
|---------|---------|--------------------------------------|-------|
| `OBJECT Get pointer` | Pointer to the data source variable | **No** — only works if the data source is a variable or field. Returns `Nil` for object property expressions like `Form.text` | Legacy approach (pre-v12, when data sources were always variables/fields) |
| `OBJECT Get value` | The validated/stored value as a variant | **Yes** — works regardless of whether the data source is a variable, field, or expression | Preferred for reading the committed value of any object |
| `Get edited text` | The text currently being edited (pre-validation) | **Yes** — works regardless of data source type | Only valid during an edit session; returns the in-progress content that may differ from the stored value |

**Rule of thumb**: use `Get edited text` when you need the current content as the user sees it mid-edit; use `OBJECT Get value` when you need the committed/stored value regardless of data source type; avoid `OBJECT Get pointer` for modern code where expressions are common.

### Styled Text Caveat

Reference: https://developer.4d.com/docs/commands/object-is-styled-text, https://developer.4d.com/docs/commands/st-get-plain-text

In 4D, styled text values are stored as a light version of HTML — the data source contains markup. `GET HIGHLIGHT` returns **character positions in the plain text**, not byte offsets in the HTML source. Therefore, calling `Substring` directly on the data source (which is HTML) returns wrong values when the input contains styled text.

Before extracting the selection, check `OBJECT Is styled text` and, if true, use `ST Get plain text` to obtain the plain text for substring:

```4d
var $text : Text
If (OBJECT Is styled text(*; $focusObjectName))
  $text:=ST Get plain text(*; $focusObjectName)
Else 
  $text:=Get edited text
End If 
$selectedValue:=Substring($text; $start; $end-$start)
```

### Styled Text Commands

Reference: https://developer.4d.com/docs/commands/theme/Styled-Text

When `styledText: true`, the full **Styled Text** command theme is available for programmatic rich text editing at runtime. These commands can set or get bold, italic, color, font, size, and other attributes on a specific character range — enabling rich text editor functionality.

**Important constraints (confirmed by test):**

1. **In/out parameter**: ST commands require a **variable or field**, not an expression like `Form.xxx`. Pattern:
   ```4d
   var $st : Text
   $st:="Hello World"
   ST SET ATTRIBUTES($st; 1; 6; Attribute bold style; 1)
   Form.st_bold:=$st
   ```

2. **Colors must be numeric `0x00RRGGBB`**: `ST SET ATTRIBUTES` is **not** in the list of commands extended to accept CSS color strings (see https://blog.4d.com/css-color-strings-for-better-readability/). Passing `"#FF0000"` raises error [7] "A Numeric argument was expected."
   ```4d
   // WRONG: ST SET ATTRIBUTES($st; 1; 6; Attribute text color; "#FF0000")
   // RIGHT:
   ST SET ATTRIBUTES($st; 1; 6; Attribute text color; 0x00FF0000)
   ```

3. **`ST GET ATTRIBUTES` returns Integer for color** (same `0x00RRGGBB` format). Returns **-1** for attributes not explicitly set on the range (inherited/default).

4. **Multiple attributes in one call** work — all values must be the same numeric type:
   ```4d
   ST SET ATTRIBUTES($st; 1; 10; Attribute bold style; 1; Attribute text color; 0x000000FF; Attribute underline style; 1)
   ```

**Key commands tested:**

| Command | Purpose | Notes |
|---------|---------|-------|
| `ST SET ATTRIBUTES` | Set style on range | Attributes: bold, italic, underline, strikethrough, font name, text size, text color, background color |
| `ST GET ATTRIBUTES` | Read style from range | Returns -1 for unset attributes |
| `ST SET TEXT` | Insert/replace with styled HTML | `<span style="...">text</span>` — interprets HTML tags |
| `ST SET PLAIN TEXT` | Insert/replace as literal text | Escapes `<` to `&lt;` — displays literal angle brackets |
| `ST Get plain text` | Strip markup | Returns character stream matching position model |

**Internal storage**: Styled text is stored as HTML. Setting `color: 0x00FF0000` produces `<span style="color:#FF0000">`. The data source contains the full HTML markup.

`ST Get plain text` strips all HTML/style markup and returns the character stream that matches `GET HIGHLIGHT`'s character-position indices.

### Character Position Model

Reference: https://developer.4d.com/docs/commands/get-highlight, https://developer.4d.com/docs/commands/highlight-text

`GET HIGHLIGHT` and `HIGHLIGHT TEXT` use the same position model. Positions represent the **spaces between characters** (like cursor positions), not character indices:

```
|A|B|C|
1 2 3 4
```

- Character "A" occupies range 1–2
- Character "B" occupies range 2–3
- Selecting "ABC" is range 1–4
- An empty selection (cursor between B and C) is start=3, end=3

`HIGHLIGHT TEXT` sets the selection programmatically using the same coordinate system:

```4d
HIGHLIGHT TEXT(*; "myInput"; 1; 4)  // selects "ABC"
HIGHLIGHT TEXT(*; "myInput"; 3; 3)  // places cursor between B and C
```

#### UTF-16 and Surrogate Pairs

4D text is stored internally as **UTF-16 little-endian**. Characters outside the Basic Multilingual Plane (emoji, some CJK characters) are represented as **surrogate pairs** — two UTF-16 code units for a single visible character. `GET HIGHLIGHT`, `HIGHLIGHT TEXT`, `Length`, `Substring`, and ST commands all measure positions in **code units**, not grapheme clusters.

**Confirmed by test**: `"Hi 😀 there"` → `Length` = **11** (not 9). The emoji 😀 (U+1F600) consumes 2 code units. `ST SET ATTRIBUTES($st; 4; 6; ...)` correctly targets just the emoji. The values from `GET HIGHLIGHT` can be passed directly to `Substring` and ST range parameters without conversion — they are consistent with each other.

This also means that `Length` returns code units, not visible characters. A string containing one emoji has `Length` = 2.

### Comparison: Built-in vs. Custom

| | Custom menu | Built-in menu |
|---|---|---|
| `contextMenu` | `"none"` | `"automatic"` (default) |
| `method` | `"ObjectMethods/Input.4dm"` | not needed |
| `events` | `["onClick"]` | not needed |
| How Copy works | Custom popup with standard action | OS-provided context menu |
| When to use | Full control over menu items | Simplest approach for standard behavior |

## System Pickers (Font and Color)

Reference: https://developer.4d.com/docs/FormObjects/propertiesText (Allow Font/Color Picker)

Input objects with `styledText: true` can enable the **system font picker** and
**system color picker** — floating, non-modal panels (on macOS; modal on Windows)
that update the selected text **live** as the user changes settings.

### Enabling

Set the **"Allow Font/Color Picker"** property on the input object (in the Form
editor, or via the property list). This is a prerequisite — without it, the picker
commands do nothing for that object.

### Commands

| Command | Ref | Behavior |
|---------|-----|----------|
| `OPEN FONT PICKER` | https://developer.4d.com/docs/commands/open-font-picker | Opens the system font dialog. No parameters. Changes are applied to the current text selection in the focused object. Generates `On After Edit`. **macOS**: floating/non-modal. **Windows**: modal. |
| `OPEN COLOR PICKER` | https://developer.4d.com/docs/commands/open-color-picker | Opens the system color dialog. Optional parameter: `0` or omitted = text color, `1` = background color. Applied to selection in focused object. Generates `On After Edit`. **macOS**: floating/non-modal. **Windows**: modal. |

### Typical Pattern

A button (set to non-focusable) triggers the picker. The button must first give
focus to the input, then open the picker:

```4d
// Button object method (button must have "Focusable" unchecked)
Case of
  :(FORM Event.code=On Clicked)
    GOTO OBJECT(*; "myStyledInput")  // give focus to the input
    OPEN FONT PICKER
End case
```

For a color picker button:
```4d
Case of
  :(FORM Event.code=On Clicked)
    GOTO OBJECT(*; "myStyledInput")
    OPEN COLOR PICKER(0)  // 0 = text color, 1 = background color
End case
```

The picker modifies the selected text **in real time** — each change generates
`On After Edit` on the input object.

### Comparison with `Select RGB color`

| | `OPEN COLOR PICKER` | `Select RGB color` |
|---|---|---|
| **Purpose** | Edit styled text color in-place | Pick a color value for any purpose |
| **Requires** | Input with "Allow Font/Color Picker" | Nothing (standalone) |
| **UI** | System floating panel (macOS) | Modal dialog |
| **Updates** | Applies directly to selected text | Returns Integer (0x00RRGGBB) |
| **Result** | No return value; changes input live | Returns selected color or -1 (cancel on Windows) |
| **Ref** | https://developer.4d.com/docs/commands/open-color-picker | https://developer.4d.com/docs/commands/select-rgb-color |

`Select RGB color` is a general-purpose modal color dialog (ref: above). It returns
an RGB Integer value and sets `OK` to 1/0. It does **not** require any input object
and can be used anywhere you need to let the user pick a color. On macOS, the dialog
can only be closed via the close box or Esc — `OK` is always 1 regardless.

## Drag and Drop

Reference: https://developer.4d.com/docs/Desktop/drag-and-drop

### Automatic vs. Custom

An input supports **automatic drag and drop** with no extra configuration: dragging selected text out of the object, or dropping text/a picture into it, works as a mouse-driven substitute for the Copy/Cut/Paste edit actions.

Automatic drag and drop works in three scenarios:

1. **Between two 4D objects** on the same form or different forms — text or picture is automatically transferred via the pasteboard on both sides.
2. **From an external application (including the desktop shell — Finder/Explorer) into 4D** — files, folders, text, or pictures are automatically retrieved on the destination side.
3. **From 4D to an external application** — text or picture is automatically set on the pasteboard.

**Limitation**: the source application may use **file promises** (to avoid blocking on large files) or **metadata-triggered scripts** (to generate data on demand). These lazy-evaluation mechanisms are **not handled** by 4D on the destination side — only concrete pasteboard data is retrieved.

Automatic drag and drop between two text inputs is a **move (cut), not a copy**. To **copy** instead, hold **Ctrl** (Windows) or **Option** (macOS) *after the drag has already started*.

Holding the modifier key from the **very start** switches the operation from automatic to **custom** drag and drop. In custom mode, 4D no longer performs the built-in text transfer; instead it dispatches `On Drag Over`/`On Drop` to the destination's method.

For full programmatic control, set `"dragging": "custom"` and/or `"dropping": "custom"` explicitly on the objects.

### Source (`On Begin Drag Over`)

Reference: https://developer.4d.com/docs/commands/set-drag-icon, https://developer.4d.com/docs/commands/append-data-to-pasteboard, https://developer.4d.com/docs/commands/set-text-to-pasteboard, https://developer.4d.com/docs/commands/set-picture-to-pasteboard, https://developer.4d.com/docs/commands/set-file-to-pasteboard

**Prerequisite**: if the input's data source is undefined or null, `On Begin Drag Over` will **not fire** — the drag gesture is silently ignored. The data source must have a value.

In the `On Begin Drag Over` handler, transfer data via the pasteboard:

- **`SET FILE TO PASTEBOARD`** — transfers a file/folder path (platform path). The preferred approach when the data originates from a file on disk
- **`SET TEXT TO PASTEBOARD`** / **`SET PICTURE TO PASTEBOARD`** — for text or picture data directly
- **`APPEND DATA TO PASTEBOARD`** — for custom/composite data types (identified by a UTI string, e.g. `"private.myapp.data"`)

By default, a ghost image of the data source is used as the drag icon. Customise with **`SET DRAG ICON`**:

```4d
// Source: drag a file reference with a thumbnail icon
Case of
  : ($event.code=On Begin Drag Over)
    var $file : 4D.File
    $file:=File("/RESOURCES/images/grid2x2.png")
    SET FILE TO PASTEBOARD($file.platformPath)

    var $icon : Picture
    CREATE THUMBNAIL(Form.src; $icon; 32; 32)
    SET DRAG ICON($icon)
End case
```

Note: `SET FILE TO PASTEBOARD` takes a **platform path** (hence `.platformPath`), not a 4D filesystem pathname.

### Destination (`On Drag Over` / `On Drop`)

Reference: https://developer.4d.com/docs/commands/get-file-from-pasteboard, https://developer.4d.com/docs/commands/is-picture-file, https://developer.4d.com/docs/commands/pasteboard-data-size, https://developer.4d.com/docs/commands/get-picture-from-pasteboard, https://developer.4d.com/docs/commands/get-text-from-pasteboard

**`On Drag Over`** fires continuously while the drag hovers over the destination. The method must return a value to accept or reject:

- **Return `0`** — accept the drop (cursor shows accept indicator)
- **Return `-1`** — reject the drop (cursor shows reject indicator)

When the pasteboard contains files, use **`Get file from pasteboard($i)`** to iterate (1-based index, returns `""` when no more files). Validate each file before accepting — e.g. with **`Is picture file`** to check if the file is a supported image format. For non-file data, use `Pasteboard data size` to test for expected data types.

**Important**: do not use `TRACE` or any blocking call during `On Drag Over` — it fires continuously and a breakpoint will freeze the drag interaction. Use non-blocking measures (write to file, update a UI label) to debug.

**Note on `return` vs `$0`**: `return 0` exits the method immediately; `$0:=0` sets the return value but continues execution. If the handler is a subroutine, the return value must be propagated back to the object method itself.

Reference: https://developer.4d.com/docs/Concepts/control-flow#return-expression, https://developer.4d.com/docs/Concepts/parameters#return-expression

The mouse pointer automatically changes to accept/reject. **`SET CURSOR` is ignored** during both `On Drag Over` and `On Drop` — the system controls the cursor throughout the drag session.

**`On Drop`** fires only if `On Drag Over` previously accepted. Retrieve data from the pasteboard and process it:

```4d
// Destination: accept only picture files, load on drop
Case of
  : ($event.code=On Drag Over)
    var $i : Integer
    var $path : Text
    $i:=0
    Repeat
      $i+=1
      $path:=Get file from pasteboard($i)
      If (Is picture file($path))
        return 0  // accept — at least one picture file found
      End if
    Until ($path="")
    return -1  // reject — no picture files

  : ($event.code=On Drop)
    var $i : Integer
    var $path : Text
    $i:=0
    Repeat
      $i+=1
      $path:=Get file from pasteboard($i)
      If (Is picture file($path))
        var $image : Picture
        READ PICTURE FILE($path; $image)
        Form.dst:=$image
        return  // done — loaded first picture file
      End if
    Until ($path="")
End case
```

`Get file from pasteboard` returns **platform paths** — they can be passed directly to `READ PICTURE FILE` and other legacy file commands without conversion.

### Entry Filter Applies to Automatically Dropped Text

An automatic drop into a destination input with an `entryFilter` is filtered exactly like keyboard entry: only the characters that pass the filter make it into the destination, and any non-conforming characters are silently dropped. Confirmed with a source containing `"abc123"` dropped onto a destination with `entryFilter: "&9"` (digits only) — only `"123"` lands.

### `enterable: false` Alone Blocks Automatic Dropping

Setting `enterable: false` on a destination input is sufficient to block drops — `dropping: "none"` is unnecessary on top of it. A non-enterable object cannot receive any user-driven data entry, keyboard or drag-and-drop alike.

### Picture Drag Is a Copy, Not a Move

Dragging a picture between two picture-type inputs **copies** the picture rather than moving it — the source keeps its copy. This is the opposite of text drag (a move/cut).

### Drop Position

Reference: https://developer.4d.com/docs/commands/drop-position

If the exact position of the drop matters (e.g. inserting text at the cursor position in an input, or determining which row in a list box), use `Drop position` during `On Drop`. For a text-type input, it returns the character position (using the same inter-character position model as `GET HIGHLIGHT`) where the drop landed.

