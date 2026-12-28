---
name: demo-shareable-repo
description: >
  Turn a 4D demo project into a repository that attendees can clone and run
  on their own machine: survey for hidden config and leftovers, the optional
  .agents skills submodule with its weekly update workflow, opening straight into
  the demo form, first-launch downloads with in-form status, UI language
  following the OS, version pinning, and the bilingual developer-facing
  README. Use when preparing, polishing or publishing a demo, webinar or
  seminar project that will be shared.
---

# Attendee-Shareable Demo Repository

Attendees clone the repository, open it in 4D and expect it to work with
no explanation. Everything they need is either in Git, downloaded
automatically, or one documented download from Releases.

## Related

| Topic | Skill |
|---|---|
| Inherited-project survey (compatibilityVersion, hidden config, scratch methods, trash) | `4dproject` ("Surveying an Inherited Project") |
| Companion pages served from project/component WebFolders, live route verification, attendee network/security requirements | `references/web-companions.md` |
| Large data files: Git, LFS or release ZIP | `demo-data-distribution` |
| Generated per-language sample data, regenerate button | `demo-sample-data` |
| Local embedding models | `4dembeddings` |
| Vector-search demo specifics | `demo-vector-search` |
| Live presentation, Japanese audience | `demo-presentation` |
| Localising the demo end to end | `demo-localise` |
| HDI ("How do I") repositories: splash form, README intro and branch table | `demo-hdi` |
| Launcher form, language toggle, side-by-side windows | `demo-launcher` |
| Old vs new technique in one demo, before/after captures | `demo-feature-comparison` |
| Earlier template preferences and what changed | `references/template-baseline.md` |
| Localisation | `4dlocalise` |
| Visual polish | `polish-ui-pass` |

## Workflow

One branch per effort. Stop after the survey and after each effort for the
owner's review.

1. **Survey** (`4dproject`) and record findings before changing anything.
   Record the audience, what the demo is *about* (polishing must not hide
   the subject, e.g. the Fluent UI forms), and whether attendees get data
   or generate it (`demo-sample-data`). Existing templates are examples,
   not rules: confirm each preference against the current requirements
   (`references/template-baseline.md`).
2. **Version.** The README badge and Requirements name the release that
   `compatibilityVersion` encodes. A value **newer** than the release the
   repository is named for (a "21R5" repo carrying 2160 = 21 R6) is a
   mismatch to investigate; an **older** one is not by itself a defect
   (`4dproject`, "Surveying an Inherited Project"). The compatibility value
   alone does not establish the lowest supported release: check the APIs,
   components and actual target builds. Changing it is the owner's decision
   because it can change behaviour. The README names the exact verified build.
3. **No hidden configuration.** Anything git-ignored that the demo needs
   (`AIProviders.json`, API keys, local paths) breaks for attendees.
   Prefer local, keyless services (`4dembeddings`); otherwise document the
   exact file to create.
4. **Components** through `dependencies.json` only, pinned to released
   versions; never commit `Components/` builds.
5. **Opens into the demo.** `On Startup` opens the main form directly, or
   a launcher when the demo has several forms (`demo-launcher`); no
   splash, no menu hunt (HDI demos keep their branded splash as the
   start form: `demo-hdi`). Show progress and readiness **in the form**
   (status line, disabled actions until ready), not in alerts. Use the
   `4dstartup` pattern (worker, reuse an open window, menu bar, `DIALOG(*)`,
   localised window title).

   In a non-HDI demo, a splash inherited from a template can still serve
   as the **version gate**: it shows the
   required version and turns its button into "Close" when
   `Application version` is too old. Keep the form for that case only --
   open the demo directly when the version is new enough, and show the
   splash when it is not. Identify splash code the demo does not use (for
   example a licence check for an unrelated product) before removing it.
   Review the demo form's `On Close Box`: an inherited `CANCEL` can leave
   attendees unable to close it, but preserve legitimate confirmation and
   unsaved-edit protection rather than forcing an unconditional close.
