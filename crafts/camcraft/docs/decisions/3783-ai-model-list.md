## #3783 - AI Chat: model list, one OpenAI row, the mode follows the model

**Decided:** The two OpenAI rows are one row, "OpenAI (ChatGPT models)", on the Responses
API. The reporter asked for that merge. The provider list has six rows.
`ChatTransport::mode_for` resolves the mode one time for each turn, on the worker thread,
from Ollama `/api/show`, before the tools payload is built. A probe error stops the turn.

**Decided:** "Local Prompt-JSON" and "Local Q&A (Read-Only)" stay selectable. A preset that
is not Native keeps its mode: `mode_at` sends no probe for it, so a probe cannot give a
model more than the user chose. The issue wants the modes picked automatically and not as
providers. A removal now would take the confirmation of each edit, and the read-only choice,
from a user of a model with tools. The rows can go when the panel has a different control.

**Decided:** A probe that gives `FallbackMode::ReadOnly` means that the model has no
"completion" capability (an embedding model). It cannot chat. The list hides it, and Send
on "Offline local (Ollama)" refuses it by name. So a probe selects Native or Prompt-JSON
and never read-only.

**Decided:** A cloud model list is requested only when the user opens the list. The Ollama
list is requested on selection, because it stays on loopback and gives the mode line. A
list error holds the host and the status, not the body and not the key.

**Why:** The panel must not send a key or a request because of a selection. A wrong mode
must not offer tools that the model cannot call, and must not skip a confirmation.

**Dropped:** A guess of the mode from the list alone: the list can be old. Shorter labels for
the kept rows: many tests and the reporter use the present names.

**Open on the issue:** the custom OpenAI-compatible endpoint and its presets; Start Ollama and
its log; the Ollama base URL; the live-ai lane (#3803). Until the custom endpoint exists, an
OpenAI model that supports only Chat Completions has no panel route.

**Cost to change later:** Low. The provider rows are one table, and the mode has one call site.
