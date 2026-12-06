# Installing a component dependency in a host project

Read `references/component-releases.md` first when the question is *which
version or tag to publish*. This reference is the consumer side: a host
project that wants to call a component's classes.

## Declaring the dependency

`Project/Sources/dependencies.json` is the project's dependency declaration:

```json
{
  "version": 2100,
  "dependencies": {
    "DateTime": {
      "github": "miyako/DateTime",
      "version": "0.1.3"
    }
  }
}
```

The key (`DateTime`) is the component name; 4D's Dependency manager
resolves `github` + `version` to that repository's release asset
(`<repository>.zip`) and installs the unpacked `.4dbase`. Pin an exact
version; floating branches make a build non-reproducible. Declare no version
at all (`{"DateTime": {}}`) only for the local form, where the component
folder is provided beside the project.

**The pin key is `version`, not `tag`.** Declarations written by the IDE on
4D 21 R5 use `"version"`, with `"latest"` and `"4d"` as the two non-numeric
values:

```json
{"dependencies": {"dashboard": {"github": "miyako/dashboard", "version": "latest"}}}
{"dependencies": {"4D AIKit": {"github": "4d/4D-AIKit", "version": "4d"}}}
```

`"4d"` is how the IDE records a component published in 4D's own catalogue
rather than on GitHub. The lock file the IDE maintains
(`userPreferences.<user>/dependencies-lock.json`) echoes the same key back --
`github`, `version`, `loaded`, `found`, `path` for each declared component --
so it is also a way to confirm which key a given build reads.

A wrong key is not diagnosed. The file parses, the dependency stays
declared, and nothing resolves -- which looks like a network or permission
problem. When hand-writing the declaration, compare it against one the IDE
itself wrote. Observed since this note was written (4D 21.2 LTS build
100694, macOS, a host project):
a `"tag"` key is silently ignored -- the manager never resolves it, and the
fix is to rename the key to `"version"`. Treat `"tag"` as unsupported.

| Entry form | Meaning |
|---|---|
| `"NAME": {}` | References a component; the path comes from the project's `Components/` folder or an `environment4d.json` entry |
| `"NAME": {"github": "owner/repo"}` | Fetched from GitHub |
| `"NAME": {"gitlab": "owner/repo"}` | Fetched from gitlab.com; add `"host"` for a self-hosted instance |
| `{"github": "...", "version": "1.2.3"}` | Pins a version; ranges (`1.*`, `>=1.2`, `~1.2`, `^1.2`, `latest`) are also accepted |

Load priority, highest first: the project's `Components/` folder, then
`dependencies.json` (with any `environment4d.json` path override), then 4D's
internal components (4D SVG, 4D NetKit, ...). A local `Components/` copy
therefore wins over the declaration, which is the useful escape hatch for
offline work and for CI where a download may be blocked.

The file must exist **before the first headless open**, even with no
components (`{"version":2100,"dependencies":{}}`); see `layout.md`,
"dependencies.json".

Only the full 4D application (IDE) acts on this file. `tool4d` does not —
see "Headless tool4d" below.

## Where a local component is picked up

| Location | Notes |
|---|---|
| `<project>/Components/<Name>.4dbase` | Highest priority; the folder 4D and `tool4d` load at startup. `<project>` is the folder that contains `Project/`: `…/host/Components/CardDAV.4dbase`, **not** `…/host/Project/Components/`. Use this for a component copied by hand or by a script. |
| `<project>/<Name>.4dbase` (beside `Project/`) | Resolved by the Dependency manager as a local dependency; **not** loaded by `tool4d`. |

A component package is a folder whose name ends in `.4dbase`:

* **compiled**: the `.4DZ` file, `Resources/` and native `Libraries/`
  (what a release ZIP contains);
* **source**: a `Project/` folder with the component's `.4dm` sources.

An interpreted host can use either; a compiled host requires a compiled
component. Do not edit files inside a downloaded component: it is a
dependency, and its revision is the release tag.

Staging one level too deep -- `<project>/Project/Components/<Name>.4dbase` --
is silently ignored: the folder is read, never loaded. `tool4d` prints the
usual pair `PackageManager Dependency '<Name>' cannot be found ()` and the
first `cs.<ComponentName>...` call then fails with
`4DRT [-10716] Object or Collection Expected.` because the class store is
`Null`. Observed with CardDAV 0.1.2 on macOS 27.2.1 arm64 / 4D 21.2 LTS
(21.100694); moving the same files up one level fixed the run immediately.

