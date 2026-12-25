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
generic shell and PowerShell recipes below do not implement these safeguards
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

`fixerupper` is an optional shared migration tool from
[`miyako/fixerupper-cli`](https://github.com/miyako/fixerupper-cli/releases),
not the skills release. See [fixerupper provisioning](#fixerupper-provisioning).

Currently the release provides platform-specific builds of:

* `xmllint`
* `boon` (JSON Schema validator)
* `tool4d-lsp-stdio` (4D LSP bridge for code validation)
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
`/tools/4dcompile-errors/`, `/tools/fixerupper/`), and append any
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
$arch = if ([System.Runtime.InteropServices.RuntimeInformation]::OSArchitecture -eq 'Arm64') { 'arm64' } else { 'x64' }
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

The new archives and `SHA256SUMS` are available only after the updated
skills build-and-release workflow publishes a release. Updating the
skillset alone does not create those assets. Until that release exists,
the installer reports missing assets; it does not silently fall back to
the older upstream universal release. Older skillset revisions can
continue using their original upstream installer.

Use Python 3.9+. macOS also needs Apple's `lipo` (provided by the Command
Line Tools); Windows needs the Evergreen Microsoft Edge WebView2 Runtime.
Run the bundled script from the skillset, passing the **consumer**
repository root, not the `.agents` directory:

```sh
python3 .agents/skills/4dtools/scripts/provision_fourdform.py \
  --repo-root "$PWD"
```

On Windows (PowerShell):

```powershell
python .agents/skills/4dtools/scripts/provision_fourdform.py `
  --repo-root (Get-Location).Path
```

If the skillset is mounted elsewhere, resolve its actual path first.
The script and `release.json` live together under
`skills/4dtools/scripts/` relative to the skillset root.
In a checkout of this skills source repository, the script is at
`4d-skills/skills/4dtools/scripts/provision_fourdform.py`; pass the actual
4D project repository path as `--repo-root`, not the skills checkout.
The source repository does not have an `.agents` submodule.

The source pin is the merged Windows-support revision from
[the upstream change](https://github.com/miyako/4d-form/pull/2).
The CLI version remains `fourdform 0.1.0`.
Supported hosts are macOS **12.0+** and Windows **10+**, arm64 or x64.
The installer selects the matching architecture archive from
the latest stable skills release. macOS archives contain the root
executable `fourdform`; Windows ZIPs contain `fourdform.exe`, companion
Swift/MSVC DLLs, and the WebView2 license notice. Each archive's SHA-256
is read from that release's
`SHA256SUMS`; the installer also checks GitHub asset digests when provided.
The bundled `release.json` records the expected CLI version and platform
mapping, not a separate upstream release. No checksum is guessed or
embedded in these instructions.

The executable embeds the product and shared-library MIT notices.
Run `tools/4dform/fourdform --license` (or
`tools\4dform\fourdform.exe --license` on Windows) to display them.
Windows additionally installs the packaged WebView2 license notice
beside the executable and DLLs; do not copy only the `.exe`.

The script rejects unsupported platforms before any download, selects
the manifest-mapped asset, verifies checksums before extracting the
executable and required companion files, checks the host architecture,
`--version` and the required `--help` options, then installs
the staged, verified payload into `tools/4dform/` (including all Windows companion
files side by side with `tools/4dform/fourdform.exe`).
Files are replaced individually with `os.replace`, executable last,
with rollback on write failure. The whole multi-file set is not
concurrently atomic; `boon` and user files are preserved.
It appends only `/tools/4dform/` to the consumer
`.gitignore` if needed, after existing rules so a later negation cannot
accidentally expose the binary to Git. It does not alter PATH or install inside `.agents`.
A compatible existing installation is reused without downloading; an
incompatible one is retained and reported, and requires `--replace`.
Use `--replace` to reprovision only after the user explicitly approves
replacement of the binary and any differing companion files; the old
installation is retained if verification fails.
A previously installed compatible universal binary can also be reused;
use `--replace` to migrate it to the skills-built release only with that approval.

The skills release workflow **Developer ID signs and notarizes** the
macOS executables, like the other macOS tools. The installer does not strip quarantine, disable
Gatekeeper, re-sign the executable, or silently bypass macOS security.
If macOS blocks execution, report the error and stop; do not claim that
installation succeeded or prescribe an automatic bypass.

Windows ZIPs are **unsigned**; macOS signing and notarization do not
apply to them. Windows requires the Evergreen Microsoft Edge WebView2
Runtime in addition to the packaged DLLs. Report a missing runtime or
launch error rather than claiming successful installation.
Linux is unavailable. Do not select a different platform, compile
automatically, or substitute an HTML output for the requested PNG.

After installation, follow `skills/4dform/SKILL.md` to render a `.4DForm`
path and verify that the output really is PNG. No 4D/tool4d runtime or
startup method is needed.

### 4dcompile-errors provisioning

This tool is published separately from the skills releases by
[`miyako/4d-compile-errors-cli`](https://github.com/miyako/4d-compile-errors-cli).
First reuse a compatible `tools/4dcompile-errors/4dcompile-errors` (or
`.exe`) if it runs. Otherwise inspect the latest release with
`gh release view -R miyako/4d-compile-errors-cli`, select its exact tag,
and download `SHA256SUMS` plus exactly one archive into a new temporary
directory:

```sh
gh release download -R miyako/4d-compile-errors-cli <tag> \
  -p SHA256SUMS -p <archive> -D <temp-dir>
