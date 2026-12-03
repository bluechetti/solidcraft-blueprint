## #5180 - Drill kind: a tap into a hole that is not drilled is refused at generate

**What was decided.** A Drill operation whose cycle taps (`Tap`,
`FloatingTap`, or `Auto` with a tap) reads each hole it enters inside the
thread's minor diameter, from the top down to the tap's lowest point
(`operation/tap_entry.rs`). The minor cylinder is #266's
(`tool_law::cutting_radius`, the one the program sim sweeps), so the
refusal and the core re-read cannot disagree. The raw stock is read
first: a hole the stock already has is open. A stock-source operation's
stock is its own material. A setup with no stock is never air: only the
program ahead can open the hole there. Only where the raw stock stands in the way is the
stock that the setup's earlier operations leave read (the prior grid of
#992, revolved for a lathe's axial hole). A hole still not open is refused
by name, with its position, the height that stands in the way and the
minor diameter to drill. Nothing cut ahead, or a program ahead that
cannot be read, counts as not open. The Drill kind already digests the
program ahead in its stamp, so a reorder marks the tap Stale.

**Why.** A tap cuts only the thread form. Fed into solid stock it breaks.
The Drill kind with the tap cycle generated, verified clean and posted a
`G84` over an undrilled hole. #992 closed the same gap for thread mills.

**Dropped.**
- Reading the part model as material: the stock is what stands in the
  tap's way, and for a stock-source operation the "material" is the stock
  itself. A tap that enters the part is judged by the part's own laws, as
  before.
- Judging taps on a stock turned off the machine axes: the column sim
  cannot read the program ahead there, so such a tap is refused by name,
  part-source or stock-source, as #992 refuses a thread mill.
- A tolerance class: the facets are read 0.05 mm inside the minor circle
  (a hole modelled in flats stands a sagitta inside its circle); a 6H
  minor diameter's tolerance is several times wider.

**Cost to change later.** Small: one function, called once in the Drill
arm of `operation/generate.rs`.
