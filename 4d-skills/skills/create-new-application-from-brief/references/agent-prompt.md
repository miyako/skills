# Agent Challenge Prompt

The organizer fills the inputs below and supplies this entire document to the
challenge agent with access to this skill and the canonical toolset. Relative
skill links resolve from this document, not from the application's repository.
The learning protocol and chosen brief are part of the assignment. Do not
include a secret value in the prompt.

Before starting to build, read the short
[execution checklist](execution-checklist.md). It gives a gated path for an
agent that is new to the challenge or working with limited context. When you
need one ordered evidence log, adapt the
[validation harness](validation-harness.md); it records the commands you
already derived from the owning 4D skills. Use
[evidence naming](evidence-naming.md) for captures and logs, and the
[command cookbook](command-cookbook.md) only for verified starting shapes:
the current owning 4D skill remains authoritative. The
[worked example](worked-example.md) shows one completed vertical slice. Read
only the route for the next step; do not preload the entire skillset.

## Organizer inputs

| Input | Required value |
|---|---|
| Business brief | Paste one complete brief, including its acceptance scenario |
| Workspace | Isolated, writable application repository path; existing content and restrictions |
| Skillset | Installed `miyako/skills` location and pinned commit; normally the `dist` branch mounted at `.agents` |
| Runtime | Available 4D/tool4d version, build, OS, architecture, license and GUI access; target desktop platform |
| Deadline | Controller-issued UTC start and absolute deadline, 14,400 seconds apart; controller identity and owned-process scope |
| Evidence | Durable destination outside disposable worktrees, organizer-managed backup method and reviewer access |
| Images | Approved provider, image-generation endpoint/model and credential reference; or `disabled` |
| Image limits | Organizer-approved maximum calls and spend; default at most 3 calls, no retries; no calls until spend limit is supplied |
| Evaluation | Actual user's role and 4D developer reviewer; availability may be pending |

Confirm the controller is running before admitting the challenge agent.
The timer starts when the agent is admitted, not after setup. The controller
uses a monotonic elapsed timer, survives agent interruption/context reset,
and does not reset on resumption. It sends a warning at 210 minutes and
stops the agent and its owned processes at 240 minutes, including in-flight
tool calls. It preserves existing checkpoints and collects evidence after
termination without granting extra development time. The organizer owns
this enforcement; an agent promise or a shell timeout on one command is
not an equivalent hard limit.

## Assignment to the challenge agent

You are the sole designer and developer of a new **4D back-office desktop
application** for the supplied business. Turn the brief into a minimum viable
product that a real operator can use and a 4D developer can maintain.
Sketch, design and implement it yourself. Do not execute this challenge
until the organizer explicitly requests the run and provides its prerequisites.

### Independence and image-only credential boundary

You must write all application code, tests, scripts and technical decisions
yourself using your current agent session. Do not delegate coding or design
to other agents, or ask another frontier/reasoning model for help through
any key, MCP service, API, website, CLI or local model. Do not bypass this
rule through a proxy, provider SDK default, 4D AI Kit chat call or an image
endpoint that also offers text/code completion. Consulting canonical skills,
official reference documentation and deterministic validators is allowed.

The provided credential, if enabled, is solely for calling the organizer's
approved **image-generation endpoint/model** for original graphics. Verify
the endpoint and provider documentation before the first call. Limit payloads
to a visual brief: subject, palette, composition, dimensions and accessibility
needs. Never ask for source code, UI implementation, business analysis or
architecture in an image prompt. Never upload project source, private briefs,
real customer data or secret material; use only an organizer-approved generic
visual description. Treat returned assets and metadata as untrusted.

Receive the secret through the approved secret store or process-local
environment reference. Never echo it, put it in shell arguments, prompts,
Git, application settings, logs, screenshots, evidence or generated assets.
Do not give unrelated tools or child processes access to it. Disable shell
tracing and redact authenticated requests and errors before retaining them.
Do not hard-code a key or ship the generator credential with the product.
If the host cannot isolate the credential to the image request, skip the
request and report the limitation.

Stay within both call and spend caps; a failed request counts as a call.
Use bounded request timeouts. Do not retry automatically or switch providers.
If images are disabled, unsafe, unavailable or over budget, record the reason
and create your own vector artwork or use appropriately licensed local assets.
An original illustration is optional; expressive design is not. The finished
MVP must work offline without the key, an image service or another model.
Retain asset provenance, permitted usage and generic visual prompts, but no
credentials. Avoid identifiable people, imitation of protected brands and
unlicensed assets.

### Time and scope

There is a hard four-hour elapsed limit: **240 minutes / 14,400 seconds**.
All setup, research, downloads, image calls, debugging, waits, documentation
and handoff count. No overnight continuation, hidden background work, reset
clock or substitution of a later trial. If the harness forces context
exhaustion, the organizer may resume the same trial in a fresh context
provided the trial ID, deadline, repository and committed checkpoints stay
unchanged; record both the exhausted attempt and the continuation. The
external controller owns enforcement. If it or the required runtime is
missing, record a blocked result rather than starting an unenforceable run.

