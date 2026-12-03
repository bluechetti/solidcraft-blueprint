## #5091 - G-code reader: an indexed A axis about X

**What was decided.** `ParseOptions::indexed_a` (`Option<IndexedA>`) states
a machine's indexed A axis: A about X, through the work offset's Y0 Z0 (the
rule of CamCraft's own 4th-axis operations), with an ISO 841 or a reversed
sense. With it:

- An A word alone on a block (G0, G1 or no motion code) sets the A index.
  The block moves no tool point. G91 adds to the index.
- A new index starts a section, as a change of work origin does. The turn
  of the part is between two sections, so a section's path stays
  continuous.
- When a section with an index other than 0 is done, each move is turned
  into the part frame (`Rx(A)`, the convention of `cl::pose`) and carries
  the tool direction `Rx(A) z` as `Move::axis`. `ParsedSection::index_a`
  states the index. A section at A0 is unchanged.
- Refused by line: an A word with X, Y, Z or another axis, parameter or
  reference word on one block (simultaneous 4-axis), an A word with a
  motion code other than G0 or G1, an arc or a canned cycle at an index
  other than 0, and every B or C word. Without the option every rotary
  word is refused, as before.

`camcraft-sim check --indexed-a +X|-X` passes the option. Each section cut
at an index other than 0 is named as not judged ("indexed A"), and its
moves are left out of every check, as a reference move with no known
position is. Without the flag, the A-word refusal names the flag.

**Why.** A 4th-axis program that indexes A between 3-axis cuts could not be
read at all. Now its 3-axis parts are judged, and the indexed parts are read
and named.

**Dropped.**
- Judging the indexed moves. The stock, fixture, limit and machine-model
  checks of `camcraft-sim check` judge a vertical tool in the machine frame;
  a part-frame move with a tilted axis needs a turned stock or a tilted
  probe. That is a later change; until then the moves are named as not
  judged.
- Arcs and canned cycles at an index: their XY plane and hole records would
  need turning too.
- Simultaneous 4-axis moves (A with X, Y or Z), and B and C axes.
- Reading the A axis from a `--machine` file: the flag is explicit.

**Cost to change later.** Small for each dropped item on its own: the reader
already keeps the index per section, and the checks see it on the section.
