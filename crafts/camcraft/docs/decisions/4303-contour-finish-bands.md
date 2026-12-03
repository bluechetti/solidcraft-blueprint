## #4303 - 2D Contour: finish bands for closed planar rings

The first slice of the research in #4204. Taken unattended.

**Decided.**

- The schedule and the band generator live in `camcraft-motion`
  (`machining2d::contour_finish`). The rough band is at `S + A`.
  Finishing pass `i` is at `S + A * ((N - i) / N)`, with the division
  first, and the last one is set to `S` directly. Each spring pass is at
  `S`.
- Each radial band is a fresh contour: its own offset rings, leads, start
  and exit picks, and depth ladder. The radial allowance is the band's
  `stock_to_leave`. The floor allowance stays at the operation's `S`
  (`plan_ring_band`'s `floor_leave`), so a finish allowance never moves
  a floor.
- All bands are planned first. Each band's lead room then fences the
  rings of the other bands on a shared level. This is the #2677 fence of
  the whole-model depth bands, now also for the Inside side: there the
  fence is cut out of the region a lead must stay in. On the Inside side
  the fenced room also certifies the bore-side descents. Without this,
  a finishing lead or its dive link crossed the rough ring, and the
  verifier's crossing law held the post. The crossing law is unchanged.
- In the research example on a 20 mm bore with a 10 mm tool, the 1 mm
  arc leads of the finishing bands shrink to 0.0625 mm. The bore-side
  entry then takes the engine's existing fallback: a dive in cleared air,
  a lift, and a second dive at the pass start. The path's notes say each
  one. A shorter lead or `Lead::None` avoids the extra dive.
- Between bands the tool rises straight to the clearance plane, and the
  next band starts from there. Notes are said once; compensation spans
  are rebased (none in this slice).
- The rough band cuts at `feed`. Finishing and spring bands cut at
  `finish_feed`, else at `feed`. The band's `ContourParams::feed` is set
  before generation, so lead feeds and automatic entry feeds follow it.
  The plunge feed and the spindle speed do not change. The second dive
  also uses the explicit entry plunge feed through `Approach::plunge`.
- A band that fails refuses the operation. The message names the band
  (`finishing band 2 of 4 at 0.1500 mm from the wall: ...`) and carries
  the moves before it as a ghost. Nothing partial is posted.
- Work bound: levels times bands must stay within `face::MAX_PASSES`.
  The command height door checks this bound before create or edit. It uses
  the motion ladder with the resolved heights and the stock cap, including
  a top level when material stands above it. `ContourFinish::work_refusal`
  owns the count check for commands and generation.
- Command door (`named_refusal` and `is_sane`): finite `A >= 0`, finite
  `S + A`, passes 1 to 64, spring passes 0 to 4, a positive finite
  `finish_feed`. The message names the field and the value.
- Supported form: picked closed rings (a selection source), Computer
  compensation, no tabs, no 3+2 tilt, no 'Do not touch' items, no DXF
  sketch, no open boundary, no open runs. Every other form with a finish
  record is refused at generate by name. The finish tilt refusal runs in
  `collect_job` before the general tilted-selection refusal. Both generation
  entry points therefore give the finish diagnostic, and its pin reaches
  the restriction. #4308 and #4309 open them.
- Project file: optional `finish` and `finish_feed` keys on the Contour
  row. `"finish": {}` reads as the defaults (0.25 mm, 1, 0). A file that
  holds either key says v90, a conditional step above the v88 base format
  for chord tolerance and above #3592's conditional v89 trunnion-mount
  step. A v88 or v89 reader refuses it. A file without the finish keys
  uses the version of its other records.
- Digest: each present record is written with its own tag. Absent
  records write nothing, so the digest of every earlier contour is
  unchanged.
- MCP: the generic merge patch of `edit_operation` carries the two
  records (`null` removes, an omitted key keeps). `list_operation_types`
  lists both fields through the #3449 field tracer (`kind_fields`), with
  `optional: true` and the object's shape; a test pins that entry. Hand
  rows in `job.rs` were tried and dropped: the tracer already gives the
  same entry, so the rows had no effect. The `camcraft-mcp` skill
  documents the fields.
- The UI page ignores the two fields until #4310 adds the controls.

**Dropped.**

- An unconditional version step. It would make every file unreadable by
  a v85 reader for a feature that most files do not use.
- Copying a whole earlier band and offsetting it. An offset cannot prove
  lead room, ring topology or a floor at a new offset.
- Turning off or relaxing the crossing law between bands. The research
  forbids it, and the fence makes the leads legal instead.
- A keep-down link between radial bands. A clearance rise is safe and
  needs no new proof.
- A generation-only work bound. It allowed an excessive finish sequence
  to enter the document before generation refused it.
- A separate estimated depth count at the command door. It could differ
  from the motion ladder when equal steps or a top level applies.

**Cost to change later.** The motion API takes the finish record as a
parameter, so #4308 can call it from the other sources. The v90 step can
fold into the unconditional ladder at a later breaking cut.
