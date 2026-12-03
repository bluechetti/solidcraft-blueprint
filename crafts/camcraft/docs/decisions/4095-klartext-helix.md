## #4095 - Klartext post: helix as CC + CP IPA IZ DR

Slice 4 of #4095. Taken unattended by issue-worker-max (Opus), 2026-12-02.

**What was decided.**

- The Klartext post (`assets/posts/heidenhain-klartext.cps`) writes an XY arc
  whose Z changes on the written grid as two blocks: `CC X.. Y..` (the pole,
  the arc centre) and `CP IPA.. IZ.. DR.. F..`. IPA is the incremental total
  angle in degrees (4 decimals). IZ is the incremental height at the
  control's coordinate decimals. IPA and DR have the same sign (CCW: `IPA+`
  `DR+`; CW: `IPA-` `DR-`).
- One arc record is at most one turn. Ends that are equal in the stream are
  one full turn (`IPA+360` / `IPA-360`), as `arcFate` (PRELUDE,
  `arc_guard.rs`) reads them.
- The post computes the end point that the control computes from the written
  start, the written pole and the written IPA. It refuses the helix by name
  when that point is farther from the written path end than the arc
  tolerance (machine `arcTolerance`, MP 7431, at most 0.016 mm). The C block
  has the same limit for its radius check.
- A Z change below the written grid keeps the C block (at the start Z). An
  arc outside the XY plane stays refused, now with the plane in the text.
- No profile flag gates the helix. The research table gives this form for
  each control (`docs/research/heidenhain/dialects.md`, "Helix: `CC` + `CP
  IPA.. IZ.. DR±` always; `LIN_` only with `arcs.helixLin`"). The `LIN_`
  form is not written.

**Why.** The Picomax review lists the helix as needed for pocket entry
(`docs/research/heidenhain/picomax-55-review.md`, the Helix row, iTNC 530
manual p. 3-52). Before this slice the post refused each helical ramp. The
polar form is the one that each control in the table reads.

**Sources.** iTNC 530 Klartext user manual 533 190-22 (NC 340 49x-03),
helical interpolation in polar coordinates (behaviour only), through the
research notes above. No vendor post was read.

**Dropped.**

- The `C X.. Y.. Z..` / `LIN_Z` form: it needs `arcs.helixLin` (TNC 640
  34059x-16, TNC 620 81760x-16, TNC7), which the iTNC 530 does not have.
- A tighter end-point limit (one output step): at 3 decimals the rounding of
  the start and the pole alone can exceed it, and the C block already
  accepts the MP 7431 band.
- Helices of more than one turn in one block: the stream has no turn count.
- The DIN/ISO post (polar G12/G13 or short lines): a later slice.

**Cost to change later.** One function (`helixBlocks`) in the script and the
golden `picomax_helix.nc`.
