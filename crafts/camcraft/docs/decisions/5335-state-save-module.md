## #5335 - the project save moves out of `state.rs`

**What was decided**

- `State::save_project_path` moves from `crates/ui/src/state.rs` to a new
  module, `crates/ui/src/state_save.rs`. The code does not change.
- `state.rs` goes from 5,260 lines to 5,224 lines. The budget in
  `egui_app::tests::source_size` stays at 5,252.

**Why**

- PR #5076 (#3691) added 17 lines to `state.rs`. The file then had 5,260
  lines, and the post-merge gate on `ce04bce49` failed the size test.
- The test says that a change must extract a domain and not add to the
  file. The fix after #4238 (`f5f6e94eb`) did the same.
- The save is one domain. Its guards (#3608, #3609) and the link rebase
  (#3691) already call helpers in other modules.

**Considered and dropped**

- Raise the budget to 5,260. The test and the 400-line law do not permit a
  higher budget for an old module.
- Revert #5076. The feature is correct. Only its place is wrong.

**Cost to change later**

- None. The function keeps its name and visibility.