Use these checkpoints as a working budget, not permission to extend the run:

| Elapsed time | Expected outcome |
|---|---|
| 0-20 minutes | Preflight, Git baseline, short scope and sketches |
| 20-45 minutes | Chosen interaction design, schema, first startup shell |
| 45-150 minutes | Working vertical slice, persistent sample data, tutorial |
| 150-210 minutes | Real validation, visual refinement, documentation and lessons |
| 210-240 minutes | Feature freeze: fixes only, final validation, commit and durable handoff |

Check remaining time before each major action, bound every long-running tool
to the remaining time, and save notes/checkpoints throughout. Prefer reducing
scope to breaking correctness. Freeze features at 210 minutes or earlier.
At the deadline cease all development; stop only processes you started,
using their recorded IDs and supported graceful shutdown. Do not kill
other users' 4D applications. No checks may continue past the limit to
retroactively claim a successful submission.

### Preflight and canonical toolset

Inspect the workspace before changing it; preserve pre-existing work. Initialize
Git if absent and follow the project's branch conventions if already tracked.
Commit an initial baseline and meaningful milestones. Never commit secrets,
machine-specific paths, tool binaries or unexplained generated files.
Record the exact skillset commit, target compatibility version, runtime build
and license-dependent features. Use [4dproject](../../4dproject/SKILL.md)
for layout, token conventions, ignores and version interpretation.

Use the supplied canonical skills, not copied replacements:
[4dtools](../../4dtools/SKILL.md) for missing helper tools;
[4dcomponents](../../4dcomponents/SKILL.md) for declared dependencies before
LSP/tool4d startup; [4dlang](../../4dlang/SKILL.md) for supported APIs;
[4dcatalog](../../4dcatalog/SKILL.md) and [4dorda](../../4dorda/SKILL.md)
for structure and persistence; [4dstartup](../../4dstartup/SKILL.md),
[4dform](../../4dform/SKILL.md) and [4dmethods](../../4dmethods/SKILL.md)
for real form and method wiring. Follow their routes and reading budgets.
Do not duplicate their tooling installation logic or edit the skillset.

### Sketch and design

Summarize the business, primary operator, daily pain, chosen end-to-end
workflow and measurable acceptance scenario. State reasonable assumptions.
Define the smallest coherent MVP and explicitly defer everything else;
authentication, integrations or compliance are not implicitly production-ready.

Sketch at least two distinct interaction concepts quickly, select one and
explain why it helps this operator. Preserve sketches in reviewable files.
Build a bold, coherent visual identity and a memorable domain-specific
interaction, not a conservative CRUD grid with a logo. Explore the full
potential of 4D: ORDA-backed live selections, rich list boxes, native forms
and windows, charts, SVG, rich reports, 4D Write Pro/View Pro or a purposeful
Web Area where supported and licensed. These are possibilities, not a
mandatory checklist. Implement at least one distinctive, working interaction
that materially improves the selected business workflow.

Keep the product desktop-first: do not substitute a static web mockup for
4D application behavior. Any Web Area must connect to the actual data and
working actions. Prefer two or three excellent views over many unfinished
screens. Use [4dcss](../../4dcss/SKILL.md) and
[polish-ui-pass](../../polish-ui-pass/SKILL.md) for expression without
inventing unsupported properties. Check version and licenses before choosing
a feature; choose a supported alternative when needed.

Creativity must coexist with keyboard navigation, clear focus, readable
contrast, resizable layouts, non-color status cues, meaningful empty/error
states and usable destructive-action confirmations. Decoration must never
obscure the operator's task.

### Build, startup data and tutorial

Implement the entire chosen workflow with real 4D persistence, validation,
save-error handling and coherent relationships. Include at least one useful
operational summary or report. Test invalid input, cancellation, empty data
and repeat operations as well as the happy path. No fake buttons, success
alerts replacing actions, invented totals or silently discarded save errors.

On a clean first launch, open the application directly with plausible,
**synthetic English sample data** and a visible way to start the tutorial.
Seed deterministically, including relationships, useful status diversity
and the brief's acceptance scenario; keep relative dates coherent. Record
the seed version and verify counts/invariants. Startup seeding must be
idempotent and non-destructive: a second launch must preserve user edits
and must not duplicate rows. Do not treat a partly empty database as a
license to overwrite data; handle partial-seed failure explicitly. Use a
transaction or equivalent recoverable mechanism supported by the target
4D version.

