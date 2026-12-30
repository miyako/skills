---
name: 4dtools
description: >
  Download and provision the platform-specific command-line tools required by
  the 4D development skills. Use when a required tool is not available
  locally, or when the skillset needs to initialize its bundled tools.
---

# 4D Tools

## Purpose

This skill provisions the external command-line tools used by the 4D
development skills.

**Installation safety:** reuse a compatible installation. Before installing,
verify the selected release archive against its matching published checksum,
inspect its member paths and types, and stage it in a new disposable
directory. Do not follow archive links outside that directory or overwrite
a differing existing file without the user's explicit approval. If safe
verification or collision-free installation is unavailable, stop and report
the limitation. The historical
generic shell and PowerShell recipes in the linked reference do not implement these safeguards
and must not be executed as written; prefer the verified per-tool installers
where available only after confirming they meet the same gate. The
`fourdform` installer refuses differing companion files by default.
Treat `--replace` as requiring explicit user approval for every differing
file it would replace.

Most tools are distributed as GitHub Release assets from:

`https://github.com/miyako/skills/releases/latest`

`dependencies-cli` is an exception: obtain its assets from
[`miyako/dependencies-cli`](https://github.com/miyako/dependencies-cli/releases),
not the skills release.

`4dcompile-errors` is also an exception: obtain its release assets from
[`miyako/4d-compile-errors-cli`](https://github.com/miyako/4d-compile-errors-cli/releases),
not the skills release.

`tool4d-lsp-stdio` is also an exception: obtain its release assets from
[`miyako/tool4d-lsp-stdio`](https://github.com/miyako/tool4d-lsp-stdio/releases),
not the skills release.

`4dref` is an optional shared reference and query tool from
[`miyako/4dref`](https://github.com/miyako/4dref/releases/tag/v1.1.0),
not the skills release. Its pinned installer, platform scope and evidence
limits are documented in [4dref provisioning](references/tool-provisioning.md#4dref).

`fixerupper` is an optional shared migration tool from
[`miyako/fixerupper-cli`](https://github.com/miyako/fixerupper-cli/releases),
not the skills release. See [fixerupper provisioning](#fixerupper-provisioning).

See the [tool catalog](references/tool-catalog.md) for capability and platform summaries.

Currently the release provides platform-specific builds of:

* `xmllint`
* `boon` (JSON Schema validator)
* `4d-language-classic` (natural-language lookup service for 4D classic-language commands)
* `4d-language-oop` (natural-language lookup service for the 4D object (OOP) language class reference)
* `4d-catalog-diagram` (renders a 4D catalog as an interactive HTML diagram, SVG, or PNG)
* `fourdform` (standalone `.4DForm` PNG previews; macOS 12+ and Windows 10+)
* `fmp2json` / `fmp2sqlite` (FileMaker `.fmp12` table/record dumps; macOS
  and Linux arm64/x64, Windows x64)
* `jetdb` (Microsoft Access `.mdb`/`.accdb` reader; macOS and Linux
  arm64/x64, Windows x64)
* `dbf2json` (dBase / FoxPro / Visual FoxPro `.dbf` reader; macOS and
  Linux arm64/x64, Windows x64)
* `px2json` (Borland Paradox `.DB`/`.MB` reader; macOS and Linux
  arm64/x64, Windows x64)
* `tps2json` (Clarion TopSpeed `.tps` reader; macOS and Linux arm64/x64,
  Windows x64)
* `ixf2json` (IBM PC/IXF `.ixf` reader, Db2 `EXPORT ... OF IXF`; macOS
  and Linux arm64/x64, Windows x64)
* `sqlite2json` (SQLite 3 database reader; macOS and Linux arm64/x64,
  Windows x64)
* `4dcompile-errors` (4D compiler diagnostic lookup and statement context;
  macOS universal, Linux x64/arm64 and Windows x64 releases published
  separately by `miyako/4d-compile-errors-cli`)
* `4dref` (versioned 4D Form schema and Catalog DTD queries, read-only
  non-authoritative `.4DSettings` lookup, deterministic geometry, and
  optional language-reference adapters; macOS universal, Windows x64 and
  Linux x64/arm64, published separately by `miyako/4dref`)
* `4d-debugger` (DAP bridge to the 4D debugger: launch/attach,
  breakpoints, stop inspection, evaluate, stepping; macOS universal,
  Linux x64/arm64 and Windows x64, published separately by
  `miyako/tool4d-dap-stdio`)

`jetdb` is built from the pinned `vendor/jetdb` submodule (upstream
`dominion525/jetdb`, pure Rust, no C dependencies) with `cargo build
--release -p jetdb-cli`, so the released binaries are self-contained.
Windows builds use the `x86_64-pc-windows-msvc` target; ARM64 Windows is
not built.

`dbf2json` is not a submodule: its source lives in this repository under
`vendor/dbf2json` (a Rust crate built on the `dbase` crate from
crates.io) and is built with `cargo build --release --locked` against the
committed `Cargo.lock`. Like `jetdb` it is pure Rust with no C
dependencies, Windows builds use the `x86_64-pc-windows-msvc` target, and
ARM64 Windows is not built.

`px2json` is maintained the same way, under `vendor/px2json` (a Rust crate
with no C dependencies), and built with `cargo build --release --locked`
against its committed `Cargo.lock`; the same platforms are built.

`tps2json` is built the same way from `vendor/tps2json` (a Rust crate
with an in-tree TopSpeed parser; no submodule, no C dependencies,
`cargo build --release --locked`; the same platforms are built as for
`px2json`).

`ixf2json` is built the same way from `vendor/ixf2json` (a Rust crate
with an in-tree PC/IXF parser; no submodule, no C dependencies,
`cargo build --release --locked`; the same platforms are built as for
`px2json`).

`sqlite2json` is built the same way from `vendor/sqlite2json` (a Rust
crate; `cargo build --release --locked`; the same platforms are built as
for `px2json`). It compiles
the SQLite amalgamation bundled by the `rusqlite` crate into the binary,
so it needs a C compiler to build but no system `libsqlite3` to run.

`fourdform` is built from the pinned `vendor/4d-form` submodule in the
same release workflow as the other tools. Its executable remains
`fourdform`; `_fourdform-macos` is the workflow job ID, not a binary name.
Windows builds use upstream `scripts/build-windows.ps1`. Use its
dedicated verified installer below; Linux is unavailable.

`fmp2json` and `fmp2sqlite` are built from the pinned `vendor/fmptools`
submodule (upstream `evanmiller/fmptools`, static yajl/sqlite3/iconv), so
the released binaries are self-contained. Windows builds use the MSYS2
MinGW-w64 toolchain and are x64-only.

> **Release status:** `v0.1.0` shipped without the `fmp2json` /
> `fmp2sqlite` assets (verified 2026-12-01); releases since `v0.1.1` carry
> them, the other tools listed above and a `SHA256SUMS` manifest. The
> check is cheap, so keep it -- confirm asset presence before provisioning:
>
> ```sh
> curl -s https://api.github.com/repos/miyako/skills/releases/latest \
>   | grep -o '"name": "[^"]*fmp2[^"]*"'
> ```
>
> Unauthenticated `curl` to `api.github.com` rate-limits quickly (HTTP
> 403) and `provision_fourdform.py` fails with `HTTP Error 403: rate
> limit exceeded` before it downloads anything. When that happens,
> use an authenticated client to obtain the exact release archive and its
> `SHA256SUMS`, then apply the installation safety gate above. The historical
> example below illustrates asset naming only and must not be executed as
> written (with no tag, `gh release download` fetches the latest release):
>
> ```sh
> gh release download -R miyako/skills \
>   -p "fourdform-macos-arm64.tar.xz" -O /tmp/fourdform.tar.xz
> tar xf /tmp/fourdform.tar.xz -C tools/4dform/
> ```

These tools are implementation dependencies of the 4D skills. They are not
themselves 4D skills.

`xsltproc` is also built and published as a release asset (a byproduct of
the same `libxml2`/`libxslt` build that produces `xmllint`), but no
current skill consumes it, so it is intentionally not provisioned or
referenced below. Add it here once a skill actually needs it.

## Installation Location

Downloaded tools must be placed under the `tools/` directory at the root
of the repository being worked on (the repo that contains the 4D
project), not inside the skills repository itself.

Tools used by one skill are installed into a subdirectory named after that
skill. A tool genuinely shared by multiple skills is installed under its own
directory directly under `tools/`, instead of duplicating it per consumer.

| Tool | Destination | Used by |
|------|-------------|---------|
| `xmllint` | `tools/4dcatalog/` | `4dcatalog` only |
| `boon` | `tools/4dform/` | `4dform` only |
| `tool4d-lsp-stdio` | `tools/4dlsp/` | `4dlsp` only |
| `4d-language-classic` | `tools/4dlang/` | `4dlang` only |
| `4d-language-oop` | `tools/4dlang/` | `4dlang` only |
| `4d-catalog-diagram` | `tools/4dcatalog/` | `4dcatalog` only |
| `fourdform` | `tools/4dform/` | `4dform` only; macOS 12+ or Windows 10+ |
| `fmp2json` | `tools/4dfmp12/` | `4dfmp12` only; macOS/Linux arm64+x64, Windows x64 |
| `fmp2sqlite` | `tools/4dfmp12/` | `4dfmp12` only; macOS/Linux arm64+x64, Windows x64 |
| `jetdb` | `tools/4djetdb/` | `4djetdb` only; macOS/Linux arm64+x64, Windows x64 |
| `dbf2json` | `tools/4ddbf/` | `4ddbf` only; macOS/Linux arm64+x64, Windows x64 |
| `px2json` | `tools/4dparadox/` | `4dparadox` only; macOS/Linux arm64+x64, Windows x64 |
| `tps2json` | `tools/4dtps/` | `4dtps` only; macOS/Linux arm64+x64, Windows x64 |
| `ixf2json` | `tools/4dixf/` | `4dixf` only; macOS/Linux arm64+x64, Windows x64 |
| `sqlite2json` | `tools/4dsqlite/` | `4dsqlite` only; macOS/Linux arm64+x64, Windows x64 |
| `dependencies-cli` | `tools/4dcomponents/` | `4dcomponents`; macOS/Windows, Linux layout experimental |
| `4dcompile-errors` | `tools/4dcompile-errors/` | `4dcompile-errors` only; macOS universal, Linux x64/arm64, Windows x64 |
| `4dref` | `tools/4dref/` | `4dform`, `4dcatalog`, `4dsettings`, and optionally `4dlang`; macOS universal, Windows x64, Linux x64/arm64 |
| `fixerupper` | `tools/fixerupper/` | conversion and related migration skills; macOS universal, Linux x64, Windows x64 |

`4d-language-classic` and `4d-language-oop` are natural-language lookup
tools for the two 4D language subsets and are consumed together by the
single `4dlang` skill (see `skills/4dlang/SKILL.md`), so they share one
destination directory. An earlier revision installed `4d-language-classic`
into `tools/4dlsp/`; reprovision it into `tools/4dlang/`.

```
<working-repo>/
  tools/
    4dcatalog/
      xmllint                  (or xmllint.exe on Windows)
      4d-catalog-diagram       (or 4d-catalog-diagram.exe on Windows)
    4dform/
      boon                     (or boon.exe on Windows)
      fourdform                (macOS arm64 or x64)
      fourdform.exe            (Windows arm64 or x64, with companion DLLs
                                and WebView2 license notice side by side)
    4dlsp/
      tool4d-lsp-stdio         (or tool4d-lsp-stdio.exe on Windows)
    4dlang/
      4d-language-classic      (or 4d-language-classic.exe on Windows)
      4d-language-oop          (or 4d-language-oop.exe on Windows)
    4dfmp12/
      fmp2json                 (or fmp2json.exe on Windows)
      fmp2sqlite               (or fmp2sqlite.exe on Windows)
    4djetdb/
      jetdb                    (or jetdb.exe on Windows)
    4ddbf/
      dbf2json                 (or dbf2json.exe on Windows)
    4dparadox/
      px2json                  (or px2json.exe on Windows)
    4dtps/
      tps2json                 (or tps2json.exe on Windows)
    4dixf/
      ixf2json                 (or ixf2json.exe on Windows)
    4dsqlite/
      sqlite2json              (or sqlite2json.exe on Windows)
    4dcompile-errors/
      4dcompile-errors         (macOS universal or Linux x64/arm64)
      4dcompile-errors.exe     (Windows x64)
    4dref/
      4dref                    (macOS universal)
      4dref.exe                (Windows x64)
    fixerupper/
      bin/fixerupper           (macOS universal or Linux x64)
      bin/fixerupper.exe       (Windows x64)
      LICENSE, THIRD_PARTY_LICENSE, licenses/
  Project/
    ...
```

Do not install them globally and do not modify the user's PATH.

Before downloading, confirm the working repo's `.gitignore` ignores the
destination directory of each tool you provision (`/tools/4dcatalog/`,
`/tools/4dform/`, `/tools/4dlsp/`, `/tools/4dlang/`,
`/tools/4dcompile-errors/`, `/tools/4dref/`, `/tools/fixerupper/`), and append any
missing entry without disturbing existing ones. (`/tools/4dcli/` holds
tool4d, which this skill does not provision; `4dcli` installs it there --
see "Obtaining tool4d" in `skills/4dcli/SKILL.md`.) The canonical list is in the ".gitignore" section of
`skills/4dproject/SKILL.md`. Do **not** ignore the whole `tools/` folder:
some repositories commit their own scripts there. A provisioned binary
that slips under GitHub's 100 MB per-file limit is accepted and
permanently bloats the repository rather than being rejected.

## fixerupper provisioning

The separately published [v0.1.0 release](https://github.com/miyako/fixerupper-cli/releases/tag/v0.1.0)
contains the following ZIPs and `SHA256SUMS`. Select an exact matching
platform; no Linux ARM64 or Windows ARM64 asset is supplied for this version.

| Asset | SHA-256 |
|---|---|
| `fixerupper-v0.1.0-universal-apple-darwin.zip` | `26168bf14c1c30d03abdb35b8f9c0ae29b2985531a8588ad87729f7bfce257f6` |
| `fixerupper-v0.1.0-x86_64-pc-windows-msvc.zip` | `92293beffc4ccbc3222fc875ef166feea9d11f23085fbbe1b48ff01ad08e4437` |
| `fixerupper-v0.1.0-x86_64-unknown-linux-gnu.zip` | `85933cfabbdf1ac3a9030b6a77bef1a9a77f02cd6a8fc59378eed1e48e54ef3f` |

Reuse a compatible existing executable; installation is optional. Otherwise
apply the installation safety gate above, including the matching manifest and
the expected digest in this table. A matching checksum identifies bytes, not
the publisher: verify applicable platform signatures against the expected
publisher as well. Do not bypass platform security checks.
Reject absolute or escaping paths, links, special files, duplicate or
platform-colliding names and unsafe Windows paths before extraction. Preserve
the archive's executable and accompanying license notices, including
`LICENSE`, `THIRD_PARTY_LICENSE` and `licenses/`, together under
`tools/fixerupper/`. Do not re-sign or strip the binary, overwrite an
existing installation, install globally or modify PATH. Confirm the
executable's `--version` after a safe installation. No general installer in
this skill implements all these checks; stop if they cannot be performed.

The release workflow reported signed macOS and Windows builds and an
accepted macOS notarization submission. This is not a substitute for checking
the downloaded artifact's signature and applicable notarization status.
For supported operations and review gates, see
[4dconversion's fixerupper reference](../4dconversion/references/fixerupper-cli.md).

## Safe data-reader exports

Reader examples can write or truncate files through `-o`, directory exports
or shell redirection. Preserve the authorized source and prior outputs. Run
write examples in a new private scratch directory with absent output paths;
do not overwrite existing files or publish sensitive data without permission.
Set `PROJECT_ROOT` to the absolute consumer repository path and use absolute
paths for installed tools and authorized inputs when working from scratch.
Replace relative example input paths with actual authorized paths. Stop on
failures and inspect outputs before treating them as complete.

## Platform Detection

Detect the operating system and CPU architecture before downloading.

On macOS and Linux:

```sh
OS=$(uname -s)     # Darwin or Linux
ARCH=$(uname -m)   # arm64 or x86_64
```

Map to asset name components:

| `uname -s` | `uname -m` | Asset pattern |
|-------------|------------|---------------|
| `Darwin` | `arm64` | `*-macos-arm64.tar.xz` |
| `Darwin` | `x86_64` | `*-macos-x64.tar.xz` |
| `Linux` | `aarch64` | `*-linux-arm64.tar.xz` |
| `Linux` | `x86_64` | `*-linux-x64.tar.xz` |

On Windows (PowerShell):

```powershell
$arch = switch ([System.Runtime.InteropServices.RuntimeInformation]::OSArchitecture.ToString()) {
  'Arm64' { 'arm64' }
  'X64' { 'x64' }
  default { throw "Unsupported Windows architecture" }
}
```

| Architecture | Asset pattern |
|-------------|---------------|
| `x64` | `*-windows-x64.tar.xz` |
| `arm64` | `*-windows-arm64.tar.xz` |

Do not assume that the operating system alone identifies the correct asset.

`fourdform` uses `fourdform-macos-arm64.tar.xz` or
`fourdform-macos-x64.tar.xz` on macOS, but **ZIP** archives on Windows:
`fourdform-windows-x64.zip` or `fourdform-windows-arm64.zip`.
There is no Linux asset for it. Use its dedicated installer rather than
the generic `tar.xz` recipes.

## Download and Install Procedure

### fourdform -- skills release, macOS and Windows arm64/x64

Follow [fourdform provisioning](references/tool-provisioning.md#fourdform) for its dedicated installer, platform prerequisites and replacement gate.

### 4dcompile-errors provisioning

Follow [4dcompile-errors provisioning](references/tool-provisioning.md#4dcompile-errors) for its separately published assets and verification.

### 4d-debugger provisioning

Follow [4d-debugger provisioning](references/tool-provisioning.md#4d-debugger) for its separately published assets and verification.

### dependencies-cli provisioning

Follow [dependencies-cli provisioning](references/tool-provisioning.md#dependencies-cli) for its separately published assets and experimental-use constraints.

### tool4d-lsp-stdio provisioning

Follow [tool4d-lsp-stdio provisioning](references/tool-provisioning.md#tool4d-lsp-stdio) for its separately published assets and verification.

### macOS and Linux

The [historical Unix recipe](references/historical-recipes.md#macos-and-linux) illustrates asset naming only and must not be executed as written.

### Windows (PowerShell)

The [historical Windows recipe](references/historical-recipes.md#windows-powershell) illustrates asset naming only and must not be executed as written.

## Provisioning Multiple Tools

Apply the installation safety gate to each required tool. Do not batch-download
tools that are not needed by the current operation.

Common sets:

- 4dcatalog needs: `xmllint` (`tools/4dcatalog/xmllint`) for validation, and
  `4d-catalog-diagram` (`tools/4dcatalog/4d-catalog-diagram`) only when the
  user asks to see or diagram the schema. Validation is far more common than
  visualisation, so do not provision the diagram tool pre-emptively.
- 4dform needs: `boon` (`tools/4dform/boon`) for validation, and `fourdform`
  (`tools/4dform/fourdform` on macOS 12+, or
  `tools/4dform/fourdform.exe` on Windows 10+, arm64 or x64) for standalone
  PNG previews; Windows also needs the Evergreen WebView2 Runtime
- 4dlsp needs: `tool4d-lsp-stdio` (`tools/4dlsp/tool4d-lsp-stdio`,
  all platforms), plus a tool4d it can drive (obtained via `4dcli`, not
  this skill)
- 4dlang needs: `4d-language-classic` (`tools/4dlang/4d-language-classic`,
  all platforms) and `4d-language-oop`
  (`tools/4dlang/4d-language-oop`, all platforms)
- `4dform` and `4dcatalog` can use the optional shared `4dref`
  (`tools/4dref/4dref` on macOS or `tools/4dref/4dref.exe` on Windows);
  `4dlang` can use it as an optional combined adapter when its existing
  language backends are explicitly configured. Do not provision it unless
  one of those capabilities is needed.
- 4dfmp12 needs: `fmp2json` (`tools/4dfmp12/fmp2json`, all platforms) and
  optionally `fmp2sqlite` (`tools/4dfmp12/fmp2sqlite`) when ad-hoc SQL
  queries against the extracted records are useful. Provision these only
  when a FileMaker source file is actually present in the project.
- 4djetdb needs: `jetdb` (`tools/4djetdb/jetdb`, all platforms). One
  binary covers every subcommand (tables, schema, export, queries, vba,
  form, macro, prop). Provision it only when an Access `.mdb`/`.accdb`
  file is actually present in the project.
- 4ddbf needs: `dbf2json` (`tools/4ddbf/dbf2json`, all platforms). One
  binary covers every subcommand (info, schema, export, dump, dbc,
  index). Provision it only when `.dbf` (dBase, Clipper, FoxPro, Visual
  FoxPro) files are actually present in the project.
- 4dparadox needs: `px2json` (`tools/4dparadox/px2json`, all platforms).
  One binary covers every subcommand (info, schema, export, dump,
  verify). Provision it only when Paradox `.DB` files are actually
  present in the project.
- 4dtps needs: `tps2json` (`tools/4dtps/tps2json`, all platforms). One
  binary covers every subcommand (info, tables, schema, export, dump,
  verify, inspect). Provision it only when Clarion TopSpeed `.tps` files
  are actually present in the project.
- 4dixf needs: `ixf2json` (`tools/4dixf/ixf2json`, all platforms). One
  binary covers every subcommand (info, schema, export, dump, verify,
  records). Provision it only when IBM PC/IXF `.ixf` files are actually
  present in the project.
- 4dsqlite needs: `sqlite2json` (`tools/4dsqlite/sqlite2json`, all
  platforms). One binary covers every subcommand (info, schema, export,
  dump, profile, verify, scan). Provision it only when SQLite database
  files are actually present in the project.

## Verification

After installation, verify only the required tools actually installed for
the current task. Apply the provenance and installation gate before
executing; see `references/tool-verification.md` for platform-specific
commands. On Windows, keep `fourdform`'s companion files installed.

A successful download is not sufficient. Treat installation as successful
only after the executable can be launched; a version or help response alone
does not establish provenance or functional correctness.

## Existing Tools

Before downloading, check whether the required tool is already available
on the host:

```sh
command -v xmllint >/dev/null 2>&1 && xmllint --version
```

If the system tool is acceptable for the current operation, it may be used
instead of downloading another copy.

If the 4D skill requires the known bundled version, use the copy at its
destination under `tools/` (see the destination table above) after
provisioning it.

Do not overwrite a working bundled executable unnecessarily.

## Failure Handling

If no release asset matches the current platform and architecture:

* do not download a different architecture;
* do not attempt to compile the tool automatically;
* report the detected platform and architecture;
* report the available matching information when possible;
* stop with a clear error.

An explicitly user-authorized source build may follow the applicable
per-tool guidance with reviewed source, an isolated build and the same
installation safety gate. Never silently substitute a local build for a
signed or notarized release. The `dependencies-cli` option is described above.

If `curl` is unavailable, report the problem rather than silently switching
to an unrelated package manager.

If the download succeeds but the executable cannot be launched, do not
report the tool as installed.

## Security

Download assets only from the selected skills release, including
`fourdform`, or from the documented separate releases for
`dependencies-cli`, `4dcompile-errors`, `4dref`, `fixerupper` and
`tool4d-lsp-stdio`. The
`fourdform` upstream source repository is not an alternative download
source for this procedure.

Do not execute arbitrary files downloaded from other URLs.

When the release provides checksums or GitHub asset digests, verify the
download before installing it.

Use a temporary file for downloads and install only after verification.

## Use by Other Skills

Other 4D skills should not contain their own download logic. They reference
this skill when a tool is unavailable.

The dependency relationships are:

```
4dcatalog --> xmllint             --> 4dtools provisions tools/4dcatalog/xmllint
4dcatalog --> 4d-catalog-diagram  --> 4dtools provisions tools/4dcatalog/4d-catalog-diagram
4dform    --> boon                --> 4dtools provisions tools/4dform/boon
4dform    --> fourdform           --> 4dtools provisions tools/4dform/fourdform (macOS) or fourdform.exe + companions (Windows)
4dlsp     --> tool4d-lsp-stdio    --> 4dtools provisions tools/4dlsp/tool4d-lsp-stdio
4dlang    --> 4d-language-classic --> 4dtools provisions tools/4dlang/4d-language-classic
4dlang    --> 4d-language-oop     --> 4dtools provisions tools/4dlang/4d-language-oop
4dform    --> 4dref               --> 4dtools provisions tools/4dref/4dref (optional schema queries/geometry)
4dcatalog --> 4dref               --> 4dtools provisions tools/4dref/4dref (optional DTD queries)
4dsettings --> 4dref              --> 4dtools provisions tools/4dref/4dref (optional caller-file settings lookup)
4dlang    --> 4dref               --> 4dtools provisions tools/4dref/4dref (optional configured language adapters)
4dfmp12   --> fmp2json/fmp2sqlite --> 4dtools provisions tools/4dfmp12/
4djetdb   --> jetdb               --> 4dtools provisions tools/4djetdb/jetdb
4ddbf     --> dbf2json            --> 4dtools provisions tools/4ddbf/dbf2json
4dparadox --> px2json             --> 4dtools provisions tools/4dparadox/px2json
4dtps     --> tps2json            --> 4dtools provisions tools/4dtps/tps2json
4dixf     --> ixf2json            --> 4dtools provisions tools/4dixf/ixf2json
4dsqlite  --> sqlite2json         --> 4dtools provisions tools/4dsqlite/sqlite2json
4dcomponents --> dependencies-cli --> 4dtools provisions tools/4dcomponents/dependencies-cli
```

The individual 4D skills should concentrate on 4D-specific behavior,
schemas, validation rules, and workflows rather than duplicating tool
installation logic.
