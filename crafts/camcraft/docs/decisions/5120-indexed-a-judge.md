## #5120 - camcraft-sim check: judge indexed-A sections against the stock and the travel

**What was decided.** `camcraft-sim check --indexed-a +X|-X` judges the
sections cut at an A index other than 0 (#5091) in two checks:

- **Stock and holder law.** The section's part-frame moves are cut into the
  same field stock as the A0 moves, with their tool axis (`Move::axis`; the
  field arm of `Stock::simulate` sweeps the tool along it). Each move is
  judged before it is cut, as an A0 move is: a rapid through material, and
  the shank and holder bands over the flute. The probe reads a disc square to
  the move's tool axis, on the body column from the tip along the axis,
  clipped to the stock box by the slab method (each slab widened by the
  disc's reach along that coordinate). `--stock` states the part at A0, in
  the first section's work frame; a finding at an index names the part frame
  and the index.
- **Machine travel.** An indexed move is turned back about X by its own tool
  axis to its program words (rounded to 1e-9 mm, so that the turn and its
  inverse cannot move a word off a stroke end) and judged as an A0 move is:
  in program coordinates, with no axis, so the travel and feed ceilings of X,
  Y and Z are judged and the pose of the A axis is not.
- **Still not judged, and named.** The fixtures and the machine model on the
  indexed sections: which fixtures turn with the A axis is not known, and the
  posed machine model is #2592's. The `indexed A` line names only those two.
  The travel and rate of the A axis itself stay with #2592.
- **The upright probe is unchanged** while only upright moves have cut the
  stock: one disc at the lowest plane of the column in the stock, as before.
  Once a move with a tool axis has been cut, every probe (an upright one too)
  reads each plane of its column inside the box, at most one cell apart: a
  cut along another axis can leave material past air on a column, where the
  lowest plane alone would read air.
- **An indexed section in another work offset** is judged only when its
  origin differs from the stock's offset along X alone. The turn is about the
  section's own Y0 Z0, so another Y or Z origin puts the A axis somewhere
  else; such a section is named as not judged in the stock check.
- `Section::skip` now means only "a position this run cannot know"; an
  indexed section is told by `Section::index_a`. The fixture and model checks
  leave indexed sections out, and `--start` still cannot start a part-frame
  first move.

**Why.** After #5091 a rapid through material or a holder strike after an
index was not found: the indexed moves were named as not judged. The
reader states those moves in the part frame, the frame of `--stock`, and the
field stock cuts posed moves, so the moves can be judged where they cut. The
travel is the machine's, so it is read at the program words: the control
drives X, Y and Z to them at any A index.

**Dropped.**
- Judging the fixtures and the machine model on indexed sections (#2592).
- The travel and rate of the A axis (#2592).
- Carrying the work-frame moves on `ParsedSection` from the reader: the
  check turns them back from the tool axis instead, which keeps the reader's
  API as #5091 left it. The cost is float dust, which the rounding removes.
- A cheaper sound read for long posed columns (a distance-bounded step along
  the column). The plane-by-plane read is bounded by the probe's work limit;
  past it the move and the later ones are named as not judged, as before.

**Cost to change later.** Small. The column read is one module
(`check/posed.rs`); a cheaper step only replaces its plane loop. Judging the
fixtures on indexed sections needs a statement of which fixtures turn with
the table, then the same part-frame moves.
