# PC/IXF format notes

What ixf2json reads, field by field, with the status of each part.
Authoritative source: IBM Db2 11.5 documentation, *PC version of IXF file
format*, *PC/IXF record types*, *PC/IXF data types* and the *Data
Movement Utilities Guide*. Those pages could not be reached from the
environment the tool was written in, so the layouts below come from the
PC/IXF reference as summarised in the design specification, and were
cross-checked against the field widths used by
[db2ixf](https://pypi.org/project/db2ixf/) (Python, AGPL-3.0; consulted
for facts only, no code used). **Check them against IBM's tables when
they are available, and against real exports** (see "Fixtures" below).

Status: **certain** = documented layout, consistent across sources;
**likely** = from one source or from Db2 behaviour, implemented with
self-checks; **unverified** = implemented from general knowledge, flagged
at run time.

## Record envelope (certain)

| Offset | Size | Field |
|---:|---:|---|
| 0 | 6 | record length: decimal characters, right-aligned, length of the rest of the record |
| 6 | 1 | record type: `H`, `T`, `C`, `D`, `A` |
| 7 | ... | record-specific fields |

`total = 6 + length`. Boundaries come only from this length. A non-numeric
indicator, a length of 0 or fewer bytes than declared stop reading with
"OUTPUT IS INCOMPLETE" (exit code 2); nothing after is guessed. Lengths
are at most 999,999, so no allocation can exceed ~1 MB per record.

## H -- header (certain)

| Field | Size | Use |
|---|---:|---|
| IXFHID | 3 | must be `IXF`, otherwise "not a PC/IXF file" |
| IXFHVERS | 4 | `0002`; anything else is read with the 0002 layout and a warning |
| IXFHPROD | 12 | `info.format.product` |
| IXFHDATE | 8 | `yyyymmdd`, reported as stored |
| IXFHTIME | 6 | `hhmmss`, reported as stored |
| IXFHHCNT | 5 | heading record count; checked against 2 + C records (A records before the data allowed) |
| IXFHSBCP | 5 | single-byte code page of the metadata |
| IXFHDBCP | 5 | double-byte code page of the metadata |
| IXFHFIL1 | 2 | reserved |

## T -- table (certain up to IXFTPKNM)

| Field | Size | Use |
|---|---:|---|
| IXFTNAML | 3 | length of the name |
| IXFTNAME | 256 | table name (`table`) |
| IXFTQULL | 3 | length of the qualifier |
| IXFTQUAL | 256 | schema / creator (`schema`) |
| IXFTSRC | 12 | data source |
| IXFTDATA | 1 | data convention, `C`; warning otherwise |
| IXFTFORM | 1 | data format, `M` (machine) |
| IXFTMFRM | 5 | machine format, `PC`; warning otherwise (PC decoding is applied) |
| IXFTLOC | 1 | data location, `I` (internal) |
| IXFTCCNT | 5 | column count; checked against the C records |
| IXFTFIL1 | 2 | reserved |
| IXFTDESC | 30 | description |
| IXFTPKNM | 257 | primary key constraint name (`primaryKeyName`) |
| IXFTDSPC, IXFTISPC, IXFTLSPC | 257 each | reserved; kept as hex (`tableRecord.extra`) only when not blank |

## C -- column (certain up to IXFCNDIM)

Fixed part: 862 bytes after the length indicator.

| Field | Size | Use |
|---|---:|---|
| IXFCNAML | 3 | length of the name |
| IXFCNAME | 256 | column name |
| IXFCNULL | 1 | `Y` nullable (data preceded by a null indicator) / `N` |
| IXFCDEF | 1 | `Y` has a default |
| IXFCSLCT | 1 | `Y` selected; `N` warned |
| IXFCKPOS | 2 | position in the primary key, blank if none |
| IXFCCLAS | 1 | data class (`R` relational) |
| IXFCTYPE | 3 | IXF type code (registry below) |
| IXFCSBCP | 5 | single-byte code page of the column |
| IXFCDBCP | 5 | double-byte code page of the column |
| IXFCLENG | 5 | length; for DECIMAL `PPPSS` (precision, scale); blank for LOBs |
| IXFCDRID | 3 | identifier of the D record holding the column |
| IXFCPOSN | 6 | 1-based position of the column in that D record's IXFDCOLS |
| IXFCDESC | 30 | description |
| IXFCLOBL | 20 | maximum LOB length |
| IXFCUDTL / IXFCUDTN | 3 / 256 | user-defined type name |
| IXFCDEFL / IXFCDEFV | 3 / 254 | default value |
| IXFCREF | 1 | reference type |
| IXFCNDIM | 2 | number of dimensions |
| IXFCDSIZ | variable | dimension sizes (kept as text) |

