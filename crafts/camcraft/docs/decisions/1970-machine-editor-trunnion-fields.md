## #1970 - Machine Editor trunnion fields and an example XYZAC machine

**What was decided.** The Machines pane edits the trunnion keys of #1962 on
each rotary: `pivot`, `offset`, `zero_offset` and `rollover`, and the
machine's `controller.rtcp`. The read-only property sheet states them where
the file states them. `assets/machines/ac-trunnion-mach4.mch` is a shipped
XYZAC table-table example for the Mach4 post. The setup WCS-to-pivot offset
of the issue is left to #3592 (#5007), which adds it to `SetupDef`.

- `pivot` and `offset` are one field each, typed as three numbers (`10, 0,
  75.5`, commas or spaces), and written as a JSON list (`FieldKind::Vector3`).
- `rollover` and `controller.rtcp` are a `true` / `false` dropdown, written
  as a JSON boolean (`FieldKind::Bool`).
- Text that does not read as the kind is written as text, so that the
  validator refuses it on its field by name (`A pivot: ... must be three
  finite numbers`). An empty field removes the key: unstated stays
  unstated, never a zero.
- `offset` is a field only on a rotary that a rotary carries, or where the
  file states it (so that it can be cleared). The RTCP field is on a
  machine with a rotary, or where the file states it.

**Why one field for a vector.** Three fields for x, y and z would write a
partial list that the reader refuses, and `fields::set` cannot make a list
entry that is not there. One field keeps the edit to one key, and the
refusal names that key.

**Kind inference.** With no `general.kind`, a C about Z on a mill reads as
a turning axis, so an XYZAC trunnion read as a mill-turn, and the shipped
inventory test refused the example. A rotary that a leaning rotary carries
is now not a turning axis (`post::machine::kind::rides_on_tilt`, the parent
chain of #1962). A C table that no leaning rotary carries still reads as
turning, as before. Files that state their kind do not change.

**The example's numbers.** Every number is invented, round and for a small
desktop mill; it is not the data of any machine. The description starts
EXAMPLE and says to replace the values with measured ones. It states
`controller.rtcp: false`, so a tilted program depends on the A pivot and
the C offset that the file states.

**Dropped.** `sign_convention` is not a field in this change (the issue
does not list it); a hand-written one is kept and validated as before.

**Cost to change later.** Small. The fields are rows of `fields::groups`
and `sheet::groups`; a `sign_convention` dropdown is one more row. The
inference change is one function in `kind.rs`; a file that wants the old
reading states `general.kind`.
