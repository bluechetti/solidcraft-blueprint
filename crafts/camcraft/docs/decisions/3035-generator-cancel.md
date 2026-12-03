## #3035 - A cancel point inside the generators

**Decided.** A generation can now stop part-way. The stdio MCP server
(`camcraft-cli mcp`) gives each generate worker a shared cancel flag. A
`notifications/cancelled` for that request sets the flag. The job reads the
flag at these cancel points:

- the start of `run_job`, and again after its rest simulation;
- each Z level of the 3D Pocket ladder (`machining3d::ladder`), which runs
  Adaptive, Offset rings and the rest leg;
- each Z level of the waterline rings (`finishing3d::rings`), which the
  Waterline, Raster-with-waterlines, Morph and Swarf patterns use.

A set flag ends the job with the new `GenError::Cancelled`. The job emits no
path. The MCP session already drops the result of a cancelled request, so
nothing lands. The worker then ends early and frees the one-worker slot.

**Why.** Before this, a cancelled worker ran to its end (PR #3860 said so).
On the mould core of the issue, that is many minutes in which a second
generate is refused as "another generate is running".

**How.** The flag is per thread (`camcraft_motion::cancel::Scope`). No
generator signature changes. A thread without a scope (the GUI, the CLI, a
batch regenerate, every test) never cancels, so its output does not change.
The generators run single-threaded inside one job, so a per-thread flag
reaches every cancel point.

**Considered and dropped.**

- A cancel flag as a parameter of each generator. This changes dozens of
  signatures across `motion` and `app` for the same result.
- A cancel point inside the adaptive growth loop. The HSM planner turns a
  refusal into an Offset rings fallback, so a cancel there would first cut
  rings. The next ladder level catches the cancel instead. A finer point
  needs the fallback to pass `Cancelled` through; that is follow-up work.
- `GenError::Invalid("... cancelled")`. It would read as "invalid machining
  parameters". A variant of its own says what happened.

**Still open on #3035.** The run time of Rough12, Rest6 and Waterline6 on
the mould core. Cancel points in other long generators (parallel, scallop,
multi-axis) and inside one level.

**Cost to change.** Small. A new cancel point is one `cancel::check()?` line
in a loop whose error propagates.
