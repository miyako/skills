---
name: demo-data-distribution
description: >
  Decide how a 4D demo ships its data: estimate data-file size before
  generating, choose plain Git, Git LFS or a GitHub release asset, package
  Data.zip without logs and journals, verify it by extracting and querying
  headless, publish only when authorized, and keep a backup outside the worktree.
  Use when a demo needs a large data file, vectors or generated records,
  or when Git / LFS limits come up.
---

# Demo Data Distribution

## Size Before You Generate

Estimate first; the answer decides the scale and the transport.

| Contribution | Estimate |
|---|---|
| Vector field | rows × dims × 4 bytes (float32) per field; 100k × 768 ≈ 300 MB, two fields ≈ 600 MB |
| Vector index (`.4DVI`) | of the order of the vectors it indexes |
| Text records | ≈ the source CSV size, plus indexes |

Observed: 100k tickets with two 768-dim vector fields gave 848 MB of
`Data/` and a 458 MB `Data.zip`.

Use realistic scale when the demo's point is performance (index vs scan
is invisible at 1k rows). Use small data when the point is a feature.

## Transport

| Size | Transport |
|---|---|
| file < 50 MB | plain Git (GitHub warns at 50 MB, rejects at 100 MB) |
| anything an attendee crowd will clone | consider a **release asset**; check current hosting limits |
| Git LFS | estimate storage and download bandwidth for the intended audience; check current plan quotas and costs |

Check generated files (CSV seeds) on every regeneration: a 37 MB seed
grew to 47 MB.

## Package

1. Establish a consistent, closed data snapshot. Stop only processes owned
   by this task; coordinate with the owner if another process uses the data.
2. Zip only `data.4DD`, `data.4DIndx` and `data.4DVI/`. Leave out `Logs/`, `*.journal`,
   `*.Match`, backups and `.DS_Store`. Confirm the actual data file names and
   required companion files for this project before packaging.
3. Zip the `Data` folder itself, so extraction yields `Data/`.

```sh
# macOS; Data is the reviewed, closed snapshot, not a live working folder.
STAGE=$(mktemp -d "${TMPDIR:-/tmp}/4d-data-package.XXXXXX") || exit 1
mkdir "$STAGE/Data" || exit 1
ditto Data/data.4DD "$STAGE/Data/data.4DD" || exit 1
for asset in data.4DIndx data.4DVI; do
  if [ -e "Data/$asset" ]; then
    ditto "Data/$asset" "$STAGE/Data/$asset" || exit 1
  fi
done
python3 - "$STAGE/Data" <<'PY' || exit 1
from pathlib import Path
import sys

root = Path(sys.argv[1])
for path in root.rglob("*"):
    if (path.is_symlink() or path.name.casefold() in {"logs", ".ds_store"}
            or path.suffix.casefold() in {".journal", ".match"}):
        sys.exit(f"Review excluded or symlinked content before packaging: {path}")
PY
ditto -c -k --keepParent --norsrc "$STAGE/Data" "$STAGE/Data.zip" || exit 1
unzip -l "$STAGE/Data.zip" || exit 1
printf 'Package: %s\n' "$STAGE/Data.zip"
```

Review the archive listing and content for unwanted files and sensitive data;
the example does not sanitize the selected data. Preserve existing outputs
and copy the verified package to an approved destination without overwriting
unrelated files.

## Verify by Extracting

Inspect archive paths and links before extraction, and extract only a
trusted archive into a fresh private directory. Run a headless query
(`4dcli`) against the extracted copy, never the working copy: count the
records and compare an indexed query with a scan using the same data,
filters and metric. Investigate differences, including ties, precision,
filtering and index behavior; matching results are evidence for the
tested queries, not proof that the index is correct. For vector queries,
follow the sanity-check guidance in
[`4dorda` queries](../4dorda/references/queries.md).

## Publish

* Only after explicit authorization, set `VERIFIED_DATA_ZIP` to the verified
  package and create a release, for example
  `gh release create data-v1 "$VERIFIED_DATA_ZIP" --title "Demo data" --notes "..."`.
  A **draft** release is invisible to attendees: publish it, then open the
  README's Releases link while logged out.
* The README says where to put the extracted folder (next to `Project/`).
* Version the tag (`data-v2`) when the schema or the model changes;
  embeddings from another model are incompatible.

## Backup

`Data/` is git-ignored (unless committed on purpose, `4dproject`), and
archiving a worktree deletes it. Keep a
verified independent backup of irreplaceable data outside the worktree.
Publication and a successful download do not replace that backup.
Re-embedding took ≈ 8 min per 100k on Apple Silicon, and longer elsewhere.

## Checklist

- [ ] Size estimated before generating; scale matches the demo's point
- [ ] Hosting limits and audience bandwidth considered
- [ ] Zip excludes logs, journal, Match files
- [ ] Extracted copy verified headless
- [ ] If publication was requested and authorized: release published and README link checked
- [ ] Backup outside the worktree
