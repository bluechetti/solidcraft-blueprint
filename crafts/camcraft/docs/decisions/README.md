# docs/decisions - one file per PR, gathered into RECOMMENDED.md at the cut

Issue branches never edit `RECOMMENDED.md`. Every branch appending to the
end of one shared file made each merge re-conflict every other open PR
(user, 2026-11-08: "this is getting annoying"). Instead, a PR records its
decisions in its own file here:

    docs/decisions/<issue>-<slug>.md      e.g. docs/decisions/208-axis-point.md

Use the same entry format as `RECOMMENDED.md`: a `## #N - <title>` heading,
then **what was decided**, **why**, what was considered and dropped, and
what it would cost to change later. One PR, one file. A review fix on the
same PR edits that PR's file, never another PR's.

At a minor or major cut, `cargo xtask decisions --version X.Y.Z` (or its
wrappers `scripts/collect-decisions.ps1` / `.sh`) appends every file here, in issue-number
order, to `RECOMMENDED.md` under a `## vX.Y.Z` heading, then deletes those
files. This file, `README.md`, stays.

## Decision index

| Issue | Decision | File |
|---|---|---|
| #4500 | The sim replay turns the tilt chain's joint angles (r2, on main's canonical letters) | [4500-sim-joint-angles-r2.md](4500-sim-joint-angles-r2.md) |
| #3803 | The live-ai lane: ignored provider smoke tests that skip without a key or a server | [3803-live-ai-smoke.md](3803-live-ai-smoke.md) |
| #4095 | Klartext post: helix as CC + CP IPA IZ DR | [4095-klartext-helix.md](4095-klartext-helix.md) |
| #5184 | 3D Pocket keeps to its picked faces; a pick that cannot limit it is refused | [5184-pocket3d-picked-faces.md](5184-pocket3d-picked-faces.md) |
| #4627 | Separate chord tolerance from cusp height | [4627-chord-tolerance.md](4627-chord-tolerance.md) |
| #4095 | DIN/ISO post: helix as pole + G12/G13 G91 H Z, then G01 G90 | [4095-din-iso-helix.md](4095-din-iso-helix.md) |
| #5228 | Workspace layout seam; panes draw as cards over the view ground | [5228-floating-frame.md](5228-floating-frame.md) |
| #5258 | Heidenhain posts: a verified manual tool change is machine-file data | [5258-manual-change-verified.md](5258-manual-change-verified.md) |
| #5198 | Refuse two part-in-spindle setups on one G43 H register with different stick-outs | [5198-shared-g43-h.md](5198-shared-g43-h.md) |