A short C record keeps whatever fields it has; one without IXFCPOSN
cannot be located and every value of it is `invalid`.

## D -- data (certain)

| Field | Size | Use |
|---|---:|---|
| IXFDRID | 3 | D record identifier within the row: 1, 2, ... |
| IXFDFIL1 | 4 | reserved |
| IXFDCOLS | variable | column data, at most 32,771 bytes (larger ones are counted and fail `verify`) |

**Row assembly.** A row is the D records 1..N, where N is the largest
IXFCDRID of the columns; a record with identifier 1 starts a row, the
record with identifier N ends it. Rows with gaps are emitted with
`_incomplete: true` and their missing columns `invalid`; a continuation
record without a row start, an identifier going backwards, 0 or above N
is skipped with a warning. Row boundaries never depend on record sizes.

Each column is read at IXFCPOSN - 1 in IXFDCOLS of its D record. A
nullable column starts with a 2-byte null indicator: `00 00` value
present, `FF FF` NULL, anything else `invalid`. Every read is bounds-
checked against the D record.

## A -- application (certain envelope; Db2 index record likely)

IXFAPPID (12) then data. Every A record is kept (identifier, offset,
size, subtype letter) and may appear anywhere after the header. Db2
writes `DB2    02.00` followed by a subtype letter; `I` (index) is
decoded with the layout documented in `src/application.rs`, and accepted
only if all lengths are numeric and in range, the column list exactly
fills IXFACNML, starts with `+`/`-` and has IXFACCNT columns, and the
uniqueness rule is `U`, `D` or `P`. Other subtypes are listed, not
decoded.

## Type registry

| Code | Type | D record layout (PC format) | Status |
|---:|---|---|---|
| 384 | DATE | 10 characters `yyyy-mm-dd` (also accepted: `mm/dd/yyyy`, `dd.mm.yyyy`) | certain |
| 388 | TIME | 8 characters `hh.mm.ss` | certain |
| 392 | TIMESTAMP | IXFCLENG characters (26 if blank) `yyyy-mm-dd-hh.mm.ss[.n...]` | certain |
| 404 | BLOB | 4-byte LE length, bytes | certain |
| 408 | CLOB | 4-byte LE length, bytes in the column code page | certain |
| 412 | DBCLOB | 4-byte LE length **in double-byte characters**, then 2 x length bytes | unverified (length unit) |
| 448 | VARCHAR | 2-byte LE length (<= IXFCLENG), bytes | certain |
| 452 | CHAR | IXFCLENG bytes, blank padded | certain |
| 456 | LONG VARCHAR | 2-byte LE length, bytes | certain |
| 464 | VARGRAPHIC | 2-byte LE length in characters, 2 x length bytes | likely |
| 468 | GRAPHIC | 2 x IXFCLENG bytes | likely |
| 472 | LONG VARGRAPHIC | as VARGRAPHIC | likely |
| 480 | FLOAT | IXFCLENG = 4 (REAL) or 8 (DOUBLE), IEEE 754 | byte order **unverified**: integers are little-endian; db2ixf reads floats big-endian. `--float-order auto` decides per column (see below) |
| 484 | DECIMAL | packed decimal, P/2 + 1 bytes, sign nibble C/A/E/F positive, D/B negative | certain |
| 492 | BIGINT | 8 bytes LE | certain |
| 496 | INTEGER | 4 bytes LE | certain |
| 500 | SMALLINT | 2 bytes LE | certain |
| 908 | VARBINARY | 2-byte LE length, bytes | likely |
| 912 | BINARY | IXFCLENG bytes | likely |
| 960 | BLOB location specifier | 2-byte LE length, LLS `file.ext.offset.length/` | likely (LLS syntax certain) |
| 964 | CLOB location specifier | as 960 | likely |
| 968 | DBCLOB location specifier | as 960 | likely |
| 988 | XML | 2-byte LE length, XDS `<XDS FIL='' OFF='' LEN='' SCH='' />` | type code unverified, XDS syntax certain |
| 996 | DECFLOAT | IXFCLENG = 8 or 16, IEEE 754 decimal64/128 DPD, LE | unverified (warned per column) |
| other | -- | IXFCLENG bytes exported as `{"unsupported", "raw"}` | -- |