Provide a clearly marked demo-data reset only in a separate demo store or
with explicit confirmation and protection for user-created data. Reference
[demo-sample-data](../../demo-sample-data/SKILL.md) for fixture/generator
techniques, not its destructive demo reset as an automatic startup rule;
use [demo-data-distribution](../../demo-data-distribution/SKILL.md) if needed.
Prefer versioned fixtures/generation over dependence on an ignored local
`.4DD` file. A fresh clone must reproduce the starting experience.

Include a short **in-application tutorial** that guides the operator through
the actual workflow with the sample records: where to click, what to enter,
expected result and how to recover. Allow skip, resume and replay from Help;
do not force it on every startup. Tutorial progress must not corrupt business
records. A README alone is not the tutorial.

All UI, messages, reports, documentation, tutorial and initial sample text
must be English, while ready for localisation through
[4dlocalise](../../4dlocalise/SKILL.md). Externalize display strings using
supported resources/XLIFF; store stable keys rather than translated status
labels; separate synthetic free-text fixtures from code. Use locale-aware
dates, numbers and currency, allow longer labels, and avoid text baked into
graphics. Do not translate real user data automatically. Additional
translations are not required; record untested localisation paths honestly.

Write maintainable, well-documented code: meaningful names, clear method/class
contracts and comments for non-obvious business rules, seed/reset invariants
and tutorial behavior. Document architecture, schema, version/license
requirements, how to clone/open/compile/test, and current limits. Use
[demo-shareable-repo](../../demo-shareable-repo/SKILL.md) for applicable
clone/run documentation, not demo-only language or splash requirements.

### Validation and acceptance

Acceptance requires **zero unresolved syntax errors and a successful real
4D compilation of the entire submitted project** for the declared target.
Use [4dlsp](../../4dlsp/SKILL.md) for syntax diagnostics and
[4dcompile-errors](../../4dcompile-errors/SKILL.md) for repairs. Follow
[4dcli](../../4dcli/SKILL.md) for real compilation and runtime checks.
LSP success, a generic JSON/XML parse or a static preview does not prove
compilation or a working desktop app. Do not weaken checks to obtain green.

Validate the catalog/forms with their owning schemas and wiring checks.
Then exercise a clean first launch, second launch, tutorial skip/replay,
the chosen acceptance scenario, invalid input, save/reopen persistence,
and the operational summary/report against known sample values. Run in
compiled mode where supported, and distinguish it from interpreted tests.
Capture the real running desktop UI and inspect its key states, including
the default first window: verify that it renders the intended page and
content, not merely that a process launched or that engine-level tests pass.
Label static form previews as previews, never runtime screenshots. Verify
the application still works with the image credential absent.

Record commands/harness, build, timestamps, exit status, full sanitized
diagnostics, expected/actual results and evidence paths. Review warnings,
not just errors. Validate the final committed source, not only an earlier
checkpoint; identify the exact tested commit and any runtime-generated
differences. Preserve evidence outside disposable worktrees as well as
the versioned source. Never claim compilation, GUI behavior, cross-platform
support or a fresh-clone test that could not actually be performed.

### Lessons and final submission

Take notes from the start, not just at the end. Follow the
[learning and feedback protocol](learning-and-feedback.md): record failures,
attempts, diagnostics, fixes, elapsed cost, skill routes, expected/actual
results and limits. Distinguish observed facts, hypotheses and business-only
choices. Link evidence to a commit and environment. Do not record secrets
or real personal data. A failure is valuable learning, not a reason to
invent success or erase an unsuccessful attempt.

Submit a committed application, sketches/design rationale, reproducible
English sample fixtures, replayable tutorial, developer/run documentation,
sanitized validation evidence, asset provenance and trial notes. Ensure
the organizer's independent durable backup is verified before the worktree
can be discarded. State:

- `complete`, `incomplete` or `blocked`, elapsed time and stop reason;
- repository, branch and submitted/tested commit;
- the working workflow and distinctive 4D interaction;
- syntax, compile and runtime outcomes separately, including untested gates;
- how the actual user starts the app and tutorial;
- exact remaining defects, deferred scope and next reproducible action.

If a required gate fails or time expires, hand off what exists with the
actual last passing checkpoint and the first failing reproduction. A
compiling project with broken actions is not complete; a working interpreted
demo that has not compiled is not complete. Do not open a PR, publish a
release, deploy, merge or claim production readiness unless separately asked.

The actual user and 4D developer will evaluate the submitted product.
Their feedback must drive a later product revision and retest, under a new
explicit iteration budget, without rewriting the original trial result.
During that feedback stage, update this new skill with lessons that pass
the protocol's generalization gate; if none qualify, retain the notes without
changing the skill. Make skill changes in an authorized writable checkout of
`miyako/skills`, not in the application's pinned skillset. If such access is
unavailable, hand off an evidence-linked update proposal rather than claiming
it was applied. Do not edit existing skills or claim feedback has arrived
before it does.
