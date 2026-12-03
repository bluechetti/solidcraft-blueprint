## #1473 - A start pick on an offset open run is taken at its proved source end

**What was decided.** A 2D Contour that rides an open run picked on a part
edge (`contour_open_run`) or on the stock (`contour_open_run_sided`) now
takes a start pick. The pick is a point of the source run, not of the
cutter path. The law is in `crates/motion/src/machining2d/contour_run_pick.rs`
(`source_start`):

- The cutter's travel start is the first point of the tool-centre run
  under climb, and the last point under conventional.
- A source end owns that start only if the start is its exact
  perpendicular image: the end moved by the offset along a normal of its
  end leg, within 1e-6 mm. If the tool centre rides the line, the end
  itself is the image.
- The pick is taken only if it is the owning end (within 1e-9 mm). The cut
  is then the automatic cut, unchanged. The path gets a note that names
  the picked end and the cutter start.
- A pick on the other end, on a point along the run, or on the cutter
  start is refused by name. The refusal names the end to pick.
- If no end owns the start, or two ends own it, the pick is refused by
  name ("no proved source endpoint mapping").

**Why.** PR #4505 took a natural-end pick on a centerline and refused each
pick on an offset run, because the offset can swallow an end leg. The
offset function `offset_run_side` writes a clear end from the normal
formula, and leaves the tube's cap intersection at a swallowed end. Thus an
exact comparison with the normal image proves a clear end and rejects a
swallowed end. The pick does not change the path, so it cannot change the
cut direction or the side.

**Considered and dropped.**
- Take the pick at the nearest run end. Dropped: a pick along the run, or
  at a swallowed end, would be moved without proof.
- Reverse the run for a pick on the other end. Dropped: that changes climb
  to conventional without a request. The refusal names the correct end, and
  the user changes the cut direction.
- Read a cutter-frame point as a pick. Dropped: the pick is a source point
  for each other contour kind.
- Thread the offset distance out of `open_run_ride`. Dropped: the law
  reads the frame from the ride itself. A ride that is the source line (in
  its order or reversed) uses the identity image only. Each other ride is
  an offset and uses the perpendicular image only. The review of PR #5255
  showed that a test of the two images at once is wrong: on a U with ends
  one offset apart, the other end's perpendicular image lands on the
  exact start of a centre ride.
- Hand on the proved cutter point as the start pick. Dropped (review of
  PR #5255): the cutter point can stand one offset past the pick bounds,
  so a valid source pick near the bound failed. The proved pick is the
  natural start, so the start pick leaves the parameters and the cut is
  the automatic cut.

**Not in this slice.** These stay refused by name: the open boundary of the
area controls (`contour_open.rs`, with its Boundary extension), the sided
open sketch chain (`contour_sketch_open.rs`), each start pick with "Do not
touch" protection, each exit pick on an open run, and a pick along the run.
The tilted contour pick (item 6) is not touched.

**Cost to change later.** The law is one function with two callers. A
later slice can add the remaining callers, or a pick along the run, without
a file format change.
