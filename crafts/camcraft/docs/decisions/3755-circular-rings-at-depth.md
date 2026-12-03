## #3755 - Circular: the rings of a flat level are one walk at depth

**What was decided.** The flat Circular (no vault) is level-major. All
rings of one level go to `run_level_walks` as the passes of that level,
in the radial order of "Pass starts at". The link from a ring to the next
ring is the in-plane ring link of `ring_links` (#3747), a radial feed of
one stepover on the +X ray. Each level has one entry, on the first ring
of the order. The code is in `circular_flat.rs`.

**Why.** The old code called `run_level_walks` one time for each ring.
Each call made a new ladder, so each ring climbed to clearance and
entered material again (#2898 added the climb to keep the traverse out
of the core). The maintainer's rule in #3741 is: a ring stays at depth
and the tool does not lift between the parts of one ring set. The ring
link of the 2D Offset already has the proof for an in-plane link (the
certified area, no crossing of a planned cut, no full-width cut in uncut
stock) and a named lift when the proof fails. Circular now uses the same
law, so there is one link law for rings and not two.

**What was dropped.**

- `ring_set` and `ring_entry` as the source of the rings (items 1 and 3
  of the issue). They are the shared modules of #3750. #3750 is
  `blocked` and its modules are not on `main` (the path kernel plan,
  #4023, replaces that move). The maintainer wrote on 2026-11-30 that
  #3755 is "a defect of the present planner". Thus the fix is in the
  present Circular code and the rings keep their own exact generator
  (`ring_loop`, `ring_walk`). The radii and the arcs do not change. The
  "Done means" clause about `ring_set` is not met; the maintainer decides
  if that part moves to the kernel recipe #4888.
- A link law of Circular's own for a stepover between 0.9 and 1.0 of the
  cutter radius. The ring law proves a link only within its swath (0.9
  of the radius). A wider step lifts, and the path names the reason
  ("the in-plane link would cut uncut stock with the full tool width").
  A second law for that band would be new safety logic for a small gain.
- The vault. A vault ring has its own depth ladder, so its rings share
  no level. The vault stays ring-major and keeps the #2898 climb to
  clearance between its rings. Its goldens do not move.
- The start turn of each ring (#3109). The flat rings had a turned start
  to keep the helix of one ring apart from the helix of the next. A level
  now has one helix, so all rings start on the +X ray. The helix check
  between rings (`Descents`) stays for the forced vault only.

**Readings that changed.** The kernel law table of the old planner
(`circular_readings_of_the_old_planner`) goes from `lifts 3 ... link L6`
to `lifts 0 ... L6`: the link law is no longer broken. The count of
overload places goes up (Inside 8 to 11, Outside 3 to 4): each radial
link is a short cut at full engagement, as the first ring is. `L6` (the
load law) was broken before and stays broken.

**Cost to change later.** Small. `circular_flat::walk` is one function.
The switch to the path kernel recipe (#4888) replaces it, and the pins
`circular_rings_link_at_depth` and `circular_rings_unchanged` read only
the posted moves, so they hold for the kernel too.
