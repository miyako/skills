## 4daikit
Use 4D AI Kit (cs.AIKit.OpenAI) from 4D code: chat completions and vision with OpenAIChatCompletionsParameters, asynchronous callbacks and streaming (formula / onData / onTerminate, stream, extraHeaders), exact …
Rules (extracted):
- 3. **Web areas loaded with `WA OPEN URL`:** never call `WA SET PAGE CONTENT` on them -- it destroys the page's JavaScript context. Update them with `WA EXECUTE JAVASCRIPT FUNCTION`.
Routes (extracted):
- Task involves -> Open
- Converting `create()` / `prompt()` calls to callbacks, streaming into web areas or inputs, HTML/JS helpers -> `references/async-streaming.md`
- Rules, callback model -> this file
More: read_section("4daikit", id). Sections: scope, route-table, rules, callback-model, steps, checklist. Reference files: references/async-streaming.md
