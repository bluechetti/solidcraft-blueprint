## #655 - Use the SolidCraft UI kit from a pinned git revision

**Licence and permission.** At rev `93b055fe` the SolidCraft workspace
`Cargo.toml` states `license = "MIT OR Apache-2.0"`, and the kit, the theme
and the other SolidCraft crates take it from the workspace. Section 1 of
SolidCraft's `LICENSE-BRAND` agrees: the built-in themes, the UI kit and the
theme's design tokens are not Brand Material and are under MIT OR Apache-2.0.
The brand licence covers only the SolidCraft name, logo, app icon and brand
kit, and the interface icon artwork (1a, 1b). CamCraft links none of that
material and does not use the SolidCraft name, logo or app icon (3d).

Recorded fact: CamCraft asked the SolidCraft maintainers about the use of the
kit in tangency-labs/solidcraft#15340 (2026-11-12). The NeoTech/Camcraft
maintainer reported the answer on Discord on 2026-11-29:

> "we got OK on using Solidcrafts-UI kit, so we could look at reusing that
> skinning model, should be a complete look n feel essentially"

The licence of the kit does not depend on that answer. This entry keeps it
as a record.

**What is used.**

| Item | Source | Licence |
|---|---|---|
| `solidcraft-ui-kit` 0.53.0 | git `https://github.com/tangency-labs/solidcraft` (upstream SolidCraft, no fork commits), rev `93b055fe32389f43c3dcffe5593ed1097a174eed` (head of `main` on 2026-11-30) | MIT OR Apache-2.0 (workspace) |
| `solidcraft-theme` 0.53.0 | same rev | MIT OR Apache-2.0 (workspace) |
| the kit's other workspace crates (`solidcraft-ui-registry`, `-ui-text`, `-color`, `-icon-svg`, `-panel-layout`, `-space-mouse`, `-viewport`, `-viewport-egui`, `-viewport-gpu`, `-window-gpu`) | same rev, pulled in by the kit | MIT OR Apache-2.0 (workspace) |
| SolidCraft's vendored solidcore (`solidcore` 1.0.1, `-convert`, `-record`, `-tess` 0.1.0) | same rev, pulled in by the viewport crates; a second copy beside camcraft-kernel's solidcore | Apache-2.0 (solidcore workspace) |
| crates.io packages new in `Cargo.lock`: `accesskit_atspi_common`, `accesskit_ios`, `accesskit_macos`, `accesskit_unix`, `accesskit_windows`, `crossbeam-channel`, `dyn-clone`, `keyboard-types`, `ref-cast`, `ref-cast-impl`, `serde_derive_internals`, `sys-locale`, `unicode-bidi` | crates.io | MIT OR Apache-2.0 |
| `atspi`, `atspi-common`, `atspi-proxies`, `muda` | crates.io | Apache-2.0 OR MIT |
| `accesskit_winit` | crates.io | Apache-2.0 |
| `phf`, `phf_generator`, `phf_macros`, `phf_shared`, `schemars`, `schemars_derive`, `zbus-lockstep`, `zbus-lockstep-macros`, `zbus_xml` | crates.io | MIT |
| `tiny-skia`, `tiny-skia-path` | crates.io | BSD-3-Clause |

The egui 0.37 family, `egui_kittest`, winit and `egui_dock` are not part of
this entry: decision `658-egui-037.md` records them. The egui family and
winit come from the same rev, and the kit needs that patched egui tree (it
reads `ViewportInfo::native_window`). An earlier trial pinned the fork
`qsmits/solidcraft` at `ca7e3ef0` (upstream `76270f28` plus two commits);
decision 658 says why neither commit is needed now, where the `DragValue`
focus-loss rule lives in CamCraft, and describes the test harness that
replaced the vendored `egui_dock`.

All SolidCraft items use the same rev. Root `Cargo.toml` takes the egui
family through `[patch.crates-io]` with that git URL and rev (#658).
`crates/ui/Cargo.toml` takes the kit and the theme. Change the rev in all
places in one commit.

**Why a git rev.** The repository is public, so a git dependency gives
contributors, CI runners and the cut runner the same source without a
sibling checkout. `Cargo.lock` records the commit. This replaces the local
path dependencies of #4601 (`../solidcraft/...` and the untracked
`.local-solidcraft/` folder).

**The form seam draws kit controls (#4601, #4602).** The adapter is
`crates/ui/src/egui_app/layout/solidcraft.rs`. The seam helpers of
`layout/form.rs`, `layout/controls.rs` and `fields.rs` call it:

- `check_row` and the captioned checkbox: `solidcraft_ui_kit::checkbox`.
  The caption still toggles the box, and the value changes before the box
  draws, so paint and AccessKit agree in the same frame (#4601).
  Contour and Pocket Feeds -> Climb milling are pinned
  (`click_apply_edits_operation_through_commands`, `tests/pocket_climb.rs`).
- The seam buttons (normal and small): `solidcraft_ui_kit::button`.
- `combo` and `combo_owned`: `solidcraft_ui_kit::dropdown`. An index past
  the list with a `missing` label keeps egui's combo (the kit has no free
  text).
- The action bar's primary and secondary verbs and the tool library's
  primary button: kit buttons. Destructive verbs keep the colour-vision
  danger ink.
- The seam's number fields (`num*`, `int_range_row`, `value_with_unit`)
  and the direct ones (`drag_row`, `drag_sized_row` and the page fields
  of #5038): `solidcraft_ui_kit::number_field` under CamCraft's commit
  policy (`fields_numeric`, decision 4603). Text rows stay egui's
  `TextEdit` with the kit's input bevel.

Each kit control draws under a scoped SolidCraft token set
(`solidcraft_theme::scoped_panel_tokens`). The adapter fills it from
CamCraft's live theme: control fill, border, hover, selection, accent, the
ink on the accent (`contrast::on_fill`), text ink, label size and corner
radius. So the kit controls take CamCraft's palette, and nothing is
published to the kit. A kit control outside a kit row reports an empty
label. The adapter clears it, so the row's `labelled_by` name holds.

**Dropped.**

- Path dependencies on a sibling checkout: they do not build on another
  machine.
- A copy of the kit crates into this repository: a copy drifts from
  upstream. The git dependency fetches it from SolidCraft's own
  repository.
- `cargo vendor` of the full dependency closure: large, and it drifts from
  upstream in the same way.
- A controls-only kit package: the kit has no such feature. The adapter
  stays in `camcraft-ui` (decision 4601).

**Notices.** `assets/ui/LICENSES.md` has the "SolidCraft UI kit" section:
the licence of each package that the kit adds to `Cargo.lock`, the
recorded permission, and the BSD-3-Clause text of tiny-skia. The site copy
`site/static/icons/LICENSES.txt` is the same file. The patched egui family
is in its #658 subsection.

**Cost to change later.** One rev in the root and `crates/ui` manifests and
a `cargo update`. Removal of the kit: drop the two `crates/ui` dependencies
and the `layout/solidcraft.rs` adapter, and route the seam helpers back to
egui's widgets; the native form rows stay as the fallback.
