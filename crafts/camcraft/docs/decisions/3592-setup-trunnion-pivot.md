## #3592 - Per-setup trunnion pivot and work datum

**What was decided**

- `SetupDef` has two new optional fields: `trunnion_pivot` (the AC trunnion `A` pivot, machine mm) and `work_datum` (`WorkDatum`: `c_platter`, `a_pivot`, `part_wcs`, or `machine [x, y, z]`). `None` is the default and each earlier file: the machine file's pivot, the datum on the `C` platter centre.
- One undoable command, `SetSetupTrunnion`, writes the pair. The MCP tools are `get_setup_trunnion` and `set_setup_trunnion`. `set_setup_trunnion` needs user approval in a live session, because the mount moves each posted coordinate.
- The stream uses the vocabulary of #3590 (PR #4991): `PARAM TrunnionAPivot`, `TrunnionWcsOffset`, `TrunnionWorkDatum`, each `X Y Z` in mm. This PR is stacked on #4991. The app writes the three resolved values ahead of each section of a setup that states a mount. A setup that states none gets no PARAM, and its stream does not change.
- One resolver, `post::trunnion_mount::mount_of`, gives the effective mount: the setup's pivot wins over the machine file's `A.pivot`, and the datum mode becomes machine coordinates. `app::setup_trunnion::effective` calls it for the post stream, the MCP reader and the Setup page. `machine::check_ops` reads the same records as the post, so the two get the same values.
- `mach4.cps` declares `trunnionDatum = true`. It shifts each block of a section, upright or tilted, by `(aPivot + cOffset + wcs) - workDatum`. With the datum on the `C` platter centre the shift is zero and the program is the same as before, block for block.
- Three refusals by name:
  - A section that states a mount PARAM on a script that does not declare `trunnionDatum = true` (the exception is a simultaneous section that the #3590 IK pass posts).
  - A 3+2 or simultaneous section on a non-RTCP AC trunnion when the section states no `TrunnionAPivot` and the machine file states no finite `A.pivot`. This is an engine law for each script.
  - A setup that states a mount with no machine, on a machine that is not an AC trunnion, or with no finite pivot in the setup or the machine file (the app refuses the post).
- A probing section under a work datum that is not on the part WCS is refused by name in `mach4.cps`. A probe writes work-offset values, and those would be set from the wrong point.
- Project file: a conditional version step, v89 (`TRUNNION_MOUNT_PROJECT_VERSION`). Only a file with a setup that states a mount says 89. An older reader refuses that file. A file without a mount keeps its version.

**Why**

- The machine owner mounts the trunnion at different table positions (#1958). The pivot is a fact of the job, not of the machine file.
- One vocabulary: #4991 already reads the three PARAMs in the IK pass. A second set of names for the same values would let the two readers disagree.
- An older reader that drops the two keys posts each coordinate from the wrong datum. That is wrong G-code without a message, so the file version must step.
- The datum transfer (`CreateSetup` with `datum_from`) carries the mount: the second setup uses the same clamping and the same G54.

**Considered and dropped**

- Nine scalar PARAMs (`TrunnionPivotX` ... `WorkDatumZ`) with an "all nine or none" law. This was the first draft. It was dropped for the #3590 vocabulary, where each of the three PARAMs is optional and has a default.
- A setup `wcs_offset` (part WCS from the `C` centre). That is #1970 and is not on `main`. The stream states a zero offset until a setup can state it; `part_wcs` then equals `c_platter`.
- A change to `machine::check_ops` to use the pivot in linear stroke checks. That is #1969. The values reach the checker in the records; the checker does not use them yet.
- An unconditional `PROJECT_VERSION` bump. It makes each open project PR conflict, and a file without a mount has the same shape as before.
- A fix for the Machine page layout with a long library label (the page content moves left out of the pane). It is not from this change; it gets its own issue.

**Cost to change later**

- The PARAM names are shared with #4991. A rename changes the two PRs and `docs/CNC-INTERMEDIATE.md`.
- `WorkDatum` is serialized in the project file (`snake_case`). A new mode is additive. A removed mode needs a migration.

**Review fix: one work offset has one resolved zero**

- Chosen: compare the placement and the resolved trunnion datum shift for each shared work-offset index in one file. The existing shared-word helper applies this rule to a single program and to each mount's file. An unstated mount has zero shift.
- Why: the controller holds one zero for each work offset. Two different shifts under G54 can move one setup's cuts away from their stated place. Datum transfer remains legal because it copies the mount.
- Considered and dropped: compare the raw datum mode or the absolute machine datum. Different modes can resolve to the same shift. A pivot can move with its C-platter datum and still have zero shift. Those comparisons would refuse legal programs.
- Cost to change later: a new datum mode or part offset must use the same resolved shift as the post. The one-file rule stays in the shared helper.