Host code reaches the component through the component's declared class
store, `cs.<ComponentName>.<Class>`. Inside the component the same class is
`cs.<Class>`; the namespace exists only in the host.

## Headless tool4d

`tool4d` has no Dependency manager. With a declared dependency it logs:

```
PackageManager No component to fetch dependencies ()
PackageManager Dependency 'DateTime' cannot be found ()
```

(the pair prints on every run, even when `Components/<Name>.4dbase` is
present and the component works: it is a package-manager diagnostic, not
proof that the load failed -- call something from the component, for example
`cs.Ns.Class.new().version()`, for real evidence). With the component not
staged, the dependency is simply absent: `cs.DateTime` is `Null` at
runtime and calls fail with an “Object or Collection Expected” error.

One exception: a dependency that is already in the shared download cache
(`~/Library/Caches/4D/Dependencies/.github/<owner>/<repo>`, populated by GUI
sessions) loads under `tool4d` without staging -- a cache hit needs no
fetch, so `cs.<Component>...` works while the warning pair still prints.
Measured on 21.2 LTS (100694): a host project whose only copy of a
component was the cache ran its full headless component test suite green
under `tool4d` while logging `PackageManager Dependency 'tcp' cannot be
found ()` on every run. The cache log (`cache.log` in the same folder)
records what each GUI session resolved, including the component's own
transitive declarations.

Installing and staging the component yourself is required:

1. Download the release asset (`<repository>.zip`) from the GitHub
   release API for the pinned tag and unpack it under `Components/`.
2. Verify `Components/<Name>.4dbase/<Name>.4DZ` (compiled) or the
   `Project/` folder (source) exists before running.
3. Keep `Components/` out of version control; it is a fetched artifact.
   Regenerate it from the pinned tag instead of committing a binary.

A short Python stand-in for the download is enough — resolve
`https://api.github.com/repos/<owner>/<repo>/releases/tags/<tag>`, pick the
asset whose name is `<repo>.zip`, and reject archive members that escape
the destination directory. Do not duplicate the Dependency manager's
prerelease selection rules; ask for the exact tag.

Restore the archive's unix mode bits as well. `zipfile` writes every member
as 0644, so a component whose CLI ships as a regular executable loses its
exec bit; each call that spawns it then fails with
`tool4d.POSX [13] Permission denied` and `launch_failed` in the envelope,
which reads like a component bug rather than an unpacking one:

```python
mode = (member.external_attr >> 16) & 0o777
if mode:
    target.chmod(mode)
```

The same rule applies to any tool the skills provision from a ZIP.

Observed locally with the DateTime 0.1.3 release: `Components/` staging
works for **interpreted** runs and for `tool4d --startup-method=<method>
--user-param=<json>`, and the component's CLI executes normally.

The lock file is not the evidence. `userPreferences.<user>/dependencies-lock.json`
is written on every run and recorded `"loaded": false, "found": false,
"path": ""` for a `tool4d` run in which the hand-staged `Components/` copy
loaded and the component's `version()` returned `0.1.2`. `tool4d` has no
Dependency manager, so the lock answers a question nobody asked; read the
component's own `version()` instead.

`Components/` is not the only place `tool4d` will find it. `tool4d` never
downloads anything itself, but it has a dependency cache, parallel to the IDE's
and separate from it:

| Tool | Cache root (macOS) |
| --- | --- |
| 4D IDE | `~/Library/Caches/4D/Dependencies/.github/` |
| `tool4d` | `~/Library/Caches/tool4d/Dependencies/.github/` |

Both use `<owner>/<repo>/<tag>/` for the unpacked component plus a sibling
`<tag>.json` recording the tag identity (`github`, `tag`, `archiveURL`,
`archiveSize`). Opening the project once in the IDE leaves a copy that can be
primed into `tool4d`'s cache, which avoids fetching anything and keeps the
project folder clean:

