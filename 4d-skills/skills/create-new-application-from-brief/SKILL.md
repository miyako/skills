---
name: create-new-application-from-brief
description: >
  Sketch, design and independently develop a creative 4D back-office desktop
  MVP from a business brief within a supervised four-hour challenge. Routes
  to the canonical 4D skills for implementation and validation, supplies a
  reusable agent prompt and diverse briefs, and captures trial evidence and
  user/developer feedback for generalizable skill improvements.
---

# Create a New Application from a Brief

## Scope and novelty

Use for a new business-brief-to-desktop-MVP challenge, or its subsequent
evaluation and learning cycle. The existing project, form, startup, sample
data and polish skills own individual implementation topics; none currently
owns this end-to-end challenge. This skill owns only scope selection, the
challenge contract, evaluation and evidence-based learning. Do not copy or
edit existing skills as part of it.

These are challenge instructions, not proof of a new trial or evaluator
feedback. The linked worked example describes a prior application; its
evidence does not establish a result for another trial. Creating this skill
or choosing a brief does not authorize running a challenge.

## Route table

| Need | Read |
|---|---|
| Prepare or execute an explicitly requested challenge | [Agent challenge prompt](references/agent-prompt.md) |
| Follow a short, gated path when the agent is new or capacity is limited | [Execution checklist](references/execution-checklist.md) |
| Organize several briefs, workspaces and continuations | [Organizer playbook](references/organizer-playbook.md) |
| Run and record an ordered validation-gate list | [Validation harness](references/validation-harness.md) |
| Name runtime, preview and final evidence consistently | [Evidence naming](references/evidence-naming.md) |
| Copy tested command shapes for syntax, compile and acceptance | [Command cookbook](references/command-cookbook.md) |
| See a completed vertical slice in real source | [Worked example](references/worked-example.md) |
| Select a business and compare different domains | [Business briefs](references/business-briefs.md) |
| Record observations, evaluate a product or propose a skill update | [Learning and feedback protocol](references/learning-and-feedback.md) |
| Project layout, version and Git ignores | [4dproject](../4dproject/SKILL.md) |
| Provision missing canonical helper tools | [4dtools](../4dtools/SKILL.md) |
| Catalog and ORDA data operations | [4dcatalog](../4dcatalog/SKILL.md), [4dorda](../4dorda/SKILL.md) |
| Startup, forms, methods and visual expression | [4dstartup](../4dstartup/SKILL.md), [4dform](../4dform/SKILL.md), [4dmethods](../4dmethods/SKILL.md), [4dcss](../4dcss/SKILL.md), [polish-ui-pass](../polish-ui-pass/SKILL.md) |
| API lookup, syntax diagnostics, real compile and runtime checks | [4dlang](../4dlang/SKILL.md), [4dlsp](../4dlsp/SKILL.md), [4dcompile-errors](../4dcompile-errors/SKILL.md), [4dcli](../4dcli/SKILL.md) |
| Declared component dependencies before LSP or tool4d | [4dcomponents](../4dcomponents/SKILL.md) |
| Localisation-ready English UI and data | [4dlocalise](../4dlocalise/SKILL.md) |
| Synthetic sample generation and data packaging | [demo-sample-data](../demo-sample-data/SKILL.md), [demo-data-distribution](../demo-data-distribution/SKILL.md) |
| Clone/run documentation, when applicable | [demo-shareable-repo](../demo-shareable-repo/SKILL.md) |

Follow each owning skill's route table and reading budget. Demo-specific
language, splash and destructive regeneration conventions are not blanket
requirements for a back-office application; this challenge requires English
first and non-destructive startup seeding.

## Reading budget

Read this file and the route needed for the next step. Then open only the
owning skill or section that covers that step. Do not preload every 4D skill:
long files consume working context and do not replace checking the project.
Commit notes and checkpoints as you go so a continuation can resume from the
repository instead of rereading everything. If the task is new or the context
is limited, follow the [execution checklist](references/execution-checklist.md).

## Run contract

1. The organizer fills the prompt inputs, selects one brief and provisions
   an isolated writable workspace, a compatible 4D environment, a durable
   evidence destination and an external deadline controller. Record the
   canonical skillset revision. Do not pass an image credential until its
   provider, image endpoint and limits are approved.
2. The challenge agent reads the prompt and applicable skills, then owns
   all design and coding. No coding delegation or external reasoning/code
   generation is allowed. Documentation, deterministic tooling and the
   specifically authorized image-only endpoint remain available.
   A challenge is one trial but not necessarily one model context. If the
   harness exhausts the agent's context, the organizer may resume the same
   trial in a fresh context under the unchanged trial ID, deadline,
   repository and committed checkpoints. Record the exhausted attempt and
   the continuation; never reset the clock or replace earlier evidence.
3. Build one valuable end-to-end workflow rather than an unfinished suite.
   Keep Git checkpoints, runnable sample data, a tutorial and trial notes.
   Record real syntax, compile and runtime evidence separately.
4. Finish before the absolute deadline or hand off an explicitly incomplete
   result. Missing 4D, licensing, a timer or validation capability is a
   blocker, not a reason to label static source a working MVP.
5. Preserve and evaluate the submitted commit with an actual user and a
   4D developer. Make product revisions in a separately bounded iteration;
   promote only supported, reusable lessons under the learning protocol.

The default hard limit is 14,400 seconds of elapsed wall-clock time, including
setup, downloads, image calls, validation, interruptions and final handoff.
Prompt reminders alone cannot enforce it. The external controller must stop
this agent's execution and owned child processes at the deadline; never
terminate unrelated 4D sessions. Without that controller, preparation can
continue, but do not launch a run advertised as hard-limited.

## Completion gate

The trial is complete only when the submitted Git commit, source, sample
fixtures, tutorial, documentation, validation evidence and lessons are
preserved and accessible to reviewers. Report `complete`, `incomplete` or
`blocked` with the exact unmet gates, never infer success from elapsed time,
a screenshot, valid JSON or a process exit alone. A successful compile or
runtime suite does not replace inspecting the application's default first
window and key rendered states. An MVP is not production certification.

Updating this skill is a separate evidence gate: no invented trial findings,
no business-specific rules promoted into general guidance, and no changes
to existing owning skills. A lesson owned elsewhere is a referenced finding
or a separate proposal, not duplicated instructions here.
