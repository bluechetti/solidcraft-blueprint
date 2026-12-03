## #4741 - Slot takes a ball end mill for a round floor

**What was decided.** The Slot operation has a new parameter, `floor_radius`
(mm). Zero is the flat floor of every earlier slot. A value over zero makes
the slot a round-bottom slot, and only then does a ball end mill cut it.

- The Slot tool family is now flat end mill, bull-nose and ball-nose
  (`tool_law::SLOT_MILLS`). The floor law (`operation::slot_floor`) decides
  which one a given slot takes.
- Bottom Z is the lowest point of the round floor. The posted point is the
  ball tip. The ball centre is one ball radius above it. For the slot
  R3 x 5 deep with a 6 mm ball, the tip is 5 mm under the top and the
  centre is 2 mm under the top.
- A floor radius equal to the ball radius gives one row on the centre line.
  It is the flat slot's centre-line path, byte for byte.
- A floor radius larger than the ball radius gives rows at the stated
  stepover. Each row is one centre-line slot cut to its own depth, with the
  ball tangent to the floor arc. The tool lifts to the clearance plane
  between rows.
- Stock to leave is measured normal to the round floor, so it is the same
  on the walls and on the floor.
- The refusals name the tool and the numbers: a ball on a flat floor, a
  flat tool on a round floor, a floor radius smaller than the ball radius,
  a floor radius smaller than half the slot width, and a slot too shallow
  to hold its round floor.
- A new Slot has a flat floor. `tool_gate::fitting_tools` lists a ball
  before the flat tools for the Slot kind, so the quick-add (it mounts the
  last name) takes a flat tool when the library has one.
- The command door (`slot_gate`) asks the floor law at create, edit,
  re-tool, change of kind and paste. Generation asks it again.

**Why.** The issue asks for a round-bottom slot and for refusals that depend
on the floor radius. The operation had no value that states the floor
radius, so the law needs a parameter. A parameter that is absent from the
file at zero keeps every earlier project, stamp and golden unchanged.
Each row reuses `machining2d::slot`, so the level, entry, link and approach
laws of the flat slot apply without a second copy.

**Considered and dropped.**

- No parameter, and a ball accepted when the slot width equals the ball
  diameter. This cannot refuse a flat-floor slot, and it cannot cut a floor
  wider than the ball.
- The floor radius read from the picked model faces. This needs a new
  geometry reader and does not work for a typed slot.
- A new operation kind "Round slot". The issue asks for the Slot op, and a
  second kind would copy the picks, the ends and the page.
- One serpentine with a different Z on each row. The level walker cuts one
  Z for each level. A 3D serpentine needs new entry and link proofs.
  The cost of the chosen form is one lift to the clearance plane for each
  row.
- "The depth is read at the ball centre" as "Bottom Z is the ball centre".
  Bottom Z stays the deepest cut point, as in every other 2D operation. The
  centre is derived from it.
- A refusal of a tool retype from end mill to ball while a flat-floor Slot
  uses the tool. The retype law reads the kind family only. Generation
  refuses that slot by name, and a test pins it.

**Cost to change.** `floor_radius` is in the project file when it is not
zero. A rename needs a migration of those files. A change to one continuous
3D pass changes the posted programs of round-bottom slots only.

## #4741 - Keep the requested depth at large floor radii

**What was decided.** Calculate the floor rise with the rationalized
sagitta formula. Add the rise to Bottom Z and stock to leave after that
calculation. Keep the separate refusal for a ball wider than the slot.
An independent motion test pins that refusal.

**Why.** The earlier expression adds the large radius to Bottom Z before
it subtracts the arc height. Floating-point rounding can lose the requested
depth. With a 6 mm ball, a 6 mm slot and floor radius `1e16`, the reported
case cuts to Z16 instead of the requested Z17.

**Considered and dropped.** Keep the subtractive formula, or only change
its evaluation order. Both forms subtract nearly equal large values. The
rationalized form avoids that loss for the floor rise. A radius limit would
refuse inputs whose depth the stable formula can preserve.

**Cost to change.** No project file change. The numerical formula and its
pins must change together. The tool-fit refusal keeps its current behavior.

## #4741 - Round-floor rows: an exact zero band, a centre row, a stated end shape

**What was decided.**

- Each row is a centre-line slot of width `tool_diameter` with no stock to
  leave of its own. The leave is already in the ball-centre radius
  `rho = R - r - leave` (across) and in the row depth (normal to the floor).
  The row band is then exactly zero for each stock to leave.
- The rows mirror about the centre line: `band(0, h, stepover)` and its
  mirror. One row is always on the centre line, so the tip reaches Bottom Z
  for each stepover. The largest row spacing is the stepover.
- The end of the floor is the round cross-section, continued to the
  semicircular end wall. Each row runs at its full depth to the end wall.
  It is not a revolved (spherical) end. The guide says so.

**Why.** The review of head `2c9a7bbc` found that a row of width
`tool_diameter + 2 * leave` gives a band of
`width / 2 - r - leave`, which rounds a little below zero or above zero.
Below zero, stock to leave 0.3 on W10 / R5 was refused as "slot is 6.600 mm
wide". Above zero, stock to leave 0.1 and 0.2 added a wall lap to each row.
A band that is zero by construction closes this class of defect. The old
`band(-h, h)` started at one wall. With an even row count no row was on the
centre line, and the tip stayed up to 0.042 mm above Bottom Z.

**Considered and dropped.**

- Treat a row band within `SLOT_FIT_TOL` of zero as zero. That keeps the
  recomputed sum and moves the defect to the tolerance edge.
- Keep the guide text and accept the centre gap. The gap leaves material,
  and the review asked for a centre row or a text change. A centre row
  makes the stated Bottom Z true.
- A revolved end floor. That needs a 3D pass at each end, with new entry
  and link proofs.

**Cost to change.** No project file change. The posted program of a
round-bottom slot changes when its row count was even, or when it had a
stock to leave. No golden has a round-bottom slot.
