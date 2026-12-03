## #5038 - Direct number fields go through the form seam's number field

**Chosen (2026-11-30, the maintainer's decision).** Each place that drew
an egui `DragValue` directly now calls `fields_numeric::add`. This
includes `layout::drag_row`, `layout::drag_sized_row` and the three
trunnion XYZ fields of the setup Machine page. Units, ranges, speeds,
suffixes and accessible names stay. The seam's commit policy (decision
4603) applies: a field that gets focus or a drag without a change writes
nothing and queues no command.

**Why.** A raw `DragValue` rounds a stored value to its shown digits when
it loses focus. The seam keeps the exact value.

**Dropped.** Keeping the raw `DragValue` in the trunnion rows with their
own draft logic: it kept the old rounding and the second commit path.

**Cost to change.** Low. Each site is one call. The pins are in
`tests/untouched_fields*.rs` and `tests/setup_trunnion.rs`.
