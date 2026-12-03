## #3325 - Trace start and exit points (the Trace slice of the 2D ring and chain kinds)

**What was decided.**

1. **One kind for this slice.** The Trace takes a start pick and an exit
   pick. Engrave, 2D Chamfer, Pocket, 2D Offset and Circular keep
   `NotTaken(PICK_OWED)` and their refusal by name. The Engrave shares the
   generator arm of the Trace; its path does not change.
2. **The capability is `PickCapability::Chain`.** A Trace cuts one or more
   lines, and a pick does two things: it chooses the line that is cut first
   (or last), and the place on that line. `Chain` says this, and the Deburr
   uses it for the same law. `Ends` does not fit: the generator of the Trace
   rides the closed loops of a region, and a closed loop has no ends. `Ring`
   does not fit: it re-seats one ring, and says nothing about the order of
   several loops.
3. **A pick re-seats a loop and changes the loop order. It does nothing
   else.** `machining2d::trace_picked` shifts the points of a closed loop so
   that the pass starts at the foot of the pick. The foot is one more point
   on its own segment. Each loop is cut whole, in the same sense, at the same
   levels. So a pick adds no new move shape, and the cut is the cut of the
   unpicked Trace.
4. **Start.** The loop nearest the start pick is cut first. Its pass starts
   where the pick meets the loop. The other loops keep the order of the
   Trace (largest area first).
5. **Exit.** The loop nearest the exit pick is cut last. A closed loop stops
   where it starts, so its pass starts and stops where the exit pick meets
   the loop. The issue table says "the projection on a closed chain": this
   is the projection.
6. **Refusals, never a moved pick.**
   - Reach: a pick farther from the traced line than `1.5 x tool diameter`
     (the reach law of the contour; a Trace has no stock to leave).
   - A pick the same distance from two places of the trace names no place.
     A corner is one place.
   - A start and an exit on one loop: with one loop they must meet it at one
     place, because the pass stops where it starts. With several loops, the
     loop that the start puts first cannot be cut last.
   - A tilted (3+2) Trace takes no pick yet, as the tilted contour and the
     tilted slot: a pick is a model-frame point.
   - A Trace on a sketch pick takes no pick yet. Its strokes are open and
     keep their drawn order (`TraceStrokes`). The generator refuses the pick
     by name.
   - Not finite, or two picks of one role: the shared `PathPicks::refusal`.
7. **No pick is the earlier Trace.** `trace_picked` calls `trace` when the
   picks are empty. `trace` builds the same passes as before and gives them
   to the same emit code (`trace_passes`), so each earlier output is the
   same to the byte. The motion pin and the app pin compare the moves.
8. **UI.** The Trace page has the Start point and Exit point groups, typed
   in model X and Y, on the tab where its "Not taken" lines were. The groups
   are the typed groups of the Face. A viewport pick button is not in this
   slice: the viewport pick collects on the Lead in / Lead out tab only, and
   the groups of the Trace are drawn where the registry puts them.
9. **MCP.** No new tool. `edit_operation` sets the `picks` field (#3339),
   and `list_operation_types` answers `start: true, exit: true` for the
   Trace from the registry. The schema text of `edit_operation` makes its
   chain list from the registry. The Trace has its limits beside its name
   there.

**Why.**
The Trace generator already cuts each loop from a point of the loop round to
the same point. A cyclic shift of the points and a change of the loop order
are the smallest changes that give the user the choice. They cannot make a
cut that the generator did not make before.

**Considered and dropped.**
- An exit that differs from the start on one loop, with the cut run on past
  the start to the exit (the law of the 2D Contour): dropped. It cuts a part
  of the line two times at each level, and it needs a new link between the
  levels. The pick is refused by name.
- `PickCapability::Ends` with a new stroke order for sketch picks in this
  slice: dropped. It needs a reversal of the analytic strokes and their arc
  sense. It is a later slice.
- A reach of zero (the pick must be on the line): dropped. A click beside
  the line is natural, and the contour law gives the same room.
- First-found foot for a pick between two places: dropped. The pick does not
  name a place, and the refusal says so.
- The viewport pick on the Trace page: not in this slice (item 8).
- A row in the `camcraft-mcp` skill: not written here. It is a process file.

**Cost to change later.**
Low. The planner is one file with no state (`trace_picks.rs`). A later slice
(the Engrave, the sketch strokes) can call it or add to it. A file that holds
a Trace pick from this version stays readable: the `picks` field is the
shared one of #3339.
