# Verifying provisioned tools

Load this reference after provisioning the specific tools required by the
current task. Apply the provenance and installation gate in `../SKILL.md`
before executing. These are individual examples, not a batch to run for
every project. A version or help response alone does not establish
provenance or functional correctness.

## macOS and Linux

```sh
tools/4dcatalog/xmllint --version
tools/4dcatalog/4d-catalog-diagram --version
tools/4dform/boon --help
# fourdform: macOS here; Windows below
tools/4dform/fourdform --version
tools/4dform/fourdform --help
tools/4dlsp/tool4d-lsp-stdio --version
tools/4dlang/4d-language-classic --help
tools/4dlang/4d-language-oop --help
tools/4dfmp12/fmp2json --help
tools/4dfmp12/fmp2sqlite --help
tools/4djetdb/jetdb --version
tools/4ddbf/dbf2json --version
tools/4dparadox/px2json --version
tools/4dtps/tps2json --version
tools/4dixf/ixf2json --version
tools/4dsqlite/sqlite2json --version
```

## Windows

Append `.exe` and keep `fourdform`'s companion files installed:

```powershell
& tools\4dcatalog\xmllint.exe --version
& tools\4dcatalog\4d-catalog-diagram.exe --version
& tools\4dform\boon.exe --help
& tools\4dform\fourdform.exe --version
& tools\4dform\fourdform.exe --help
& tools\4dlsp\tool4d-lsp-stdio.exe --version
& tools\4dlang\4d-language-classic.exe --help
& tools\4dlang\4d-language-oop.exe --help
& tools\4dfmp12\fmp2json.exe --help
& tools\4dfmp12\fmp2sqlite.exe --help
& tools\4djetdb\jetdb.exe --version
& tools\4ddbf\dbf2json.exe --version
& tools\4dparadox\px2json.exe --version
& tools\4dtps\tps2json.exe --version
& tools\4dixf\ixf2json.exe --version
& tools\4dsqlite\sqlite2json.exe --version
```
