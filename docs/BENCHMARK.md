# Benchmark protocol

**Status: not executed.** Local `llama-server` reports version 1.1.1,
build 12977, commit `1579b0254`. A bounded search of the standard
Hugging Face, LM Studio and Ollama cache locations found only a Gemma 4
E4B Q8 GGUF matching the model-family filenames, not one of the requested
model/quantization configurations. Other storage locations were not
searched, and compatible tokenizers and controlled settings were not
established. Do not infer model performance from byte counts.

Compare A: original canonical repository; B: refined canonical repository;
and C: generated task-specific distribution. Pin each source revision and
record the bundle manifest. Use separate tuning and held-out evaluation
tasks; the business briefs used for evaluation must not be used for tuning.

Use the same initial project state and task text for every configuration.
Include application-from-brief, catalog design, ORDA, forms, business logic,
compile diagnostics, a repair, an enhancement, modernization and a native
plugin task. Reserve context for system and tool instructions, conversation,
code and output, not just knowledge. For each of the six requested model
configurations, pin the model file/hash, quantization, tokenizer, runtime,
sampling parameters, context limit and tools. Use at least three independent
runs per model/configuration where resources allow; record deviations.

Record loaded files and hashes, input and output tokens including chat
template, retrieval calls, elapsed time, peak memory where available,
compile/runtime outcomes and failures. Independently evaluate each result:
functional correctness 25, compilation/runtime 20, 4D accuracy 20,
architecture 15, UI 10 and testing 10 points. Record unavailable checks as
`not_run`, not passes. Report unnecessary or repeated retrieval, incorrect
selection and documentation gaps separately. Compare engineering scores and
knowledge overhead together; no improvement claim is justified without
the controlled runs.
