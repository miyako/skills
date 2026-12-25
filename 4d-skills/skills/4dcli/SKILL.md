---
name: 4dcli
description: >
  Run a 4D project from the command line with tool4d or the full 4D
  application: the invocation protocol to follow, a task router, version
  requirements, binary paths, flags, startup-method patterns, automated
  testing, and the DIALOG + CALL FORM render cycle.
  Ships installable source for eight ready-made startup methods that
  capture or execute a form. Use when executing 4D code headlessly,
  capturing form output, or wiring 4D into CI.
---

# 4D Command Line

## Scope

This skill covers **invoking** a 4D project from a shell -- the `tool4d`
and `4D` binaries, their flags, and the startup-method patterns that make
a headless run produce observable output.

It also ships the source of eight ready-made startup methods in `assets/`,
which a project must contain before it can be driven this way. See
"Bundled Startup Methods".

It does not cover:

* the skillset's own helper binaries -- see `skills/4dtools/SKILL.md`
* syntax checking `.4dm` files -- use `check-syntax` in
  `skills/4dlsp/SKILL.md`, which does this without writing a startup
  method or running a CLI session by hand
* 4D command and class syntax -- see `skills/4dlang/SKILL.md`
* what a captured form image actually shows -- see
  `skills/4dform/references/screenshot-rendering.md`

Reference: https://developer.4d.com/docs/Admin/cli

## Task Router

Before every tool4d start, check the target project's
`Project/Sources/dependencies.json` (relative to that project's root, not
necessarily the repository root). If it declares dependencies that need
staging, follow [4dcomponents](../4dcomponents/SKILL.md) first.

Find the row for what you are trying to do. Open the section it names,
and use the binary it names. Choosing the wrong binary is a real and
confusing failure, not a style preference -- see "Choosing the Right
Engine".

