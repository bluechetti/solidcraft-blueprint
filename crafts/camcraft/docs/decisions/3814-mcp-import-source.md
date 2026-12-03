## #3814 - import_model answers with its source link

**Decided:** the MCP tool `import_model` adds `source` (`path`, `sha256`) to
its answer. A first import and an update both add it. The key is written in
`crates/app/src/mcp/reimport_changes.rs` (`add`), the same hook after
`api::v_import` that writes `changes` (#3915). `set_model_link` joins the
core tool set (`CORE_TOOLS`), so a local model can read or remove a link.

**Why:** the issue names `crates/app/src/script/api.rs` (`v_import`). That
file has 563 lines and `crates/app/src/mcp/tools.rs` has 414. The code-shape
rule does not let a file over 400 lines grow. The `reimport_changes` hook
already reads the model that the answer names, so `source` costs one lookup
there. The issue's "Done means" is about MCP only.

**Dropped:** adding `source` in `v_import`. That also gives the script verb
`cam.import` the key, but it makes `api.rs` grow.

**Cost to change later:** small. If `cam.import` needs the key, move the
four lines into `v_import` after `api.rs` is split, and remove them from the
hook.
