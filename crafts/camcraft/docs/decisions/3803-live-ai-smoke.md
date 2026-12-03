## #3803 - The live-ai lane: ignored provider smoke tests

**Decided.** Four ignored tests in the `camcraft-ui` lib suite
`crates/ui/src/egui_app/tests/ai_chat/live_ai.rs`: `live_ai_anthropic`,
`live_ai_openai`, `live_ai_gemini` and `live_ai_ollama`. Each test prints
`SKIPPED (live-ai): <test>: <reason>` and passes when it has no key (cloud)
or no local server (Ollama). With a key, a cloud test does the five steps
of the issue: the key lookup (environment, then the OS keychain, with the
lookup of the app), the panel Test status `Ready (key from ...) - Test
passed`, one chat turn that returns text, one tool turn in which the model
calls `get_job` and the call succeeds on the committed fixture
`q08-start.camproj`, and a wrong key that gives the text `the provider
rejected the key`. The Ollama test does the first four steps; it takes no
key.

Run the lane with:
`cargo test -p camcraft-ui --lib live_ai -- --ignored --nocapture`.

**Why.**
- The lowest crate that has the panel status (`NativeSettings`), the
  text extraction and `camcraft_app` is `camcraft-ui`. The ai_chat
  directory suite already holds the other AI chat tests.
- The ignore reason starts with `live-ai lane:`. No gate code reads that
  prefix, and the lane needs no `xtask/` change (a process file). The
  release heavy step runs each ignored test; there, a test without a key
  or a server skips and passes.

**Models.** A model is set per provider with
`CAMCRAFT_LIVE_AI_MODEL_<PRESET>` (`ANTHROPIC`, `OPENAI_CHAT`, `GEMINI`,
`OLLAMA`). Without it, Anthropic uses `claude-haiku-5-5` (the cheapest
current Claude model), and OpenAI and Gemini use the defaults of
`CLOUD_DEFAULTS` (`presets.rs`). Ollama uses the first installed model that
can call tools (`discover_ollama_cancellable`).
- Dropped: cheaper OpenAI and Gemini model names. No file of this
  repository verifies them, and a wrong name fails the test with a 404. The
  maintainer runner can set the variable to a cheaper model.

**Skips.** A server that answers but has no tool-capable model is a skip,
not a failure. A cut runner that runs Ollama for a different reason must
not turn the release gate red. Set `CAMCRAFT_LIVE_AI_MODEL_OLLAMA` to force
a model.

**Not done here.** No distinct key-rejected status enum (#3804). The test
checks the text of the panel status.

**Cost to change.** Low: one test file and one re-export for tests.
