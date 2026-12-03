## #5175 - A face over its plan tolerance gets the one finer plan

**Decided.** In `planned` (`crates/kernel/src/machining_mesh.rs`), a face or
an edge that the planner leaves over the tolerance it was planned to gets, on
the first pass, the same one finer plan (`PLAN_MARGIN`) that a measured
overshoot already gets. This holds only when nothing worse stands in the
stats: no face left out, no lenient fill, no edge left unsampled. The finer
plan is judged against the tolerance that the caller asked for: an entry over
its finer plan tolerance is a note when every middle was measured and its sag
is within the tolerance asked, and a named refusal when it is not. That
refusal names the tolerance asked, not the finer one of the plan, so its text
reads as it did. There is no second plan where it cannot help: a finer plan
takes off at most the sag of the chords, which the planner held within the
chord, so an entry more than twice the chord off is refused at once. The
measured deviation of the whole plan still decides whether a mesh is handed
out.

**Why.** A file whose edges lie off their surfaces is meshed at a looser
chord (#2976). An edge off its surface adds its gap to the sag of its own
chords. A straight edge has no chord sag, so the #2976 fixtures pass. A
curved edge has: a rim circle 0.009 mm inside its wall, planned at 0.02 mm,
puts its boundary sides 0.0224 mm off the wall, and the file was refused at
the one chord the import could offer. Planned at 0.01 mm the same face lies
0.0123 mm off, inside the 0.02 mm asked. A Fusion export with gaps up to
0.011 mm on curved edges met the same refusal (0.02012 mm at 0.02 mm).

**Dropped.**
- Plan the loose pass at the loose chord less the file's widest gap. This
  closes every case, but `planned` does not know the gap, and the import
  would need a second tolerance.
- Replan until the residual stops falling. More than one extra plan for a
  file that is then refused anyway; one finer plan matches the measured
  overshoot's rule.
- Compare the planner's sag with the tolerance asked on the first pass as
  well. That changes nothing there: the plan tolerance is the tolerance
  asked.

**Cost to change.** Local to `planned` and `judge`. `judge_stats` reads as
before. A file whose gap alone is over the chord, but under twice it, costs
one more plan before its refusal (`edge_gap_009_unstated.step` at 0.005 mm);
one whose gap is over twice the chord costs nothing more
(`edge_gap_018_stated_010.step` at 0.005 mm). Pinned by the fixture test in
`step_edge_gap` and the unit test
`a_finer_plan_is_judged_against_the_tolerance_asked`.

**Limit.** One finer plan, at half the chord. A face whose gap and chord sag
at half the chord still add up past the tolerance asked stays refused,
although a finer plan again would bring it in.
