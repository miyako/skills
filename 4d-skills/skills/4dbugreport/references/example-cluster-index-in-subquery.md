# Example: a complete report

A historical report produced with this procedure. Its fixed `/tmp` path is
an observation, not an instruction to reuse an existing data location; use a
fresh private path for a new run. The reproduction project it describes
had five tables (one parent, four children crossing relation / "foreign key" /
index, and one table with a column per index type) and a `Repro` method that
ran each condition through `QUERY BY SQL` and `SQL EXECUTE`. The first
explanation, "a relation field", was wrong: only the controls (a relation
field without an index, an indexed field without a relation, one column per
index type) found the real trigger.

---

## SQL: `IN (subquery)` returns the first record when the subquery's column has a Cluster B-tree index

**Component:** 4D SQL engine. Same result through `QUERY BY SQL`, `SQL EXECUTE` (`SQL_INTERNAL`) and the SQL server (TCP 19812).

### Environment

| | |
| --- | --- |
| 4D versions | **21.2 LTS**: `Application version($build; *)` = `F0012102`, build **100711**<br>**21 R5**: `B0012150`, build **100189** |
| Mode | 4D standalone (`Application type` = 0), project interpreted, run headless (`--headless`) |
| OS | macOS 27.2.1 (build 26B8132) |
| Architecture | Apple silicon, arm64 (4D's universal binary running natively) |

Both versions give identical results.

### Summary

```sql
SELECT ID FROM Parent WHERE ID IN (SELECT copyIdx FROM Child WHERE amount > 7)
```

returns **only the first record of `Parent` (ID 1)** instead of IDs 8, 9, 10 when `Child.copyIdx` has a **Cluster B-tree** index. `NOT IN` returns the exact complement: every record *except* the first. With no index, or with a standard B-tree index on the same column, the result is correct. `= ANY (subquery)` and `EXISTS (…)` are correct in every case.

Wrong results come back silently: no error, no warning.

### Steps to reproduce

The attached project `InSubquery` reproduces it without any component or external tool.

1. Open `InSubquery/Project/InSubquery.4DProject` with 4D 21.2 and create a new data file.
2. Run the project method `Repro`. It seeds the data and runs 64 queries. It then writes the 4D version and build number, followed by a tab-separated table of expected and actual results, to standard output, and quits.

Or headless:

```sh
"/Applications/4D 21.2/4D.app/Contents/MacOS/4D" --headless \
  --project="$PWD/InSubquery/Project/InSubquery.4DProject" \
  --data=/tmp/insubquery/data.4DD --create-data --startup-method=Repro
```

`results-4D-21.2.tsv` and `results-4D-21R5.tsv` are the outputs of those runs.

#### Data

- `Parent`: `ID` (Longint, primary key, autosequence) 1…10.
- `Plain`: no relation; 10 rows with `amount` = 1…10 and the same values 1…10 in four Longint columns:
  - `v`: no index
  - `vB`: index type 1 (Standard B-tree)
  - `vC`: index type 3 (**Cluster B-tree**)
  - `vA`: index type 7 (automatic)
- `ChildFK`, `ChildFKNoIdx`, `ChildRel`, `ChildRelNoIdx`: 10 rows each.
  - `parentID` = `copy` = `copyIdx` = `amount` = 1…10.
  - `parentID` is the source of a many-to-one relation to `Parent.ID`. "Foreign key" is on for the `ChildFK…` tables and off for `ChildRel…`.
  - `parentID` has a Cluster B-tree index in the tables without `NoIdx` and no index in the `NoIdx` tables.
  - `copy` has no index; `copyIdx` has a Cluster B-tree index. Neither is part of a relation.

Every condition selects `amount > 7`, so the expected IDs are 8, 9, 10.

### Results (4D 21.2 and 21 R5, identical for `QUERY BY SQL` and `SQL EXECUTE`)

| Condition | Subquery column | Expected | Actual |
| --- | --- | --- | --- |
| `ID IN (SELECT v FROM Plain WHERE amount > 7)` | no index | 8,9,10 | 8,9,10 ✓ |
| `ID IN (SELECT vB FROM Plain WHERE amount > 7)` | Standard B-tree | 8,9,10 | 8,9,10 ✓ |
| `ID IN (SELECT vC FROM Plain WHERE amount > 7)` | **Cluster B-tree** | 8,9,10 | **1** ✗ |
| `ID IN (SELECT vA FROM Plain WHERE amount > 7)` | index type 7 | 8,9,10 | 8,9,10 ✓ |
| `ID IN (SELECT copyIdx FROM ChildFKNoIdx WHERE amount > 7)` | Cluster B-tree, no relation | 8,9,10 | **1** ✗ |
| `ID IN (SELECT parentID FROM ChildFK WHERE amount > 7)` | Cluster B-tree, relation | 8,9,10 | **1** ✗ |
| `ID IN (SELECT parentID FROM ChildFKNoIdx WHERE amount > 7)` | no index, relation | 8,9,10 | 8,9,10 ✓ |
| `ID NOT IN (SELECT parentID FROM ChildFK WHERE amount > 7)` | Cluster B-tree | 1…7 | **2…10** ✗ |
| `ID = ANY (SELECT parentID FROM ChildFK WHERE amount > 7)` | Cluster B-tree | 8,9,10 | 8,9,10 ✓ |
| `EXISTS (SELECT * FROM ChildFK WHERE ChildFK.parentID = Parent.ID AND ChildFK.amount > 7)` | Cluster B-tree | 8,9,10 | 8,9,10 ✓ |
| on `ChildFK`: `copy IN (SELECT parentID FROM ChildFK WHERE amount > 7)` | Cluster B-tree | rows 8,9,10 | **row 1** ✗ |

The full matrix of 64 queries is in `results-4D-21.2.tsv` and `results-4D-21R5.tsv`: 22 wrong in each, all of them `IN`/`NOT IN` over a Cluster B-tree column.

### Observations

- **The trigger is the index type of the column the subquery selects.** It isn't the relation: a relation field without an index is correct, and an indexed field outside any relation is wrong. The "foreign key" option makes no difference.
- **The outer column doesn't matter.** The outer field can be the primary key of another table or an ordinary unindexed field of the same table.
- **The wrong result is always the first record.** Any non-empty subquery yields exactly the first record of the outer table, whichever values the subquery returns. An empty subquery correctly yields none. `NOT IN` yields every record but the first.
- **Qualified names and aliases don't change it.** For example: `c.ID IN (SELECT o.customerID FROM Orders o WHERE o.amount > 28)`.
- **Same through every SQL entry point:** first seen through the SQL server (TCP 19812, from an external client), then reproduced with `QUERY BY SQL` and `SQL EXECUTE` in this project.

### Expected

`IN (subquery)` and `NOT IN (subquery)` return the same rows whatever the index type of the subquery's column, as they already do with no index or a standard B-tree index.

### Workaround

Use `= ANY (subquery)` or a correlated `EXISTS`, both correct, or change the column's index to a standard B-tree.

### Not tested

4D Server in client/server mode, Windows, Intel Macs, compiled mode, other 4D versions (19, 20, earlier 21 R releases), text or other column types, keyword or composite indexes, and whether ORDA or classic `QUERY` share the problem.
