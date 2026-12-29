# 4D Project Layout and Boilerplate Files

Reference: https://developer.4d.com/docs/Project/architecture

Given a project named `{ProjectName}`, the standard structure is:

```
{ProjectName}/
├── .gitignore                         # see "## .gitignore" in ../SKILL.md
├── Project/
│   ├── {ProjectName}.4DProject        # see ../SKILL.md
│   └── Sources/
│       ├── dependencies.json          # components to install -- see "## dependencies.json"
│       ├── catalog.4DCatalog          # database schema (XML) -- 4dcatalog skill
│       ├── catalog_editor.json        # visual layout for the Structure editor (JSON)
│       ├── folders.json               # Explorer folder definitions
│       ├── menus.json                 # menu bar definitions -- see menus.md
│       ├── roles.json                 # security/permissions
│       ├── settings.4DSettings        # structure settings -- 4dsettings skill
│       ├── styleSheets*.css           # form stylesheets -- 4dcss skill
│       ├── Methods/                   # project methods ({MethodName}.4dm)
│       ├── Classes/                   # class definitions ({ClassName}.4dm)
│       ├── DatabaseMethods/           # onStartup.4dm, onExit.4dm, ...
│       ├── Triggers/                  # table triggers
│       ├── Forms/{FormName}/          # project forms -- 4dform skill
│       └── TableForms/{tableNum}/{FormName}/
├── Resources/                         # images, XLIFF ({lang}.lproj/) -- 4dlocalise skill
├── Documentation/                     # developer-written .md docs for methods/classes/forms
├── Data/                              # data file(s) + Logs/ + Settings/ (see "## .gitignore")
└── Settings/                          # user settings (see "## .gitignore" in ../SKILL.md)
```

`{ProjectName}/` is the **package folder**: `Project/`, `Resources/`,
`Documentation/`, `Data/` and `Settings/` are all its children. The official
architecture page says `Documentation/` lives "at the first level of the
package folder" -- that means **sibling of `Project/`**, not inside it;
`Project/Documentation/` is not part of the layout. Same for `Data/`: the
`.4DD` goes at `{ProjectName}/Data/`, beside `Project/`.

Each `.4dm` file maps to one method or class; the file name is the method
or class name. Methods and classes are auto-discovered by 4D -- no
registration is needed.

For disposable projects and native probes, follow
[4dcatalog: Journaling and Disposable Probes](../../4dcatalog/SKILL.md#journaling-and-disposable-probes)
when defining tables or diagnosing startup prompts.

## catalog_editor.json

Stores visual/graphical data for the IDE structure editor (table positions,
colors, field colors). For agent-generated projects, use a minimal version:

```json
{
  "tables": {}
}
```

## folders.json

```json
{
  "Default Classes": {},
  "Default Folder": {
    "groups": [
      "Default Classes",
      "Default Forms",
      "Default Project Methods",
      "Default Tables"
    ]
  },
  "Default Forms": {},
  "Default Project Methods": {},
  "Default Tables": {},
  "trash": {}
}
```

## dependencies.json

Declares the components the project loads. Write it **before the project's
first open**:

```json
{
	"version": 2100,
	"dependencies": {
		"SomeComponent": {}
	}
}
```

The entry forms (`{}`, `github`, `version` pins) and the load priority of a
vendored `Components/` copy are in `dependencies.md`. If the schema version is
wrong, 4D either ignores the file or asks to install each dependency.

**Why before first open:** a project without `Project/Sources/dependencies.json`
can trigger the modal "import components" dialog on first open. In a headless
run (`tool4d`, CI, `--startup-method`) that dialog blocks forever, because
nobody can dismiss it -- and the block looks like a compiler or startup hang.
The file also makes the dependency list explicit for a reader.

Do not add a dependency entry for a component whose release cannot be resolved
(for example because the published package lacks a CLI for this platform): the
Dependency manager reports the dependency as not found and a fresh checkout may
fail to open. Fix or choose a resolvable release instead. Committing a copy
under `Components/` with no declaration works but goes against the canonical
`.gitignore` (`/Components/`, in `../SKILL.md`) and `demo-shareable-repo`, so
do it only as an explicit, documented decision.

## menus.json

Default menu bar with File (Quit), Edit (standard items), and Mode (Design).
Items use standard `"action"` values and 4D's built-in `Common*` XLIFF IDs;
see `menus.md` before adding or changing menu items.

```json
{
  "bars": [
    {
      "id": 1,
      "name": "Menu Bar #1",
      "items": [
        { "link": 32001 },
        { "link": 32002 },
        { "link": 32003 }
      ]
    }
  ],
  "menus": [
    {
      "link": 32001,
      "title": ":xliff:CommonMenuFile",
      "items": [
        { "title": ":xliff:CommonMenuItemQuit", "shortcutAccel": true, "shortcutKey": "Q", "action": "quit" }
      ]
    },
    {
      "link": 32002,
      "title": ":xliff:CommonMenuEdit",
      "items": [
        { "title": ":xliff:CommonMenuItemUndo", "shortcutAccel": true, "shortcutKey": "Z", "action": "undo" },
        { "title": "(-", "isSeparator": true },
        { "title": ":xliff:CommonMenuItemCut", "shortcutAccel": true, "shortcutKey": "X", "action": "cut" },
        { "title": ":xliff:CommonMenuItemCopy", "shortcutAccel": true, "shortcutKey": "C", "action": "copy" },
        { "title": ":xliff:CommonMenuItemPaste", "shortcutAccel": true, "shortcutKey": "V", "action": "paste" },
        { "title": ":xliff:CommonMenuItemClear", "action": "clear" },
        { "title": ":xliff:CommonMenuItemSelectAll", "shortcutAccel": true, "shortcutKey": "A", "action": "selectAll" },
        { "title": "(-", "isSeparator": true },
        { "title": ":xliff:CommonMenuItemShowClipboard", "action": "showClipboard" }
      ]
    },
    {
      "link": 32003,
      "title": ":xliff:CommonMenuMode",
      "items": [
        { "title": ":xliff:CommonMenuItemDesign", "action": "design" }
      ]
    }
  ]
}
```

## roles.json

This minimal example disables forced login and is not a production security
baseline. Preserve an existing project's access controls; require explicit
authorization and review before changing authentication or permissions.
For a closed-by-default configuration and the login function, see
[4dorda, Roles and Privileges](../../4dorda/references/data-model-classes.md#roles-and-privileges).

```json
{
  "forceLogin": false,
  "restrictedByDefault": false,
  "privileges": [],
  "roles": [],
  "permissions": {
    "allowed": [
      {
        "applyTo": "ds",
        "type": "datastore",
        "read": [],
        "create": [],
        "update": [],
        "drop": [],
        "execute": [],
        "promote": []
      }
    ]
  }
}
```

## Methods (.4dm files)

**File**: `Project/Sources/Methods/{MethodName}.4dm`

- Method names follow the same identifier rules (max 31 chars, no reserved
  names -- see `4dcatalog` for examples and the target-version documentation;
  [Identifiers](https://developer.4d.com/docs/Concepts/identifiers)). A
  longer name is not reported at its definition: the errors land on the
  **call sites** as plain syntax errors (32 characters, 21 R5 100233), so
  check the length when a caller fails on a name it does not define.
- The first line may carry method attributes (`//%attributes = {...}`) --
  see the `4dmethods` skill.
- Whether to write token suffixes (`:C###`) is governed by `tokenizedText`
  and the token rules in `../SKILL.md`.
- Validate every `.4dm` you write with the `4dlsp` skill.
