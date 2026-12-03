## #659 - The SolidCraft look (palette, IBM Plex, contrast rule)

**Context.** The maintainer reported on Discord on 2026-11-29: "we got OK on
using Solidcrafts-UI kit, so we could look at reusing that skinning model,
should be a complete look n feel essentially". Decision 655
(`655-solidcraft-ui-kit.md`) records that permission and the pinned
source. The user approved a trial of the complete look on the fork branch
`side/solidcraft-full`, and on 2026-11-29 set its rule: "Stay as closely as
possible to the SolidCraft look." The workflow stays CAM-first (#4245).

**Chosen: one seam, in the design-system crate.** `camcraft-ui-kit`
depends on `solidcraft-theme` (the same pinned rev as `crates/ui`).
`crates/ui-kit/src/theme/skin.rs` maps SolidCraft's palette onto CamCraft's
token names at compile time:

- `Tokens::DARK = from_solidcraft(solidcraft_theme::Tokens::dark(), CLASSIC_DARK)`
- `Tokens::LIGHT = from_solidcraft(solidcraft_theme::Tokens::light(), CLASSIC_LIGHT)`

Every caller of the built-in tables (the live table, the theme switcher, the
theme-file overlays, the painted strips, the tests) gets the SolidCraft look
from this one place. No page names a SolidCraft colour.

