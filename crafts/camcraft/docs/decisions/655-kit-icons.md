## #655 - The kit's drop-down chevron comes from an icon set of our own

**Context.** The kit's drop-down (`solidcraft_ui_kit::dropdown`) paints its
arrow with `icons::paint_ink(.., "chevron", ..)`, from the icon set that the
host installs (`solidcraft_ui_kit::icons::install`). CamCraft installed no
set, so the kit resolved `chevron` in its empty fallback set and painted
nothing. Each seam drop-down then looked like a number field, while the Tool
combo and the Settings window combos kept egui's arrow.

**Decided.** `crates/ui/src/egui_app/layout/kit_icons.rs` installs a set of
our own (`IconSet::new` over a small `IconData`): one colour role, `line`
(SVG `currentColor`), and two masters, `chevron` and `chevron_right`. The
geometry is the Tabler Icons chevrons (MIT, already in
`assets/ui/LICENSES.md`) scaled to the kit's 64-unit grid (the kit scales a
master by `px / 64`). The kit's controls paint with an ink, so the role's
light and dark values only show for a caller without one. `kit_dropdown`
calls `ensure_installed()` before the kit paints; the kit's install is
process-wide and keeps the first set, so every window and every test
context has it.

Two traps on the way, now pinned: a set without a `line` role paints
`currentColor` as nothing, and a 24-unit master draws at 24/64 of its size.

**Pinned by.**
- `kit_icons::tests::the_kit_chevrons_resolve_and_paint_pixels`: each
  master renders inked pixels at 16 px in both themes (it fails with
  "paints 0 pixels" without the `line` role).
- `kit_icons::tests::a_seam_drop_down_paints_its_chevron`: the drop-down
  paints a textured mesh in the right half of its rect (it fails with
  "icon meshes: []" without the install).

**Dropped.**
- `solidcraft_look::icons::install()` (SolidCraft's full icon set): one
  line, but it ships SolidCraft's icon artwork, which decision 655 does not
  list (it takes `solidcraft-look` for the IBM Plex faces only), and
  AGENTS.md "Assets" asks for free icon sets or original glyphs.
- A chevron painted by the adapter itself: the kit already has one paint
  path for its arrow; a second path would drift from the kit's size and ink.
- An install in `theme::apply`: the kit's set is process-wide, and the test
  harness does not call `theme::apply`; the call at the first kit drop-down
  covers both.

**Cost to change later.** If decision 655 later takes SolidCraft's icon set,
replace `ensure_installed` with `solidcraft_look::icons::install()` and
delete `kit_icons.rs`. The test stays.
