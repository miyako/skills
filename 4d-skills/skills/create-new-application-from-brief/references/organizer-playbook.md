# Organizer Playbook for a Brief Cohort

Use this when one organizer runs several `create-new-application-from-brief` trials, rather than a single challenge. Each trial remains independent and subject to the same contract, deadline and evidence rules.

## 1. Prepare the cohort

- Pin one `miyako/skills` revision for the whole cohort and record it in every assignment.
- Give every brief one isolated writable workspace. Never let two agents edit the same repository or data file.
- Place the brief, workspace, runtime, deadline, evidence destination, skill revision and approved image policy in a per-brief assignment file.
- Record one immutable trial ID per brief. A new attempt for the same brief is a continuation, not a new trial.
- Write a manifest that records at least:

| Field | Meaning |
|---|---|
| Brief | The exact assigned brief |
| Workspace | Isolated application path |
| Session | Agent session identifier |
| State | queued, running, complete, incomplete or blocked |
| Last known commit | Source commit that has been preserved |
| Evidence | Durable evidence location |
| Notes | Failures, continuations, unmet gates and review state |

- Check the runtime once before admitting a wave: 4D build, OS, architecture, license, GUI access and target platform.
- If the optional image provider has no approved endpoint or credential, mark it `disabled`. Do not make a brief wait for it; local vector/form artwork is the fallback.

## 2. Launch one brief per agent session

- Start a fresh agent session for each brief. Do not reuse a session after its context or conversation has been polluted by another brief.
- Respect the harness's active-child limit. Start as many briefs as there are slots and leave the rest `queued`; launch the next one when a slot frees.
- Give the agent the same complete prompt and owning-skill route for each brief. Do not shorten the contract to speed up launch.
- Include the [execution checklist](execution-checklist.md) when the agent may be new or less capable.
- Require early commits. A failed or context-exhausted run must still leave a readable checkpoint.

## 3. Monitor without inventing results

- Check the manifest and each session; do not infer a result from elapsed time, a subagent's first reply or a claimed number.
- Prefer independent evidence: repository commit, working tree, test logs, form-schema output, compile result and screenshots.
- A compile result, JSON output or process exit is not proof that the first window rendered. The default first window must be inspected.
- When a brief supports it, have the agent use the [validation harness](validation-harness.md) so the command, exit code and output are recorded consistently.
- Keep failed attempts in the manifest. Do not silently replace them with the successful continuation.

## 4. Continue after context exhaustion

When the harness exhausts an agent's context:

1. Preserve the previous attempt's session ID, last commit and evidence.
2. Start a fresh agent session with the **same trial ID, deadline, workspace, skill revision and evidence destination**.
3. Hand it a compact resume note: what is committed, the last passing gate, the first failing command, the exact next action and any untested items.
4. Continue under the original absolute deadline. Do not reset the clock.
5. Record both the exhausted attempt and the continuation in the manifest.

A continuation must not redo work from an earlier commit or claim the code before it. Ask it to read the current repository and resume notes first.

## 5. Verify each closure

Before marking a brief `complete`:

- the final tested source is committed and the working tree is clean;
- the application starts and its first window renders the intended content;
- the brief's acceptance path and reopen path were exercised;
- positive and negative checks are recorded separately;
- the evidence destination contains the final logs and correctly labelled screenshots, following [evidence naming](evidence-naming.md);
- the manifest links the exact submitted commit;
- any remaining user or 4D developer review is marked pending, not passed.

For an incomplete or blocked result, record the last passing gate and one reproducible next action. Never leave the state blank.

## 6. Close the cohort

- Freeze a summary with each brief's final state, commit, evidence location and unresolved limits.
- Capture token usage and actual working time where the harness exposes them. Label working time as model plus tool time, separately from elapsed wall time.
- Review the manifest for duplicate session IDs, missing evidence and stale runs.
- Stop any processes owned by the cohort. Do not terminate unrelated 4D sessions.
- User and 4D developer reviews remain a separate evaluation stage. A list of completed trials is not evidence that those reviews happened.
- Publishing demo pages or repositories is a separate delivery step; do not let it change the recorded trial result.

## Common cohort failures

- launching more agents than the harness allows and losing track of the queue;
- two briefs writing to one workspace;
- treating an interrupted initial session as if it had no result;
- losing the first failure when a continuation succeeds;
- accepting a closing summary without checking the commit and evidence;
- resetting a deadline or token accounting when a context is resumed;
- reporting model working time as elapsed wall time.
