## #2653 - The viewport overlay is shared parts

**Chosen:** `Scene.overlay` is an `Overlay` (`crates/ui/src/overlay_parts.rs`):
a list of `Arc` parts in draw order. The cached path lines, the cached DXF
profile lines and the selection lines are shared. A producer that builds fresh lines moves them in. The parts
are made flat only for an upload, behind the scene digest gate. The digest
reads the same vertices in the same order, so its value does not change. The
vertex budget and its truncation do not change: a refusal's ghost and mark get
the count of vertices that are drawn before them (`used`).

**Why:** on an 8232-move path (125,658 overlay vertices, release, selected),
`scene/collect` went from 1.33 ms to 0.05 ms for each frame. Four copies of the
path lines were about 95% of it: `path_overlay::append`, the joins in
`interact` and in `world`, and a regrowth of the full buffer when the region
lines were added to it. The issue did not name the fourth.

**Dropped:** shared model vertices in `GpuPart`. `scene/parts.models` is
0.06 ms on fig8, and the change touches a public type and about 20 literals.
A cheaper digest: it stays 0.55 ms on this path and is a follow-up. The model
extent that `gizmo_len` reads on each frame (0.48 ms on fig8) and the grid
(0.44 ms on fig8) are a follow-up too.

**Cost to change later:** low. `Overlay` is made and read in the UI crate only.
