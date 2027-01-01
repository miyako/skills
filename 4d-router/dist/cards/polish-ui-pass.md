## polish-ui-pass
Ordered checklist for a visual polish pass on an existing 4D project: stylesheet split per platform, brand header band, typography classes, dark mode, Liquid Glass / Fluent UI control heights, fitted list boxes, callback-driven status lines, label fit in every UI language, and verification captures that do not disturb the user's desktop. Routes each step to the skill that owns it.
Rules (extracted):
- This skill only orders the work and routes it. The owning skill holds the rules. Polish comes **after** the code works: never restyle and change behaviour in the same commit.
- 2. Real rendering with 4D in the background, captured by window ID with no clicks or keystrokes, selecting only the PID you started ([`4dcli` shared desktop](../4dcli/references/shared-desktop.md)). Never quit 4D by app name or path: the user may have their own 4D open.
- 6. Write down what you could not verify (Windows / Fluent UI; `Common*` strings on a Japanese OS; or any appearance not exercised via `SET APPLICATION COLOR SCHEME` + window reopen) with the work or in an existing PR. Do not claim it.
More: read_section("polish-ui-pass", id). Sections: order, values-that-worked-demo-4d-21, japanese-label-fit, exemption-colours-that-are-the-feature, verify, checklist
