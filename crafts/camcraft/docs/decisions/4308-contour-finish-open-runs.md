## #4308 - 2D Contour: finish bands on picked open runs (slice 1)

The first slice of #4308. Taken unattended. The PR uses `Refs #4308`:
the issue stays open for the slices that follow.

**Decided.**

- A pick list of open runs only (model-edge chains, stock-source runs,
  and disconnected runs) takes the finish sequence of #4303. Each radial
  band cuts every run of the list again at its own allowance, with the
  run's own air-side read, leads and depth ladder. All runs and levels
  of one band are cut before the next band starts.
- The band loop is `machining2d::contour_finish_each` in
  `camcraft-motion`. It takes a closure that cuts the whole run set for
  one band, so the motion crate needs no app types. It uses the same
  schedule, field refusals, work bound and band join as
  `contour_finish_bands`: the tool rises to the clearance plane between
  bands, and a band that fails refuses the operation by its name and
  allowance.
- A run reads `stock_to_leave` only as its radial offset (tool radius
  plus stock to leave). Thus the floor of a run stays at the operation's
  floor for each finish allowance.
- A band that gives no cutting move is refused by name. A band never
  passes as an empty cut.
- A run with no part material beside it rides its own line (existing
  behaviour). There each band cuts the same line. This is not refused:
  the path is safe, and the note of each band says the offset.

**Still refused by name (later slices of #4308).**

- Closed rings and open runs in one pick list. The message names the two
  kinds and asks for one kind.
- The whole-model sources (`Stock`, `Entity`) and an explicit open
  boundary, with the texts of #4303.
- Tabs, 'Do not touch' items, Control and Wear compensation, and a 3+2
  tilt stay refused for each source, as in #4303.

**Dropped.**

- Bands inside each run (run 1 at all bands, then run 2). The issue asks
  for all items at one offset before the next offset.
- Fencing the leads of one band against the cuts of the other bands, as
  the ring planner does. A run's lead stays on the air side of its own
  offset line, and the verifier checks each band.
