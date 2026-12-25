# Original baseline

Measured before skill or router changes at
`cecb2bb3b4fe40321f41d5d1b4f3e291dd90ce2c` on a clean worktree.
Counts include tracked regular files only; uninitialized submodule contents,
Git metadata and untracked files are excluded. Bytes are UTF-8 file bytes.
References include all tracked files under skill `references/`, not only
Markdown. The inventory is a lexical aid, not a completed semantic audit.

| Metric | Baseline |
|---|---:|
| Tracked regular files | 320 |
| Tracked regular-file bytes | 3,687,603 |
| Tracked Markdown bytes | 1,855,841 |
| Skills | 47 |
| Skill entry points: bytes / lines / words | 624,181 / 12,806 / 89,463 |
| Router: bytes / lines / words | 28,640 / 492 / 3,868 |
| Reference files / bytes | 92 / 1,428,691 |
| Median entry point bytes | 8,652 |

| Largest entry point | Bytes |
|---|---:|
| 4dcli | 115,799 |
| 4dlsp | 42,079 |
| 4dtools | 31,888 |
| 4dcatalog | 28,576 |
| 4dform | 26,961 |
| 4dlang | 24,793 |
| 4dlocalise | 22,444 |
| 4dorda | 18,556 |
| 4dfmp12 | 17,765 |
| 4dsqlite | 17,330 |

No tokenizer counts were measured; bytes and words are not token counts.
The inventory generator requires Python and PyYAML, already used by the
repository's existing validation. Its dependency and version detections
are lexical, so absence of a match does not establish absence of a requirement.

Baseline checks, run locally:

```
python3 .github/scripts/validate_skills.py
OK: 47 skills, 139 Markdown files checked
python3 .github/scripts/check_skill_integrity.py
OK: integrity of 47 skills, 139 Markdown files
```

The publishing workflow derives `dist` from `main`; this work does not
change the publishing workflow or write to `dist`. Twelve external
submodules were uninitialized at baseline.
