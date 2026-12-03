## #4603 - The form seam's number fields use the SolidCraft kit number field

**Chosen (2026-11-30, the maintainer's decision).** Each number field of
the form seam draws with `solidcraft_ui_kit::number_field` at the
upstream pin `93b055fe` (decision 658). That is `num`, `num_feed`,
`num_narrow`, `num_by`, `num_named`, `num_feed_named`, `num_plain*`,
`num_unit*`, `int_range_row` and `layout::value_with_unit`, in mm and
through the inch lens. The adapter is `layout::kit_number_field_preserving`. The
commit policy stays CamCraft's, in `fields_numeric.rs`.

**Why now.** Upstream SolidCraft fixed the blocker of the first
evaluation (below) in the kit. #24233 and #24241: a kit number field
remembers the text it showed when it took the keyboard and the exact
value behind it. Text that is still that text gives back the exact value.
So a field that is left without typing (Tab, Enter, Escape, a click
elsewhere) keeps its value bit for bit and reports no change.

**What CamCraft keeps.** The kit field updates its value on each accepted
key (egui's default). CamCraft's commit policy (#4658) holds typed text
until Enter, Tab or focus loss. The kit API does not expose that option,
so `fields_numeric::add` gives the kit field a pending copy of the value
while the field has the keyboard:

- Typed text changes only the pending copy. Enter, Tab or a click
  elsewhere writes it to the draft. Escape drops it.
- A drag, an arrow step and an AccessKit value write the draft at once,
  as before.
- The last typed text decides a refusal. Text that the kit's
  `parse_number` refuses ("bad", "NaN", "inf") keeps the previous value
  and shows "Enter a finite number; previous value kept." The typed text
  comes from the field's own text-input event (egui `OutputEvent`).
- A pending copy ends when the draft changes under it (an undo while
  editing) or when the field is not drawn for two passes.
- The response is `changed()` only when the draft was written, so each
  page still sends its command once.

Units, precision, clamping and speed are unchanged: the mm fields use
egui's number text with the unit suffix and speed 0.1; the inch lens
shows its fixed decimals through the style's number formatter (the kit
reads its text format from there) at speed 0.1/25.4; counts keep their
range and egui's whole-number speed 0.25. The kit draws its own input
bevel under CamCraft's scoped tokens, so the look and the layout do not
change. The kit's empty row label is cleared, so the row's `labelled_by`
name and `layout::named` hold.

One behaviour comes from the kit: a decimal comma reads as a point
("1,5" is 1.5). Before, that text was refused.

**The CamCraft rule is gone.** PR 2 (decision 658) kept its own copy of
the focus-loss rule in `fields_numeric.rs` as a bridge: without it, the
re-pin red-check (`32fa8c87e`) had the four `untouched_*` tests red. This
change removes that copy. The kit field holds the rule now.

**Pinned by.**

- `tests/contour_plunge_feed.rs`: the four `untouched_*` tests (Plunge
  feed and Stock to leave; mm and inches; Tab, Enter, Escape, a click
  elsewhere; draft, live value and history bits) and the two typed-edit
  tests.
- `tests/numeric_commit.rs`: each key stays in the field until Enter (mm
  and inches), focus loss, Apply and Generate with pending text, invalid
  and non-finite text, plain, unit, feed and count fields, the inch
  sub-micron value, and (new) Escape and the decimal comma.
- `tests/stock_quick_op.rs`: the refusal disables the Add button.

**The direct fields too (#5038, folded into this change).** The number
fields outside the form seam use the same adapter and the same commit
policy: the helpers `layout::drag_row` and `layout::drag_sized_row` and
the raw `DragValue` sites of the wire, deburr, adaptive load, turning
tool, tool shape, cutter, rotary, spindle, setup (align, relative,
orient, sheet job, workholding), machine axis chain, machine editor,
post option, fixture accessory, mesh repair, viewport snap and tool
library (recipe speeds, holder, component gauge, stack) pages. Each
calls `fields_numeric::add`; there is no second copy of the rule. Each
field keeps its units, range, speed, suffix and accessible name. One
egui option has a `Field` equivalent: `max_decimals` (through the
style's number formatter). Each field draws with
`clamp_existing_to_range(false)` (see "Out-of-range stored values"). The
spindle speed and the rotary nose-to-axis rows keep their own drag
draft; a drag that ends where it began sends no command. Before this,
each of the 23 decimal sites wrote its rounded display text back when it
was left without typing (the table on #5038).

Pinned by `tests/numeric_commit.rs` (`drag_row_keeps_an_untouched_value`,
`drag_sized_row_keeps_an_untouched_value`: Tab, Enter, Escape and a
click away) and `tests/untouched_fields_*.rs` (one click-in-and-out pin
for each page: the value bits and the command history do not change).

**Dropped.**

- Keep egui's `DragValue` with CamCraft's own focus-loss rule as the end
  state: a second copy of a rule that the kit now owns.
- `whole_number_field` for the counts: it adds step arrows, a look
  change that no issue asked for.
- A `preserve` flag for each site (the first form of this change): only
  the turning tool values set it. The other ranged sites clamped a stored
  value on draw. "Out-of-range stored values" below replaces the flag.
- A second commit rule for the direct fields: they call the seam's
  `fields_numeric::add`.

### Out-of-range stored values (pre-review of 2026-12-01)

**Chosen.** A draw never writes a value. Each seam number field draws
with the kit's `number_field_preserving` (egui
`clamp_existing_to_range(false)`). A stored value outside the field's
range (from a project file, a theme or an older build) shows as it is.
When the user edits it (a drag, an arrow step, typed text or an
AccessKit value), `fields_numeric::add` clamps the edit to the range.
An edit that clamps back to the stored bits writes nothing. The
per-site `Field::preserve` flag is gone: the rule holds for the class.

**Why.** "Everything Is a Command": a draw must not change a value. The
kit's default `number_field` (egui's default
`clamp_existing_to_range(true)`) clamps a stored value inside the draw.
The seam then saw a moved draft without focus and committed it on the
first frame, with no user action.

**Red first.** Two class pins on the code before this change
(`4406d38ee`, winbuild, log
`gate-logs/solidcraft-r4/redfirst-pr3-4406d38ee.log`):

- `an_out_of_range_draft_value_is_kept_when_drawn` (wire taper 60 deg,
  range -45..45): FAILED, the draft became 45.
- `out_of_range_snap_steps_are_kept_when_drawn` (rotate snap 400 deg,
  range 0.1..360): FAILED, the value became 360.

**Main's behaviour: an existing behaviour, not a regression.** Main
(egui 0.36.2) calls `DragValue` with the default
`clamp_existing_to_range(true)` at these sites (`wire_page.rs:242`
`drag_row(.., DragValue::new(taper_deg).range(-45.0..=45.0))`, the snap
steps in `viewport_bar_controls.rs`). egui's `DragValue::ui` clamps the
value and calls `set` when it differs from the old value
(`drag_value.rs` 534-545 in 0.36.2), then marks the response changed.
So main also wrote the clamped value on the first draw. This change
fixes that old behaviour for every seam field.

**Dropped.**

- `preserve: true` only at the sites that load from a file: a per-site
  patch, and the next ranged site would repeat the bug.
- Detect "the kit clamped an unfocused, undragged value" after the draw:
  the draw must then still clamp, and an AccessKit value or an arrow step
  is hard to tell from a clamp.

### History: the first evaluation (2026-11-28/29)

The kit at pin `76270f28` was not used. Its number field did not expose
the commit policy, and egui's `DragValue` parsed its rounded display text
again on focus loss. A field that was left without typing wrote the
rounded value and reported a change. The fork commit `41b75bb8` fixed
that in the vendored egui for a time; the upstream pin dropped it, and
PR 2 carried the rule in `fields_numeric.rs` until this change.
