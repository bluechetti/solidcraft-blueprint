## #5199 - Part-in-spindle: the readers of the work offset word follow the table station

**What was decided.**

1. The turned-WCS refusal (`posting_wcs_rotation::rotated_wcs_problems_with`)
   takes the work offset word of an operation from its tool's table station
   (`part_in_spindle::station_of`), as the post (#4486) and the one-file
   clause (#5124) do. With no station it keeps the setup's own slot.
2. The NC simulation frame (`nc_sim::frame_for`) judges the program word of
   an active part-in-spindle setup against the table stations in use
   (`part_in_spindle::stations_in_use`). It does not compare the setup's own
   slot for such a setup.
3. The frame **refuses** a station word, and names the word, the table tool
   and the setup. It does not simulate the section. A caller origin for that
   word does not lift this refusal.
4. A word that no station in use states is a mismatch, as before. The
   refusal names the station words. This includes the setup's own slot,
   which the program of such a setup never writes. A caller origin maps
   such a word, as before.
5. A setup that does not state the mode (or whose machine is not a mill)
   keeps the old rule and the old text.

**Why.**

- The issue permits two results for the NC simulation: simulate the
  program, or name the station word in the refusal. A correct simulation is
  not possible with this frame. The post lays each part-in-spindle section
  on the XZ meridian and mirrors a `+X` station (`post::table_station`): the
  words are the position of the part seen from a tool on the table. The
  frame is a translation and a sign for a tool that moves in the world. A
  map of a station section through it would show cuts in the wrong place
  (Prime Directive: correct, or visibly refused).
- For the same reason a caller origin cannot make the map correct, so the
  station word is refused before the origin override is read.
- The old text told the user to give an origin for the word. For a station
  word that advice leads to the wrong simulation, so the new text does not
  give it.
- "In use" is the set that the post writes: the stations of the tools of
  the unsuppressed operations of the setup (`used_stations`). A station
  that no operation uses is not in the program.

**Considered and dropped.**

- Simulate a station section with the setup's WCS origin. Dropped: the
  result is wrong for a `+X` station and for a radius along world Y, and the
  NC simulation sweeps milling cutters only.
- Accept the setup's own slot for a part-in-spindle setup, as before.
  Dropped: the post never writes that word for such a setup, so the program
  is not the program of the setup.
- Lift the station refusal when the caller gives an origin. Dropped: see
  "Why".
- A lathe-style NC simulation of a part-in-spindle program (invert the
  mirror, sweep a turning insert). This is new work, not this issue.

**Cost to change later.** Small. The rule is one function,
`nc_sim::frame::station_refusal`, with its pins in
`crates/app/tests/machine/part_in_spindle/station_words.rs`. A later
part-in-spindle simulation replaces the first branch of that function.
