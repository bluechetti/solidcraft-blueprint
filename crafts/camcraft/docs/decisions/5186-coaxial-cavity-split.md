## #5186 - Coaxial bores split by an enclosed cavity are separate holes

**What was decided:**

- Hole recognition splits a chain of touching coaxial walls at each wall
  that is wider than a wall on each side of it. A straight tool enters
  from one end and passes no wall narrower than the walls before it, so
  no tool reaches such a wall from either end. It is an enclosed cavity,
  not a counterbore. The cavity wall is dropped. The runs on the two
  sides become separate holes.
- A counterbore at either end of a chain stays in its run. A stepped
  hole (a counterbore over a through hole, or a back counterbore that is
  open at the bottom) still folds into one stepped hole.
- An end that opens into a cavity is never a mouth. The run is blind at
  that end (`through: false`). In the reported can, the top hole is entry
  Z100, floor Z90, blind, not stepped. The bottom bore is a reverse
  record that enters from Z0. Top-side tools do not use it.
- A contiguous block of enclosed wider walls whose combined axial span
  is no longer than the bore diameter (the narrower bore on its two
  sides) is an internal groove (an O-ring, circlip or relief groove),
  not a cavity. It does not split the chain. The walls fold as on main:
  one hole with the narrowest radius, the whole span, `stepped`, and
  `through` when the bore exits the part. A drill of that radius passes
  each wall, so the through record is correct. Pins:
  `a_groove_in_a_through_bore_keeps_one_through_hole` (a D10 through
  bore with a 4 mm groove) and
  `a_stepped_groove_within_the_bore_diameter_keeps_one_through_hole`
  (a D10 through bore with two 3 mm steps). Review findings on PR #5294.
- A longer chamber (single-wall or stepped) splits the bore. A wall that
  borders the cavity after a split and is wider than a wall toward the
  open mouth is also part of the cavity. Each split logs one warning
  that names the cavity span and tells the user to set the depth by
  hand. Pins:
  `a_chamber_longer_than_the_bore_diameter_splits_the_bore`,
  `a_stepped_chamber_of_groove_sized_walls_splits_the_bore`,
  `a_stepped_chamber_with_a_narrower_middle_wall_splits_the_bore`, and
  `a_stepped_cavity_narrower_than_the_top_bore_does_not_extend_the_bottom_bore`.
- A wall with floor evidence at both ends is a sealed void and no hole.
- The same split applies to the radial (X and Y) records.

**Why:** The #2601 rule folded any coaxial walls whose spans touch. A
wide cavity wall touches the bores of both plates, so the fold bridged
the cavity. The result was one stepped hole across 70 mm of air: Thread
refused a counterbore that does not exist, and Drill computed a depth
through both plates.

**Considered and dropped:**

- Mark the top hole `through`. The Drill then adds the breakthrough
  allowance and the drill point length below the cavity ceiling. The
  hole record cannot carry the depth of the cavity, and the drill point
  length grows without limit as the tip angle gets smaller. In a short
  cavity over a narrower far bore, the drill could cut the far plate.
  Blind is the safe record. A user who wants a clean breakthrough sets
  the Drill depth.
- A cavity mark or a diagnostic field on the hole record. The record is
  built in many places (recognition, hand-entered holes, MCP, the
  operations that read it), so a new field is a change of several
  crates, larger than this fix. The log warning is the diagnostic until
  a record field exists.
- A far-run condition for the groove rule (keep the fold only when the
  far bore is no narrower than the near bore). The fold keeps the
  narrowest radius of the run, so a drill of the record passes each
  wall in each direction. The condition adds nothing.
- Test air with a point-in-solid ray between the bores. The radius
  order of the walls already gives the answer without a second mesh
  query.

**Cost to change later:** Low. The rule is one function
(`crates/motion/src/drilling/chain.rs`). A record field for the cavity
depth would let a later change mark such holes `through` with a safe
breakthrough limit.