| Task | Open | Binary |
|---|---|---|
| Verify form / object method bindings and events before testing behavior | [4dform done-gate](../4dform/SKILL.md#definition-of-done), then "Automated Testing" | none for wiring checks; `tool4d` or `4D` for runtime |
| Quickly assess a `.4DForm` visually before requesting a 4D-produced second opinion | `skills/4dform/SKILL.md`, "Visual Assessment: Quick Preview First" | `fourdform` (macOS/Windows; static reference preview, not a native screenshot) |
| Capture a form to PNG as the Form Editor draws it | [Contracts](references/bundled-startup-methods.md#contracts) -> `project_form_to_image` | `tool4d` |
| Print a form to PDF with stylesheets applied | [Contracts](references/bundled-startup-methods.md#contracts) -> `print_form_to_file` | `tool4d` |
| Screenshot a form as it looks *after* `On Load` | [The `dialog_screenshot` chain](references/bundled-startup-methods.md#the-dialog-screenshot-chain), Pattern 4 | `4D`, **no** `--headless` |
| Screenshot a `formClass` form, or a form in a given UI language | [Contracts](references/bundled-startup-methods.md#contracts) -> `dialog_screenshot_with_data` | `4D`, **no** `--headless` |
| Capture a window of a running app (`MODIFY SELECTION`, app dialogs); blank-looking or transparent PNGs | Pattern 4, "Windows Owned by Another Process", "Transparent Window Background" | `4D` |
| Dump the `Form` object as JSON at runtime | [Contracts](references/bundled-startup-methods.md#contracts) -> `run_project_form` | `4D`, **no** `--headless` |
| Run an automated test suite | "Automated Testing" | `tool4d` |
| Compile a project that declares a component dependency | "Compiling with a Component Dependency" | `tool4d` (with limits), `4D` IDE |
| Run 4D code that needs no UI at all | Pattern 1 | `tool4d` |
| Run a batch task that needs no `DIALOG` but needs the full app | "Choosing the Right Engine" | `4D --headless` (licensed) |
| Diagnose Primary Key Manager / journal prompts or prepare a disposable native probe | [4dcatalog: Journaling and Disposable Probes](../4dcatalog/SKILL.md#journaling-and-disposable-probes) | none (diagnosis); full `4D` for features absent from tool4d |
| Install a bundled startup method into a project | [Installing a Bundled Method](references/bundled-startup-methods.md#installing-a-bundled-method) | none |
| Write your own startup method | "Startup-Method Patterns" | task-dependent; see "Choosing the Right Engine" |
| Pass an argument into a startup method | Pattern 3, "Flags" | task-dependent |
| Pass a path into a startup method, or resolve a structure-not-found error | "Path Arguments" | task-dependent |
| A headless run exits non-zero with no output, or stops part-way | "When a Startup Method Dies With No Output" | the engine you already chose |
| Decide where a run may write its output | "Writing Output Files" | none |
| Decide which version a feature needs | "Version Requirements" | none |
| Compile the whole project and read the result | "Compile Check" | `tool4d` |
| Obtain or install tool4d | "Obtaining tool4d" | none |
| Make an installed tool4d visible to `4dlsp` | "Pointing `4dlsp` at it" | none |
| Understand what a capture actually *shows* | `skills/4dform/references/screenshot-rendering.md` | none |
| Open the full 4D app on the user's desktop without stealing focus, capture only its own window by PID, let it quit itself; stop helper servers (llama-server) a run started | `references/shared-desktop.md` | `4D` (GUI) |

### Reading budget

Start with this router and the sections your row names. Read additional
sections when the task or a validation result requires them; reading the
entire file is not normally necessary.

There is nothing to remember across turns. If you lose context, re-enter
at PHASE: ROUTE and read the row for the current task again. Do not try
to reconstruct what you had already read.

## Invocation Protocol

Follow these four phases in order. Announce the phase before each action,
for example:

```
PHASE: PREFLIGHT -- locating tool4d and confirming its build
```

The announcement is not decoration. If you cannot name the phase you are
in, you have drifted, and drifting into open-ended exploration is the
known failure mode for this task.

### PHASE: ROUTE (one step)

Read the Task Router above. Name the task, the section you will open, and
the binary the row requires. Do not list directories to "see what is
there" -- the layout of this skill and of a 4D project is fixed and is
given in this file.

### PHASE: PREFLIGHT (before any invocation)

Establish all four of these before running anything. Each is a command,
not a judgement:

1. **A binary exists.** Prefer an installation already on the host, and
   check for one *before* downloading anything (see "Obtaining tool4d",
   Step 1). On macOS the conventional layout is:

   ```sh
   ls -d /Applications/4D* 2>/dev/null
   test -x tools/4dcli/tool4d.app/Contents/MacOS/tool4d
   ```

2. **Its version satisfies the task.** Both binaries accept `--version`,
   print one line and exit `0`:

   ```sh
   "/Applications/4D 21 R3/tool4d.app/Contents/MacOS/tool4d" --version
   # 21 R3 build 21R3.100186
   ```

   Compare the build number against "Version Requirements" -- that
   section is stated in build numbers for this reason. Verified on macOS
   with 21 R3; the flag has not been checked on Windows or Linux, so
   treat a failure there as unknown rather than as a broken install, and
   fall back to the version carried in the install path.

3. **The project path resolves**, and the startup method the task needs
   is present in it:

   ```sh
   test -f "<project>/Project/Sources/Methods/<name>.4dm"
   ```

   If it is absent, install it first -- see "Installing a Bundled
   Method". A missing startup method is not an error 4D reports usefully.

4. **The output path is inside the project scope**, or you have accepted
   the sandboxing risk described under "Writing Output Files".

### PHASE: INVOKE (one command)

Run the command once, in the foreground, and keep its exit code. Always
pass `--dataless` when the project may be open elsewhere.

Do not re-run an unchanged command. If it failed, change something first
-- the project, the method, the arguments or the binary -- and say what
you changed.

### PHASE: VERIFY

Run the done-gate under "Definition of Done". The task is not finished
until it passes, and a command that appeared to succeed is not evidence
on its own.

## Stuck Detector

This detector applies to **research** -- PHASE: ROUTE and PHASE:
PREFLIGHT. It never restricts legitimate repeated work. Re-running a
command after fixing the project, reading back an output file you just
produced, re-checking a version after installing a different build, and
enumerating output files during the done-gate are all normal and
expected.

While researching, any of these means **stop and reassess the next step**:

* You are about to request a download URL that differs from one that
  just returned `404` only in how the branch or version is spelled. A
  `404` means the branch/version pair is wrong, or that version is not
  publicly released -- betas are not published at that endpoint.
  Re-check the pairing table under "Obtaining tool4d" **once**. If your
  target pair is not in that table, **stop and report** -- do not
  enumerate variants. There is no directory listing at that endpoint, so
  guessing cannot converge, and probing variants has already led to the
  false conclusion that the endpoint serves no R-releases. It does.
* You are about to re-run an identical command, unchanged, expecting
  different output.
* You are about to download tool4d without having completed PREFLIGHT
  step 1 on the host.
* Your last message began with "Let me look at", "Let me check whether",
  or any other phrase that describes looking rather than doing.

Return to the Task Router when stuck. Re-read or inspect the project when
needed; do not invoke a command until its prerequisites and effects are clear.

## What is tool4d

`tool4d` is a CLI build of 4D intended for CI/CD and automated testing:

* No license activation required.
* Runs 4D methods headlessly, without a GUI.
* Must be compatible with the project's `compatibilityVersion` (owned by
  `skills/4dproject/SKILL.md`). A newer tool4d can run an older project;
  the reverse also works, but the project may use commands that do not
  exist in the older tool4d.

## Feature Releases vs LTS

Reference: https://blog.4d.com/4d-versioning-feature-releases-lts-releases-explained/

* **Feature releases** (21 R2, 21 R3, 21 R4) contain new features **and**
  bug fixes, and ship more frequently.
* **LTS releases** (21.1, 21.2) contain only bug fixes backported from
  feature releases, and are intended for production stability.

Fixes land in feature releases first and may be backported to LTS later.
This matters when choosing a binary: a fix you depend on may not yet be
in the LTS you have installed.

Being a released version and being downloadable are not the same thing:
the newest feature release is often still in beta and is not published at
the download endpoint. See "Obtaining tool4d", Step 1.

## Version Requirements

`FORM SCREENSHOT` works in both `tool4d` and the full 4D application
(`4D.app`), but requires **tool4d 21 R3 (build 100186) or later**.

It also renders the form **offscreen**: on a host where no 4D window is
composited on screen (app launched from a background shell, or the host
process lacks Screen Recording permission so `screencapture` returns
wallpaper-only images), `FORM SCREENSHOT` still produces the full form
render. That makes it the reliable capture path on locked-down macOS hosts
-- do not conclude from an empty `CGWindowList` or a blank `screencapture`
that form rendering is impossible. The PNG may carry partial transparency
(dark-appearance artifact); flatten it before use. Measured on 21.2 LTS
(100694).

A capture of a **live** form that comes back absurdly tall (thousands of px
for a fixed-size form, real content only in the top band) is usually not a
`FORM SCREENSHOT` bug: it is the signature of load-time geometry code
corrupting the form render -- see
`skills/4dlang/references/pitfalls.md`, "Form Rendering at Load Time"
(`OBJECT SET COORDINATES` in `On Load`). The window-id capture
(`screencapture -l<WID>`) shows the same corruption.

Earlier builds, including 21.1 LTS, had a bug that caused
`FORM SCREENSHOT` to crash (segfault) or silently produce blank or
incorrect output for certain picture formats (SVG, WEBP), and failed to
apply conditional form behavior such as dark-mode picture substitution.
This was a bug, not a design limitation of `tool4d`. Until 21.1 LTS is
confirmed to have the fix, use tool4d 21 R3 or later.

`21 R3` is an **R-release**, not LTS. If you need to download it, see
"Obtaining tool4d" below -- the two trains use different `branch` values
and are not interchangeable.

### 4D Write Pro is unusable headless

`WP New` — even with no arguments — segfaults `tool4d` (21.2 LTS 100695,
macOS arm64): `EXC_BAD_ACCESS / SIGSEGV` in
`WriteImportInternal(runtime4dLink*, bool)` before any document exists,
verified in the DiagnosticReports `.ips`. Building a report as HTML and
calling `WP New($html)` kills the whole process, so a headless test that
passes everywhere else dies silently at the first Write Pro call. Generate
PDFs with the classic printing engine instead (`SET PRINT OPTION(Destination
option; 3; $path)` before `OPEN PRINTING JOB`, `FORM LOAD` + `PRINT FORM`,
`CLOSE PRINTING JOB`), which works headless in `tool4d` and in GUI 4D alike.

### Workaround for Older Builds

If an older build is unavoidable, use the full 4D application in headless
mode instead of `tool4d`:

```
/Applications/4D\ 21.1/4D.app/Contents/MacOS/4D --headless ...
```

Treat this as a workaround, not a preference.

### Binary Paths

| Binary | Typical path |
|--------|-------------|
| `tool4d` (21 R3) | `/Applications/4D 21 R3/tool4d.app/Contents/MacOS/tool4d` |
| `4D` (21 R3) | `/Applications/4D 21 R3/4D.app/Contents/MacOS/4D` |
| `4D` (21.1 LTS) | `/Applications/4D 21.1/4D.app/Contents/MacOS/4D` |
| `tool4d` (21.2 LTS, build-suffixed folder) | `/Applications/4D 21.2 LTS (100694)/tool4d.app/Contents/MacOS/tool4d` |

Installer folders often carry the build number in their name, and several
builds of one train can sit side by side (observed: `4D 21.2 LTS (100691)`
and `(100694)`). Do not assume a version-only folder name: list
`/Applications/4D*/` and pick the build the task needs.

## Obtaining tool4d

`tool4d` is a 4D product download, not one of the helper binaries that
`4dtools` provisions from this skillset's own releases. Do not look for it
there, and do not propose adding it there.

### Step 1: Look for an existing installation first

This is the primary path, and PREFLIGHT step 1 above makes it a command
rather than a preference. Check whether a usable 4D or tool4d
installation already exists on the host before downloading anything --
the search order that `tool4d-lsp-stdio` uses (documented under
"Prerequisites" in `skills/4dlsp/SKILL.md`) lists the conventional
locations, and "Binary Paths" above gives the typical macOS layout.

Download only when no suitable local build is found.

**The endpoint publishes released versions only.** A `404` for a version
newer than the newest released one means that version is **not publicly
released** -- typically still in beta, which 4D distributes to beta
participants rather than publishing here. It does not mean the endpoint
is stale, broken, or that you built the URL wrong. This is a terminal
condition: do not retry, do not probe spellings, do not look for a
mirror. See the Stuck Detector above.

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

Among local builds, pick one **at least as new as** the project's
`compatibilityVersion`: an older build still runs the code but reports
false errors on newer syntax (`skills/4dlsp/SKILL.md`, "Pin the build").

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

The `FORM SCREENSHOT` requirement under "Version Requirements" above is
**21 R3**, an R-release. Use the `21%20Rx` / `21%20R3` pair for it, not
the `21.x` LTS branch.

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
  [`4dproject`'s hosted-CI reference](../4dproject/references/hosted-ci-failures.md).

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

## Flags

| Flag | Description |
|---|---|
| `--project` | Path to the `.4DProject` file |
| `--startup-method` | 4D method to execute at startup |
| `--dataless` | No data file. Use whenever the project may be open elsewhere, to avoid lock conflicts |
| `--data <path>` | Data file to open. On macOS pass an **absolute** path: a relative `--data` fails with *Read-only file system*. The flag is silently ignored unless the path points at the **`.4DD` data file itself** (conventionally inside a `Data/` folder that already exists): another extension (e.g. `.4DBase`) is not rejected, and neither is a plausible-looking name elsewhere -- the run falls back to the project's remembered default location and dies with `[-10524] The current data file was not found at its last known location '…Data/data.4DD'`, quoting the remembered path, not the one you passed (measured on 21.2 LTS 100695) |
| `--create-data` | With `--data`: create the data file when it does not exist instead of failing. Easy to miss in `tool4d --help`; without it a fresh checkout fails with `[-10524] current data file not found`. `--data` itself must point at a `.4DD` file (row above): a path such as `Data/test.4db` is ignored and fails with the same `[-10524]`, `--create-data` or not. |
| `--user-param` | A single text argument, read back with `Get database parameter(User param value; $text)` -- it is a **function**: capture the return value or the compiler rejects the bare procedure form (`skills/4dlang/references/pitfalls.md`). It is **not** a positional parameter of the startup method -- `#DECLARE($spec : Text)` leaves `$1` empty (Pattern 3) |
| `--headless` | Full `4D` only: run without a GUI. Requires a license |
| `--skip-onstartup` | Do not run the `On Startup` database method (which typically opens windows) before `--startup-method`. Without it, tool4d **and** full 4D run both: a start method called from `On Startup` and from the test method runs twice |

`--create-data` is the missing piece for headless builds that start from an
empty checkout (the repository ships no `Data/`, or the build drops and
recreates it): point `--data` at the wanted path and add `--create-data`, and
tool4d creates the data file before running the startup method. Measured on
21 R5 (100189).

The CLI parser rejects macOS app-style flags: passing
`-AppleInterfaceStyle Light` to the `4D` binary fails with
`error: unknown option 'A'` (verified 21 R5 build 100189), and there is no
flag to force a light or dark appearance. Which theme a capture shows is
decided by the OS appearance at launch -- check
`defaults read -g AppleInterfaceStyle` (`Dark` or unset = light) before
claiming a capture is light mode; dark captures of a light-styled form are
the expected result on a dark-mode Mac, not a rendering bug. To make a form
render the same on any host, pin it with the form property `colorScheme`
(`skills/4dform/references/form-concepts.md`).

## Path Arguments

One invocation carries three different path spellings, and 4D converts none
of them for you. On Windows, with tool4d 21 R4 (verified live 2026-11-25):

| Consumer | Needs | Wrong form gives |
|---|---|---|
| `--project` | native separators: `D:\a\repo\tools\X.4DProject` | `tool4d.HDLS (Structure "D:/a/repo/tools/X.4DProject" doesn't exist.)`, the path echoed back unconverted |
| path text opened by `File()` / `Folder()` in the method | POSIX separators: `D:/a/_temp/out.json` | a valid `4D.File` whose `.exists` is `False`, with no error raised |
| the shell, for comparison | either, via `cygpath` | `test -f` on the same string passes while `File()` fails |

So convert per consumer, not once for the command line: `cygpath -w` for
`--project`, `cygpath -m` for anything the method opens. macOS hides the
difference, because it normalises the project argument (`/tmp/x` arrives as
`Macintosh HD:private:tmp:x`), so a forward-slash `--project` path passes
every local test and fails only on Windows.

On macOS the reverse trap is `--data`: a **relative** data-file path is not
resolved against the working directory — tool4d fails with
`Read-only file system` and tries to create a bogus `Project:Data:` path
(observed on 21.2 LTS build 100695). Pass `--data` (and `--project`) as
absolute paths.

### Do not ask 4D where its own files are

`Application file` is empty under `tool4d`, so the natural
`Folder(Application file; fk platform path)` raises

```
tool4d.FiFo [3] A valid posix path was expected.
```

before the method can log anything -- the run dies with no output and no
clue. The caller already knows where it unpacked the build, so pass those
paths in `--user-param` and read them back:

```sh
--user-param="{\"dump\":\"D:/a/_temp/builtins.json\",\"xlf\":\"D:/a/_temp/t4d/tool4d/Resources/en.lproj/4D_ConstantsEN.xlf\"}"
```

```4d
If (Get database parameter(User param value; $text)=0)
	$config:=JSON Parse($text)
	$dumpPath:=$config.dump
	$xlfPath:=$config.xlf
End if
```

Project resources are still reachable as virtual paths (`/RESOURCES/...`);
the tool's own bundle is not, so anything inside the unpacked tool4d build
must be passed in. Validate each one with `File(...).exists` and log the
path on failure -- "no such file" without the path costs a whole CI cycle.

The same message has a second, easier-to-hit trigger: an **HFS** path --
`Get 4D folder(...)` (`Macintosh HD:private:tmp:x:Resources:`) or a
`.platformPath` -- given to a `File` / `Folder` built with `fk posix path`
(or with no kind). It is raised at runtime inside the method, so the text
points at the constructor, not at the caller that chose the spelling, and a
headless run simply produces no report. Convert at the boundary (before a
worker, callback or `--user-param` payload); the conversions and the
cascade of follow-on errors are in `skills/4dlang/references/pitfalls.md`,
"Paths, File and Folder".

### The temporary folder is Null under `--dataless`

`Folder(fk temporary folder)` returns **Null** in a `tool4d --dataless`
run. The failure is quiet: `Folder(fk temporary folder).folder("x")` yields
Null and the run only dies later, on the first `.file(...)` or write, with a
message about the consumer rather than the cause. `Get 4D folder(Temporary
folder; *)` does not help -- it returns an HFS path
(`Macintosh HD:private:...`) that `Folder()` rejects with `A valid posix path
was expected.`

Write artefacts under the database folder instead:

```4d
var $out : 4D.Folder
$out:=Folder(fk database folder).folder("output")
var $made : Boolean
$made:=$out.create()   // create() returns a Boolean, not the folder
```

`Folder(fk database folder)` resolves to `/PACKAGE/` and is writable in
`tool4d` and in the IDE alike, which also makes the output easy to find
afterwards and trivial to gitignore (`/output/`).

One spelling of the temporary folder does survive `--dataless`:
`Folder(Temporary folder; fk platform path)`. The second parameter tells
`Folder` that the value is a system path, so it converts instead of rejecting
it, and a run that must exercise a component writing to the temp folder works:

```4d
var $tmp : 4D.Folder
$tmp:=Folder(Temporary folder; fk platform path)   // /var/folders/.../T/
var $out : 4D.File
$out:=$tmp.file("probe.png")                       // writable, readable back
```

Still prefer `Folder(fk database folder)` for artefacts you want to keep; this
one is the escape hatch for a dependency that hard-codes the temp folder.
Measured with `tool4d --skip-onstartup --dataless` on 21.2 LTS (100694) and
21.3 LTS (100715).

### The resource folder is Null even with a data file

The Null is not limited to `--dataless`: `Folder(Resource folder)` returns
**Null** on 21.2 LTS (100694) in a normal `tool4d --data …` run too, while
the same folder resolves in the IDE. Project resources remain reachable
through the virtual path form, which is the portable spelling for headless
code:

```4d
$dir:=Folder("/RESOURCES/seed")   // works under tool4d and in the IDE
```

## Choosing the Right Engine

| Engine | Mode | Use for |
|--------|------|---------|
| `tool4d` | Always headless | Work that needs no UI: string manipulation, file I/O, calculations, `FORM LOAD`-based screenshots |
| `4D` (no flags) | GUI | Work that needs windows: `Open form window`, `DIALOG`, `FORM SCREENSHOT` after runtime code |
| `4D --headless` | Headless, licensed | Server-like batch tasks that do not need `DIALOG` |

Use full `4D`, not `tool4d`, for features absent from tool4d, including
**Label Editor** and **anything SQL**: `SQL EXECUTE`, `START SQL SERVER` and
`QUERY BY SQL` raise error 33 (*Unimplemented command or function*) in
tool4d. A test fixture that needs the SQL server runs under
`4D --headless --project=… --data=… --create-data --startup-method=…`; give it
a data file, and wait for the port rather than a fixed delay. Use GUI mode
when the task needs the editor's windows.

**Key limitation**: in headless mode (`tool4d` or `4D --headless`) every
call to a dialog box is intercepted and answered automatically. `DIALOG`
is therefore dismissed immediately -- the form loads but closes before
any deferred code (such as a `CALL FORM` that takes a screenshot) can
run, and the process may then hang. For `dialog_screenshot`-style
workflows, use `4D` **without** `--headless`. Under tool4d, `ALERT`,
`CONFIRM` and the other dialog commands do not display at all and execution
continues with `OK`=0 (see "Dialog commands under tool4d are forbidden, not
skipped").

## Automated Testing

```bash
/path/to/tool4d --dataless --startup-method=test_all --project=/path/to/{name}.4DProject
```

`--dataless` gives the run **no ORDA datastore**: a suite that touches `ds`
needs `--data <abs path>/<name>.4DD --create-data` on a scratch copy
instead (see "Flags" and the `--dataless` note under "Tips").

### Driving form handlers without real clicks

Synthetic events are not a reliable way to exercise button handlers: on a
host where the 4D window is never composited on screen (background launch,
no Screen Recording/Accessibility permission), `POST CLICK(x; y; process)`
delivered into the form's own process did **not** dispatch to the button's
object method -- tried with form-local, window-local (title-bar offset) and
screen-global (`*`) coordinates against a verified button centre (21.2 LTS
100694; reproduced on 21.2 LTS 100695, where the centre came from
`GET WINDOW RECT` and the click was also retried with `Current process` and
with the `*` flag -- no `On Clicked` either way). The reliable pattern is to extract the handler body into a project
method (`Gantt_ShiftWindow(7)`) that both the object method and the test
call, then drive it with `CALL FORM($win; Formula(Gantt_ShiftWindow); 7)`
and assert on the resulting form state (`Form.windowStart`, rebuilt rows).
This tests the same code the click would run; only 4D's own hit-testing
remains unverified. The same caveat applies to `POST EVENT`: use the
6-argument signature `POST EVENT(what; message; when; mouseX; mouseY;
modifiers {; process})` -- the shorter historical form raises error 59.

### Test the seam, not only the depths

A suite can pass every case and still ship a form that disagrees with itself.
Measured case: six CLI presets each rendered correctly (pixels, envelopes,
byte counts all green), while the parameter fields beside the picture kept
their defaults, because the preset -> field mapping used
`Value type($v)=Is number` (always false; `skills/4dlang/references/pitfalls.md`).
Every assertion sat on the engine side of the seam; nothing asserted what the
form handed the engine.

* Assert the **wiring** numerically: preset input -> the form object's fields
  -> the options object passed to the CLI. If the form builds its arguments
  from form state, that mapping is part of the product, not glue.
* Write the expected values **literally** in the test
  (`New object("blur"; 18; "opacityPct"; 35; ...)`), not by recomputing them
  with the same helper the form uses. A test that mirrors the implementation
  agrees with any implementation, including a wrong one.
* Report the mismatch as *got / want* per field (`drop.blur got 10 want 18`),
  which turns a red case into a diagnosis.
* **Mutation-test the new case once.** Reinstate the bug, watch the case fail,
  then restore the fix. A case written after a bug is worth nothing until it
  has been seen to fail; this one failed with exactly the five wrong fields.
* A runtime capture is not that assertion. OCR proves what rendered, not that
  it was right -- the wrong capture printed `10 40 8` for a preset whose
  options were `18 35 12`, and the numbers looked perfectly plausible. Compare
  the numbers in the capture with the source data they came from before
  believing it.

### Web areas: capturing them

`FORM SCREENSHOT` renders the form **offscreen**, and a web area's page
never takes part in that render: with either engine (`embedded` CEF or
`system`) the area comes out blank or black even minutes after the page has
painted on screen, and the offscreen render drives no web-area load events
either, which can make a working page look broken. Measured on 21.2 LTS
(100711, macOS). `FORM SCREENSHOT` remains the right tool for web-area-free
forms. To capture a form that hosts a web area, capture the live window:

1. Open the form (blocking `DIALOG`, or `DIALOG(...; *)` plus a delay in
   the startup method) and load the page after the first display cycle
   (`WA OPEN URL` in `On Load` does nothing; see
   `skills/4dform/references/objects/webArea.md`).
2. Find the window id from `CGWindowListCopyWindowInfo`, matched on owner
   `4D` and the **exact** window title (several 4D processes may be
   running); a small Swift or PyObjC snippet prints `kCGWindowNumber` +
   `kCGWindowName`.
3. `screencapture -x -l <windowID> out.png`. The capture is Retina 2x and
   includes the window shadow; crop to the window rect before comparing
   with `FORM SCREENSHOT` output of web-free forms.
4. Let the startup method finish on its own (delay + `QUIT 4D`) instead of
   killing the process, so the data file is released cleanly.

Concurrent 4D GUI sessions contend for the CEF cache: while another
project's capture drove its own web area, this project's areas rendered
blank and every `WA GET URL` / `WA GET PAGE CONTENT LOADED` /
`WA EXECUTE JAVASCRIPT FUNCTION` call hung the process. Before testing web
areas, check `ps ax` for other 4D GUI sessions and wait them out; never kill
another session's processes. Cleanup after killed runs: "Contracts" below (CEF helpers and caches).

### Exit Behavior

* **PASS**: stdout contains `PASS`, exit code 0.
* **FAIL**: `ASSERT` aborts the method -- no `PASS` is printed and no
  statement after the assertion runs.

**The exit code alone proves nothing.** Measured with
`tool4d --dataless --skip-onstartup --startup-method=<method>` on 21.2 LTS
(100694) and 21 R5 (100175, 100176), a failed `ASSERT` prints

```
tool4d.4DRT [-10518] Assert failed: deliberate failure (task=-1, taskName=Main task)
```

and the process still exits **`0`**. An interpreted runtime error inside the
startup method does the same (`[58] A ")" was expected.` → exit `0`): the
mechanism is that tool4d reports the error on **stderr**
(`tool4d.4DRT [-10716] Object or Collection Expected. (task=-1, taskName=Main
task)`) and aborts the method at that line — statements after it never run.
The diagnostic log records nothing by default (the `Logs/` folder next to the
data file stays empty; diagnostic logging is opt-in), so in-process capture
means `ON ERR CALL` + `GET LAST ERRORS`, and the harness signals are the
stderr lines plus missing markers. A
non-zero status does occur when 4D itself refuses to open the project (for
example `[-10524] ... current data file not found`), which is a different
failure and easy to mistake for "the tests failed".

Consequences for a test harness:

* Gate on a marker, never on `$?`. Print `PASS`/`FAIL` lines and/or write a
  report file the wrapper parses, and make the wrapper read that file.
* Keep `QUIT 4D` after the final assertion. A failed `ASSERT` aborts the
  method, so the missing `PASS` line -- not the exit status -- is the signal.
* Run the same method against a deliberately failing assertion once, and
  confirm the harness reports failure. With an exit-code gate it will not.

### A harness that supplies its own inputs skips the real startup

A test that starts the project with `--startup-method=<test>` and passes the
paths, worker names or configuration the application would normally compute
for itself never runs the code that computes them. In one demo both the
headless and the window suites passed on every run while the first normal
launch raised `Undefined Object` dialogs, because the production startup
method built a status-file path that nothing under test ever executed.

* Put anything the production startup derives (a data or log path, a
  settings file, a worker's inputs) in its own method and call that method
  from both the startup and the test. Assert on its result: the file object
  is not Null, the parent folder exists, the path survives the round trip.
* After a change to startup, also launch the real application once without
  `--startup-method` (and without `--skip-onstartup`) and check for the
  artifact it should create. A modal error dialog is invisible to a headless
  gate: launched with the **full 4D binary** the dialog really displays, the
  process stays alive and the exit code is `0` — under **tool4d** there is no
  dialog at all: the error is stderr-reported and the method aborts (see
  Exit Behavior). Concrete instance:
  a suite that always passes `--skip-onstartup` never executes `On Startup`,
  so a `Storage.x:=New object()` there (a shared-object write that needs
  `Use...End use`, error `-10719`) passes every test and breaks the first
  real launch. Measured on 21.2 (100694).

### Dialog commands under tool4d are forbidden, not skipped

`CONFIRM`, `ALERT` and the other UI commands do not display and do not block
under tool4d: the HDLS layer rejects the call with
`tool4d.HDLS ([Call of Forbidden Method] CONFIRM: …)` plus a JSON frame
(`projectMethod`, `line`, `formula`) on stderr, and **execution continues**
past it — the `OK` system variable reads `0`, so a correct
`CONFIRM(...)` / `If (OK#1)` guard headlessly takes the *cancel* path
(measured 21.2 LTS 100695: a startup method with `CONFIRM` then `ALERT`
logged before/after markers around both and exited normally). Consequences:
a headless test of a method containing a dialog neither hangs nor fails — it
silently exercises the cancel branch, which is why confirmations belong in
object methods (UI path) and not in shared project methods; and only the
full 4D binary blocks on a real modal (see the launch-check bullet above).

### Waiting on another process

A harness that waits for a device, a session or a worker should wait on
**state**, not on a schedule: timers and `DELAY PROCESS` stretch in an
unattended application (see `skills/4dlang/references/pitfalls.md`, "Timers,
Ticks and Background Windows"), so a tick budget is either too short or paid
in full. Re-read a published status file or a form dump each round and stop as
soon as the condition holds.

A stale helper can keep a resource (a PTY, a port, a lock file) that the
kernel then hands to the new run, producing a green-looking run that silently
talks to nobody. Track the helpers this run starts and stop only those
verified PIDs. A matching script name or path alone does not establish
ownership; leave other processes alone and report a blocking resource.

### When a Startup Method Dies With No Output

A method that stops early leaves nothing behind: exit code `1` and an empty
stdout, which is indistinguishable from a crashing binary. Work in this
order -- each step costs one run and narrows the cause.

1. **Handle the error first.** `ON ERR CALL` as the method's first
   statement makes 4D name the failure instead of vanishing:

   ```4d
   ON ERR CALL("dump_on_err"; ek local)
   ```

   ```4d
   // dump_on_err.4dm -- called with no parameters
   var $first : Object
   ON ERR CALL(""; ek local)   // a failure in here must not re-enter
   $first:=Last errors[0]
   // one statement, one line: 4D has no line-continuation character
   LOG EVENT(Into system standard outputs; "failed in "+Error method+":"+String(Error line)+" ("+String($first.errCode)+"): "+$first.message)
   ```

   `ek local` keeps the handler inside the method; restore it with
   `Method called on error(ek local)` if the method is long. There is no
   `Error description` or `Error code` variable (both read as empty):
   the message is `Last errors[0].message`, and `Error formula` is the source
   text of the failing call.

   A subroutine that ends with `ON ERR CALL("")` (the usual "clear my
   handler" line) disarms the *caller's* handler for the rest of the
   process: after the call, errors surface as raw `4DRT` alerts and the
   test's `dump_on_err` never sees them. A subroutine that installs its
   own handler should capture and restore the previous one instead.

2. **Install the handler before anything can fail**, because the locations
   that fail silently are the ones a handler installed late never reaches:
   reading `--user-param`, resolving `Application file`, opening the first
   `File()`.

3. **Number the steps** when the handler still is not enough. Traces are
   the only line information a headless run has:

   ```4d
   LOG EVENT(Into system standard outputs; "dump t04 xlf="+$xlfPath)
   ```

   The highest number printed is the last statement that completed. Use
   `LOG EVENT(Into system standard outputs; ...)`, not `TRACE`, which needs
   a debugger; see "Tips".

4. **Isolate calls that go through a component or `SystemWorker`.** A
   prebuilt component's worker-backed call can abort a startup method with
   no error at all -- no `ON ERR CALL`, no `QUIT 4D`, exit code 0 -- when
   another native command already failed in the same method. Give those
   calls their own `--startup-method` and write a step marker before each
   one so an abort still tells you where it happened:

   ```4d
   $build.file("step.txt").setText("show")
   $handle:=$overlay.show($options; Null)
   $build.file("step.txt").setText("shown")
   ```

   The file content after a silent death is the only post-mortem evidence you
   get; treat a missing final marker as a `failed` step, not as `not_run`.

5. **Do not use `QUIT 4D` as the early-out of a failure branch.** 4D queues
   it for the end of the current method rather than aborting, so a guard
   that reports a problem and quits then falls into the code it was
   guarding, and the cascade of later errors buries the first one. Verified
   live: after a "no such file" message, `QUIT 4D(1)` was followed by the
   `File("")` call it was meant to skip. Structure the method so the failure
   branch is an `Else` / `Case of` arm that simply ends, and let `QUIT 4D`
   fall through once at the bottom.

With a handler installed, execution also **continues past** the statement
that raised, so read the log as interleaved rather than sequential: the
first error is the real one, and the ones after it are its consequences.

### File-sandbox chokepoint: SIGSEGV at open

Under a write-restricted file sandbox (a workspace-write policy that denies
writes outside the workspace), both `tool4d` and full `4D` crash **at open**,
before any method runs: exit code `139` (SIGSEGV) in
`V4DPackageManager::CheckCacheFolder`, a null dereference reached because the
process could not write its dependency cache. The diagnostic log names the
real cause:

```
[602] Cannot open file inuse.txt (.../Library/Caches/4D/Dependencies)
Operation not permitted
```

The crash reproduces on every build tried and on unrelated projects, so it
reads as "this 4D build is broken" rather than "the sandbox did it". Run 4D
invocations with filesystem write access to the user cache
(`~/Library/Caches/4D`), not just the workspace. Measured on 21 R5
(100175 / 100176 / 100189) in
the sample application.

## Driving a GUI Form with Synthetic Clicks

4D form objects are **not exposed to accessibility**: System Events sees only
window chrome (close/zoom/minimize buttons), so UI-scripted clicks cannot
reach form controls. Drive real interactions with synthetic CGEvents instead
(mouse down/up, and keyboard events with `keyboardSetUnicodeString` for
typing), posted from `osascript -l JavaScript` (step 5). Verified live: tab
controls (built-in `gotoPage` action), buttons, text inputs and drop-down
selections all react to synthetic clicks, and a multi-step flow can be
driven without a human.

Procedure that worked:

1. Get window bounds from `CGWindowListCopyWindowInfo` (window title is the
   form title). Form content starts below the title bar (~28 pt).
2. Locate click targets by OCR **bounding boxes**, not by guessing from form
   JSON: capture the window (`screencapture -l <id>`), OCR with
   `VNRecognizeTextRequest` per-observation bounding boxes (normalized 0-1,
   origin bottom-left — convert to top-left), and click the label centre.
   Tab labels merge into one OCR observation; derive per-tab centres from
   the merged span's evenly spaced labels.
3. **Activate the app first** (`tell application "4D" to activate`): the
   host desktop's frontmost window silently swallows clicks aimed at the
   covered 4D window — the cursor moves, the click lands on the wrong
   window, and nothing appears to happen. Confirm the target is actually
   visible with a full-screen capture before blaming coordinates.
4. **`System Events` `click at {x, y}` is a silent no-op on 4D controls.** It
   performs an accessibility press on the element under the point, which is
   the window, so it returns `window "..." of application process 4D` without
   an error and nothing fires (a refresh button left `observedAt` unchanged).
   Post real mouse events instead. The permission is **Accessibility**
   (Privacy & Security ▸ Accessibility, for the app that hosts the agent's
   shell), not the Automation toggle for System Events; without it every
   System Events click fails with `-25211 ... not allowed assistive access`.
   Open the pane directly with
   `open "x-apple.systempreferences:com.apple.preference.security?Privacy_Accessibility"`.
   Changes may need the host app restarted.
5. Post the events from `osascript -l JavaScript`, not a compiled Swift
   helper: it runs under the host app's grant, while a freshly compiled binary reported
   `AXIsProcessTrusted() == false` and its events were dropped. Coordinates are
   **points**, not screenshot pixels (divide a Retina capture by its scale, and
   by the downscale factor if the image was shrunk for display):

   ```js
   // click.js -- osascript -l JavaScript click.js X Y
   ObjC.import('ApplicationServices');
   function run(a) {
     const p = $.CGPointMake(parseFloat(a[0]), parseFloat(a[1]));
     for (const t of [$.kCGEventMouseMoved, $.kCGEventLeftMouseDown, $.kCGEventLeftMouseUp]) {
       $.CGEventPost($.kCGHIDEventTap, $.CGEventCreateMouseEvent($(), t, p, $.kCGMouseButtonLeft));
       delay(0.1);
     }
   }
   ```

   Do this only when the user asked for a watched live test (see
   [shared desktop](references/shared-desktop.md)); a modal `CONFIRM` dialog
   is then reachable too, and its buttons can be clicked the same way.
6. Verify each step by re-capturing and OCR-ing: page content after a tab
   click, the results label after a button click, the re-ordered list box
   after a search. OCR misreads glyphs (類似度 → 瀬似度); confirm wording in
   the XLIFF/HTML source before reporting a text bug.

## Compile Check

The canonical whole-project compile, for a project without component
dependencies (with them, read the next section):

```4d
// compileTest
MESSAGES OFF  // the compiler's progress MESSAGE can abort a tool4d run
var $r : Object:=Compile project({targets: ["arm64_macOS_lib"; "x86_64_generic"]})
File("/PACKAGE/compile.json").setText(JSON Stringify($r; *))
QUIT 4D
```

```sh
"$TOOL4D" --project "$PWD/Project/MyDemo.4DProject" \
  --startup-method=compileTest --dataless --skip-onstartup
```

`/PACKAGE` in the startup method resolves to the **project folder root**
— the directory that *contains* `Project/` — so `compile.json` lands
next to `Project/`, not inside it. Measured on 21.2 LTS (100695).

Read `compile.json`: `success` true and an empty `errors`. If tool4d
aborts the method at the compiler's progress dialog instead (seen on
21.2 LTS 100695 even with `MESSAGES OFF`), run the same method with the
full `4D --headless` binary; the details are in
`skills/4dlsp/SKILL.md`, "Compiling headless with `Compile project`".
Install the
method in a scratch copy of the project when it should not be committed.
When refreshing a disposable scratch copy you own with `rsync --delete`,
confirm the destination first; never use this on a user's project. It also
**deletes the scratch-only files** (capture-chain methods, mock variants,
`compileTest` itself) — re-create them after every sync, or exclude them;
the symptom of a wiped method is `[-10508] Project method not found` at
startup, which reads like a project defect.
This catches what `4dlsp` misses (undeclared variables, form-method
parameters; see "The compiler also finds defects interpretation forgives").

Two defect shapes from one interpreted-only HDI demo (21 R5, 110 errors
-> 0), both invisible in interpreted runs and only partly visible to
`4dlsp`:

* **Form variables referenced by object `dataSource` need a `Compiler*`
  method.** `var vtPaddingTop : Integer` inside the form method does not
  satisfy the compiler ("variable not clearly defined in method
  (Compiler...)"): in compiled mode a `var` in a method is local to that
  method, while object methods and `dataSource` bindings read the process
  variable of the same name. Declare every such variable once in
  `Compiler_Methods.4dm` (invisible attribute); interpreted behaviour is
  unchanged because `Compiler_Methods` never executes.
* **Variable names collide case-insensitively with table names.** A local
  `var Infos : Collection` next to an `INFO` table compiled as five
  "variable INFOS not defined" errors -- the compiler resolves `Infos`
  to the table. Rename the variable (`$infos`) rather than the table.

## Compiling with a Component Dependency

A host project that calls `cs.<ComponentName>.<Class>` needs the component
installed. For the declaration file and `Components/` staging, see
[4dproject: dependencies](../4dproject/references/dependencies.md) and
[4dcomponents](../4dcomponents/SKILL.md).

`tool4d` does not run the Dependency manager, but it does load a component
staged in `Components/`, so an **interpreted** run works after staging.
Two constraints follow that the declaration alone does not imply: tool4d
cannot resolve a `github`+`tag` entry (`PackageManager Dependency '<name>'
cannot be found`), and it executes `On Startup` before `--startup-method`.
The working recipe for a host project is therefore: stage the component
into `Components/`, copy the project to a scratch folder, replace
`Project/Sources/dependencies.json` there with
`{"version":2100,"dependencies":{}}`, and pass `--skip-onstartup`. Keep the
real github+tag declaration in the repository and never commit the staged
component or the empty scratch declaration.

Staged executables must keep their Unix modes, or the first process call
fails with `launch_failed` / `POSX [13] Permission denied`; see
[4dproject: dependencies](../4dproject/references/dependencies.md#headless-validation).

Do not promise the same for compilation — but do attempt it, because the
outcome depends on the build. `Compile project` resolved the staged
component's class store on 21.2 LTS (100694) and 21.3 LTS (100715): a host
project with `Components/<name>.4dbase` present compiled with
`success:true` and zero errors, and the same pass found six
`The variable IS NUMBER has not been explicitly declared` errors and a
one-parameter `Round` that every interpreted run had accepted. Other builds
report `The class cs.<Name> is unknown` plus warnings for every member beyond
`new()`; the cause and the tested builds are in
[4dproject: dependencies](../4dproject/references/dependencies.md#headless-validation).
`Compile project` returns a status object; a zero tool exit without a fresh
`success:true` in that file is not compilation success, so run in a fresh
scratch copy with a new report path and treat a stale report as `not_run`.

When the compile happens in the IDE instead, read
`Data/Logs/<project>_errors.xml` (enable `<options error_file="true"/>`
once in `Project/Sources/settings.4DSettings`; `skills/4dlsp` covers the
format and the `tool4d --opening-mode=compiled` smoke test). Do not
screen-scrape the `シンタックスエラー` dialog and do not OCR a screenshot of
it: the XML is one small file that names the method and the line, and it
does not depend on which window is frontmost.

When that happens:

1. State that compiled-mode evidence is `not_run`; keep the interpreted
   runtime acceptance that actually exercised the component.
2. Compile in the 4D IDE with the dependency installed through the
   Dependencies panel, and say that path is unverified rather than
   inferring success from the interpreted run.
3. Do not shadow `cs` with variants or delete type declarations to make
   the diagnostics disappear; the host code is correct for the runtime and
   for an IDE compile.

### The compiler also finds defects interpretation forgives

Even when the class-store error blocks the build, the run is worth doing:
`Compile project` type-checks code the interpreter happily executes. These
came out of projects that ran clean under `tool4d`:

| Interpreted code | Compiler verdict | Fix |
|---|---|---|
| `$file.parent.create()` as a statement | `This function has been called as a procedure.` | `create()` returns a Boolean; assign it (`$made:=$file.parent.create()`), do not declare it as `4D.Folder` or the next error is `Impossible to cast Boolean to 4D.Folder` |
| `For each ($item; $collection)` in a class function or method, with no `var $item` anywhere | `The variable $ITEM has not been explicitly declared.` (reported once per use, name upper-cased). `validate` and `check-syntax` stay silent | declare it: `var $item : Object` (or add it to an existing `var` line). The loop variable is not auto-declared in compiled mode |
| `#DECLARE($params : Object)` at the top of a form method (`Forms/<Name>/method.4dm`) | `Too many parameters have been passed to this method.` and `The parameter $1 has not been explicitly declared.`, `code.type` `formMethod`. Silent when interpreted and under `validate` | remove it; a form method receives no parameters, read `Form` (see [4dform](../4dform/SKILL.md)) |
| `ON ERR CALL("handler"; ek local)` whose method reads `$1`, `$2`, `$3` | `The parameter $1 has not been explicitly declared.` | remove the parameters: a handler is called with none (`skills/4dlang/references/pitfalls.md`), so `$1`..`$3` are never set and a `#DECLARE` only silences the compiler. Read `Last errors`, `Error method`, `Error line` and `Error formula` instead (the `dump_on_err` sample above) |

`Compile project` does not choke on form-bearing projects: with forms
present it still returned a normal status object with `formMethod`
errors, and with the form methods fixed it returned `success:true`. Do not
attribute a failed compile to the `Forms/` folder before reading `errors`;
if a form-load crash (`VFormList_json::_LoadFolder`) is ever seen, bisect by
removing one `Forms/<name>/` at a time in a scratch copy.

Fix these rather than dismissing every diagnostic as the dependency's
fault. Once fixed, what remains is the useful baseline: one error per
unresolved component class (the class store) plus one warning per member
the host uses beyond `new()`. Anything beyond that list is the host's own
code.

## Definition of Done

A CLI task is complete when all three hold. Each is a shell check, not a
judgement. Report each explicitly.

1. **The process exited with the expected code.** For a run that is meant
   to succeed that is `0`. A `0` is necessary but not sufficient: a failed
   `ASSERT` or a runtime error still exits `0` ("Exit Behavior" above), so
   for a test suite the absence of `PASS` on stdout is the failure signal.

2. **The expected artifact exists and is non-empty** -- and was written
   by *this* run. Use a new output path in a disposable working directory;
   never delete or overwrite a differing user file to eliminate stale output.

3. **The process terminated by itself.** A run that never returns has not
   succeeded, however plausible its output looks. This is what `QUIT 4D`
   is for, and why "Where to Place `QUIT 4D`" places it in the last
   chained method: with a non-blocking `DIALOG` the process stays alive
   until something quits it.

Putting the three together:

```sh
BIN="/Applications/4D 21 R3/tool4d.app/Contents/MacOS/tool4d"
OUT="<project>/output.png"                     # /PACKAGE = the folder that contains Project/

test ! -e "$OUT" || { echo "Output already exists; choose a fresh path"; exit 1; }
"$BIN" --project "<project>/Project/x.4DProject" \
       --startup-method project_form_to_image \
       --user-param "MyForm:1:/PACKAGE/output.png" \
       --dataless
rc=$?                                          # gate 1

test "$rc" -eq 0 && test -s "$OUT" && echo "DONE" || echo "NOT DONE (rc=$rc)"
```

The shell regaining control is gate 3. To bound a hang rather than wait
on it, wrap the invocation:

```sh
timeout 120 "$BIN" ... ; rc=$?    # rc 124 means it hung
```

`timeout` comes from GNU coreutils and is not present on a stock macOS.
Where it is unavailable, run in the foreground and treat a command that
has not returned as a hang -- then check `QUIT 4D` placement, and check
whether `DIALOG` was auto-dismissed because the run used a headless
binary.

For a test-suite run, gate 2 is the `PASS` marker rather than a file (swap
`--dataless` for `--data ... --create-data` when the suite touches `ds`):

```sh
"$BIN" --dataless --startup-method=test_all --project=<project>/Project/<name>.4DProject \
  | tee /tmp/run.log
rc=${PIPESTATUS[0]}
test "$rc" -eq 0 && grep -q PASS /tmp/run.log && echo "DONE"
```

### What the done-gate cannot catch

The gate proves that a file was produced. It never proves that the file
shows what you asked for. A capture can exit `0`, write a valid,
non-empty, correctly-sized PNG, and show the wrong thing -- with no
error anywhere. The three ways this happens are all documented behavior,
not speculation:

* **Wrong content.** `FORM SCREENSHOT` called with a form name renders
  the Form Editor's static template. It never runs `On Load` and never
  reflects a `Form.xxx` value, so an input bound to `Form.myText` renders
  the literal text `Form.myText`. The capture is correct; the
  expectation was wrong. Use `dialog_screenshot` when you need the
  runtime appearance.
* **Wrong styling.** `FORM SCREENSHOT` with a form name (the static
  template) does not apply CSS stylesheets; printing to PDF does. After
  `FORM LOAD`, the picture form (`FORM SCREENSHOT($pict)`) does resolve the
  stylesheet geometry (see
  `skills/4dform/references/screenshot-rendering.md`). A PNG that disagrees
  with the stylesheet is the expected result of that path, not a defect.
* **Wrong page.** A page number beyond the form's page count is clamped
  to the last page, and a page below `1` is clamped to `1`. Clamping is
  silent: you get a valid capture of a page you did not ask for. Confirm
  the page count with `FORM GET PROPERTIES` rather than assuming the
  request was honored.

`skills/4dform/references/screenshot-rendering.md` is the authority on
what a capture shows, per object type and per property. Read it before
concluding from an image that a form is wrong -- it is the single most
common source of false alarms. Do not modify a form to "fix" something
that section says the static template never renders.

Two adjacent failures are **not** in this class, because the gate does
catch them: running a `DIALOG`-based method under a headless binary
either produces no file or hangs, and a `--user-param` with fewer than
three colon-separated segments returns silently without writing one.
Gates 2 and 3 catch both. Note that the form name and page number must
not themselves contain a colon, or the value splits into the wrong
segments.

## Bundled Startup Methods

The eight shipped methods in `assets/` provide form capture and execution; they are project methods, not 4D built-ins. Select the right engine and install only on an isolated project copy when needed.

### Contracts

Read the [method contracts](references/bundled-startup-methods.md#contracts) for parameters, prerequisites and output behavior.

### The `dialog_screenshot` Chain

For runtime screenshots, read the [chain and GUI safeguards](references/bundled-startup-methods.md#the-dialog-screenshot-chain).

### Installing a Bundled Method

Follow the [installation and collision checks](references/bundled-startup-methods.md#installing-a-bundled-method).

## Startup-Method Patterns

The patterns below are for writing your own startup method when the
bundled ones do not fit. They are the same techniques the bundled methods
use.

### Pattern 1: Direct Test (no UI needed)

Run commands against variables and write the result to a file:

```4d
//%attributes = {"invisible":true}
var $st : Text
$st:="Hello World"
ST SET ATTRIBUTES($st; 1; 6; Attribute bold style; 1)

var $result : Object
$result:={}
$result.styled:=$st
$result.plain:=ST Get plain text($st)
$result.length:=Length($st)

var $file : 4D.File
$file:=File("/RESOURCES/tests/result.json")
$file.parent.create()
$file.setText(JSON Stringify($result; *))

QUIT 4D
```

```bash
tool4d --project path/to/project.4DProject --startup-method test_method --dataless
```

### Pattern 2: Form + DIALOG (UI needed)

To observe form-level behavior -- `On Load`, object methods, `Form`
population -- open the form and serialize the `Form` object afterwards:

```4d
//%attributes = {"invisible":true}
var $formName : Text
$formName:="MyForm"

var $form : Object
$form:={}

var $window : Integer
$window:=Open form window($formName)
DIALOG($formName; $form; *)
CALL FORM($window; Formula(ACCEPT))

// $form now contains all Form.xxx values set during On Load
var $file : 4D.File
$file:=File("/RESOURCES/tests/form_result.json")
$file.parent.create()
$file.setText(JSON Stringify($form; *))

QUIT 4D
```

This pattern requires `4D`, not `tool4d`, because it uses `DIALOG`. The
bundled `run_project_form` is this pattern parameterised with
`--user-param` (Pattern 3):

```bash
/Applications/4D\ 21\ R3/4D.app/Contents/MacOS/4D \
  --project path/to/project.4DProject \
  --startup-method run_project_form \
  --user-param "FormName:1:/RESOURCES/tests/output.json" \
  --dataless
```

### Pattern 3: Parameterized with `--user-param`

The value is **not** delivered as a positional parameter: a startup method
declared `#DECLARE($spec : Text)` finds `$1` empty at runtime, and a guard
that quits on empty input then exits silently with no diagnostic. Read the
value back with `Get database parameter` as shown.

```4d
var $userParamValue : Text
var $paramStatus : Integer
  // a function: the bare procedure form fails Compile project
$paramStatus:=Get database parameter(User param value; $userParamValue)
var $params : Collection
$params:=Split string($userParamValue; ":")
// $params[0] = form name, $params[1] = page, $params[2] = output path
```

One generic method can then drive any form/page combination.

### Pattern 4: Runtime Screenshot with `dialog_screenshot`

Combines `DIALOG` (which runs `On Load` code) with `FORM SCREENSHOT`
(which captures the rendered state) in a single CLI call:

```bash
/path/to/4D --project path/to/project.4DProject \
  --startup-method dialog_screenshot \
  --user-param "FormName:Page:/RESOURCES/output.png" \
  --dataless
```

Architecture: `dialog_screenshot` opens `DIALOG` with `*`
(non-blocking), then `CALL FORM(goto_page_then_screenshot)`, then
`CALL FORM(screenshot_and_accept)`.

Full 4D also opens the Design environment (Explorer) behind the dialog.
`FORM SCREENSHOT` captures the form only and is unaffected; a real-window
capture by window ID (`references/shared-desktop.md`) is too. Never take a
whole-screen `screencapture` to look at 4D: 4D is not frontmost, so it
records the user's desktop and other apps (delete such images).

#### Smoke-testing a running app without UI automation

To test flows that start from buttons (open a second window, switch
language), let a scratch startup method call the app's real entry point,
then drive the open form with `CALL FORM(<window>; "<method the button
calls>"; ...)`: the method runs in the form's context, as a click would.
Between steps, log the state as JSON and quit:

```4d
// smoke_log -- appends one step to /PACKAGE/out/smoke.json
#DECLARE($step : Text)
ARRAY LONGINT($windows; 0)
WINDOW LIST($windows)
var $list : Collection:=[]
var $i; $l; $t; $r; $b : Integer
For ($i; 1; Size of array($windows))
	GET WINDOW RECT($l; $t; $r; $b; $windows{$i})
	$list.push({title: Get window title($windows{$i}); process: Window process($windows{$i}); rect: [$l; $t; $r; $b]})
End for 
var $file : 4D.File:=File("/PACKAGE/out/smoke.json")
var $log : Collection:=$file.exists ? JSON Parse($file.getText()) : []
$log.push({step: $step; language: Get database localization(Current localization); windows: $list})
Folder("/PACKAGE/out").create()
$file.setText(JSON Stringify($log; *))
```

`CALL FORM` callbacks queued by the startup method run only when the
form's process is idle. A startup method that keeps running after
queueing them -- for example a wait loop that polls for the capture file
-- starves them: the queued step never executes and the loop times out
with no error. Let the startup method return instead and schedule the
quit from a worker, as in `references/shared-desktop.md` ("Preparing the
window from inside 4D"): the callback then runs at the next idle cycle,
within a few hundred milliseconds of the return. Measured on 21 R5
(100189): a callback queued by a `DIALOG(form; *)` startup method never
ran during a 15-second wait loop in that same method, and ran 20 ticks
after the method returned.

Assert on the JSON from the shell (window count, titles in the new
language, rects kept). Such a log caught a start method that opened two
windows. Keep the harness in a scratch copy, out of the shipped project.

#### Form Rendering Cycle

4D defers form rendering to the end of each execution cycle (a form event
or a `CALL FORM` execution). `FORM GOTO PAGE` and `FORM SCREENSHOT` in
the **same** cycle therefore capture the **old** page.

Chain `CALL FORM` calls instead; each one is a separate cycle:

0. **Cycle 0** (`goto_page_then_screenshot`, first run): with
   `DIALOG(...; *)` the queued `CALL FORM` can execute before the form's
   first display cycle, and a `FORM GOTO PAGE` issued that early is
   silently ignored -- the form then displays page 1 no matter what was
   requested. The shipped asset requeues itself once (`Form.__hop`) so the
   navigation lands on a displayed form.
1. **Cycle 1** (`goto_page_then_screenshot`, second run): call
   `FORM GOTO PAGE($page)`, then issue `CALL FORM(screenshot_and_accept)`.
   Rendering happens at the end of this cycle.
2. **Cycle 2** (`screenshot_and_accept`): call `FORM SCREENSHOT` -- now the
   page is correctly rendered. Then `ACCEPT` and `QUIT 4D`.

```4d
// goto_page_then_screenshot -- called via CALL FORM
If (Form.__hop=Null)  // first run may precede the first display cycle
	Form.__hop:=1
	CALL FORM(Current form window; Formula(goto_page_then_screenshot))
	return 
End if 
FORM GOTO PAGE(Form.__page)
// Chain: screenshot runs in the NEXT cycle, after this cycle renders
CALL FORM(Current form window; Formula(screenshot_and_accept))
```

The same rule applies anywhere state is changed and then observed: the
change and the observation must be in separate execution cycles.

If the target form has a tab control with the `gotoPage` standard action,
the action reverts programmatic `FORM GOTO PAGE` to the tab's own page --
remove the action for the capture and restore it afterwards
(`skills/4dform/references/objects/tab.md`, "Goto Page").

#### Windows Owned by Another Process

`FORM SCREENSHOT($window; $picture)` called from a different process on a
window of a `MODIFY SELECTION` / `MODIFY RECORD` process hung until the
timeout. Run the capture inside that window's own process instead:
`CALL FORM($window; "screenshot_in_form"; $path)`, which calls
`FORM SCREENSHOT($picture)` there (verified for output and input forms).
`CALL FORM` from another process into an idle window is not guaranteed to
run (`skills/4dlang/references/pitfalls.md`): wait for the PNG with a
timeout, and if it never appears fall back to the real-window capture in
`references/shared-desktop.md`.

Find `$window` by title (`WINDOW LIST` + `Get window title`) or by process
name, not with `Frontmost window`: with `--skip-onstartup`, or once
`On Startup` has opened nothing, the Design Explorer is frontmost. List the
window from **inside its own process** with plain `WINDOW LIST($wins)`: the
all-processes form `WINDOW LIST($wins; *)` returned an **empty array** on
21.2 LTS (100695) with the target window open in another process, so a
cross-process search can loop forever. Before trusting an empty result,
rule out a `var $wins : Integer` line ahead of `ARRAY LONGINT($wins; 0)`,
which also leaves `WINDOW LIST` with no array to fill
(`skills/4dlang/references/pitfalls.md`). Conversely, a window list
logged from process 1 of a GUI run **includes the Design Explorer**
(`<Project> - エクスプローラー` / `Explorer`, its own process): exclude it
before asserting window counts or "all windows in one process" (a smoke
check failed on it in a sample application,
21.2 100711). the `--startup-method` already
runs in process 1, so do not hop there with `CALL WORKER(1; ...)` (a
self-queue that never runs); call the app's start method directly so the
window opens in process 1. To probe
a running app (menus, table forms, a language switch), use a test startup
method that calls the app's real entry points and then captures each
window this way. Keep such harness methods out of the committed project.

#### Transparent Window Background

Why `FORM SCREENSHOT` PNGs come back (nearly) transparent in dark
appearance is in `skills/4dform/references/screenshot-rendering.md`: a
dialog can look blank or a title missing. For review and README images,
prefer the real-window capture (`references/shared-desktop.md`), which has
an opaque background. When a `FORM SCREENSHOT` PNG is all you have,
composite it before reviewing (Pillow):
`python3 skills/4dcli/scripts/flatten_screenshot.py dark out.png`
(`dark` = `#1E1E1E`, `light` = `#F6F6F6`). Do not add a form `colorScheme`
just for captures: it changes the deliverable (pinning one is a
deliberate design decision, `demo-presentation`, "Appearance").

#### Scratch Copies

When capturing from a copy of the project, copy `Project/`, `Resources/`
(icons, `.lproj`, CSS images) **and** `Data/` if the forms show records.
Without `Resources/`, every icon renders blank, which looks like a theme
or dark-mode bug.

#### Where to Place `QUIT 4D`

With `DIALOG($form; *)` (non-blocking) the process stays alive while the
dialog is open. Put `QUIT 4D` inside the **last chained method**, after
`ACCEPT` -- not in the startup method, or the process may exit before the
chained `CALL FORM` runs.

## Writing Output Files

Write output next to the project with the filesystem objects, then read it
back from the shell:

```4d
Folder("/PACKAGE/out").create()
File("/PACKAGE/out/debug.json").setText(JSON Stringify($log; *))
```

A missing output file is not proof that the code did not run. The usual
cause is the path syntax, and the write fails without an error:

* Classic document commands (`TEXT TO DOCUMENT`, `BLOB TO DOCUMENT`) take a
  **platform** path, which on macOS is not a POSIX path. In a headless
  21 R5 run, `TEXT TO DOCUMENT("/tmp/x.json"; ...)` wrote nothing while
  `File("/tmp/x.json"; fk posix path).setText(...)` worked. For a POSIX
  path, use `File($path; fk posix path)`.
* `Get 4D folder` returns a system path (`:`-separated on macOS). Append
  only system-path fragments (`Get 4D folder(Database folder)+"output.json"`
  works with `BLOB TO DOCUMENT`); a POSIX fragment such as `"out/x.txt"`
  gives a path that does not exist.
* Locations outside the project may also be blocked by macOS sandboxing:
  prefer the project folder (`/PACKAGE`).

The path APIs themselves (`File`, `4D.File`, `Convert path system to POSIX`,
`Convert path POSIX to system`) are language-level -- look them up via
`skills/4dlang/SKILL.md`.

## Tips

* `QUIT 4D`: always include, or 4D stays open indefinitely in GUI mode.
* Give tool4d a pseudo-terminal where needed. In a shell
  with no controlling tty, tool4d can block in `open()` before printing
  anything, so invoke it as `timeout 180 script -q /dev/null "$TOOL4D" ...`.
  A timed-out or killed tool4d can keep the project locked and the next
  run waits silently; before retrying, stop only a verified process started
  by this run, or wait for the other owner. Measured on 21.2 LTS (100695).
  Where the shell may not allocate a pty (some agent sandboxes), `script`
  itself fails with `script: openpty: Operation not permitted` before
  tool4d starts. Then run tool4d directly under `timeout` with stdout and
  stderr redirected to a file, and end the startup method with an
  unconditional `QUIT 4D` so termination does not depend on the tty
  (21 R5 100233).
* `Application info.headless`: branch behavior on it, for example logging
  to stdout when headless and showing UI otherwise.
* Output format: JSON is easiest to parse; use `JSON Stringify($obj; *)`
  for pretty-printing.
* `LOG EVENT(Into system standard outputs; $message)` prints to stdout,
  the simplest way to get short results out of a headless run. Output is
  **buffered per process** and flushed when that process exits normally: a
  worker's lines can appear after the main task's, and a run killed with
  SIGKILL (or `QUIT 4D` while a worker is still writing) loses them. When a
  run must prove a worker's progress, have the worker write to a file with
  `File(...).setText(...)` instead of relying on stdout ordering. Neither
  channel appends a line break: consecutive `LOG EVENT` messages
  **concatenate into one line** (seen with channel 6 on stderr, 21.2 LTS
  100695), which defeats line-oriented gates such as
  `grep '^\[PASS\]'`. Append `Char(Line feed)` to every message when the
  shell gate greps line by line.
* A GUI run that produces **no output and no artifact** may be stuck behind
  a modal system dialog, not a code defect: macOS shows
  `"4D" would like to access files in "..."` (TCC) when the project or data
  file lives in a protected folder (`~/Downloads`, `~/Documents`,
  `~/Desktop`) and the prompt blocks the whole startup sequence --
  `On Startup` and `--startup-method` never run. Diagnose with
  `screencapture -x` + OCR (or look at the screen): the fix is a human click
  on **Allow**, after which the same command line works. If no human is
  available, copy the whole project (`Project/`, `Resources/`, `Data/`) to a
  scratch directory outside the protected folders -- `/tmp` is not
  TCC-guarded -- and run the identical command line from there; the prompt
  never appears. Measured on 21.2 LTS (100695), macOS 26: a project under
  `~/Downloads` hung windowless on every launch; the same project under
  `/tmp` opened and captured immediately.
* A GUI 4D **cannot open a project while the console is locked**, and
  nothing reports it: launched with `open -g -n -a 4D.app --args --project …
  --startup-method …`, the process stays alive at 0 % CPU (~56 MB), opens
  neither the project nor the data file, creates no window and never runs
  its startup method -- so a quit guard *inside* 4D (a worker that
  `QUIT 4D`s after a delay) never fires either; only a shell deadline plus
  `kill -9` of the run's own PID ends it. tool4d and `4D --headless` are
  unaffected (the same suite ran in 3 s under `4D --headless` with the
  screen locked). Check the lock before a GUI run and skip instead of
  waiting out deadlines:
  `swift -e 'import CoreGraphics; let d = CGSessionCopyCurrentDictionary() as? [String: Any]; print(d?["CGSSessionScreenIsLocked"] ?? 0)'`
  prints `1` when locked (the window list then also shows `loginwindow`
  windows at layer 2000/2001). Measured with 4D 21.2 (100711), macOS 27,
  in a sample application.
* **Code after `ACCEPT` never runs** in an object method: `ACCEPT` returns
  control to the `DIALOG` caller, so the statements following it in the
  button method are dead. Put cleanup (dropping rows created for the
  capture, restoring state) in the dialog *caller*, or run it headlessly
  after the GUI process exits.
* Omit `--dataless` (see "Flags") only when a test must read or write records, and run
  it on a copy of the data file. Note that `--dataless` provides **no ORDA
  datastore**: `ds.<Table>` still resolves to a non-null object, but
  `.all()`, `.query()`, `.first()` and friends abort with `[-10716] Object
  or Collection Expected` or `[-10729] Unknown member method` -- the failure
  looks like a code bug, not a missing data file (verified 21.2 LTS
  100695). Any test touching `ds` needs `--data <abs path> --create-data`
  on a scratch copy.
* A data file already open by a running **GUI 4D** instance is locked: a
  `tool4d` run against it pops an interception dialog
  (`Intercepted 4D Dialog: [MESSAGE]`) and exits 1 with no test output (a
  second **GUI** 4D on the same project instead exits 0 silently; see
  "Contracts"). Copy
  the whole project (`cp -R Project /tmp/scratch`) and run against the copy.
* `[-10508] Project method not found` for a method that exists: check that
  the `.4DProject` file sits at `Project/{Name}.4DProject`, not inside
  `Sources/` (`skills/4dproject/SKILL.md`, "Location of the `.4DProject`
  file").
* A run that opens the data file can rewrite it even when the method only
  reads: the engine builds indexes on first use (`IndexManager ... built
  ...` in the log) and the bytes of a committed `Data.4DD` change. Run
  verification against a disposable copy instead. If a user's data file
  changed, report it and preserve the current file; do not restore or
  overwrite it without the user's explicit decision.
* Runtime error line numbers count from the start of the **method or
  function** (the `Function` line is line 1), not from the start of the
  class file.
* tool4d has no Dependency manager: stage components yourself and prove
  the load by calling one, since the `PackageManager ... cannot be found`
  lines print even when it works -- see "Compiling with a Component
  Dependency" and
  [4dproject: dependencies](../4dproject/references/dependencies.md#headless-validation).
* `SVG EXPORT TO PICTURE` needs an XML tree reference, not SVG text. Passing
  the source text compiles (a reference is a Text) and fails, in the GUI as
  well as headless, with `-9926 The referenced element is invalid` /
  `action_description: "The XML command cannot be executed"`, leaving
  `Picture size` at 0 even for a well-formed document. This was once
  misdiagnosed as a missing rasterizer in `tool4d`. Parse first:
  `$dom:=DOM Parse XML variable($svg)`, then
  `SVG EXPORT TO PICTURE($dom; $picture)`, then `DOM CLOSE XML($dom)`; the
  export then works headless and `Picture size` is greater than 0. An
  unhandled failure like the one above may also abort later calls in the same
  startup method with no catchable error; keeping component or `SystemWorker`
  checks in their own `--startup-method` remains cheap insurance.
* Where `FORM LOAD` stops: an unknown form name raises
  `[81] The form was not found`, which is what makes a load a real assertion
  rather than a no-op. Read objects with the current-form call after
  `FORM LOAD`, not a name-taking variant (`skills/4dform/SKILL.md`, "Headless
  Layout Check"); `FORM Convert to dynamic(<name>)` likewise fails with a
  `[59]` argument error, not because a window is missing. Treat per-object
  property checks as `not_run` without a GUI.
* A `Catch` block is not a logging facility: `Last errors` can be empty
  there (`[-10713] Index in collection is out of range`), and some failures
  (`DOM Parse XML variable(<object property>)`, `[59]`) are caught by `Try`
  yet never reach `ON ERR CALL`. Write a fixed sentinel from `Catch` and
  assert on it; do not build a bridge from `Last errors[1]`.
* A clean `Compile project` does not prove a method can run. Stale or removed
  constants such as `Folder(Home folder)` compile without a single error and
  abort at execution with `tool4d.FiFo [2] The constant value is invalid`,
  which names neither the constant nor the line. When a
  `--startup-method` run dies that way, bisect the constants
  (`fk home folder`, `fk system folder`, ...) before suspecting paths.
* A fix on disk does not reach a 4D instance that is already running. The
  user's open 4D keeps the class and method code it loaded when the project
  opened. If the same dialog returns with the **same line number** after a
  fix that shifted the lines above it, the instance is stale, not the fix
  wrong: ask the user to quit 4D completely and reopen the project. Before
  saying so, prove the fix in a fresh instance of the user's exact build, old
  code against fixed code: a scratch copy of the project for each, and a
  startup method that wraps the call in `ON ERR CALL` (a parameterless
  handler, like `dump_on_err` above, writing `Last errors` to a file), writes a small result object to a file, then
  `QUIT 4D`. Launch with `open -n -a "<exact build>/4D.app" --args
  --project=<copy> --dataless --skip-onstartup --startup-method=<name>`, poll
  for the file, and stop only the PID you started (`references/shared-desktop.md`).
  Observed in 4D 21.2 LTS (100691): the old class raised error 15 and drew 0
  `<rect>`, the fixed class ran clean and drew 3; the user's restart then
  cleared the dialog.

## Smoke Scripts: Locating tool4d and Keeping Assertions Honest

Defects that a fully green smoke script did not catch:

* **Do not pin one tool4d build in the script.** A hardcoded
  `.../tool4d/21R4/100224/tool4d.app/...` breaks the moment that build is
  removed. The standalone installer lays builds out as
  `/Applications/tool4d/tool4d/<release>/<build>/tool4d.app`, so resolve the
  newest one and let `TOOL4D` override it (set it to the build the project
  targets when the newest is a beta; a 4D installer puts tool4d under
  `/Applications/4D <version> (<build>)/` instead, see "Binary Paths"):

  ```sh
  if [ -z "${TOOL4D:-}" ]; then
    TOOL4D="$(ls -d /Applications/tool4d/tool4d/*/*/tool4d.app/Contents/MacOS/tool4d 2>/dev/null | sort -V | tail -1)"
  fi
  ```

* **An assertion must be able to fail.** `Position("px"; $table)>0` passed
  because the row label itself contained "px", so a check meant to prove
  every unit was answered could not have caught a missing one. Have the
  model return data (`rows`, `identical`) and assert on that, not on a
  substring of text built for display.
* **Prose is a claim too.** Notes, captions and README sentences that state
  a count or an error code drifted from the behaviour the self test
  verified, and a green run said nothing about them. When a caption
  states a count, a code or a dimension, assert the same value in the self
  test, or phrase it so it cannot be wrong.
* **Committed artifacts need a comparison.** If a script regenerates files that
  are also committed (example SVGs, previews), diff them and report drift;
  "byte-identical to the committed files" is otherwise an unchecked sentence.

## Screenshot Sanity Check

A written PNG is not proof of a useful capture. Before reporting a
screenshot, check its size and its share of non-background pixels; a
CSS-styled project form captured through
`FORM SCREENSHOT(formName; pic; page)` in `tool4d` produced a valid
996×699 PNG with roughly 1.5% non-background pixels -- effectively blank
for a hand-off. The same project, captured through the `dialog_screenshot`
chain in the full 4D application, produced content-rich pages (100+ KB
PNGs). When the screenshot must show data or styling, use the full 4D app
and verify the result, do not trust the file's existence.

When the agent has no image input, read the capture with macOS **Vision
OCR** instead -- one small Swift binary verifies both the window title
(see `references/shared-desktop.md`, the `winid` helper prints it) and the
rendered text:

```sh
# ocr.swift -- usage: ocr <image.png>
# VNRecognizeTextRequest, recognitionLevel .accurate,
# recognitionLanguages ["en-US", "ja-JP"]; swiftc ocr.swift -o ocr
./ocr /tmp/capture.png
```

The text output is enough to assert the things that matter after a run:
the localised window title, that a version gate shows its error and Close
button, that tab captions and status lines resolved from XLIFF, and that
no `Syntax Error` dialog is stacked in front of the form (a dialog appears
as its own window in `winid`'s list before you even capture). Compile both
helpers once per host; they have no dependencies beyond the OS.

For label-level truncation checks, OCR each label's own rectangle instead
of the full page: crop the object's bounding box from the form JSON
coordinates (small text benefits from a 3x Lanczos upscale before the
request), then compare the recognised text with the expected `:xliff:`
string. Full-page OCR of an 11 px label can still return the complete
text while hiding a one-glyph loss; per-rect OCR makes the comparison
mechanical (character-count and tail match), and a truncated label shows
up as a short read (e.g. `テキストエリ` for `テキストエリア`). Skip
multi-line paragraph objects (they wrap legitimately) and judge those by
full-page OCR instead.

## Tool Dependencies

This skill needs a `tool4d` or `4D` installation on the host. Prefer an
existing one; otherwise download and install it as described under
"Obtaining tool4d" above, and point `4dlsp` at it with `--tool` (see
"Pointing `4dlsp` at it").
Report the detected version before relying on any behavior that is
version-dependent.
