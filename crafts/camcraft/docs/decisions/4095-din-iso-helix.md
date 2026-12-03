## #4095 - DIN/ISO post: helix as pole + G12/G13 G91 H Z, then G01 G90

Slice 5 of #4095. Taken unattended by issue-worker-max (Opus), 2026-12-02.

**What was decided.**

- The DIN/ISO post (`assets/posts/heidenhain.cps`) writes an XY arc whose
  Z changes on the written 1 um grid as three blocks:
  1. `I.. J..`: the pole, which is the arc centre in absolute words.
  2. `G12` (CW) or `G13` (CCW) `G91 H.. Z.. F..`: H is the incremental
     total angle in degrees (4 decimals), with the sign of the direction
     (`G13 H+`, `G12 H-`). Z is the incremental height.
  3. `G01 G90 X.. Y.. Z.. F..`: back to absolute words, to the path end.
- One arc record is at most one turn. Ends that are equal in the stream
  are one full turn (`H+360` / `H-360`), as `arcFate` (PRELUDE) reads
  them. This is the same rule as the Klartext helix (slice 4).
- The post computes the end point that the control computes from the
  written start, the written pole and the written H. It refuses the helix
  by name when that point is farther from the written path end than
  `HELIX_END_TOL` (0.016 mm, or the machine `arcTolerance` when it is
  smaller). Nothing of a refused helix is written.
- A Z change under the written grid is no helix: the G02/G03 block is
  written, as for a planar arc. Before this slice the post refused it.
- An arc without a finite start or end Z keeps a named refusal ("arc
  without a start or end Z - refused, not guessed").
- No profile flag gates the helix. The TNC 640 and the iTNC 530 ISO
  manuals give the same form, and the research table gives the polar
  helix for each control (`docs/research/heidenhain/dialects.md`,
  `arcs.helixLin`: "else helix only as polar `CP` / polar ISO").
- The test-side mirror reader (`crates/post/tests/mirror_trace/`) now
  models the polar helix and the modal G91 for the Heidenhain dialect. It
  panics on any other block under G91. The WCS mirror suite
  (`script_wcs/wcs_flip_dialects.rs`) now runs the helix fixture through
  the Heidenhain post too, with each flip on a reversed-axis reader.

**Why.**

- Before this slice the post refused each helical ramp and thread mill
  path with "Heidenhain helix requires polar interpolation". The manual
  form is now written instead.
- G91 is modal in HEIDENHAIN ISO: it holds into later blocks until a G90
  (TNC 640 ISO manual p. 324: `N150 G91 X+20 M99*` / `N160 Y+20 M99*` /
  `N170 X-20 G90 M99*`). A later block without G90 would be read
  incrementally. A `G01 G90` block right after the helix closes that
  hazard for each later block, whatever writes it. It also moves the tool
  from the end that the control computed to the written end (at most the
  end tolerance).

**Sources.** HEIDENHAIN TNC 640 ISO Programming User's Manual 892909-25
(9/2016) pp. 257, 269-274, 324; HEIDENHAIN iTNC 530 ISO Programming
User's Manual, NC 340 490-xx (12/2005) pp. 215-217. Public user
documentation, behaviour only. No vendor post was read.

**Dropped.**

- Cartesian `G02/G03` with a third axis: the manuals give it only with
  `arcs.helixLin` (newer software), which the iTNC 530 does not have.
- A bare `G90*` block after the helix: no manual example shows a block
  with only G90. The `G01 G90` positioning form is in the manual
  (p. 274: `N120 G01 G40 G90 X+50 Y+50 F1000*`).
- Helices of more than one turn in one block: the stream has no turn
  count.
- A tighter end limit (one output step): the rounding of the start and
  the pole to 1 um alone can exceed it.

**Cost to change later.** One function (`helixBlocks`) in the script, the
goldens `recorded/golden/heidenhain/{arcs.nc, tool_change.refusal,
picomax_helix.nc}` and `golden/wcs_flip/heidenhain_x.nc`, and the reader in
`mirror_trace/`.
