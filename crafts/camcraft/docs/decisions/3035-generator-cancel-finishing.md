## #3035 - Cancel points in the 3D finishing generators

**Decided.** The second set of cancel points follows
`3035-generator-cancel.md`. A cancelled MCP generate now also stops here:

- each line of a raster pass (`finishing3d::raster::raster_pass_seamed`),
  before the march of that line. Parallel, ParallelMulti, Scallop, Blend,
  Swarf and multi-pass Swarf all run their lines there. So does the raster
  with a start or an exit point;
- each level of the Morph loft loop (`finishing3d::morph`), after the ring
  ladder;
- each shared edge and each corner run of the Pencil and Corner passes
  (`finishing3d::pencil::loci`).

The multi-axis operations that wrap these generators get the same points
with no change of their own: 5-axis Parallel (the raster), 5-axis Contour
(the rings), 5-axis Swarf (the raster and the rings) and multi-axis
roughing (the 3D Pocket ladder).

A set flag ends the generation with `GenError::Cancelled`. The builder is
dropped, so no path lands. `with_ghost_moves` passes `Cancelled` through
unchanged, so a crossing pass or a later rung does not turn it into a
different refusal.

**A count of the cancel points.** `cancel::points_reached()` returns how
many cancel points the thread reached. It is a reading only. The Morph
rings run before the loft and have a cancel point of their own, so a set
flag cannot show that the loft loop has one. The count can: a Morph
reaches two points for each level, and a Waterline reaches one.

**Why.** The first part left these generators with no cancel point of their
own. A raster with the ring pass off ran to its end after a cancel.

**Considered and dropped.**

- A cancel point inside `march_curve`. It returns the pieces, not a
  `Result`. A new return type changes each caller for a finer step than one
  line.
- A hook that sets the flag after N cancel points, for the tests. The count
  gives the same proof with less code in `cancel`.
- A cancel point in each rung of `swarf_multi`. Each rung starts with a
  raster pass or a ring ladder, and each of them has a point.

**Still open on #3035.**

- The run time of Rough12, Rest6 and Waterline6 on the mould core.
- A cancel point inside one level or one line (the adaptive growth loop,
  `march_curve`).
- The finishing generators with a loop of their own and no cancel point:
  Radial, Spiral and Morphed Spiral (`finishing3d/polar.rs`), Flow and its
  5-axis form (`finishing3d/flow.rs`, `multiaxis/flow.rs`), Geodesic
  (`finishing3d/geodesic.rs`), and Contour and Project
  (`finishing3d/shadow.rs`). Each returns `Result<Toolpath, GenError>`, so
  each can take a `cancel::check()?` line.

**Cost to change.** Small. Each point is one line. No signature changed,
and a thread without a scope gets the same path as before.
