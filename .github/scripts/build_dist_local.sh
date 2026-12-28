#!/usr/bin/env bash
# Build the content of the `dist-local` branch (the router distribution for local
# models) from the checked-out commit of main.
#
#   .github/scripts/build_dist_local.sh <out-dir>
#
# <out-dir> receives 4d-skills/ (the unchanged canonical skills), 4d-router/
# (router code, rules, generator and freshly generated cards), README.md,
# VERSION and LICENSE. Existing content of <out-dir> other than .git is removed.
set -euo pipefail

out=${1:?usage: build_dist_local.sh <out-dir>}
include=(4d-skills 4d-router/router 4d-router/rules.json 4d-router/generate.py)

mkdir -p "$out"
out=$(cd "$out" && pwd)
find "$out" -mindepth 1 -maxdepth 1 ! -name .git -exec rm -rf {} +

git archive --format=tar HEAD "${include[@]}" | tar -x -C "$out"
python3 4d-router/generate.py --root "$PWD/4d-skills" --out "$out/4d-router/dist"
git show HEAD:4d-router/INSTALL.md > "$out/README.md"
git show HEAD:VERSION > "$out/VERSION"
git show HEAD:LICENSE > "$out/LICENSE"
printf '__pycache__/\n' > "$out/.gitignore"
