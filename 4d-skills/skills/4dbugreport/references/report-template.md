# Report template

Copy this into `BUG-REPORT.md` next to the reproduction project and replace
every placeholder. Keep every heading; write "not tested" or "none" instead
of deleting a section.

````markdown
# <Area>: <what goes wrong> when <condition>

**Component:** <4D language / ORDA / SQL engine / compiler / form editor / ...>.
<Entry points that show it, e.g. "Same result through QUERY BY SQL, SQL EXECUTE and the SQL server.">

## Environment

| | |
| --- | --- |
| 4D versions | **<version>**: `Application version($build; *)` = `<long version>`, build **<build>**<br>(one line per build run) |
| Mode | <4D standalone / 4D Server / remote>, <interpreted / compiled>, <GUI / headless> |
| OS | <macOS 27.2.1 (build 26B8132) / Windows 11 (version 10.0.26100)> |
| Architecture | <arm64 / x86_64>, <native / Rosetta> |

<"All builds give identical results." or what differs>

## Summary

<Two to four sentences: the call, the condition, what happens instead, and
whether it fails silently.>

## Description

<The structure and data the cases use (fields, index types, relations,
values), what the documentation says should happen, with a link.>

## Steps to reproduce

1. Open `<Project>/Project/<Project>.4DProject` with <4D version> and create a new data file.
2. Run the project method `Repro`. It seeds the data, runs <N> cases and writes the 4D version and build, then a table of expected and actual results, to standard output and to `repro-results.tsv`.

Headless:

```sh
DATA_DIR=$(mktemp -d "${TMPDIR:-/tmp}/4d-repro.XXXXXX") || exit 1
<4D executable> --headless --project="$PWD/<Project>/Project/<Project>.4DProject" \
  --data="$DATA_DIR/data.4DD" --create-data --startup-method=Repro --user-param=quit
```

## Expected result

<What should happen, citing the documentation or the controls.>

## Actual result

| Case | Variant | Expected | Actual |
| --- | --- | --- | --- |
| <case> | <the one property that varies> | <value> | <value> ✗ |
| <control> | <without the suspected cause> | <value> | <value> ✓ |

The full results are in `results-run-<number>.tsv`: <N> wrong of <M>.

## Notes

- <What triggers it and what does not, each backed by a row above.>
- <Entry points and builds that agree.>

## Workaround

<Only if a case verifies it; otherwise "none known".>

## Not tested

<Platforms, versions, modes, field types and features that were not run,
including any wider-impact question such as "whether ORDA is affected".>
````