```

The release assets are:

| Platform | Archive | Binary inside |
|---|---|---|
| macOS (Apple silicon or Intel) | `4dcompile-errors-macos-universal.tar.xz` | `4dcompile-errors` (Developer ID signed and notarized) |
| Linux x64 | `4dcompile-errors-linux-x64.tar.gz` | `4dcompile-errors` (unsigned) |
| Linux arm64 | `4dcompile-errors-linux-arm64.tar.gz` | `4dcompile-errors` (unsigned) |
| Windows x64 | `4dcompile-errors-windows-x64.zip` | `4dcompile-errors.exe` (Authenticode signed) |

Verify the archive against the matching line in `SHA256SUMS` **before**
extracting. Compare the complete digest and exact filename. Extract only
the executable into `tools/4dcompile-errors/`, preserve executable
permissions on macOS and Linux, and verify `--version` and `--help`. On
macOS do not strip, alter, or bypass the signature; on Windows do not
replace the signed executable with a local build. Do not install the
Windows x64 asset on Windows arm64, and do not use the x64 Linux archive on
arm64. Do not build the CLI automatically; if no suitable release asset
exists, report the missing asset and stop.

The CLI is read-only and embeds the compiler catalogue. The Rust source,
catalogue updates and release/signing tooling are maintained in
`miyako/4d-compile-errors-cli`; the skills repository does not build or
re-sign it.

### dependencies-cli provisioning

This tool is published separately from the skills releases. First reuse a
compatible `tools/4dcomponents/dependencies-cli` (or `.exe`) if it runs.
Otherwise inspect the latest stable release with
`gh release view -R miyako/dependencies-cli` and select its exact tag and
version. Download that release's `SHA256SUMS` and exactly one archive into
a new temporary directory with `gh release download -R
miyako/dependencies-cli <tag> -p SHA256SUMS -p <archive> -D <temp-dir>`.
Do not install when a release, matching asset, or checksum is missing.

The upstream release workflow names archives as follows (`VERSION` is the
release's Cargo version, without a leading `v`):

| Platform | Archive |
|---|---|
| macOS arm64 or x64 | `dependencies-cli_VERSION_macos_universal.zip` |
| Windows x64 or arm64 | `dependencies-cli_VERSION_windows_x64.zip` or `dependencies-cli_VERSION_windows_arm64.zip` |
| Linux x64 or arm64 | `dependencies-cli_VERSION_linux_x64.tar.gz` or `dependencies-cli_VERSION_linux_arm64.tar.gz` |

Verify the archive against the matching line in `SHA256SUMS` **before**
extracting (for example `shasum -a 256 <archive>` on macOS, `sha256sum
<archive>` on Linux, or `Get-FileHash <archive> -Algorithm SHA256` on
Windows). Compare the complete digest and exact filename, not just a
prefix. Extract only the executable into `tools/4dcomponents/`: the macOS
ZIP contains `package/dependencies-cli`; the Windows ZIP contains
`dependencies-cli.exe` at its root, and the Linux tarball contains
`dependencies-cli` at its root. Preserve executable permissions on Unix;
do not overwrite a working installation. Verify
`--version` and `--help` before use. On macOS do not alter the signed
binary or bypass Gatekeeper.

If there is no suitable release asset, follow the normal failure policy:
report the missing asset and stop; never build automatically. If the user
explicitly requests or approves a source build, clone the upstream repository
to a temporary directory, check out a specific reviewed commit, and run
`cargo build --release --locked` there. Copy the resulting
`target/release/dependencies-cli` (or `.exe`) to the ignored destination
and verify it as above. A local macOS build is not the notarized upstream
release. Do not silently use it as a substitute for a signed distribution.

The upstream project currently describes the CLI as experimental and warns
against production use. Follow [4dcomponents](../4dcomponents/SKILL.md)
for staging, platform limits, and verification.

### macOS and Linux

Historical asset-selection example (not a safe installation recipe): the
tool is `xmllint` for `4dcatalog`; other tools use the destinations in the
table above.

```sh
TOOL=xmllint
DEST_DIR=tools/4dcatalog
OS=$(uname -s)
ARCH=$(uname -m)

# Map to asset naming convention
case "$OS" in
  Darwin) PLATFORM=macos ;;
  Linux)  PLATFORM=linux ;;
  *)      echo "Unsupported OS: $OS" >&2; exit 1 ;;
esac

