## #5189 - An opening under a declared hole is not a wall of it

**Decided.** The region of the containment kinds (`source_region`, the
`Drill` and `Bore | Thread` arms in
`crates/app/src/operation/material_source.rs`) drops a silhouette loop that
lies inside a declared hole's own circle when no facet of the part reaches
inside that hole (`hole_openings::opens_under`). "Inside the hole" is nearer
its axis than the wall less the rim band that `rim_is` uses, and between its
floor and its mouth, each plane left out by a micron. A loop that leaves the
circle stays. A loop inside a hole that anything stands in stays.

**Why.** The silhouette is the union of 16 evenly spaced sections
(`slice::project`, `FOOTPRINT_SAMPLES`). Material thinner than their spacing
can fall between two planes. A blind hole whose floor is that thin, standing
over an opening lower in the part, then shows the lens the two share as open.
The lens is a loop of the silhouette, and its inner edge - the lower
opening's wall, under the floor - crosses the declared hole. `rim_is` does
not match it, the containment kinds verify with no model in the context, and
`section::tangency` read the edge as a wall: a bore and a drill that fit the
hole were convicted at every move. On an 80 mm block a 1 mm floor between
z = -6 and z = -7 gave 19 gouges on the bore; the same floor 2 mm thick,
cut by the plane at z = -7.5, gave none.

**Dropped.**
- Drop every silhouette loop inside a declared circle. That also drops a
  D-bore's flat and the rim of a model hole narrower than the declared one.
  Those are walls the tool meets, and the tangency law is the first to say
  so.
- Ask one section at the hole's mid depth whether material stands beside the
  loop. A wall that stands over part of the depth only is missed, and the
  slice costs more than a pass over the facets.
- Give the containment kinds the model, so the tangency law probes each edge
  at each move's plane. That brings the model's own tessellated walls back
  into the law the rim loops replaced (#689, #1057).
- Make `project` exact. It is the root, and it feeds every kind that takes a
  silhouette; this change is for the verdict that was wrong.

**Cost to change.** One new module, `hole_openings.rs`, and one predicate in
each of the two arms. The facets are walked only for a loop that lies inside
a declared circle. Pinned by `hole_over_opening` (the made-up block, and a
made-up D-bore that still holds the post) and the module's unit tests.

**Limit.** The silhouette still misses material thinner than a sixteenth of
the part's height where it falls between two planes. A loop that such a gap
draws outside every declared hole is still a wall to these kinds, and the
other kinds read the same sampled shadow. The read of "stands in the hole" is
wide: a leaning facet that only passes the hole counts, so a loop can stay
that could have gone.
