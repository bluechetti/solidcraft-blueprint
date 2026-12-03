## #2593 - a machine model from a URDF file: the research decisions

Research #2593 (part of #2574) set the file contract of a URDF machine
model. Its code is in three issues: #3638 (the `.mch` block), #3640 (the
loader) and #3641 (`camcraft-sim check`). The details of each slice are in
`docs/decisions/3638-mch-urdf-block.md` and
`docs/decisions/3640-urdf-machine-model.md`. This entry records the
research decisions that the three slices share.

**What was decided**

- **The `.mch` key and the joint map.** One optional object,
  `kinematics.default.urdf`, beside `units` and `parts`. `file` is the
  URDF path, relative to the folder of the `.mch` file. `joints` maps each
  driven axis letter to one URDF joint, as a name or as
  `{ joint, sign, zero }`. `sign` (1 or -1) aligns the joint sense with the
  ISO 841 axis sense; `zero` is the joint value at axis zero. Optional:
  `root_frame`, `tool_link`, `table_link`. The map is one to one between
  the driven axes and the moving joints, and each mismatch refuses by
  name.
- **SI units.** URDF is metres and radians (the public URDF XML
  specification). Each length (origins, primitive sizes, prismatic limits,
  mesh vertices after `<mesh scale>`) is multiplied by 1000; each angle
  goes to degrees. There is no unit override in the block: `<mesh scale>`
  takes a mesh in another unit.
- **The root frame.** The machine frame is right-handed, in mm, with +Z
  along the spindle. With no `root_frame`, the URDF root link frame is
  the machine frame. A link pose is the forward kinematics of the serial
  chain (J. J. Craig, "Introduction to Robotics"), with a 6-DOF origin
  (`xyz`, then a fixed-axis X-Y-Z `rpy` turn) for each joint.
- **The `.mch` wins the program limit.** The `.mch` `travel` stays the
  limit of each controller and program check; a URDF file never changes
  posted G-code or the travel check. A URDF `<limit>` that disagrees with
  the travel is a named note: a rotary travel is compared as joint values,
  a linear travel by its span only (the `.mch` stroke does not know the
  work offset). A posed joint past its URDF `<limit>` is a named finding,
  and nothing is clamped. A `continuous` joint has no stop.
- **The mesh scope.** URDF `<box>`, `<cylinder>` and `<sphere>`, and mesh
  files in STL (binary and ASCII) and OBJ. Each mesh must be one closed
  2-manifold surface. Each other format (`.glb`, `.gltf`, `.dae`, ...)
  refuses with the list of the supported formats. `<collision>` comes
  first; a link with none uses its `<visual>`, with a note.
- **A pure-Rust XML reader.** The URDF text is read by the XML 1.0
  reader that `camcraft-tools` already has (`camcraft_tools::xml`), with
  its depth limit and no DTD or entity. There is no new third-party
  dependency and no new crate edge.

**Why**

A wrong joint map, a lost link or a guessed mesh moves the wrong steel in
a collision check. So each of these is a named refusal, never a silent
default. A file contract (not a live call to the program that made the
model) keeps the simulator free of a run-time dependency.

**Considered and dropped**

- A live call to the modelling program at run time. A file is the
  contract.
- A top-level `urdf` key outside `kinematics.default`, and a separate
  joint-map file.
- A `units` override in the block. URDF is SI by its specification.
- GLB and COLLADA readers. The URDF exports that the research read give
  STL meshes.
