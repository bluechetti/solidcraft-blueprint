## #5185 - A picked 2D Pocket passes its open edges

**What was decided.** The picked region of a 2D Pocket on a part grows past
each outer edge that has no part material beyond it (`operation/open_edge.rs`).

- The growth is `1.5 r + stock to leave`. The planner erodes by `r + stock to
  leave`. Thus the tool centre passes an open edge by half a radius, and the
  cutter passes it by one and a half radii.
- All the part material that stands above the cut planes is taken out of the
  growth: the picked part and each other part of the setup. Along a wall the
  growth is all material, and nothing is added. The stock to leave holds on
  the walls only.
- A region with no open edge is returned unchanged, byte for byte. A closed
  pocket is planned as before.
- The law runs in the job collector, on the selection region, before the
  planner. No planner code in `crates/motion` changed.

**Why.** `detect_pockets` finds the open spans, but the operation keeps only
the floor face. The planner eroded the floor on each side. It left a skin of
the stock to leave along the open edge, and the corner material where a wall
meets the open edge. The open edge is read from the part at each generation,
not stored: a moved or edited part gives the correct answer, and a floor face
that a user picks by hand gets the same law as a detected pocket. The project
file does not change.

**Why half a radius.** A pass of a full radius was tried first. With no stock
to leave, the tool centre could then go round the end of a wall and along the
outer face of the part, tangent to it. A pass below one radius makes that
impossible for each stock to leave. Half a radius is the middle of the range.

**The guards.**
- The growth keeps 0.01 mm off the part material. The planner erodes with
  chorded arcs, and a chord about the sharp end of a wall cuts inside the arc
  by its sagitta (0.0025 mm in the pin, before the guard).
- A strip of growth thinner than 0.04 mm is noise between the picked ring and
  the section of the part. It is not an open edge.
- A piece of growth beyond a thin wall does not touch the picked area. It is
  dropped.

**Where the law does not run.**
- No part material stands on the picked outline. A picked face with no wall
  (the top of a slab or of a boss) is a boundary that the user drew. It is not
  an open pocket, and it stays as picked. The first quick gate showed this
  case: `corner_relief_safety` (a relief that leaves the stock must refuse)
  and `do_not_touch` pick the top face of a slab.
- The Boundary settings of the operation are edited (containment, offset,
  extension, an open or an extra boundary). Those settings say where the tool
  goes, as before.
- The selection is an open-edge band (#1735). Its lane law stays.
- The source is not picks on a part, or the operation has a 3+2 index.
- 2D Adaptive and 2D Offset. The issue names the 2D Pocket only.

**Considered and dropped.**
- To store the open spans of `detect_pockets` on the operation. This needs a
  new field in the project file, goes stale when the part moves, and does not
  help a face that the user picks by hand.
- To set Containment Outside on a detected open pocket. This changes the
  Boundary settings of the user, and it reaches out to the stock outline plus
  one tool diameter. That is more than the issue asks.
- To extend the area out to the stock outline where the stock is larger than
  the part. The growth is measured from the open edge only. A user who wants
  the stock outline has Containment Outside and the extension.
- A change in the planner (`crates/motion`). The planner has no part and no
  stock. The region law in `app` has the two.
- A note on the toolpath that names the open edges. The picked region carries
  no notes today.

**Limits.** Fixtures are not taken out of the growth. The post gate judges
them on each move, as for each other operation. The region preview in the
viewport shows the picked floor, without the growth.

**Cost to change later.** The pass is one constant (`OPEN_PASS_PER_R`). To
extend the law to 2D Adaptive and 2D Offset, add the two kinds to the match in
`open_edge::grown`. Each recorded program of an open pocket moves again.
