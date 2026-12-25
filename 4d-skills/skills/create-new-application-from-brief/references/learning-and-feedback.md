# Learning and Feedback Protocol

## Evidence, not invented experience

The purpose of each challenge is to improve the skill as well as the product.
No trials or feedback have occurred merely because these templates exist.
Record observations while working; preserve unsuccessful attempts as evidence.
Never infer a general 4D rule from a visual impression or a single unexplained
failure.

Create the following records in the **application trial repository**, not
in existing skills. These are requested challenge deliverables, not planning
files to add automatically when no trial has been authorized. Commit sanitized
notes and keep full sanitized evidence in the organizer's durable destination.
Exclude secrets and real personal/customer data throughout.

## Trial record

Use one trial ID and immutable submitted commit. Suggested note sections:

| Section | Record |
|---|---|
| Identity | Trial ID, brief, operator role, repository, branch, skillset commit, submitted and tested commits |
| Environment | OS/architecture, 4D/tool4d version/build, compatibility version, GUI and license capabilities, dependency pins |
| Timing | Controller start/deadline, elapsed milestones, interruptions, feature freeze, actual stop and stop reason |
| Scope/design | Acceptance scenario, assumptions, two sketches, chosen concept, distinctive working 4D interaction, deferred features |
| Assets | Local or image-generated provenance, generic visual prompt, endpoint/model, request count and cost; no secret values |
| Validation | Per-gate expected/actual, command or harness, timestamp, exit status, sanitized diagnostics and evidence link |
| Outcome | Complete/incomplete/blocked, actual last passing checkpoint, defects, untested paths and reproducible next action |
| Preservation | Git/source location, fixtures, tutorial, evidence destination, independently verified backup and reviewer access |

Report unknown cost or unavailable results as unknown, not zero or passed.
If runtime execution changes files, distinguish those changes from the tested
source commit. Preserve evidence for the exact submission. An interrupted run
retains its original outcome even if a later revision succeeds.

If the harness forces context exhaustion, record the exhausted attempt and its
last commit. A fresh-context continuation remains part of the same trial: the
trial ID, deadline, repository and durable notes stay unchanged, the clock is
not reset, and the earlier attempt is not overwritten or reclassified.

## Lesson entry

Keep one entry per meaningful observation:

```text
Lesson ID / trial ID:
Observed at / elapsed minutes:
Environment and commit:
Task and owning skill route:
Expectation:
Observed result and sanitized diagnostic:
Attempts (including unsuccessful ones) and time cost:
Minimal reproduction / evidence location:
Fix or workaround, if any:
Retest expected / actual:
Evidence limits and untested cases:
Classification: observed fact | hypothesis | business-only choice
Generalization candidate and applicability boundary:
Disposition: retain locally | propose new-skill update | route elsewhere
```

Useful candidates include scope decisions that preserve a runnable slice,
startup/tutor interactions, evidence collection under a deadline and patterns
for translating a brief into a testable workflow. Tool usage and API facts
remain owned by their existing skills. Record those routes instead of copying
their instructions into this skill.

## Actual user and 4D developer evaluation

Evaluate the **same preserved submission** with two complementary reviewers.
If either is unavailable, mark that review pending; agent self-review is not
actual user or developer feedback. Do not silently replace a failed submission
with an updated build before evaluation.

Give the user the clean-launch instructions, sample scenario and tutorial.
Observe them perform the real workflow without developer assistance, recording
completion, errors, confusing steps, time and their own comments. Give the 4D
developer source, design rationale, schema, seed/tutorial contracts and the
compile/test reproduction. They examine supported/version-correct 4D use,
compilation, persistence, error handling, maintainability and localisation.

Record reviewer roles without unnecessary identifying data, date, trial/commit,
scenario, observed behavior, severity, exact reproduction, expected behavior
and evidence separately from proposed fixes. Use the following rubric; marks
are evidence labels, not a fabricated overall score:

| Dimension | Evidence required |
|---|---|
| Functional value | User completes the brief's end-to-end acceptance scenario; results persist |
| Expressiveness | Distinctive working domain interaction improves the task, not just decoration |
| Usability | Tutorial skip/replay, keyboard/focus, contrast, resizing and recovery demonstrated |
| Startup/data safety | Clean and second launches, fixture invariants, edit preservation and failed-seed recovery |
| Technical correctness | Zero unresolved syntax errors, successful whole-project real compile, runtime results |
| Maintainability | Understandable contracts, documented schema/rules, reproducible clone/open/test |
| Localisation readiness | English resources, stable stored keys, locale formats and label-expansion review |
| Integrity | Deadline respected, coding independence, image-only credential use and durable evidence |

Mark each `pass`, `fail` or `not tested`, with its evidence. Reviewer ratings
and comments cannot waive compilation, independence or data-safety failures.
Document production gaps separately; no challenge result establishes security,
compliance or deployment readiness.

## Product revision loop

1. Triage feedback into reproducible defects, usability problems, feature
   requests and hypotheses. Relate each to the original acceptance scenario.
2. Agree a narrow revision scope and a new explicit elapsed budget; do not
   extend or rewrite the original four-hour trial. Preserve its commit,
   notes, evaluator feedback and outcome.
3. Implement the accepted changes in a new commit/iteration, retaining
   synthetic data and protecting any reviewer-created records. Record which
   feedback IDs each change addresses.
4. Repeat affected checks and the original acceptance scenario; run syntax
   and whole-project compilation for changed code. Ask the actual user and
   developer to verify resolved issues; absent confirmation remains pending.
5. Compare expected/actual before and after. Collect new lessons and evaluate
   them for skill promotion independently of product acceptance.

## Generalizable skill-update gate

Update only `create-new-application-from-brief` and its own references, and
only when skill editing is authorized, in a writable `miyako/skills` checkout
rather than modifying a consumer's pinned submodule. The requested feedback
stage includes this update when the evidence gate passes. Without writable
access, deliver an evidence-linked proposal and mark application pending.
If no reusable learning emerges, record that outcome; never force an update
to show activity.

A candidate must have:

- linked trial/feedback evidence, environment, reproduction and retest;
- a causal explanation distinguishing a tool limitation from incorrect
  usage, a product-specific preference or an untested hypothesis;
- applicability beyond this business, demonstrated by a second independent
  context or a controlled reproduction plus authoritative support;
- explicit version/platform/license boundaries and counterexamples where
  known;
- an ownership check: it adds challenge-level knowledge not already owned
  by an existing skill.

Keep weak candidates in trial notes pending further evidence. A user's
request for a particular palette, field or business calculation belongs to
the product, not this skill. A confirmed general defect in an existing skill
is a separately routed proposal with evidence, not permission to edit it here.

For each promoted lesson, retain its evidence lineage and applicability in
the new skill's reference material, change the smallest relevant instruction,
and remove superseded guidance explicitly. Validate links/front matter with
the repository's skill validators and review the diff for duplication and
project-specific names. Do not claim a later trial has tested the revised
skill until one actually has.