`Tokens::visuals()` follows SolidCraft's skinning model: header fills one
step up, the same hover fill in both themes, pressed and selected fills on
`accent_soft`, and title bars on the header ground. The window surface
(fill, hairline, corner and shadows) is a later step (#655 window chrome).
`apply_to` also publishes the theme to the
kit (`skin::publish`): `solidcraft_theme::set_dark` from the ground, and,
for a theme file, its whole palette through `solidcraft_theme::set_custom`
(`skin::kit_palette`). A built-in table draws the kit with SolidCraft's
own palette. A theme file's field fill, hover, stroke, text inks, accent,
label size and corner radius reach the kit controls as they reach the
native ones (the contract of decision 655), pinned by
`a_theme_file_s_colours_reach_the_kit_controls` (`camcraft-ui-kit`) and
`a_theme_file_s_colours_reach_the_kit_controls_as_they_draw` (`camcraft-ui`).

`theme::apply` installs SolidCraft's faces (`solidcraft_look::fonts`: IBM
Plex Sans in the kit's four weight families, Plex Mono, Hack last for the
symbols, so the U+2192 fix of #4626 holds) and SolidCraft's type sizes for
egui's text styles: body, button and monospace at `font_body` (12), small at
`font_small` (11), headings at `font_heading` (14).

**Mapping (SolidCraft -> CamCraft).**

| CamCraft token | SolidCraft token |
|---|---|
| `ink` | `panel` |
| `ink_alt` (strips, headers, window title) | `panel_header` |
| `well` | `field` |
| `text` | `text` |
| `text_dim` | `text_dim` |
| `text_faint` | `text_dim` moved 31 % toward `panel` (SolidCraft has no third step) |
| `border` | `border` |
| `accent`, `selection_stroke` | `accent` |
| `accent_hover` | `accent`, 19 % lighter (dark) or 16 % darker (light); SolidCraft has no hover accent |
| `field_bg`, `field_hover`, `field_active` | `control_fill`, `hover`, `accent_soft` |
| `selection_bg` | `accent_soft` |
| `viewport` | `viewport_top` |
| `ribbon_ink` | `icon` |
| text on an accent fill (`theme::on_accent`) | `on_accent` (white, drawn semibold); a theme file: `contrast::on_fill` |
| `item_spacing_x`, `button_padding_x` | `space_6`, `space_6` |
| `font_row`, `font_row_suffix`, `font_label`, `font_caption`, `font_label_min`, `font_op_tab` | `font_label`, `font_small`, `font_small`, `font_panel`, `font_micro`, `font_body` |
| `radius_widget` | `radius_sm / 2` |

A theme file that changes no accent keeps the base's selection stroke
(SolidCraft's accent); a file that changes its accent strokes at its hover
(`contrast::follow_states`), which clears 3:1 where its own accent may not.

**Not taken.** The kit's `ribbon`, `app_bar`, `panel` and `status`
components: each brings SolidCraft's own command model and layout state.
The ribbon, pane headers, fold chips and status strip keep CamCraft's code
and take the SolidCraft palette through the tokens.

**Form controls (the form seam, `layout/solidcraft.rs`).** The seam's
controls draw with SolidCraft's kit components:

- `check_row` and captioned checkboxes: `solidcraft_ui_kit::checkbox`;
- seam buttons: `solidcraft_ui_kit::button` (normal and small);
- number fields are the kit's `number_field_preserving` under CamCraft's commit policy (`fields_numeric`, decision 4603);
- `combo` / `combo_owned`: `solidcraft_ui_kit::dropdown`;
- action bar primary/secondary and the tool library's primary button: kit
  buttons (the primary's white label is SolidCraft's);
- inch lens fields, configured `DragValue`s and text rows keep egui's widget
  and take the kit's input bevel.

A kit control outside a kit row reports an empty label; the adapter clears
it so the row's `labelled_by` name holds (each input keeps its name).

**What stays CamCraft's.** The CAM-only token groups keep the classic
values of the same ground: viewport furniture (view cube, axes, marker,
hover gold), overlays, tool drawings with their refusal and warning inks
(`bad_ink`, `warn_ink`), mount marks, the window close button, and the
colour-vision palettes (`theme/verdict.rs`); destructive actions keep the
colour-vision danger ink. Control and row heights stay egui's 18 and
CamCraft's 20 (SolidCraft's own egui widgets use 18 too; its 28-point
height belongs to its kit form rows, which are not used).

**Deviations from SolidCraft (each forced by CamCraft's layout at
1280x720 or by a CAM rule).**

1. Vertical item spacing 3 and button padding 1 (SolidCraft 4 and 3).
2. The machine page's own row gaps are 1 and 0 (were 2 and 2).
3. The Do-not-touch row wraps, so its pick button stays in the pane.
4. Two WCS/origin page tests use a 1000 px window (was 900 px).
5. `accent_hover` is derived (SolidCraft has none).
6. SolidCraft's white label on the accent applies to the built-in tables
   only; a theme file keeps CamCraft's `contrast::on_fill`.
7. Number fields are the kit's `number_field` under CamCraft's commit
   policy (decision 4603), not a SolidCraft form row.
8. At 1280 x 720 the Display menu's rows pass the room above its button
   and scroll (#4491); its tests scroll a row into view before the click.
9. At 1366 x 768 the Plex caption face hid the DRILLING caption under its
   one cell (47.4 px of text, 44.2 px of span). Chosen: a group caption
   can use its span and GAP / 2 of each divider gap, and the group
   dividers stop above the caption row. Dropped: a smaller caption size
   (below SolidCraft's `font_panel`), and a wider group (it takes width
   from every other cell). At 1280 px DRILLING stays hidden, as on main.
10. The 2D Pocket fit note (several sentences) wraps across the full form
   width (`layout::consequence_wide`), not in the value column. In the
   value column the Plex sizes pushed the Boundary header out of the
   Properties pane at 1366 x 768. Dropped: a smaller `BAR_RESERVE` (the
   action bar needs it).
Both are pinned by `tests/page_layout_1366.rs`.

**Contrast rule (the user's decision, 2026-11-30: "Lets adopt that rule
and be done with it").** CamCraft takes SolidCraft's contrast rule (#9468,
SolidCraft `crates/look/src/lib_tests.rs`): 4.5:1 for body text; 3:1 for dim
and secondary labels, icons, bold labels and marks. It replaces CamCraft's
single 4.5:1 floor for every reading pair, and the two earlier deviations
(lifted dim text, black on the accent) are gone. `contrast::ratio` calls
`solidcraft_theme::contrast_ratio` (the same WCAG 2.x formula). The tiers
are `contrast::BODY` (4.5), `contrast::DIM` (3.0) and `contrast::UI` (3.0,
the name for marks).

| Pair (role) | Tier | Dark | Light |
|---|---|---|---|
| `text` on ink, ink_alt, well, field_bg (body) | 4.5 | 10.0+ | 10.0+ |
| tree row label, selected row (body) | 4.5 | pass | pass |
| status line, warning/error/missing text inks per colour-vision mode (body) | 4.5 | pass | pass |
| selected block on the selection fill (selected ink) | 4.5 | pass | pass |
| `text_dim` on panel / header (dim label) | 3.0 | 5.07 / 4.47 | 4.53 / 4.04 |
| tree row suffix on hover / selection (dim label) | 3.0 | 3.91 / 3.42 | 3.88 / 3.70 |
| `ribbon_ink` on the ribbon ground (icon) | 3.0 | pass | pass |
| white on `accent`, the selected operation tab (semibold label, SolidCraft's `on_accent`) | 3.0 | 3.54 | 4.39 |
| a kit primary button's label on `form_primary_fill` (regular label; dark: the kit swaps white for black) | 4.5 | 5.94 | 5.38 |
| strong text on panel, window, well (bold label) | 3.0 | pass | pass |
| `selection_stroke`, text cursor, tool drawings (marks) | 3.0 | pass | pass |

**sn3ro's UI/UX pre-check (#4245, 2026-11-30), findings 3 and 4.**

- `text_faint` reads 2.32 to 2.69:1 (light) and 2.82 to 3.20:1 (dark) on
  the grounds. It is the disabled tier only, which WCAG excuses. The live
  small text that used it - the status note and the operation count
  (`status_bar.rs`), the recent project paths and the empty-list line
  (`home.rs`), and the build badge (`ribbon_strip.rs`) - now uses
  `text_dim` (3:1 tier: 4.04 to 5.07:1). Chosen over a lighter
  `text_faint`: a faint step above 3:1 would sit next to `text_dim` and
  the disabled state would no longer read as disabled. Pinned by
  `faint_ink::only_disabled_states_paint_the_faint_ink` (an allow-list of
  the disabled sites) and `the_faint_ink_is_the_disabled_tier_and_live_dim_text_reads`
  (contrast suite).
- The house text inks on a light panel (finding 4 and its follow-up).
  The warning, refusal and missing-reference inks are body text (the
  stale line, refusal lines, the missing chip's label): 4.5:1. On the
  light panel the house literals read 2.21:1 (warning `#FF8F00`), 2.97:1
  (error `#FF5959`) and 1.89:1 (missing `#B8B8C8`); on `main` too. A
  light ground now takes SolidCraft's own light inks
  (`ui-kit` `theme::skin`, read from `solidcraft_theme::Tokens::light()`):

  | Role | Ink | panel / header / field |
  |---|---|---|
  | warning | `surface_ink` `#A45000` | 5.44 / 4.85 / 5.64 |
  | error | `form_error` `#A1342C` | 6.66 / 5.94 / 6.90 |
  | missing | `icon` `#464E5C` | 8.09 / 7.22 / 8.38 |

  They are the house text inks on a light panel (`TextInks::HOUSE_LIGHT`)
  and egui's `warn_fg_color` and `error_fg_color` on a light theme
  (`skin::light_text_inks`). The dark theme keeps the house literals.
  Open point: the dark house red reads 4.61:1 on the dark panel but
  4.06:1 on the dark header (SolidCraft's own dark error: 3.98:1 there);
  it is not changed here. The dark theme also keeps egui's own
  `error_fg_color` (pure red: 3.55:1 on the dark panel, 3.12:1 on the header) for the
  refusal lines drawn through it. Pinned by
  `the_house_text_inks_read_as_body_text_on_both_themes` (`theme_files`).

The face follows the tier. White on the built-in accent reads under
4.5:1, so the one CamCraft label in that ink, the selected operation tab,
is drawn in the semibold family (`op_tabs::accent_label`, pinned by
`the_accent_label_is_semibold_where_its_ink_takes_the_bold_tier`). Where
the semibold family is not bound, the label is regular and takes
`contrast::on_fill`, the body tier. The kit's primary button draws its
label regular. On the dark palette its fill is the accent, and the kit
swaps a label ink under 4.5:1 for its most readable ink (SolidCraft
`actions.rs` `button_appearance`): black, 5.94:1. On the light palette
its fill is `form_primary_fill` (`#236EAD`): white reads 5.38:1. Both
are body text.
A theme file's accent label uses `contrast::on_fill` (the better of white
and black, 4.5:1 or more on any fill): a pale accent of a file needs it. A file that spells an accent
strokes its selection at its hover: its own dark accent can fall under 3:1
as a mark (a red accent reads 2.7:1 on the dark header).

**Dropped.**

- A hand-written copy of SolidCraft's palette: it drifts.
- `solidcraft_theme::apply` for the egui visuals: it writes only the active
  theme slot and fixes the OS theme; CamCraft writes both slots (#506).
- `solidcraft_look::install` (icons, glyphs, built-in themes): CamCraft keeps
  its own icons (#661). Only the font definitions are used.

**Changes to earlier decisions.** This PR does not edit the decision files
of other PRs. It records here how it changes them:

- #4655 (strong text and pressed chrome; gathered into `RECOMMENDED.md`
  at the 0.29.0 cut): superseded in part. The single 4.5:1 floor for each
  reading pair becomes SolidCraft's two-tier rule: 4.5:1 for body text,
  3:1 for dim labels, icons, bold labels and marks ("Contrast rule" above).
  The pressed fill, the pressed ink and the text cursor of #4655 stay.
- #655 kit entry (`655-solidcraft-ui-kit.md`):
  - `crates/ui/Cargo.toml` also takes `solidcraft-look` (only the IBM Plex
    faces are used). Its manifest states
    `(MIT OR Apache-2.0) AND LicenseRef-SolidCraft-Brand AND OFL-1.1`;
    the recorded permission covers it, and the faces are OFL 1.1.
    `crates/ui-kit/Cargo.toml` takes `solidcraft-theme` for the skin. The
    rev is the same in each manifest, so a rev change touches three
    manifests (root, `crates/ui`, `crates/ui-kit`).
  - The adapter no longer draws the kit controls under a scoped token set
    filled from the classic palette. `theme::apply_to` publishes the
    theme to the kit: a built-in table as SolidCraft's palette, a theme
    file as its whole palette (`skin::kit_palette`), so the theme-file
    contract of #655 holds for the kit controls.
  - `assets/ui/LICENSES.md` and its site copy add `solidcraft-look`,
    `toml_writer` and the IBM Plex OFL 1.1 text.
- #4603 (kit number fields): the kit's input bevel draws with the tokens
  of the published theme, as the other kit controls do. The layout does
  not change.

**Cost to change later.** Remove the skin: point `DARK`/`LIGHT` back at the
classic tables, drop `solidcraft-theme` from the kit and `solidcraft-look`
from `crates/ui`, and route the seam helpers back to egui's widgets.
