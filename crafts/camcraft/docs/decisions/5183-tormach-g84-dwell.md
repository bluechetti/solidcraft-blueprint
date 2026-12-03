## #5183 - The Tormach reader reads P on G84 as the tap dwell

**What was decided.** The Tormach dialect of `camcraft-gcode` reads `P` on
`G84` as the bottom dwell, in seconds. `Dialect::tormach()` sets
`tap_dwell: true`. The post `tormach.cps` does not change: it keeps `P` on
`G84` (#4518). Thus CamCraft reads back its own Tormach tap output, and the
golden `crates/post/tests/golden/tap_dwell/tormach.nc` parses with the
Tormach dialect.

**Why.** The public documents say that PathPilot accepts `P` on `G84`:
- LinuxCNC G-code reference, section "G84 Right-hand Tapping Cycle,
  Dwell" (https://linuxcnc.org/docs/stable/html/gcode/g-code.html#gcode:g84):
  the syntax is `G84 X- Y- Z- R- L- P- $- F-`, and "P- - Dwell time
  (seconds)". PathPilot runs on LinuxCNC.
- Tormach "PathPilot Post Processor Guidelines"
  (https://knowledgebase.tormach.com/pcnc-440/pathpilot-post-processor-guidelines)
  and the Tormach `G84` page (https://tormach.com/tapping-cycle-g84): `P`
  on `G84` is an optional dwell in seconds. Without `P`, PathPilot uses its
  own dwell (about 0.5 s for each 1000 rpm).
- The decision of #4518 (`RECOMMENDED.md`, entry "#4518") used the same sources for the post.

The post and the control agree. Only the reader was wrong. A refusal in the
post would remove a word that the control accepts.

**The flag came with PR #5088.** PR #5088 (#5072) is merged
(612f4d823). The field `Dialect::tap_dwell` and the rule in `cycle.rs` came
with it. The FANUC dialect has `tap_dwell: true` from #5088. This change
only sets the flag for Tormach. All other dialects keep `tap_dwell: false`.

**What the reader does not model.** A `G84` with no `P` reads as dwell 0.
PathPilot then uses its own dwell (0.5 s for each 1000 rpm). The reader
records no dwell that the program does not state. The motion and the hole
are the same; only the time at the bottom differs. The release notes of
PathPilot v2.3.4 say that an MX mill ignores `P` for a rigid tap. The
reader keeps the stated value: the program states it, and the reader does
not know the machine model.

**Considered and dropped.**
- Refuse the dwell in `tormach.cps` and remove `P` from the golden.
  Dropped: the control accepts `P` on `G84`, so the post output is correct.
- A second, Tormach-only flag. Dropped: the brief asks to reuse the flag of
  #5088, and two flags for one rule would drift.
- Set `tap_dwell` for the RS-274 dialect too (LinuxCNC accepts `P` on
  `G84`). Dropped: the issue says that the other dialects do not change.
  RS-274/NGC (NISTIR 6556) has no `G84` dwell.

**Cost to change later.** One line in `Dialect::tormach()` and the pins in
`crates/gcode/tests/parse/tormach_tap.rs`.
