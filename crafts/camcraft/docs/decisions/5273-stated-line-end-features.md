## #5273 - The stated rotary line tolerates minority end features

**What was decided.** The stated-line face judge (`axis_stated.rs`) keeps the
plain gate (90 % of the answering surface meets the stated line) as its first
verdict, so every part that passed before keeps its exact verdict bit for bit.
When the plain gate fails, the judge re-reads the same stated line at the lathe
fit's consensus share (75 %, `axis_consensus.rs`, #113) with the fit's
minimum-keeps backstop (`axis_robust.rs`), counting two minority classes as
agreeing:

- an end feature - the miter-cut cylinder's angled end plane, a face the band
  never machines, the way the fit sets a keyway or a flat aside;
- a skew-anchor facet - a wall facet whose edges span a cut: its vertices keep
  the cylinder's radius and its normal stays square to the axis, but the
  circumcenter anchor leaves the facet's own meridian plane, so its anchored
  line misses by the anchor's own tangential excursion past the facet's
  footprint. The facet counts as agreeing when its whole miss is inside that
  excursion plus the sagitta budget. The excursion is read off the facet's own
  three vertices (`data_of` now carries them), so the law rides a translation
  of the part and its line together (the review of PR #3674).

The stated line is never refitted: the statement is the machine's. The
swept-ball guard (`rotary_flow_guard::prove_path`) still proves every emitted
move against every facet, so the tolerance relaxes only the axis-resolution
gate, never the collision proof. A shape whose own surface disagrees - helical
lobes (normals leave the axis), a prism (bearings folded onto its flats), a
tube mitered at BOTH ends (the disagreeing faces outgrow the consensus share) -
keeps #2772's refusal, named as before.

**Why.** The plain gate refused the reporter's miter-cut cylinder both ways the
axis is stated (op-stated and machine-stated), while the same wall about its
own fitted line would pass the fit's tolerant consensus gate. The skew-anchor
class is the tessellation fact behind the defect: the app's own
`geometry::primitives::cylinder` is a two-ring mesh, so a miter cut makes half
the wall's facets skew, and their circumcenter anchors miss by millimetres no
matter how the line is placed. A share relaxation alone cannot carry them; the
anchor-excursion rule can, and it stays inert for every well-formed revolve
facet (a co-ring pair pins the anchor to its own meridian, excursion zero).

**Considered and dropped.**
- Chain-scoped agreement (judge only the faces the guide chains span): the
  skew wall facets lie inside any band's span, so scoping does not lift them.
- Admitting square-to-axis facets by the #246 half-size rule into the share:
  a wall facet is bigger than any honest line error, so a 1 mm-off stated
  line would pass - the wrong-line refusal law would fall.
- Re-anchoring skew facets onto their own meridian plane: relative to the
  stated line it is circular (every square facet meets); relative to the world
  origin it breaks translation invariance.
- Relaxing the free fit (`axis.rs`) the same way: out of scope; the fit has its
  own consensus machinery and its behaviour on two-ring mitered meshes is a
  separate matter, not exercised here.

**What it would cost to change later.** The consensus share (75 %) and the
anchor-excursion budget are the two dials. Tightening the share refuses the
reporter's tube again; tightening the excursion budget reverts to the
tessellation-dependent refusal.
