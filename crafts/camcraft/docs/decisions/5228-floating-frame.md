## #5228 - UI revD slice 3: the workspace frame and the workspace layout seam

**Decided (unattended, by the worker of #5228):**

- **The seam.** A new module `crates/ui/src/egui_app/workspace/` holds the
  type `Workspace` over the dock engine. The shell, the View door, the
  window shells and the tests call only `Workspace` (open, close, toggle,
  reset, fold, unfold, rects, save, load, show, chips) and the trait
  `PaneBody` for the pane bodies. The dock law (`dock.rs`), the fold law
  (`fold.rs`, `fold_state.rs`) and the saved setups (`setups.rs`) moved
  into the module unchanged. The test `only_the_workspace_seam_names_the_dock_engine`
  keeps each other UI source file free of `egui_dock`.
- **Test hooks.** The tests that built arrangements by hand (a tab beside
  Properties, a split, a float) now call `#[cfg(test)]` hooks of the seam
  (`workspace/test_hooks.rs`). Each test keeps its assertions; no test was
  removed.
- **The look.** The panes draw as cards: a 6 pt gap between the cards and
  to the window edge, rounded corners (the theme's `radius_window`), a 1 px
  edge (`border`) and a soft shadow under each side card (the theme's
  `handle_shade` at 35 %). The ground in the gaps is the viewport colour
  (`viewport`), so the cards read as raised over the view. No new theme
  token: each value comes from a token that each theme table already has.
- **Cards behave docked.** As the UI owners decided on #5228: open, close,
  fold, resize, reset and the saved setups are the dock's, unchanged. The
  separators stay draggable in the gaps (transparent at rest, the hover
  and drag colours of the egui style when used).
- **Default pane shares.** The default shares are 0.172 (Browser) and
  0.732 (viewport of the rest), not 0.17 and 0.735. The wider card gap
  takes about 3 pt from each side pane. The new shares keep the
  Properties pages at their old width. A first, narrower version broke
  11 page tests.
- **Fold width.** A folded side pane is held at the chip width plus half
  the card gap, so the folded pane is exactly one chip wide with the
  wider separator (before: half a point less than the chip).

**Why:** the issue's done-means ("the seam exists, the shell calls it, no
UI file outside the seam uses `egui_dock` types") and the design note of
2026-12-02 (panel layout check, section 6). The engine move (#5229) is
then one new implementation inside `workspace/`.

**Dropped:**

- The view drawn under the whole window, with the cards over it. The 3D
  view renders into its own leaf rect, and the pick and the viewport
  furniture read that rect. A view under the cards changes the pick
  geometry and is out of the scope of a look slice. The ground in the
  viewport colour gives the same reading without that risk.
- Free-floating cards. The UI owners keep them for later (#5228).
- New card tokens in the kit theme. They would touch the theme file
  format; the existing tokens give the look.

**Cost to change later:** the gap, the radius and the shadow are three
constants and one style function in `workspace/cards.rs`.
