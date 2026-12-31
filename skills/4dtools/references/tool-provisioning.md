# Individual Tool Provisioning

## 4dref

`4dref` v1.1.0 is an optional shared CLI from
[`miyako/4dref`](https://github.com/miyako/4dref/releases/tag/v1.1.0).
Its pinned release manifest and offline-testable installer live together
under `skills/4dtools/scripts/`. Use Python 3.9+ and run the installer
from the consumer repository root:

```sh
python3 .agents/skills/4dtools/scripts/provision_4dref.py \
  --repo-root "$PWD"
```

In a skills source checkout, use
`4d-skills/skills/4dtools/scripts/provision_4dref.py` and pass the
consumer 4D repository as `--repo-root`. PowerShell uses `python` and the
same arguments (for example, `--repo-root (Get-Location).Path`).

The installer selects the matching macOS universal, Windows x64, Linux x64
or Linux arm64 release, checks the exact published `v1.1.0` release, GitHub
asset digests when provided, the pinned `SHA256SUMS` digest and archive
entry, and each packaged file against its pinned digest. It rejects
unsupported platforms, unsafe archive entries and unapproved file
collisions. It preserves the release license, README, support document,
package manifest and any signing evidence, and writes a local
`release-provenance.json`. macOS installation also verifies the Developer
ID signature and pinned team identity. Windows installation uses native
PowerShell Authenticode verification and checks the pinned signer. Linux
archives are unsigned. All platforms run `version`, `--help` and required
`doctor` checks before installation. No source-build or latest-release
fallback is provided. A differing existing installation is retained; use
`--replace` only after explicitly approving the changed files.

The release embeds the Form JSON Schema and Catalog DTD snapshot dated
`2026-12-25`, sourced from `miyako/skills` commit
`d58e1e6f5bbea9f93bca7d31f6d741b49011ca72`. The pinned schema and DTD
digests were checked against this repository's canonical files. This is a
versioned reference snapshot, not proof that a particular 4D runtime accepts
an artifact. It contains no authoritative compatibility registry: absent
records must remain **UNKNOWN**. Language lookup is optional and requires
explicitly configured `4DREF_LANGUAGE_CLASSIC` and/or
`4DREF_LANGUAGE_OOP` backend paths; the release does not bundle or replace
the canonical language corpora. macOS is Developer ID signed and notarized;
Windows Authenticode verification is performed by the installer but has not
been exercised on this macOS host. Linux archives are unsigned; provenance
is checked against the pinned GitHub release digests and package hashes.

## fourdform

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

## 4dcompile-errors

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

## 4d-debugger

This tool is published separately from the skills releases by
[`miyako/tool4d-dap-stdio`](https://github.com/miyako/tool4d-dap-stdio).
First reuse a compatible `tools/4d-debugger/4d-debugger` (or `.exe`) if
it runs. Otherwise inspect the latest release with
`gh release view -R miyako/tool4d-dap-stdio`, select its exact tag, and
download `SHA256SUMS` plus exactly one archive into a new temporary
directory:

```sh
gh release download -R miyako/tool4d-dap-stdio <tag> \
  -p SHA256SUMS -p <archive> -D <temp-dir>
```

The release assets are:

| Platform | Archive | Binary inside |
|---|---|---|
| macOS (Apple silicon or Intel) | `4d-debugger-macos-universal.tar.xz` | `4d-debugger` (Developer ID signed and notarized) |
| Linux x64 | `4d-debugger-linux-x64.tar.gz` | `4d-debugger` (unsigned) |
| Linux arm64 | `4d-debugger-linux-arm64.tar.gz` | `4d-debugger` (unsigned) |
| Windows x64 | `4d-debugger-windows-x64.zip` | `4d-debugger.exe` (Authenticode signed) |

Verify the archive against the matching line in `SHA256SUMS` **before**
extracting. Compare the complete digest and exact filename. Extract only
the executable into `tools/4d-debugger/`, preserve executable
permissions on macOS and Linux, and verify `version` and `--help`. On
macOS do not strip, alter, or bypass the signature; on Windows do not
replace the signed executable with a local build. Do not install the
Windows x64 asset on Windows arm64, and do not use the x64 Linux archive
on arm64. Do not build the CLI automatically; if no suitable release
asset exists, report the missing asset and stop.

`4d-debugger` is a client-side bridge: it attaches to or launches a 4D
executable that already provides the debugger endpoint: 4D Server with
`--dap`, minimum 4D 20 R8. `tool4d` opened no debugger port on 21.3, 21 R4
or 21 R5, and the full 4D application is untested. It does not install or
modify 4D itself. The Rust source, protocol documentation and
release/signing tooling are maintained in `miyako/tool4d-dap-stdio`;
the skills repository does not build or re-sign it.

## dependencies-cli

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
against production use. Follow [4dcomponents](../../4dcomponents/SKILL.md)
for staging, platform limits, and verification.

## tool4d-lsp-stdio

This tool is published separately from the skills releases by
[`miyako/tool4d-lsp-stdio`](https://github.com/miyako/tool4d-lsp-stdio).
First reuse a compatible `tools/4dlsp/tool4d-lsp-stdio` (or `.exe`) if it
runs. Otherwise inspect the latest release with
`gh release view -R miyako/tool4d-lsp-stdio`, select its exact tag,
and download `SHA256SUMS` plus exactly one archive into a new temporary
directory:

```sh
gh release download -R miyako/tool4d-lsp-stdio <tag> \
  -p SHA256SUMS -p <archive> -D <temp-dir>
```

The release assets are:

| Platform | Archive | Binary inside |
|---|---|---|
| macOS arm64 or x64 | `tool4d-lsp-stdio-macos-arm64.tar.xz` or `tool4d-lsp-stdio-macos-x64.tar.xz` | `tool4d-lsp-stdio` (Developer ID signed and notarized) |
| Linux arm64 or x64 | `tool4d-lsp-stdio-linux-arm64.tar.xz` or `tool4d-lsp-stdio-linux-x64.tar.xz` | `tool4d-lsp-stdio` (unsigned) |
| Windows arm64 or x64 | `tool4d-lsp-stdio-windows-arm64.tar.xz` or `tool4d-lsp-stdio-windows-x64.tar.xz` | `tool4d-lsp-stdio.exe` (Authenticode signed) |

Verify the archive against the matching line in `SHA256SUMS` **before**
extracting (for example `shasum -a 256 <archive>` on macOS, `sha256sum
<archive>` on Linux, or `Get-FileHash <archive> -Algorithm SHA256` on
Windows). Compare the complete digest and exact filename, not just a
prefix. Extract only the executable into `tools/4dlsp/`, preserve
executable permissions on Unix, and verify `--version` and `--help`
before use. On macOS do not strip, alter, or bypass the signature; on
Windows do not replace the signed executable with a local build. Do not
use the arm64 Windows archive on x64 Windows or the x64 archive on ARM64
Windows. Do not build the bridge automatically; if no suitable release
asset exists, report the missing asset and stop.

If there is no suitable release asset, follow the normal failure policy:
report the missing asset and stop; never build automatically. If the user
explicitly requests or approves a source build, clone
`miyako/tool4d-lsp-stdio` to a temporary directory, check out a specific
reviewed commit, and run `cargo build --release --locked` there. Copy the
resulting `target/release/tool4d-lsp-stdio` (or `.exe`) to the ignored
destination and verify it as above. A local macOS build is not the
notarized upstream release. Do not silently use it as a substitute for a
signed distribution.
