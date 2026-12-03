## #4500 - the simulation turns the tilt chain's joint angles (r2)

**What was decided.** The sim's replay uses the same joint-angle rule the
post and the travel check use, on main's canonical stream letters. The
solve moved from `post::machine::tilt_solve`/`tilt_chain` into one shared
module, `cl::tilt_chain::Chain` (moved verbatim, with `lattice_angle`;
`post::post::cnc::lattice_angle` delegates, and `post::machine::tilt_chain`
is a thin facade - `of_machine`, `joint_angles`, `JointTrack`, `path_joints`
- so every post-facing path and the `post::tilt_chain` host call are
unchanged). `sim::Traverse` carries the chain, read by
`Traverse::from_machine` from the same `kinematics.static.rotaries` the
strokes ride in (the app feeds the sim the mirror, as
`posting::machine_value` always has; `cl::tilt_chain`'s `tilting` accepts
the mirror's `letter` key next to the script's `name`).

`sim::script` feeds each move's commanded letters into that solve with the
check's own per-section held state (`chain_held`, fresh at each op - the
post's engine resets it at each SECTION), and turns the RESULT:

- the rotary leg time (`move_legs`'s `dabc`) divides the joint change -
  never the letter change. A rapid or a corrupt move commands no angle:
  the joint words hold, and no rotary wait is invented;
- each `Seg` carries `rot`, the joint words it starts and ends with (the
  pose letters stay in `abc`, so the tool axis law reads the commanded
  pose exactly as before), and `Frame::rot` interpolates them on the
  rotary clock;
- the transport readout (`sim_readout`) states the frame's joint words
  where a chain solved them, and keeps the stage-G letter reading
  everywhere else.

**The degenerate law.** A machine without an A/B pair keeps the letters
bit for bit: `words` then always equal the commanded letters, so the
timeline, the totals and the readout string are the stage-G law,
unchanged. The same holds for every pose whose letters ARE the joint
angles (a B-carrying letters nest, a one-turn pose, the upright return) -
the solve returns the latticed letters and the letter law stands. A pose
the solve refuses (an unstated nest, an A-outer pose with a live C) falls
back to the letters with one `tracing::warn!` - the display invents no
word and no wait, and the post is the gate that refuses the program.

**Scope, held to the maintainer's smaller one.** This re-implements the
issue's Done means after main REVERTED the #5014 one-walker
branch-continuity layer (a456f62a0). It does NOT reintroduce branch
continuity, `RotaryTravel`, `pose_walk` or any of that layer, and it does
NOT touch the posted A/B words: the post stays canonical. The prior
attempt (PR #5174, stacked on #5014) was orphaned by that revert; its
integration ideas - the shared solver in `cl`, the `Seg::rot`/`Frame::rot`
words, the replay pin on the real `assets/machines/tilthead.mch` - carry
over; its letter-walk parts do not.

**Why.** The post and the travel check turn and judge the joint angles
the chain solve gives (#4417); the replay turned the letters, so its time
estimate and its rotary readout showed a motion the machine does not make
on a tilt-head where A carries B. One solve, shared, is one rule: the
words the post writes, the words the check judges and the words the
replay turns are one choice.

**What was considered and dropped.** A `sim -> post` dependency (calling
`post::machine::tilt_chain` straight from the sim) was dropped: it would
add a crate edge between two peer domains for one entry point, where the
solver itself is a machine-kinematics fact that `cl` - which both crates
already depend on - hosts next to the pose law. The `serde_json`
dependency `cl` gains with it is the workspace's existing one, for the
rotaries' own read.

**Cost to change later.** Small and local: the solve in `cl::tilt_chain`,
the facade's thin wrappers, and the replay's per-move solve call. A new
nest rule or a third rotary joins the shared module; the replay follows
the post with no second implementation to keep in step.
