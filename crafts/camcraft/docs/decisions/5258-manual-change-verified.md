## #5258 - Heidenhain posts: a verified manual tool change is machine-file data

Slice 6 of #4095. Follows #4114.

**The owners' decision** (issue #4095, comment 7356656311, 2026-12-02), quoted:

> Decision (UI and post owners, 2026-12-02): the fixed installation checks become data in the machine file.
>
> - A `.mch` file states a verified manual tool change itself, for example `manual_change_verified: { m92_is_change_position: true, halts_on_m0: true }`.
> - `heidenhain.cps` and `heidenhain-klartext.cps` refuse `manual-retract-top` unless the machine file states both flags as true. The fixed `MANUAL_VERIFIED` machine, model and NC check is removed.
> - The Fehlmann Picomax 55 machine file states the two flags, so its output does not change.
> - A machine without the flags is refused by name, as today. Nothing becomes less safe.
>
> Why: the two facts are parameters of one installation, not of the control dialect (#4114). With the flags in the machine file, the remaining Klartext items can serve other installations. What was dropped: keeping one fixed machine in each post. The maintainer can change this later.

**What was decided while the work was done (unattended):**

1. **Where the field goes: `tooling.manual_change_verified`.** It is next to
   `tooling.tool_change`, which it qualifies. The script reads it as
   `machine.manualChangeVerified`, with the snake-case keys of the file (as
   `machine.controllerIdentity` keeps `nc_software`). Dropped: a top-level
   key, and a `controller` key (the facts are about the change position and
   the halt, not about the control's language).
2. **Both keys are required, and no other key is accepted.** A stated object
   with one key, a non-boolean or an extra key refuses the file at load
   (`machine file: tooling.manual_change_verified: ...`). Reason: a typing
   error must not read as "not verified" without a message. A `false` flag
   is a legal statement; the post then refuses by name.
3. **The field is not refused on a machine that states another change
   mode.** It has no effect there. Dropped: a cross-check against
   `tooling.tool_change`, because it adds a refusal with no safety gain and
   changes many existing test fixtures that switch the Picomax file to
   `changer`.
4. **DIN/ISO post:** the `MANUAL_VERIFIED` machine, model and NC comparison
   is removed. A `manual-retract-top` machine needs only the two flags. The
   dialect of the stated control still comes from the resolver (#4095), as
   before; a machine with no controller identity keeps the TNC 640 level of
   today.
5. **Klartext post:** the fixed machine model check is removed, and the
   manual quill procedure needs the two flags. The fixed `iTNC 530` NC
   `340490-03` check **stays**, with a new message ("is not a release this
   post is specced for"). Reason: the other Klartext words (`TOOL CALL`,
   `FUNCTION DWELL`, the drill cycles, the options) are still specced for
   that one release; those #4095 items are still owed. Removing the check
   would let another release post words that nobody verified. This is a
   dialect limit, not an installation limit, so it does not conflict with
   the decision. Dropped: removing the NC check now.
6. **Refusal text.** Each refusal names each missing flag by its full key
   (`tooling.manual_change_verified.halts_on_m0`), so the user knows what to
   check and state.
7. **Projects saved before this change (review of PR #5285).** A project
   file embeds its own copy of the machine (the document machine and each
   setup's own machine). An older copy has no `manual_change_verified`, so
   the two posts refuse a Picomax 55 project that posted before. Chosen:
   keep the refusal and assume no flag. The refusal tells the user to load
   the machine again from the machine library or its `.mch` file (the
   existing `LoadMachine` / `SetSetupMachine` commands, MCP `load_machine`).
   Reason: a project upgrade that sets both flags to `true` would state that
   somebody verified the installation when nobody did. Dropped: a forward
   step in the project reader that copies the flags from the library file
   when the stored machine matches the Picomax 55.

**Cost to change later:** low. The field is optional; a later decision can
add flags (a new key would need the loader's struct to grow) or move the
check into the shared engine law (`crates/post/src/post/manual_change.rs`).
