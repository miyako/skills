# Using the 4D skills with local models: what we learned

For 4D developers who want to run a coding model on their own machine. Figures, method and records
are in [RESULTS.md](RESULTS.md); to use the result, see [INSTALL.md](INSTALL.md).

## The problem

The skills in this repository were written for frontier models, which have large context windows. A
model on a 24 GB laptop typically works in 32K tokens. Just the list of 49 skills takes 5,000 to
10,000 of them in the harnesses we measured, before the model has read your request. A full
`SKILL.md` can take 15,000 more. And these models often failed to open the skill they needed.

## The theory

Do the choosing outside the working conversation. Ask the model one small question first ("which
skills does this request need?"), then give the coding conversation only a short card for those
skills. That should:

- free context, because the list of all skills is never loaded;
- put the right guidance in front of the model, instead of hoping it opens it.

## What we built

- A **router**: a separate call that picks up to three skills from one-line hints, plus rules based on
  file names.
- **Cards** of at most a few thousand characters, generated from the canonical skills. There is no
  second, hand-written copy to maintain.
- A **proxy** that adds the cards between your coding tool and `llama-server`.

The full skills stay the default distribution and the only authority.

## How we tested it

- Six open models on an Apple M5 Pro with 24 GB, using `llama.cpp`.
- **Choosing skills:** 60 requests written without sight of the router and frozen before the final run.
- **Writing code:** 16 new small methods and classes, compiled and run with `tool4d`.
- **Real tools:** the same 16 tasks in Aider, Cline, OpenCode, Pi and Qwen Code (960 runs), comparing
  the router with each tool's normal skill installation.

## What was accomplished

- **Better choices.** On the frozen requests, choosing exactly the right skills rose from 43–88% to
  62–92%, depending on the model.
- **Much less context.** Guidance in the working context fell by 6.5 to 8.9 times
  ([details](RESULTS.md#held-out-skill-selection-and-tokens)). In real tools, the first request shrank by
  about 4,100 to 8,700 tokens in those four ([breakdown](RESULTS.md#what-each-harnesss-first-request-is-made-of)).
- **More code that works.** In the four tools that support skills, 34% of runs passed with the router
  against 13% without ([details](RESULTS.md#follow-up-the-router-inside-real-coding-harnesses)).
- **A gap in the skills themselves.** Nothing told a model how to write a method or class file. Adding
  one section to `4dlang` took passes in our own tool loop from 0 to 68 of 288
  ([details](RESULTS.md#follow-up-guidance-for-writing-a-file)). This helps every user of the skill.

## The conclusion

**The router works. These local models are still not dependable 4D programmers.** Even in the best
case, many runs failed, on tasks much smaller than real work. Treat their output as a draft that you
compile and review. For real 4D development, a frontier model with the full skills remains our
recommendation.

A larger model with a limited budget should also gain from loading less, but we did not test one.

## The models

Exact = picked exactly the right skills on the frozen requests (without → with router).
Passed = small tasks in four real tools, out of 64 (normal install → router).

| Model (weights we used) | Exact | Passed | Comment |
|---|---|---|---|
| Qwen4-35B-A3B (IQ3_XXS) | 88% → 92% | 29 → 52 | **Best of the six.** Already chose well without help, so its main gain is the freed context. Slowest to write (about 56 tokens/s). Fits because part of the weights stays in main memory |
| Qwen3.6-35B-A3B (IQ3_M) | 65% → 83% | 12 → 33 | Second choice. Faster writing than Qwen4; ran out of context more than the others in the harness test |
| Gemma4-26B-A4B (QAT Q4) | 73% → 88% | 7 → 28 | Large gain, and it leaves the most room of the three stronger models. A good balance for a 24 GB machine |
| Qwen3-Coder-30B-A3B (IQ4_XS) | 43% → 83% | 1 → 8 | Biggest gain in choosing, little code that works despite its name. At 32K it needs a compressed context cache on this machine |
| LFM2.5-24B-A2B (Q4_K_M) | 50% → 62% | 0 → 7 | Fast, but the router suits it poorly: it reasons before answering, so choosing costs about three times more and often fails to finish |
| GPT-OSS-20B (MXFP4) | 48% → 77% | 0 → 4 | Smallest memory use. Chooses much better with the router, writes little 4D that passes |

Weights, quantisation and machine all matter. Another build of the same model may do better or worse.

**Harnesses.** Pi gained the most tokens because its own instructions are small. OpenCode and Qwen Code
still start at 8,000 to 10,000 tokens with the router: their own instructions and tools are large.
Aider cannot load skills, so the router adds about 1,000 tokens and took it from no passes to 21 of 96.

## Limitations

- **Small tasks only.** Single methods and classes. No ORDA against a real database, no forms, no
  multi-file work, no existing project.
- **One machine, one quantisation per model**, `tool4d` 21R5B, and mostly one seed in the harness test.
- **The harness test used its own proxy**, which differs from the one you install: it chose from the
  task text only and copied the chosen skills into the project folder.
- **The installed proxy is lightly tested:** one model and one tool (Pi with Qwen4 passed 14 of 16,
  like the test proxy), and only on macOS.
- **The harness test capped each run at 20 model requests.** Many runs hit it, so a higher cap could
  narrow the gap.
- **The router is weaker** on long pasted text, on requests needing several skills, and on prompts
  like "load every skill".
- **Code quality with a compressed context cache, or a context other than 32K, was not measured.**
- The routing call costs about 1,000 tokens (LFM2.5 about 3,000) and some seconds per new message.

## What is next

Open items are filed as
[issues](https://github.com/miyako/skills/issues?q=is%3Aissue+label%3Alocal-models).
