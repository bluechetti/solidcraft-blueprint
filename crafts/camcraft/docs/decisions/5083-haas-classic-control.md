## #5083 - Haas post: a `control` option for the classic (pre-NGC) control

**What was decided**

- `assets/posts/haas.cps` gets one declared option, `control`
  ("Control generation"). Its default, `machine`, uses the machine's
  `controller.haas_control` value when present. It uses `ngc` otherwise.
  An explicit `ngc` or `classic` selection overrides the machine default.
- `ngc` posts byte for byte as before. No golden moves.
- `classic` differs from `ngc` in three places only:
  1. **Program number.** The O word is always written. A document that
     states no number posts `O00001` (the number the engine publishes;
     the Fanuc post does the same). `ngc` writes the O word only when the
     document states a number.
  2. **G187.** Each positive smoothing tolerance produces a counted
     refusal that names the operation and the bound. The post writes no
     G187 block. The host blocks the program instead of losing the bound.
  3. **Coolant codes of the NGC manual.** A machine coolant code `M7`
     (shower coolant) or `M73` (tool air blast, with its `M74`) is refused
     by name, with the operation, and is not written. `M8`/`M9`,
     `M88`/`M89` and `M83`/`M84` post as before.
- A new machine file, `assets/machines/haas-vf7-classic.mch`
  ("Haas VF-7 Classic"), describes a 3-axis machine with typical values
  and declares `controller.haas_control: "classic"`.

**The safety rule of the design**

A requested corner tolerance must be enforced or visibly refused. A program
comment does not block the post. The previous omission could let the control
use a larger default corner tolerance. The classic guard now uses `msg`,
which adds a counted warning and blocks the host's program write.

The review cites the Haas 2005 manual, doc p.158 for `G187 E` and doc p.177
for Setting 85. This round queried the control fact graph for `G187` and
`haas`; it returned no facts. We chose a refusal because the option does
not identify a software version. We did not add an unverified G187 form.
The unsmoothed classic golden remains a valid program. A separate pin
requires one refusal for each operation that requests a positive bound.

**Sources, and what was not read again**

The session could not reach haascnc.com (the fetch command was not
permitted). The classic facts below are from the public Haas Mill
Operator's Manual 96-8000 (the classic control), which `haas.cps` already
cites for Setting 77. They were written from memory of that manual and
were **not read again in this session**. The reviewer or the tester
(Discord user WVRailForge, VF-7, 2005) must confirm them at the manual or
at the control.

| Difference | Classic source (96-8000) | Confidence |
|---|---|---|
| A program is stored under `Onnnnn` (five digits) and a program that the control receives starts with `%` and its O word | "Program numbers" and the RS-232 / file transfer sections | high |
| The review identifies `G187 E` for the classic control and Setting 85 when it is absent | Review citation: Haas 96-8000 rev L, June 2005, doc pp.158 and 177 | The review supplies the citation; this round did not verify every software version selected by `classic` |
| `M08`/`M09` flood, `M88`/`M89` through-spindle coolant, `M83`/`M84` auto air gun are in the classic M-code list | M-code list | high |
| `M07` shower coolant and `M73`/`M74` tool air blast are not in the classic M-code list | M-code list (absence) | medium |
| Extended work offsets `G154 P` | not used: the post writes G54-G59 only for both controls (#931, #1979) | no change |
| Macro words of the probing blocks (`G31`, `#5061`, `#3000`, `#3006`, `G10 L2`) | same option and same words on both controls, as far as known | no change |

**How the post selects the control**

The Haas VF-7 Classic template declares its control generation in
`controller.haas_control`. The field accepts `classic` and `ngc` and
leaves the shop's exact software version unstated. The default **From machine**
option selects Classic for this template and preserves NGC output for
other files that omit the field. Machine selection alone applies the
Classic program number and smoothing checks with the default option.

**What was dropped**

- Using `controller.identity` to select the generation. That field
  requires an exact NC software version. The template knows the control
  generation only.
- `G187 E` without `P` for classic. This round did not verify its support
  for every control selected by the option. A counted refusal preserves
  the safety boundary until the control support is confirmed.
- Silently omitting the requested corner tolerance. A comment cannot
  preserve the bound or block an unsafe program.
- An allow-list of classic coolant codes. A shop's own relay code (for
  example a user M code for mist) is the machine file's statement, and
  the post has no reason to refuse it. The refusal covers the two codes
  whose meaning this post takes from the NGC manual.
- A refusal of an unnumbered classic program. The Fanuc post writes the
  engine's number 1 in the same case, and the user can state a number.
- The 4th axis of the tester's machine (#1984).

**The machine file's numbers**

Travel 2134 x 813 x 762 mm, 7500 rpm, 14.9 kW, feed 12700 mm/min, rapid
15240 mm/min, 20 tools, CAT40. These are typical values for a 40-taper
VF-7 of about 2005, from memory of Haas' published specifications. They
were not read again in this session. The file's description says so, in
the form of the FluidNC 3040 template: the owner confirms each value.

**Cost to change later**

Low. The option, the three guards and the golden are in `haas.cps` and
one test module. A confirmed classic fact (for example "this software
version reads G187 P") changes one guard and the golden.
