# Moving UI text out of the data file

Older demos keep their instructions, tab titles or help pages in a table
(an `INFO` table with a `PageNumber` and styled-text `Description`) inside
a committed `Data/data.4DD`. That text is not greppable, not diffable and
has one language. When the text is application UI rather than user data,
consider moving it to XLIFF after reviewing its owners and consumers.
Different from `language-attributes.md`, which keeps per-language
**data** in the data file on purpose.

## Recipe (verified on a 4D 21 R5 demo, 13 styled-text rows)

1. **Find it.** Grep the code for queries that feed labels, tabs or
   descriptions (`ds.INFO.query(...)`, `QUERY([INFO]...)`, `.toCollection()`
   assigned to a form variable). The forms show only the variable.
2. **Extract it with tool4d** (`4dcli`): preserve an independent backup,
   then use isolated copies of both the project and data. A throw-away
   startup method writes the rows as JSON and quits. Inspect the startup
   path for side effects before running it. Use a new private output path,
   check that it does not exist even as a symlink, and review exported data
   before sharing; `setText` overwrites existing files:

   ```4d
   var $rows:=ds.INFO.all().orderBy("PageNumber").toCollection("PageNumber,TabTitle,Description")
   File("/PACKAGE/info.json").setText(JSON Stringify($rows; *))
   QUIT 4D
   ```

   Use a `File` object, not `TEXT TO DOCUMENT` with a POSIX path, which
   wrote nothing in a headless run (`4dcli`, "Writing Output Files").
   Keep the original bytes: styled text uses CR line breaks and
   `<span style=...>` markup.
3. **Generate XLIFF** from a script (`xliff_pair.py` and "Styled text" in
   `../SKILL.md`). List proposed English typo corrections separately for
   the owner's review; do not silently change meaning.
4. **Read it from XLIFF** in the init code instead of the table:

   ```4d
   // This example assumes extracted PageNumber values are exactly 1..$pageCount.
   Infos:=[]
   For ($i; 1; $pageCount)  // the number of rows extracted
   	Infos.push({PageNumber: $i; TabTitle: Localized string("Step_Tab"+String($i)); Description: Localized string("Step_Info"+String($i))})
   End for 
   ```

   First verify the extracted numbers are unique and contiguous from 1.
   Otherwise preserve an explicit mapping from each original page number
   to its XLIFF IDs; do not substitute the loop index. Remove `READ WRITE` /
   `QUERY` lines only after confirming they have no other purpose.
5. **Verify**: `xliff_check.py` (the `"Step_Tab"+String($i)` pattern is
   detected as a dynamic prefix), then the tool4d runtime test and
   `fourdform --language ja` renders (`../SKILL.md`, "Verification").
   Static renders do not prove runtime content or interaction.
6. **Leave the table** in the catalog and data unless the owner agrees to
   drop it: removing a table changes the structure and the shipped data.
   Report which consumers were migrated and any remaining or unknown uses;
   static searches alone do not prove the table is unused.
