# Historical Generic Recipes

These examples do not satisfy the [installation safety gate](../SKILL.md#purpose); do not execute them as written.

## macOS and Linux

Historical asset-selection example (not a safe installation recipe): the
tool is `xmllint` for `4dcatalog`; other tools use the destinations in the
[installation table](../SKILL.md#installation-location).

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
`DEST_DIR=tools/4dlsp` (its assets are published by
`miyako/tool4d-lsp-stdio`, not the skills release -- see
[tool4d-lsp-stdio provisioning](tool-provisioning.md#tool4d-lsp-stdio)),
and for `4d-language-classic` or
`4d-language-oop` it is
`DEST_DIR=tools/4dlang`. `4d-catalog-diagram` shares `4dcatalog`'s
directory with `xmllint`, so it uses `DEST_DIR=tools/4dcatalog` as
well. `fmp2json` and `fmp2sqlite` both use `DEST_DIR=tools/4dfmp12`.
`jetdb` uses `DEST_DIR=tools/4djetdb`. `dbf2json` uses
`DEST_DIR=tools/4ddbf`. `px2json` uses `DEST_DIR=tools/4dparadox`.
`tps2json` uses `DEST_DIR=tools/4dtps`. `ixf2json` uses
`DEST_DIR=tools/4dixf`. `sqlite2json` uses `DEST_DIR=tools/4dsqlite`.

## Windows (PowerShell)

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
`$destDir = "tools/4dlsp"` for `tool4d-lsp-stdio` (published by
`miyako/tool4d-lsp-stdio`, not the skills release),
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