```sh
cp -R ~/Library/Caches/4D/Dependencies/.github/<owner>/<repo>/<tag> \
      ~/Library/Caches/tool4d/Dependencies/.github/<owner>/<repo>/<tag>
cp    ~/Library/Caches/4D/Dependencies/.github/<owner>/<repo>/<tag>.json \
      ~/Library/Caches/tool4d/Dependencies/.github/<owner>/<repo>/<tag>.json
```

Copy the `<tag>.json` with the folder; alone it leaves the tag unresolved.
Observed on 4D 21.2 LTS (build 21.100694) and 21 R5 on macOS with
DraftEmail 0.1.4: before priming, the component's classes were unknown to a
`--startup-method` run; after priming, the same project ran
`cs.DraftEmail.Composer.version()` successfully with no `Components/` folder.
`install-components` (see `4dlsp`) reloads what such a cache supplies; it does
not populate one.

Never commit a populated `Components/` folder that the dependency declaration
reproduces; ignore it and let the Dependency manager or a local install supply
it.

## Compile-time limit: the class store is not resolved under tool4d

`Compile project` in a `tool4d` session does **not** see a dependency
component's class store. Compiling a host that calls
`cs.DateTime.DateTime.new(...)` produced, on 21.2 LTS (builds 21.100691
and 21.100694) and 21 R5 (21R5.100176):

```
error: The class cs.DateTime is unknown.
warning: The function or property convert does not exist on type cs.DateTime.DateTime. (550.2)
```

The same result appears with the compiled release staged in
`Components/`, with the component's source project staged there, with the
component at the project root, and when `Compile project` is called from a
separate helper project with the component staged in both. The release's
generated `Resources/en.lproj/syntaxEN.json` lists only `new()` for
`cs.DateTime.DateTime`, so the compiler never learns the method
signatures; the class-store error follows from the same missing metadata.

This is not universal. On the same 21.2 build (100694) and on 21.3 LTS
(100715), a host with the `miyako/shadow` release staged in `Components/`
compiled under `tool4d` with the component's class store resolved
(`skills/4dcli/SKILL.md`, "Compiling with a Component Dependency"). The
difference observed is the component, not the build, so attempt the compile
and report what it returns instead of assuming either outcome.

Practical consequences for a **host** project (not a component project):

* Treat an interpreted run against the real component as the acceptance
  evidence for headless CI. Do not promise a compiled-mode check there.
* Keep host code typed as `cs.<ComponentName>.<Class>`: that is the API
  the IDE compiles against once the Dependency manager has installed the
  dependency.
* Compile in the 4D IDE, where the Dependencies panel performs the
  install. This reference has not verified that IDE compile path on a
  clean machine; say so in evidence instead of inferring it from a
  successful interpreted run.
* This is about hosts of a dependency. Compiling a component's own
  matrix project has no such class-store dependency.

## Minimum host wiring checklist

* `Project/Sources/dependencies.json` pins the tag.
* `Components/<Name>.4dbase` exists before any headless run.
* The component's version is visible in the UI or a test report
  (`version()`), so a stale staging is detectable.
* One interpreted acceptance run exercises a success case, a rejection
  (`ok:false` with an error code) and a batch call with a mixed result.
* Probe the pinned release from the *host* before building a demo on it. A
  component can pass its own contract tests and still fail in a host: the
  `miyako/shadow` 0.3.1 release rejected every successful `generate()` with
  `invalid_protocol` because two validation branches in `_validEnvelope` were
  inverted — a wrapper bug that a self-test driving the CLI directly never
  reaches. One call is enough —
  `$tool:=cs.Name.Class.new(); $r:=$tool.version()` shows the class store
  resolves, and one real call shows the envelope:
  `$r:=$tool.generate($in; $out; $opts)` must report `ok:true`, a `width` and a
  file on disk. If it does not, either pin the last good tag or stage the
  release, patch it, and say so in the README and in a findings document, so a
  reader does not mistake a private fix for released behaviour.
* Expect a release whose sources are shipped (not just a compiled `.4dbase`) to
  be *loaded* interpreted but still fail the IDE's compiler. `miyako/shadow`
  0.3.1 opens with a modal *syntax error* on `Generator._execute` while every
  `tool4d` run is green, so a host project looks broken to a reader who only
  double-clicks it. The check is cheap: open the host once in the GUI before
  publishing and note what the first window says, or say in the README that a
  launch-time compiler dialog can be dismissed with *Continue*.
