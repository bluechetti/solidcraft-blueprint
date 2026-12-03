## #3643 - The component editor's "Body from file…"

**Decided.** The tool library window's component editor has a "Mesh body"
group under "Used by". It shows the row's mesh record (the file name and
each stored frame) read-only, a judge choice (Spindle or Lathe), the
frames for an STL or OBJ file (name, origin, Z axis and X axis, each
number with its own accessible name), Add frame and Remove frame, and
"Body from file…" (a STEP, STL or OBJ filter). A picked file lands only as
one `SetComponentMesh` through the pending command queue. Each refusal
(the file, a frame that is not a frame, the command) shows on the editor's
error line with the prefix "mesh body not set: ".

**Why.**
- The draft is kept by component id in the window's own view
  (`ToolLibraryView::component_mesh`), apart from `ComponentDraft`. A
  frame edit must not light "Apply component", which lands a different
  command.
- The draft starts from the row's stored frames, else from one MCS frame
  on the file's axes. The judge starts as Lathe when the row holds a lathe
  body. A second pick of the same file then keeps the typed frames.
- A STEP file gets no typed frames. It states its own ISO 13399 frames,
  and the command reads them when it gets no stored frames.
- A frame whose axes are not a frame is refused before the command, by
  its name. A blank name passes to the command, which refuses it by name.
- There is no "Remove body". `SetComponentMesh` has no clear form; an
  edit of the body (for example a gauge length change) drops the record.
  A clear command is a follow-up.

**Dropped.**
- Editing the frames in the read-only record in place: the record names
  the body that landed, and a change of a frame is a new pick.
- Reading the file when it is picked and keeping its bytes in the draft:
  the handler reads it once, at the command, as the MCP tool does.

**Cost to change.** Small: one UI file, one state file, one queue variant.