- A second XML reader in `camcraft-sim`. One reader keeps one set of
  safety rules (#3640).
- The URDF limit as the program limit, and a clamp of a pose to the URDF
  stop.

**Cost to change later**

Small. The block is one reader in `camcraft-post`, the loader is one
module in `camcraft-sim`, and the check uses it in one module of
`camcraft-simview`. A new key, joint type or mesh format is one entry and
one test.

## #3641 - `camcraft-sim check` on a `.mch` URDF machine model

**What was decided**

- `read_machine` loads the URDF model when the tree states a `urdf`
  block. So a missing, unreadable or invalid URDF file or mesh refuses
  as bad input (exit 1) with the loader's message after the machine file
  path. There is no fallback to a generated model. A `.mch` with no block
  uses the generated model of #2584 as before.
- The URDF file is read from the folder of the `.mch` file (the
  research). Each mesh is read from the folder of the URDF file. A mesh
  path in a URDF file is written beside that file, so the URDF folder is
  its base.
- The spindle side of a URDF model is the branch of the link tree that
  carries `tool_link`, cut where it leaves the chain of `table_link` (the
  root link when no `table_link` is stated). Each other link (the bed, the
  frame, the table and what carries it) is on the work side. Only a pair
  of a spindle-side body and a work-side body is tested. A block that
  states no `tool_link`, or a `tool_link` that carries the `table_link`,
  makes the machine model "not judged" with the reason (exit 3).
- The axis value that poses a URDF joint is the machine position in the
  program frame (work position + `--wcs` origin) for X, Y and Z. The
  `.mch` `direction` is not applied: the joint map `sign` states the
  joint sense against the ISO 841 axis sense. A rotary letter is posed at
  zero, as on the generated model (this slice is 3-axis).
- A URDF finding reads "the body of link <a> meets link <b>", and each
  finding and pass says "judged on a URDF machine model".
- The collision is judged on each move as a sweep, not at samples (on
  the generated model too: one loop poses both). The joints that a move
  drives are linear, so along a straight piece each body translates on
  a straight line. Each spindle-side body is swept along that line, as
  seen from the work-side body, and the swept body is tested with the
  same separating axes and touch tolerance (0.01 mm). An arc is followed
  by chords of sagitta 0.001 mm, and the tolerance of each chord is
  narrowed by four times its sagitta (a chord stands off the arc by at
  most twice its sagitta, and the joint map stretches that by at most
  the square root of 3). A finding names the first contact point on its
  chord. A body that also turns along a move makes the model not judged
  for that move.
- A body that is not convex (a URDF mesh need not be) is tested on its
  convex hull. A hull that clears the other body proves the contact
  clear. A hull that meets it proves nothing, so that move is "not
  judged" with both link names (exit 3), never a failure. The first 10
  such moves are named, and the rest are counted.
- The URDF stops are a check of their own, "mechanical limits". A joint
  value is the joint zero plus the sign times one program axis, so along
  a move it is extreme at an end or at a quarter point that an arc
  passes. Those points are judged, exactly (`move_extremes`, as "machine
  limits" reads them). A move past a stop fails once, with its NC line
  and the point farthest past the stop. A
  section with no `--wcs` origin is "not judged", because a stop is in
  joint values, not in program coordinates. A machine with no URDF model
  has no mechanical limits, and the check prints nothing.
- "machine limits" still judges the `.mch` travel and is unchanged. The
  notes of the URDF model (each `<limit>` that disagrees with the travel,
  each `<visual>` fallback) are printed once, in the header, after the
  machine line.
- `MachineModel::part_parent` (new in `camcraft-sim`) gives the parent of
  a part, for the spindle-side branch.
- Playback: main has no playback that draws the machine model, so there
  is nothing to feed. The URDF model and its posed bodies are ready for
  it.

**Why**

The issue asks for a collision on the real bodies with no generated
tag, for the `.mch` travel to stay the program limit, and for a URDF stop
to fail with its NC line. A refusal at load time keeps a bad model from
giving a pass on the wrong steel.

**Considered and dropped**

- The URDF stops inside "machine limits". That check is in program
  coordinates and needs no `--wcs`; the stops need the machine position.
  Two names keep the two laws apart.
- The `.mch` moving sides of the part tree for the URDF spindle side. The
  URDF links are not the `.mch` parts; `tool_link` names the link.
- A test of each pair of links. Two links of one side that touch (a ram
  in its carriage) are not a collision.
- Mesh paths from the `.mch` folder. A URDF file and its meshes move
  together.
- A smaller fixed sample step. No step covers every mesh size that the
  loader accepts.
- A test of concave meshes face by face, or a split into convex parts.
  Each is a larger change. The touch tolerance of a face test also needs
  its own rule. The hull test is safe, and a concave body that stays
  clear of the work side is still judged.

**Cost to change later**

Small. The URDF part of the check is `crates/simview/src/check/urdf.rs`
and `mechanical.rs`, with pins in `crates/simview/tests/check/urdf.rs`.
The sweep is in `model.rs` (`judge_move`) and `sat.rs` (`Hull::swept`,
`is_convex`).
