## #4390 - Holder form: Edit outline and Import model (STEP)

**Decided.**

- "Edit outline…" in the holder form opens a table of the holder's outline
  points (the height from the body's foot and the radius of each point).
  "Add point" and "Remove point" change the table. "Apply outline" lands
  the points as one `EditDocumentComponent`: one undo step, in which each
  tool that uses the holder derives again.
- "Import model (STEP)…" queues the existing `SetComponentMesh` (#3643)
  with the picked STEP file and the spindle judge. The command places the
  model by its own ISO 13399 frames and lands a revolved outline that is
  never smaller than the facets. This is the component form of
  `convert_tool_step_to_profile`. It is one undo step, and the tools
  follow.
- The steel law of a free outline
  (`ComponentGeometry::holder_steel`, in
  `crates/tools/src/component_geometry_outline.rs`): a free outline has no
  shape values. Thus "the steel" is only what the holder's kind states:
  1. The outline covers the holder from the nose face (the `CSW` port,
     `ADAPTIVE_PORT`) up to the gauge line (the MCS, z = 0).
  2. Over that span, the outline's radius is larger than the radius of the
     largest shank that the holder clamps. For an ER collet this is the
     collet's largest bore. For a Weldon or a shrink-fit bore it is the
     bore diameter.
  The law measures from the `ADAPTIVE_PORT` port in the outline editor
  and in `SetComponentMesh`.
- The law checks the flattened outline, so arcs are checked too. It skips
  only a segment at one constant height (a radial face). The segments on
  each side of that face carry the radius at that height. A segment at
  one constant radius is checked like each other segment.
- `SetComponentMesh` applies the law to each spindle body of a holder whose
  kind states a clamp. This covers "Body from file…" and the MCP tool
  `set_tool_component_mesh` too.
- After an outline edit or a STEP import, the holder's outline is no longer
  a library outline. The holder then opens in the component editor (the
  form cannot show its values). The component editor gets the same "Edit
  outline…" button for a holder with a clamp. When a command (an apply, an
  import, an undo) changes whether the row reads as a form shape, the
  window reads the draft again from the row.

**Why.**

- The holder outline feeds the collision checks of each tool that uses the
  holder. An outline inside the bore would describe less steel than the
  shank that the holder clamps.
- The law is a minimum, not a model of the real holder. A user can still
  make a holder's body narrower than the real steel, for example to replace
  a conservative library outline with measured values. That makes the
  collision envelope smaller, by the user's own choice. The law refuses
  only an outline that cannot be steel around the clamped shank, or one
  that leaves part of the nose-to-gauge span uncovered.
- The steel above the gauge line (the taper, a pull stud) is not checked:
  a pull stud is often narrower than a large bore.
- The outline draft is ephemeral view state in egui's memory, keyed by the
  component id. The window's state structs are in files that are over 400
  lines (`state_tool_library_dialog.rs`, `state_components.rs`), and the
  draft is no document data.
- The edit and the import reuse `EditDocumentComponent` and
  `SetComponentMesh`. No new command, no project-file change: the outline
  is the existing saved `ComponentGeometry` body.
- The two buttons are disabled while the form's fields have unapplied
  changes, so a field draft and an outline edit never mix.

**Considered and dropped.**

- A new MCP tool for the outline edit. It is owed work, to file as the
  follow-up "MCP: edit holder outline" (`area:mcp`, `P5`). The STEP import
  already has its MCP door (`set_tool_component_mesh`), and that door gets
  the law.
- An input for the arc of a point. The editor keeps the arc of each
  existing point and adds straight points only.
- Checking a free outline against the library outline of the old shape.
  That would forbid each measured outline that is narrower than the
  conservative library outline.
- A drawing of the draft outline in the form. The drawing still shows the
  applied holder while the editor is open.

**Cost to change later.** The law is one function in the tools crate with
its own tests. A stricter or a looser steel rule changes that function and
its tests only.
