## 4dembeddings
Local text embeddings for 4D vector search: running a GGUF model with the llama-cpp component and calling it through 4D AI Kit (no API key, no AIProviders.json), downloading models from Hugging Face, model prefi …
Rules (extracted):
- 1. **Tokenizer metadata.** The GGUF `tokenizer.ggml.model` must match the original `tokenizer.json` `model.type`: Unigram → `llama`/`t5`, WordPiece → `bert`, BPE → `gpt2`.
- Steps 1-2 are scripted (stdlib only; start any llama-server on the model first for `--server`). Use only authorized test text and a trusted endpoint: the tokenizer request sends its text to the configured server. Do not send real corpus text to a remote service without explicit authorization.
- On exit, stop only a verified server instance **this run** started. Do not terminate a pre-existing or shared service merely because its port is ready.
More: read_section("4dembeddings", id). Sections: scope, setup, downloading-from-hugging-face, acceptance-test-mandatory, testing-an-openai-provider-demo-without-a-key, lifecycle, checklist
