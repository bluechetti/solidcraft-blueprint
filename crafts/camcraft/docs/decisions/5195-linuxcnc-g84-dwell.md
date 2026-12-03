## #5195 - LinuxCNC reads P on G84 as the tap dwell, with its own dialect

**What was decided.** `camcraft-gcode` gets a new constructor
`Dialect::linuxcnc()`. It is `Dialect::rs274()` with `tap_dwell: true` and
the name `linuxcnc`. The `camcraft-sim check` reader maps the name
`linuxcnc` (the file stem of `linuxcnc.cps`, or `--dialect linuxcnc`) to
it. Before, `linuxcnc` mapped to `rs274`. `Dialect::rs274()` does not
change: it still refuses `P` on `G84`.

**Why.** The LinuxCNC G-code reference gives `G84 X- Y- Z- R- L- P- $- F-`
with "P- - Dwell time (seconds)". `linuxcnc.cps` writes the dwell of a
floating-holder tap as that `P`. The reader refused it, so CamCraft could
not read back its own LinuxCNC tap output.

`rs274` is not LinuxCNC only:

- `Dialect::default()` is `rs274()`. Each caller that uses the default
  parse options reads with it.
- The haas, grblhal, tinyg and carvera constructors start from
  `..Self::rs274()`. A `tap_dwell: true` in `rs274()` would also make those
  dialects accept `P` on `G84`.
- The parse tests use `rs274` as the strict RS-274/NGC reader
  (`cycle_rules.rs` `a_g84_with_p_is_still_refused_by_line_in_the_ngc_dialect`,
  `tormach_tap.rs` `other_dialects_still_refuse_p_on_g84`).

Thus LinuxCNC gets its own setting, as Tormach did in #5183.

**Considered and dropped.**

- `tap_dwell: true` in `rs274()`: it changes the default reader and four
  other dialects (see above).
- A `linuxcnc` dialect that also changes other LinuxCNC rules: out of
  scope. The new dialect is `rs274` plus the tap dwell, and a test pins
  that the two differ only by that flag and the name.

**Found during the work.** The reader also refuses `G92.1` and `G97` in
the preamble of `linuxcnc.cps` (line 3), so no full LinuxCNC program reads
back yet. That gap is #5214, not this fix. The read-back pin removes only
those two words from the golden and keeps the line numbers. A second pin
states the refusal of the full golden at line 3, so the fix of #5214 must
change it.

**Cost to change later.** Small. A later LinuxCNC rule goes into
`Dialect::linuxcnc()` only. The pins are
`crates/gcode/tests/parse/linuxcnc_tap.rs`,
`crates/simview/tests/check/linuxcnc_dialect.rs` and the golden
`crates/post/tests/golden/tap_dwell/linuxcnc.nc`
(`crates/post/tests/script_cycles/linuxcnc_tap_dwell.rs`).
