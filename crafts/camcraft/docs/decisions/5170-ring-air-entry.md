## #5170 - A tool that is not centre-cutting enters a 3D Pocket level from the air

**Decided.** A whole-model 3D Pocket enters each level by a plunge in the
air outside the stock (the #1950 air entry) in these three cases:

- The Adaptive plan, with any tool. Before, the ladder kept the air entry
  for centre-cutting tools only. A tool that is not centre-cutting took its
  own entry law, and that law ramped into the stock.
- Offset rings and Waterline started Outside, with a tool that is not
  centre-cutting. These rings now get the #1950 air band
  (`stock_band(r, true)`) and the stock outline, the same as the Adaptive.
  The start ring then stands off the stock, and `machining3d/hsm.rs` marks
  its air entry with the same `in_air` proof as the HSM plan.
- Any of the above with stock to leave. The air band is widened by the leave
  (`open_side::open_footprint`). Each level's centre area is the footprint
  shrunk by `r + stock_to_leave`. Without the widening, the first pass's disc
  overlaps the stock by the leave, and `in_air` is false when the leave is
  over 0.005 mm.

`feed_down` does not run the plunge guard on an air entry. The guard reads
solid from the path's own cleared columns, so it reads an air plunge outside
the stock as solid. The `in_air` proof already shows that the disc is clear
of the stock prism at every height.

The proof is made where the tool goes down (`hsm::air_at`, in the ladder
after `level_seam::seat_plan`), not carried from the plan. A start pick can
move a level's start off the plan's air point and into the stock. That level
then takes the tool's own entry law (a helix for a tool that is not
centre-cutting), and the air-entry note is not said for it.

The fixture check of the band (`open_side::air_band_refusal`) judges what the
cutter reaches: the planning footprint less the leave. Steel just past the
cutter's reach does not refuse an op with a leave. The refusal names the plan
that made the band and a remedy that fits that plan.

**Why.** An indexable face mill is not centre-cutting: it must not plunge,
and a ramp into the side of the stock is the motion that the shop wants to
prevent. The rule at the machine is to start each face pass in the air off
the stock edge and feed in. #1950 already plans this entry. It was not
available to the one kind of tool that needs it most. With the default
leave of a rough, it was not available to any tool.

**Considered and dropped.**

- Air band for rings started Outside with every tool. This changes the
  paths of centre-cutting tools: one ring in the air at each level, and the
  fig8 kernel pins move. Nothing asked for it, so centre-cutting tools keep
  today's band.
- Accept the start ring's overlap by the leave in `in_air` (test the disc
  shrunk by the leave). This plunges the tool through a sliver of stock that
  the proof says is clear. Widening the band keeps the proof true.

**Cost to change later.** Low. The case is one boolean in the Pocket3D arm
of `generate.rs` (`rings_air`) and one argument of `open_footprint`. To give
the air band to all Outside rings, remove `!tool.center_cutting` and record
the moved goldens again.
