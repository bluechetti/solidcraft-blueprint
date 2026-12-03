## #5214 - the G-code reader reads `G97` and `G92.1`

**What was decided**

- The reader accepts `G97` (spindle speed in RPM) in the LinuxCNC, Tormach
  and FANUC profiles. RPM is the only spindle mode in the reader, so
  `G97` changes no state.
- `G96` (constant surface speed) is refused by name with its own reason.
- `G92.1` is read where it resets the `G92` offsets. A new dialect flag,
  `Dialect::g92_1_resets_offsets`, says so. It is true for `rs274`,
  `linuxcnc`, `tormach`, `grblhal`, `tinyg` and `carvera`. It is false for
  `fanuc` and `haas`.
- The reset changes no offset state because the reader refuses `G92`.
  On Carvera, axis words on the reset block cause no move.
- The reader checks `G92.1` for conflicts with the other group 0 words it
  reads, including `G53`. It also checks for multiple spindle mode words
  on a block in profiles that accept `G97`. LinuxCNC puts these words in
  group 14.
- `G92`, `G92.2` and `G92.3` are refused by name, with a reason that names
  the `G92` offset. `G92.1` in `fanuc` and `haas` gets the same refusal.

**Why**

- `assets/posts/linuxcnc.cps` writes `G92.1` and `G97` in its safety line.
  The reader refused each LinuxCNC program at that line, so
  `camcraft-sim check` could not read the output of a shipped post.
- RS-274/NGC (NISTIR 6556) and the LinuxCNC G-code reference define `G92.1`
  as the reset of the `G92` offsets. The grblHAL post (`grblhal.cps`) can
  write the same word.
- Carvera clears the offsets on a reset block and makes no move. Passing
  its axis words to the active motion mode could give the wrong start
  position for the next move.
- The LinuxCNC G-code reference, Tormach's PathPilot Post Processor
  Guidelines and FANUC's 0i-F Machining Center System manual
  (B-64604EN-2/01, Table 2(a)) document `G97`. The NIST RS-274/NGC,
  TinyG and Haas mill code lists omit it. grblHAL documents it for lathe
  builds. The Makera code list omits `G97`.
- On a FANUC control, `G92.1` is a different word: it presets the workpiece
  coordinate system and takes axis words. To read it as "no change" there
  could hide a coordinate shift. A refusal is the safe result.
- The Haas mill G-code list has no `G92.1`. A refusal is correct there too.

**Considered and dropped**

- Accept `G92.1` in every dialect. The FANUC meaning could hide a coordinate
  shift.
- Accept `G92.1` only for LinuxCNC. RS-274/NGC and other controllers also
  use it as an offset reset.
- Accept `G97` in every dialect. Some controllers reject the word, and
  accepting it could hide a program error.
- Accept `G92.2` (suspend the offsets). No post writes it, and `G92.3`
  restores an offset that the reader cannot know. The reader refuses both.

**Cost to change later**

- A `G92` offset model would use the reset to clear the offsets it tracks.
- A lathe reader with `G96` needs a spindle mode in `ModalState`.
