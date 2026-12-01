#!/usr/bin/env bash
# Copy the license files for a released third-party tool into its
# staging directory, under licenses/<tool>/, so they ship in the archive.
#
# Usage: stage_licenses.sh <tool> <staging-dir>
#
# A per-tool subdirectory is used because several tools are extracted into
# the same destination (e.g. fmp2json and fmp2sqlite into tools/4dfmp12/),
# so a bare LICENSE at the archive root would be overwritten.
#
# Run from the repository root, after a recursive submodule checkout.
set -euo pipefail

if [ "$#" -ne 2 ]; then
  echo "usage: $0 <tool> <staging-dir>" >&2
  exit 2
fi

tool=$1
dest="$2/licenses/$tool"
mkdir -p "$dest"

copy() {
  # copy <source> <name-in-archive>
  test -f "$1" || { echo "missing license file: $1" >&2; exit 1; }
  cp "$1" "$dest/$2"
}

case "$tool" in
  jq)
    copy vendor/jq/COPYING jq-COPYING
    copy vendor/jq/vendor/oniguruma/COPYING oniguruma-COPYING
    copy vendor/jq/vendor/decNumber/ICU-license.html decNumber-ICU-license.html
    ;;
  xmllint)
    copy vendor/libxml2/Copyright libxml2-Copyright
    ;;
  xsltproc)
    copy vendor/libxslt/Copyright libxslt-Copyright
    copy vendor/libxml2/Copyright libxml2-Copyright
    ;;
  boon)
    copy vendor/boon/LICENSE-MIT boon-LICENSE-MIT
    copy vendor/boon/LICENSE-APACHE boon-LICENSE-APACHE
    ;;
  fmp2json|fmp2sqlite)
    copy vendor/fmptools/LICENSE fmptools-LICENSE
    copy vendor/yajl/COPYING yajl-COPYING
    cat > "$dest/sqlite-NOTICE" <<'EOF'
This binary includes SQLite (https://sqlite.org/), which is in the
public domain. See https://sqlite.org/copyright.html.
EOF
    ;;
  *)
    echo "unknown tool: $tool" >&2
    exit 2
    ;;
esac

echo "Staged licenses for $tool:"
ls -1 "$dest"