Character columns with both code pages 0 are FOR BIT DATA (binary).

**FLOAT byte order (`--float-order auto`).** For each FLOAT column, the
first value that is plausible in one byte order only (finite, normal,
magnitude 1e-30..1e30, or 1e-20..1e20 for REAL; zero is plausible both
ways) decides the order for the column. Until then values are read
little-endian; if the decision is big-endian after differing values were
read, a warning says to re-run with `--float-order big`. Values that look
implausible in the decided order but plausible in the other are counted
and warned about. `schema` reports `byteOrder` per column.

## Code pages

CPGID mapping in `src/encoding.rs`. Character data: mixed pairs first
(1208/1200 UTF-8; 943, 932, 897/301, 1041/941 Windows-31J; 954, 895/952
EUC-JP; 949, 1088/951 and 970 Korean; 1386 GBK; 950 and 1114/947 Big5;
1383 GB2312), then single-byte pages (367, 819, ISO 8859-x, DOS 437..869,
Windows 1250..1258 and their 53xx euro CPGIDs, KOI8, Mac Roman).
Graphic data: 1200/13488/17584 UTF-16BE, 1202 UTF-16LE, 301/941
Shift-JIS DBCS, 952/953 EUC-JP, 951/971 Korean, 947 Big5, 1380/1382/1385
GBK. Unknown pages (EBCDIC included) are never mapped to UTF-8: values
stay raw and `--encoding` / `--graphic-encoding` override.

## Fixtures from a real Db2

The tests use synthetic files. To confirm the unverified parts, export
from a Db2 for LUW (11.1 or 11.5; the free Db2 Community Edition
container works) and compare `ixf2json export` with a `SELECT`:

```sql
CREATE TABLE APP.T (
  ID INTEGER NOT NULL PRIMARY KEY, S SMALLINT, B BIGINT,
  D DECIMAL(31,4), R REAL, F DOUBLE, DF16 DECFLOAT(16), DF34 DECFLOAT(34),
  C CHAR(10), V VARCHAR(200), LV CLOB(1M), G GRAPHIC(5), VG VARGRAPHIC(50),
  DB DBCLOB(10K), BIN CHAR(16) FOR BIT DATA, VB VARBINARY(20),
  DT DATE, TM TIME, TS TIMESTAMP, TS12 TIMESTAMP(12),
  BL BLOB(10M), X XML, BO BOOLEAN);
CREATE INDEX APP.T_V ON APP.T (V ASC, DT DESC);
CREATE UNIQUE INDEX APP.T_C ON APP.T (C);
-- rows: values, NULLs, negatives, 0, -0.0, NaN/Infinity (DECFLOAT), 1e300,
-- Japanese text in V/G/VG, 0001-01-01, 24.00.00, a 40 KB CLOB, a PNG BLOB
EXPORT TO t.ixf OF IXF MESSAGES t.msg SELECT * FROM APP.T;
EXPORT TO tl.ixf OF IXF LOBS TO lobs/ MODIFIED BY lobsinfile
  XML TO xml/ MESSAGES tl.msg SELECT * FROM APP.T;
```

Also export a table wider than 32 KB per row (several D records per row),
a database created with `CODESET IBM-943 TERRITORY JP` and one with
`CODESET 1252`. Keep a manifest per fixture (Db2 version, command, DDL,
expected rows) and check the redistribution terms before committing any
file; real exports of client data never go into this repository.

## Threat model

Input files and the files they reference are untrusted:

* **Lengths.** Every length (record indicator, VARCHAR/LOB prefixes, LLS
  and XDS ranges) is validated against the bytes actually present before
  use; arithmetic is checked; no allocation is sized from a file value
  except a record body (<= 999,999 bytes) and a LOB/XML value read into
  memory (<= `--max-lob-size`, 256 MiB by default).
* **No panics.** Decoders return `invalid` values instead of indexing out
  of bounds; the mutation run in `cargo test` exercises corrupted
  envelopes, fields, lengths and truncations.
* **File system.** LLS and XDS file names must be a single plain path
  component (no `/`, `\`, `:`, `..`, NUL, control characters); the opened
  file must canonicalise to a regular file directly inside the resource
  directory, so symbolic links leading elsewhere are refused. Output
  files under `--blobs DIR` are named from sanitised table and column
  names and row numbers only.
* **Content.** Application-record content is never interpreted beyond
  the index layout and never executed; XML is exported as text, not
  parsed (no entity expansion).
* **Recursion.** None; memory is bounded per record and per row.
