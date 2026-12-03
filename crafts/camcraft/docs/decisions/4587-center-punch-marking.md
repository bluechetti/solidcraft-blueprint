## #4587 - Center Punch operation and the marking head of a sheet machine

Sources (behaviour only): the SheetCam TNG manual (a plasma drilling
operation over circles between a minimum and a maximum diameter; a plate
marker at an offset from the torch), Tormach's public 1300PL manual
UM10720 sections 7.1-7.2, the public LinuxCNC G-code reference. The
circle fit is I. Kasa, IEEE Trans. Instrum. Meas. 25 (1976) 8-14.

### Decisions

- **Chosen: one new kind, `OpType::CenterPunch`, in the Plasma section.**
  Stored kind id 50 and digest tag 50, appended. It mounts a plasma
  torch. Why: a section gives exactly one family, and only the plasma
  family can post on `main`. Dropped: the same kind on waterjet and
  laser setups in this PR. `posting_waterjet.rs` refuses each waterjet
  and laser program by name, so a mark there cannot be posted or tested.
  The generator (`motion::sheet::punch`) knows no family, so the two
  later kinds reuse it. Issue #5101 holds that work.
- **Chosen: the marks ride the plasma record** (`PlasmaCut.marks`), not a
  new field of `Toolpath`. The header gets two words, `MARK<ms>` and
  `HEAD`, and the dump gets one line, `; MARK`, after the rapid whose
  end is the mark. Why: a new `Toolpath` field changes about 50 struct
  literals in five crates; this change touches four. The `.cl` version
  stays 5 and no recorded path moves. Cost to change later: a waterjet
  or laser mark needs the same two words on its own header.
- **Chosen: the moves are the marked points, in part coordinates. The
  post applies the head's offset, from the machine file, at post time.**
  The path stores only `HEAD`. Why: a path that stored the offset or the
  M codes could go stale when the machine file changes, and would then
  post a wrong position with no refusal. The offset is a machine-axis
  quantity; the post already works in the machine's frame. Dropped: the
  offset in generation (it needs the machine in the stale stamp, and it
  is wrong under a rotated work offset).
- **Chosen: sign of the offset.** `dx`, `dy` say where the marking head
  is FROM the cutting head. The post sends the cutting head to the mark
  minus the offset. `machine::plasma::check_plasma_ops` makes the same
  subtraction before it judges the strokes, so the check and the post
  agree by construction.
- **Chosen: `tooling.marking_head { dx, dy, on_code, off_code }`, M code
  NUMBERS only (1-999).** Refused by name: an offset of zero, two equal
  codes, a code that the control already uses (M0-M9, M30, M60 per the
  LinuxCNC reference; M200-M213 per UM10720 7.2), an unknown key, and a
  marking head on a machine that is not plasma, waterjet or laser.
  Dropped: free text code blocks (a word such as `M64 P2`). A number
  cannot hold a comment or a second command. A follow-up can add a `P`
  word if a machine needs one.
- **Chosen: the torch mark uses only words that the plasma post already
  writes.** `M200`, `M209 P<dwell>`, `G15`, `G16`, `M205`, `G30`: the
  pierce delay is the time that the arc stands at the pierce height, and
  `M205` follows at once. No lit move is written. Dropped: `G16` then
  `G4 P<dwell>` (the torch would stand at cut height with the THC on and
  no motion; UM10720 does not describe that state).
- **Chosen: the marking head writes `M<on>`, `G4 P<dwell>`, `M<off>`**
  and never strikes the torch. `G4 P` is seconds in the LinuxCNC
  reference. The post invents no code: a machine that states no marking
  head is refused by name in generation (when a machine is mounted), in
  the machine check and in the post.
- **Chosen: the dwell is 0.001 s to 60 s.** The header stores
  milliseconds, so less than 1 ms reads back as 0. The upper limit is
  our own: a longer stationary arc is a pierce, not a mark. Cost to
  change: one constant, `cl::MAX_MARK_DWELL`.
- **Chosen: marking before cutting is a post-gate refusal, not a sort.**
  `posting_marks.rs` maps a Center Punch to `CutPhase::Marking` and a
  Plasma Profile to `CutPhase::Breakthrough`. A Center Punch that stands
  after a cut of its setup is refused by name. Why: the program posts in
  tree order everywhere; a silent reorder would make the posted order
  differ from the order that the user sees. Dropped: `plan_sheet` as the
  scheduler (it has no production caller and plans contours of one nest,
  not operations).
- **Chosen: the Tormach plasma post refuses Center Punch marks in a
  partial program.** The rule applies to the torch and the marking head
  when `resumeFrom` is greater than 1 or `skipCuts` names a cut. The post
  cannot tell if material remains under the mark. Suppress the Center
  Punch operation or post the full program. Dropped: skip marks that lie
  inside completed cuts. This would require a link from each mark to
  its cut.
- **Chosen: a circle is a closed contour whose least-squares circle
  passes each vertex (0.01 mm or 0.2 % of the radius) and each edge
  midpoint (0.05 mm or 3 % of the radius).** A circle sampled with 13
  edges or more passes; a hexagon and a D shape do not. Concentric
  circles get one mark. The marks run nearest first from the lowest-left
  centre, so the order is deterministic.
- **Chosen: no Machines pane field for the marking head in this PR.** The
  block is read from the `.mch` file and kept in the project. A
  Issue #5102 holds the editor field.
- **Chosen: two new tests join existing suites** (`mcp_plasma`,
  `tormach_plasma_post`), so no new test binary is added.

### Not decided here

- A rotated work offset in Control mode (G68) with a marking head. The
  plasma post declares no coordinate rotation, so the engine refuses it
  before the script runs.
