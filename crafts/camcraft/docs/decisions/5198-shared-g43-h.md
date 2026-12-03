## #5198 - Two part-in-spindle setups on one G43 H register

**Decided.** The program gate (`part_in_spindle::program_problems`, read by
the gate and by the post) refuses two part-in-spindle setups that post the
same `G43 H<n>` register with different stick-outs. One message names the
register, the two setups and their stick-outs. The pair is named one time,
from its earlier setup. The same register with the same stick-out, and two
distinct registers, stay legal.

**What the comparison reads.**
- `Holding::h_register`: the word that the post writes.
- `Holding::stick_out`: the length that the register must hold. Two
  values differ when they are more than 1e-6 mm apart; a value that is not
  a number is refused.
- Only a setup that posts the section counts: an active mill setup with at
  least one unsuppressed operation at a table station (as `shared_offset`).

**What it drops.**
- `Holding::collet_od`. The post writes no collet diameter, and the control
  holds one length for the register, not a diameter. A different diameter
  with the same stick-out gives the same Z. The diameter is for the
  collision model of the setup, which judges each setup on its own.
- The machine of the setup. The comparison is program-wide, as the
  work offset clause is; two setups on different mounts are refused too.
  That is the safe side: a split into files is not read here.

**Considered and dropped.** Refusing any shared register: it would refuse
the legal case of two setups that hold the bar the same way. Comparing the
tool or the station: the register is the stock's, not the tool's.

**Cost to change.** Reading the mount of each setup would allow the
different-machine case; a follow-up can add it with the per-mount file.
