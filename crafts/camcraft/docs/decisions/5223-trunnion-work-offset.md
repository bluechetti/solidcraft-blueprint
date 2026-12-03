## #5223 - Non-RTCP AC trunnion pass: a shifted work offset origin is refused

**What was decided.** The non-RTCP AC trunnion pass
(`crates/post/src/post/trunnion_ik.rs`) refuses by name a simultaneous
5-axis section whose work offset origin (`OriginX/Y/Z`) is not at the world
origin. The refusal names the operation, the origin and the two ways out:
put the work offset origin on the world origin, or post with RTCP. The
origin is read as the stream states it: modal, each axis stays until a
section states it again. The tolerance is 1e-6 mm for each axis.

**Why.** The pass solves each record's X, Y and Z about the C line. The
stream carries world coordinates. The 3+2 post and the setup law put the
work offset origin on the C line. When the two points differ, the pass
turns the part about the wrong point: an origin of (0, 80, 0) moves the
posted tip by tens of mm. A refusal is the safe result (Prime Directive).
The issue accepts it ("Or the section is refused by name"). The checks of
#5105 and #5219 refuse the same section in the app.

**What was dropped.** The pass could subtract the origin and solve in
program coordinates. That is the better end state, and it is not in this
PR:

- The pass then posts X, Y and Z in a different frame from the other
  sections of the same program. A script that subtracts `OriginX/Y/Z`
  itself (as `mach4.cps` does) would subtract it two times. The script
  contract of `trunnionInverseKinematics` must say which side subtracts.
- The entry pose of a section (`Start::Stream`) comes from a section in
  world coordinates, possibly at a different origin.
- The frame passes that run before this pass (`table_station`, `wcs_flip`,
  `wcs_rotate`, `invert`) change `OriginX/Y` and the records. Each
  combination needs its own reading.
- The fixture track of #5105 and the gate of #5219 must solve in the same
  frame as the pass.

No shipped post sets `trunnionInverseKinematics`, so the refusal changes
no shipped program.

**The guard is in `apply`, in its own function.** The open PRs #5105 and
#5219 change `section` of the same file. A guard outside `section` merges
with them without a conflict.

**Cost to change later.** Low. The guard is one function (`work_origin`)
and one call. The work that solves in the work offset frame replaces the
refusal with the subtraction and changes the pin
`a_simultaneous_section_at_a_shifted_work_offset_origin_is_refused_by_name`
to compare the posted X, Y, Z, A and C with the zero-origin program.
