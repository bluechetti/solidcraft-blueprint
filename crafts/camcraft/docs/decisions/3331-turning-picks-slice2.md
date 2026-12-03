## #3331 - Turning start and exit points, slice 2: the outer-diameter nose rides

**Decided.** Chamfering, Taper Turning and Multi-Pass Turning take a start
and an exit pick. The capability is `PickCapability::Meridian`, as for
Facing and the two Profile kinds (slice 1). Each arm calls the slice 1
law `turning::with_picks` after its kernel. The law reads:

- Chamfering: the insert's nose radius, no stock to leave, the kind's tolerance.
- Taper Turning: the same.
- Multi-Pass Turning: the insert's nose radius, its `stock_to_leave`, the
  kind's tolerance. The exit test of the law already takes the lesser of
  the kept distance and the distance at the end of the last pass. Thus a
  last spring ride on the finished surface is not refused for the leave.

**Why.** These three kinds cut with the same nose insert on the same outer
diameter as the Profile kinds. The slice 1 law tests what they need: the
pick is in air outside the bar, the rapid to and from it does not cross the
bar, and the feed between the pick and the cut keeps the nose off the part.
No new law is necessary, so no new geometry code is added.

**Dropped.**

- Groove Rough, Groove Finish and Part: the blade has a width. The nose law
  does not test the blade's side faces against the groove walls. They need
  their own clearance law (a later slice).
- Form Turning: the form gauge has a profile, not a nose circle. It needs
  its own law.
- Boring Turning: the approach side is inside the bore. The slice 1 law
  says "in air" means outside the bar radius or past its free end, which is
  wrong for a bore. It needs its own law.
- These five kinds keep the "owed" row (`PICK_OWED`).

**Cost to change.** Small. Each arm has one call; the capability is one
row in `KindInfo::pick`.