case "$ARCH" in
  arm64|aarch64) ASSET_ARCH=arm64 ;;
  x86_64)        ASSET_ARCH=x64 ;;
  *)             echo "Unsupported arch: $ARCH" >&2; exit 1 ;;
esac

ASSET_PATTERN="${TOOL}-${PLATFORM}-${ASSET_ARCH}"

# Query the GitHub Releases API for the latest release
DOWNLOAD_URL=$(curl -sL \
  "https://api.github.com/repos/miyako/skills/releases/latest" |
  grep -o "\"browser_download_url\": *\"[^\"]*${ASSET_PATTERN}[^\"]*\"" |
  head -1 |
  sed 's/.*": *"\(.*\)"/\1/')

if [ -z "$DOWNLOAD_URL" ]; then
  echo "No asset matching ${ASSET_PATTERN} found" >&2
  exit 1
fi

# Download and extract
mkdir -p "$DEST_DIR"
TMP_FILE=$(mktemp)
curl -sL "$DOWNLOAD_URL" -o "$TMP_FILE"
tar -xJf "$TMP_FILE" -C "$DEST_DIR/"
rm -f "$TMP_FILE"

# tar.xz preserves Unix permissions including the execute bit,
# so chmod is not needed.

# On macOS, do NOT modify the binary after extraction --
# it is code-signed and notarized; any modification invalidates
# the signature.

# Verify
"$DEST_DIR/${TOOL}" --version
```

For example, the asset variables for `boon` are `TOOL=boon` and
`DEST_DIR=tools/4dform`; the destination for `tool4d-lsp-stdio` is
`DEST_DIR=tools/4dlsp`, and for `4d-language-classic` or
`4d-language-oop` it is
`DEST_DIR=tools/4dlang`. `4d-catalog-diagram` shares `4dcatalog`'s
directory with `xmllint`, so it uses `DEST_DIR=tools/4dcatalog` as
well. `fmp2json` and `fmp2sqlite` both use `DEST_DIR=tools/4dfmp12`.
`jetdb` uses `DEST_DIR=tools/4djetdb`. `dbf2json` uses
`DEST_DIR=tools/4ddbf`. `px2json` uses `DEST_DIR=tools/4dparadox`.
`tps2json` uses `DEST_DIR=tools/4dtps`. `ixf2json` uses
`DEST_DIR=tools/4dixf`. `sqlite2json` uses `DEST_DIR=tools/4dsqlite`.

### Windows (PowerShell)

Historical asset-selection example only; do not execute it as written.

```powershell
$tool = "xmllint"
$destDir = "tools/4dcatalog"
$arch = if ([System.Runtime.InteropServices.RuntimeInformation]::OSArchitecture -eq 'Arm64') { 'arm64' } else { 'x64' }
$pattern = "${tool}-windows-${arch}"

$release = Invoke-RestMethod "https://api.github.com/repos/miyako/skills/releases/latest"
$asset = $release.assets | Where-Object { $_.name -like "*$pattern*" } | Select-Object -First 1

if (-not $asset) {
    Write-Error "No asset matching $pattern found"
    exit 1
}

New-Item -ItemType Directory -Force -Path $destDir | Out-Null
$tmp = [System.IO.Path]::GetTempFileName()
Invoke-WebRequest -Uri $asset.browser_download_url -OutFile $tmp
tar -xJf $tmp -C "$destDir/"
Remove-Item $tmp

# Verify
& "$destDir/${tool}.exe" --version
```

As above, set `$destDir = "tools/4dform"` for `boon`,
`$destDir = "tools/4dlsp"` for `tool4d-lsp-stdio`,
`$destDir = "tools/4dcatalog"` for `4d-catalog-diagram`,
`$destDir = "tools/4dlang"` for `4d-language-classic`/`4d-language-oop`,
or `$destDir = "tools/4dfmp12"` for `fmp2json`/`fmp2sqlite`,
`$destDir = "tools/4djetdb"` for `jetdb`,
`$destDir = "tools/4ddbf"` for `dbf2json`,
`$destDir = "tools/4dparadox"` for `px2json`,
`$destDir = "tools/4dtps"` for `tps2json`, or
`$destDir = "tools/4dixf"` for `ixf2json`, or
`$destDir = "tools/4dsqlite"` for `sqlite2json`. These are destination
examples, not authorization to run the historical recipe.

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

After installation, verify each tool can run:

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

On Windows, append `.exe` and keep `fourdform`'s companion files installed:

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

A successful download is not sufficient. Treat installation as successful
only after the executable can be launched.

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

The explicit upstream source-build option for `dependencies-cli` is the
exception described above; it requires user authorization.

If `curl` is unavailable, report the problem rather than silently switching
to an unrelated package manager.

If the download succeeds but the executable cannot be launched, do not
report the tool as installed.

## Security

Only download tool assets from the selected skills release, including
`fourdform`, except for `dependencies-cli`, which comes from its own
upstream release as described above. The `fourdform` upstream source
repository is not an alternative download source for this procedure.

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
