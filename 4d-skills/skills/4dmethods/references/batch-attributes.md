# Batch method attributes

Load this reference when changing method attributes in a batch. Read
`../SKILL.md` first for attribute semantics and the visibility audit.
Inspect every target, preserve unrelated attributes, and obtain approval
for the complete affected set before writing.

## In the 4D IDE

Use **Explorer > Methods > Options > Batch setting of attributes…** to
modify attributes for groups of methods matching a wildcard pattern (`@`):

- `helper@` — methods starting with "helper"
- `@_internal` — methods ending with "_internal"
- `@util@` — methods containing "util"

## Programmatically

Use arrays with `METHOD SET ATTRIBUTES`:

```4d
ARRAY TEXT($paths; 0)
ARRAY OBJECT($attrs; 0)

// Collect method paths and build attribute objects
// ...

METHOD SET ATTRIBUTES($paths; $attrs)
```

## In source control

Since attributes are stored in the first line of `.4dm` files, they can be
audited and modified using standard text processing tools (grep, sed,
scripting) as part of a CI/CD pipeline or code review process.
