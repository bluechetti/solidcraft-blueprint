## #3643 - Mesh bodies of document tool components (app wiring)

**What was decided.** `SetComponentMesh` (MCP `set_tool_component_mesh`)
reads a STEP, STL or OBJ file when the command is made, places it with
`camcraft_tools::mesh_body::MeshBody`, and writes the result into the
fields that the resolvers already read: a spindle body becomes the
revolved body in the row's `geometry`, and a lathe body becomes the row's
`lathe_body` (with the ports and the cutting point from the mesh in
`geometry`). The change lands through `EditDocumentComponent`, so every
tool built from the component is derived again in the same undo step. The
row gets a new optional field `mesh` (`ComponentMesh`: the file name and
the stored STL/OBJ frames). The field is a record of where the body came
from. It is display data only. The judges never read it.

**Why.** The resolvers in `crates/app/src/tool_assembly.rs` and
`tool_assembly_lathe.rs` already read `geometry` and `lathe_body`, and the
project file already saves them. A baked body needs no new resolver path,
no file read at derive time, and no new safety law: the mesh body is
judged by the same checked code (`spindle_geometry` never draws a body
smaller than the facets; `lathe_geometry` keeps the facets and the pad).
The project file reads a document with a `mesh` key, which is an optional
key inside the v84 `components` table like `lathe_body`, so there is no
version step.

**Rules for the record.**
- The record holds only while the row's `geometry` and `lathe_body` are
  the body it names. A hand edit (`EditDocumentComponent::new`, the
  `upsert_tool_component` tool) or a library sync that changes the body
  drops it. An upsert can restate the record of a listed row, but it
  cannot write a new one.
- A component library save refuses a row with a mesh record, and a library
  file with one is refused, as for `lathe_body`. Nothing is dropped
  without a word.
- The row's bore stops stay on the ports of the same name. A stop whose
  port the mesh does not have is refused by name.

**Considered and dropped.**
- Keep the mesh file path in the document and read it in the resolver.
  Dropped: a moved file would change a judged body silently, and every
  derive would read a file.
- Embed the facets in the record and mesh again at derive time. Dropped:
  this duplicates `lathe_body` and the revolved body, and the STEP chord
  deviation is not recoverable from the facets alone.
- A "clear mesh" command. Dropped for now: undo takes the body back, and
  the previous parametric body is not known after a later save.

**Cost to change later.** Low. The record is an optional key. A later
reader can ignore it, or a later version can add the facets.
