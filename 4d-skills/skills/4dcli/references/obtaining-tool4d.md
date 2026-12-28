# Obtaining tool4d

`tool4d` is a 4D product download, not one of the helper binaries that
`4dtools` provisions from this skillset's own releases. Do not look for it
there, and do not propose adding it there.

### Step 1: Look for an existing installation first

This is the primary path, and [PREFLIGHT step 1](../SKILL.md#phase-preflight-before-any-invocation)
makes it a command rather than a preference. Check whether a usable 4D or tool4d
installation already exists on the host before downloading anything --
the search order that `tool4d-lsp-stdio` uses (documented under
"Prerequisites" in `skills/4dlsp/SKILL.md`) lists the conventional
locations, and [Binary Paths](../SKILL.md#binary-paths) gives the typical
macOS layout.

Download only when no suitable local build is found.

**The endpoint publishes released versions only.** A `404` for a version
newer than the newest released one means that version is **not publicly
released** -- typically still in beta, which 4D distributes to beta
participants rather than publishing here. It does not mean the endpoint
is stale, broken, or that you built the URL wrong. This is a terminal
condition: do not retry, do not probe spellings, do not look for a
mirror. See the [Stuck Detector](../SKILL.md#stuck-detector).

A locally installed build *newer* than anything the endpoint serves is
therefore most likely a beta install. Using it is legitimate when it is
already on the host -- that is exactly the "prefer an existing
installation" case -- but do not expect to download it, and do not
report the download as temporarily unavailable.

At time of writing the newest publicly available builds are `21 R3` and
`21.2` LTS; `21 R4` is in beta and 404s here. Those version numbers date
quickly -- the rule above does not. (Later, `21 R5` also 404ed while
`/Applications/4D 21 R5 (100189)/` already held both `4D.app` and
`tool4d.app`: the local probe is what found it.)

Among local builds, select one compatible with the project's
`compatibilityVersion` and required features. An older build may fail to
open the project or lack its syntax and commands; verify the target build
(`skills/4dlsp/SKILL.md`, "Pin the build").

### Step 2: Download

```
https://resources-download.4d.com/release/{branch}/{version}/latest/{platform}/tool4d_{suffix}.tar.xz
```

No authentication is required.

#### branch and version must be chosen as a matching pair

`branch` and `version` are **not** independent parameters. There are two
parallel release trains, and a branch from one train never pairs with a
version from the other. Pick a row, then use both of its values:

| Train | branch | version |
|---|---|---|
| LTS | `{N}.x` | `{N}.{minor}` |
| R-release | `{N} Rx` | `{N} R{n}` |

The R-release branch and version both contain a **literal space**, which
must be percent-encoded as `%20` in the URL. `21R.x`, `21R`, `21.R` and
`21R3` are all wrong and all 404. Mixing trains 404s too: `21.x` paired
with `21%20R3` does not resolve.

Complete worked example for each train -- macOS Apple Silicon:

```
# LTS 21.1
https://resources-download.4d.com/release/21.x/21.1/latest/mac/tool4d_arm64.tar.xz

# R-release 21 R3
https://resources-download.4d.com/release/21%20Rx/21%20R3/latest/mac/tool4d_arm64.tar.xz
```

For the 21 R3 feature-release example in
[Version Requirements](../SKILL.md#version-requirements), use the
`21%20Rx` / `21%20R3` pair, not the LTS branch. Compatible LTS builds
follow their own train; verify the specific build and capture type.

`20.x` / `20 Rx` is the **oldest train served**. There is no `19.x` at
this endpoint; a reader targeting 4D 19 or earlier must obtain it
elsewhere.

#### platform and suffix are a matrix, not two free columns

| platform | suffix | Target |
|---|---|---|
| `mac` | `arm64` | Apple Silicon |
| `mac` | `x86_64` | Intel Mac |
| `win` | `win` | Windows x64 |
| `linux` | `linux` | Linux x86-64 |

Linux offers a single artifact, `tool4d_linux`, with no architecture
variants: `linux/tool4d_x86_64.tar.xz` and `linux/tool4d_arm64.tar.xz`
both 404. The binary it contains is an x86-64 ELF.

There is **no Windows ARM build** -- `win` + `arm64` does not exist, and
its 404 is permanent, not a transient outage.

#### Verify the download, never trust a 200 on a path

Any *directory* path on this host returns **HTTP 200** with an 87-byte
HTML login-redirect stub -- not a 404 and not a listing. `release/`,
`release/21.x/` and `release/21.x/21.1/latest/mac/` all behave this way.
A truncated or mistyped path that lands on a directory therefore looks
like success to a status-code check. There is also no directory listing,
so valid versions cannot be enumerated by browsing; that is why the
known-good pairs above are carried here.

So: verify with `Content-Length` on the `.tar.xz` itself, never trust a
200 on a path. This is only a response sanity check, not an integrity or
authenticity check. Before extraction, also verify the archive digest
against an independently trusted source; a hash calculated from the same
unverified download does not establish provenance.

```sh
curl -sIL "$url" | grep -i '^content-length:' | tail -1
```

`-L` is required: the endpoint answers `302` and redirects to a CDN, so
an unredirected `curl -I` reports neither the size nor the real status.
Expect tens of megabytes -- verified archives are 23-27 MB. An
`87`-byte or `text/html` response means the path resolved to a directory
stub, and a real missing file returns `404`.

A `404` is evidence about **one cell** of the matrix, so recheck the row
before concluding that a platform is unpublished. A transposed suffix or a
mistyped path segment is indistinguishable from a real absence from inside
a script, and a one-off "mac arm64 does not exist" for 21 R4 became a
24,736,236-byte archive on recheck (2026-11-25). Re-probe the same URL
once, and probe a neighbouring cell, before moving a whole pipeline to a
different platform on that evidence.

#### Pinning an exact build (reproducible, digest-pinned downloads)

Everything above uses `/latest/`, which is **mutable**: 4D replaces the
content under the same URL, so any SHA-256 recorded against a
`/latest/` URL is valid only until the next server-side update. A
download that must be reproducible -- release pipelines, component
asset locks, audit trails -- pins a concrete **build number** instead.
The build number replaces the `latest` path segment:

```
https://resources-download.4d.com/release/{branch}/{version}/{build}/mac/tool4d_arm64.tar.xz
```

- The `{branch}`/`{version}` pairing rules and the two release trains
  are exactly as above; `{build}` is the numeric build of that
  version (e.g. `101905` for LTS `20.7`).
- Worked example, verified in production (November 2026):
  `https://resources-download.4d.com/release/20.x/20.7/101905/mac/tool4d_arm64.tar.xz`
  -- publicly available, no authentication, same redirect/CDN behavior
  as `/latest/`.
- LTS (`20.x`) concrete-build availability is verified; R-train
  (`{N} Rx`) concrete-build filenames have not been independently
  verified as published at time of writing. Apply the R-train 404 rule
  above (a 404 for a beta version is terminal, not an outage) and
  verify with a `Content-Length` check before relying on a new pair.
- Record the digest as an exact lowercase 64-hex SHA-256 of the archive,
  and carry URL + digest together in one place (a `tool.sha256`-style
  pin or a documented override pair). Precedence that has proven
  workable: CLI flags > environment pair (e.g.
  `TOOL4D_URL`/`TOOL4D_SHA256`, always supplied together) > the project
  pin file. The override pair exists for one purpose only -- surviving a
  bad committed pin without a code change -- and must never silently
  fill in for a missing pin. For the hosted-CI failure signatures
  around these downloads (files that must exist in CI, evidence that
  travels between jobs), see
  [`4dproject`'s hosted-CI reference](../../4dproject/references/hosted-ci-failures.md).

### Step 3: Install and make it discoverable

Extract to `tools/4dcli/` in the working repo, alongside the tool
destinations that `4dtools` uses (see "Installation Location" in
`skills/4dtools/SKILL.md`). tool4d is not provisioned by `4dtools`, but
it is a per-skill tool consumed only by `4dcli`, so it follows the same
layout.

Use a new private staging directory. Before extraction, inspect the
verified archive for absolute paths, parent traversal, links and special
files; reject any entry that could escape staging or overwrite another
entry. Check the destination and every staged path for collisions, and
do not overwrite existing files or follow destination symlinks. If an
independently trusted digest, safe extraction or collision-free installation
cannot be established, stop and report the blocker. No general installer
implementing these checks is provided.

**Before extracting, confirm `/tools/4dcli/` is ignored in the target
repo.** An unpacked tool4d is upwards of 100 MB (the macOS arm64 build is
about 108 MB across 145 files; the Linux build contains a single 93 MB
`bin/tool4d`). No individual file exceeds GitHub's 100 MB limit, so an
accidental commit is *accepted* and permanently bloats the repository
rather than being rejected. Append `/tools/4dcli/` to the working repo's
`.gitignore` if absent, leaving existing entries untouched -- ignore the
per-skill directory, not all of `tools/` (see the ".gitignore" section of
`skills/4dproject/SKILL.md`).

```sh
# Only after the archive, staging directory and destination pass the checks above.
tar -xJf tool4d_arm64.tar.xz -C "$STAGING"
```

`STAGING` must name the newly created private directory, not the destination.
Inspect the extracted contents and install only after the collision checks.

The archive unpacks a single top-level directory and preserves execute
bits, so no `chmod` is normally needed:

| Archive | Unpacks to | Binary |
|---|---|---|
| `tool4d_arm64.tar.xz`, `tool4d_x86_64.tar.xz` | `tool4d.app/` | `tools/4dcli/tool4d.app/Contents/MacOS/tool4d` |
| `tool4d_win.tar.xz` | `tool4d/` | `tools\4dcli\tool4d\tool4d.exe` |
| `tool4d_linux.tar.xz` | `bin/` | `tools/4dcli/bin/tool4d` |

The Linux archive's top-level directory is the generic name `bin`, so
stage it first and install it within `tools/4dcli/` rather than somewhere it
could collide with an existing `bin/`.

On macOS, clear the quarantine attribute **if present**, only on the newly
installed bundle after verifying it is owned by this installation and
contains no links that could escape the bundle. Browser downloads and some
transports set it, and Gatekeeper then blocks the bundle. A `curl` download
as prescribed above does not set it (it sets only `com.apple.provenance`).
Do not recursively alter attributes on a pre-existing or shared installation:

```sh
xattr -l tools/4dcli/tool4d.app | grep -q quarantine \
  && xattr -dr com.apple.quarantine tools/4dcli/tool4d.app
```

#### Pointing `4dlsp` at it

`tools/4dcli/` is **not** in any of the four locations
`tool4d-lsp-stdio` searches (see "Prerequisites" in
`skills/4dlsp/SKILL.md`), so a tool4d installed there is invisible to
`4dlsp` unless every invocation is told where it is.

Pass `--tool <path-to-tool4d>` on each `tool4d-lsp-stdio` invocation.
This is the reliable method and the default one to use:

```sh
tools/4dlsp/tool4d-lsp-stdio validate \
  --tool tools/4dcli/tool4d.app/Contents/MacOS/tool4d \
  --workspace Project/ Sources/Methods/foo.4dm
```

`--tool` is accepted by `validate`, `check-syntax` and the one-shot
subcommands (`hover`, `completion`, `goto-definition`,
`document-symbols`) alike. There is no config file or persisted setting
that records the path.

`TOOL4D_PATH` is the environment-variable equivalent (the same
search-order entry 1) and is a convenience for an interactive shell only:

```sh
export TOOL4D_PATH="$PWD/tools/4dcli/tool4d.app/Contents/MacOS/tool4d"
```

An `export` applies only to the shell process that runs it and must be
repeated in every new shell. If each command runs in a fresh process --
as it does in most agent harnesses -- the export will appear to work on
the first call and then fail with "tool4d not found" on the next. **Use
`--tool` in that case**, not `export`.

An explicitly configured host-registered MCP server can also supply
`TOOL4D_PATH` on each launch. Do not suggest host registration; prefer
the one-shot or self-managed approach.

Do not install tool4d globally and do not modify the user's PATH.
