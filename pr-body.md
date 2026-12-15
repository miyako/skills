Findings from a second review pass on the FMP_Membership port (Claris FileMaker sample 0094 「会員管理」 → 4D 21 R5 project mode, ORDA + project forms), verified on tool4d 21R5 (build 100227) with headless `Test_all`, `check-syntax`, `Compile project`, boon schema validation and a temporary `_Probe.4dm` runtime oracle. Distributed to the owning skills:

## 4dlang pitfalls

- `String(Null; "###,###,##0")` returns the literal `"null"`, same as `String(Null)` — every display-formatted column fed by a nullable numeric needs a `#Null` guard. The two Null shapes differ: attribute access *through* a Null entity relation (`$member.plan.planName`) evaluated to `""` while `String()` of a Null scalar gave `"null"`.
- Ported/JSON text mixes CR/LF/CRLF: `Char(Carriage return)` misses `Char(10)`, so flatten both before single-line display or print fields.

## 4dorda

- **Attribute drift fails at run time, not compile time**: `$e.createdStamp:=...` on a table without that field raises -10729 while `validate`, `check-syntax` and `Compile project` all stay clean — a newsletter save method passed every gate and would have failed on first use. When a GUI save fails while tests are green, diff written attributes against the catalog.

## 4dform

- `"droppable": true` on an input is a dead key (validates clean, ignored at runtime); the real property is `"dropping"`, and automatic picture drag & drop needs no opt-in.
- A *wired* object method's body still never runs under `FORM LOAD`/headless tests — keep write logic in project methods the suite can call.

## 4dstartup

- Derived lists/counts must be rebuilt at **each** `DIALOG(...; *)` return point, not only at load — plan member counts were stale after member edits.

## 4dlsp

- New "Runtime semantics the compiler cannot check" note: the temporary `_Probe.4dm` + `--startup-method` + `--create-data` headless run as a cheap oracle for Null semantics the compiler cannot settle.