6. **First-launch downloads**, when authorized (models, data), show size and progress, go
   to a stable per-user cache (e.g. `~/.GGUF/<repo>`), and are reused on
   later launches. Verify the source and artifact integrity before use.
7. **Language.** UI follows the OS language, en + ja XLIFF (`4dlocalise`),
   or, when the presenter or attendees need both, an in-app language
   switch on the start screen (`4dlocalise`, "Switching Language at Runtime").
   Decide separately whether the **data** and sample inputs are localised.
   If a generator builds data in the current UI language, the shipped data
   file has one language: say which in the README and how to rebuild it in
   the other (e.g. the "create sample data" button).
8. **Clean up.** Identify scratch or destructive methods (e.g. one that nulls
   every vector and ends with `TRACE`), apparently dead code, obsolete locale
   labels in `menus.json`/`folders.json`, and vendored `.agents/skills` copies.
   Verify ownership and usages, then remove or change only what the owner
   authorizes; do not assume non-English text is obsolete.
   Also sweep: default names (`Barre #1`, `Button`), typos in object names
   (`bPrrint`), headers and comments copied from another demo, duplicate
   sample names, placeholder modal `ALERT`s wired to buttons whose real
   purpose is visual (an icon inside an input needs visible in-form
   feedback, not a dialog with hardcoded English), and latent bugs a live
   demo will hit (cancel paths that
   dereference null). List each fix: attendees read the code.
   Shareability greps (expect no hits; provisioned `tools/` ignored):

   ```sh
   grep -rn "/Users/\|C:\\\\Users\|/private/var\|/tmp/" \
     --include='*.4dm' --include='*.4DForm' --include='*.json' --include='*.md' .
   git status --ignored --short tools/
   ```

   Screenshot harness methods (`4dcli`) are not in the committed project.
   `Data/` is committed only on purpose (`4dproject`, `demo-sample-data`).
   `.gitignore` starts from the canonical list (`4dproject`); add the root
   `Settings/` folder when it holds machine-specific user settings.
9. **Skills submodule (owner's choice).** Ask whether attendees should get
   the agent skills. A submodule is not included in GitHub's "Download
   ZIP", and attendees who only run the demo do not need it. When kept: `.agents` tracks the `dist` branch of
   the skills distribution repository; never edit inside
   `.agents`. Consider `copilot-setup-steps.yml` with `submodules: true`.
   A scheduled direct-push updater is an additional owner choice, not a
   consequence of enabling the submodule. Review existing workflows and
   repository policies before adopting either template:
   `references/workflows.md`.
10. **README** (`references/readme.md`).
11. **Verify like an attendee:** fresh clone in a temp folder, data from
    the release, open, first launch, search, quit; no orphan processes
    afterwards (`4dcli`, `skills/4dcli/references/shared-desktop.md`). Also run every
    add/edit path and **cancel** it: nothing may be left behind (`4dorda`,
    "Save only on confirmation").

## Checklist

- [ ] compatibilityVersion not newer than the target release; README states that release and the verified build; any change decided by the owner
- [ ] Runs from a fresh clone + documented release download only
- [ ] Opens straight into the demo form; status shown in the form
- [ ] UI in the OS language (en/ja) or an in-app switch; data-language decision recorded; README says which language the shipped data uses
- [ ] Baseline preferences not adopted are recorded
- [ ] No machine paths; harness methods and tools not committed
- [ ] The subject of the demo (e.g. the Fluent theme) is shown, or the gap is stated in the README
- [ ] Cancelling an add or edit leaves no record
- [ ] Scratch methods, obsolete locale labels and vendored skills reviewed
- [ ] Skills submodule and any automatic-update decisions recorded
- [ ] README follows `references/readme.md`
- [ ] No orphan helper processes after quit
- [ ] The real application opened once with a real data file (not only `--dataless`): a modal startup error is invisible to a headless acceptance run, and `Storage` restored from that data file is the usual cause
