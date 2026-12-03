# Release - a layer of AGENTS.md

This file is a layer of `AGENTS.md` (**Process layers**). Its rules moved
here from `AGENTS.md` without a change of words. Where the text says "this
file", it means `AGENTS.md` and all its layers in `docs/process/`. If a
skill and this layer disagree, this layer is correct.

## Commits and Releases

Format ([Conventional Commits](https://github.com/qoomon/conventional-commits)):
`<type>(<optional scope>): <subject>`. Types: `feat`, `fix`, `perf`,
`refactor`, `test`, `docs`, `build`, `ci`, `chore`. A breaking change says
so: `feat!:` / `fix!:` or a `BREAKING CHANGE:` footer (an incompatible
project-file or post-output change, a removed parameter or command). The
body of the fixing commit ends with `Fixes #N`.

**Versioning is semantic: MAJOR.MINOR.PATCH, derived from the commits.** A
cut takes the highest bump of the commits since the last tag.

| Commits since the last tag | Bump |
|---|---|
| a breaking change | MAJOR (while the major is 0: MINOR, and the release notes say "breaking" first) |
| a `feat` | MINOR |
| only `fix` / `perf` / `refactor` | no cut: ships in the next minor |
| only `docs` / `test` / `ci` / `build` / `chore` | no release |

**When to cut: only MAJOR and MINOR.** There are no patch cuts. A fix
merges to `main` when it is reviewed and gated, and ships in the next minor
or major release. Cut when merged `feat` work or gated breaking PRs wait to
ship, not on a calendar. `release.yml` builds and publishes on `vX.Y.0`
tags only.

**Fixes are tested in the background.** `post-merge.yml` runs the batch
tier on each push to `main`. A red run opens or updates the issue `main is
red (post-merge gate)`: `P2`, or `P1` when a wrong-output suite fails. The
next green run closes it. A red result does not revert the merge; the issue
is worked in the normal order. The main session does not start a gate for a
merge that the workflow covers. If the runner is down, the `gate` skill has
the local fallback: one batch gate for each merge batch, by a gate-runner
subagent, and the session does not wait for it, except under **Post-merge
hold**.

**Runner stops** (#3303). A runner stall is not a red main. The gate's
watchdog kills a step that writes no output for 15 minutes
(`CAMCRAFT_GATE_STALL_MIN`) and gives it a `STALL` row that names the step.
The step "Batch gate tier" stops at 75 minutes. Such a run opens no
`main is red` issue.
- A post-merge run with a `STALL` row or a step timeout, and no `FAIL`
  row: log it on #3303 (run, commit, runner, step) and re-run it one time.
- A second `STALL` of the same step at the same commit is a red main, not
  a runner stop: a commit that deadlocks a test stalls on each run. File it
  as a red main. Do not re-run it again.
- A gate job with no output at 50 minutes is a runner stop: cancel only
  that run and log it on #3303.
- A run that fails with no `FAIL` row and no `STALL` row is re-run one
  time.

**A cut goes PR review -> merge to main -> tag.** The `release-cut` skill
has the procedure. Its rules:

- **The cut list.** A cut does not clear all `P1` and `P2` issues. Before a
  cut starts, the maintainer decides which open issues and PRs the cut
  includes. That list is the cut list. The agent proposes it one time, in
  the question dialog: each open `P1` and `P2` and each waiting breaking PR,
  with "in" or "out" recommended. The maintainer's answer is the list.
- **The cut line.** When the list is set, it is closed. Nothing is added to
  it: not a new `P1`, not a defect that a review of a listed PR finds in
  other code, not a PR that became `merge-ready` later. Only the maintainer
  adds an item, in his own words.
  - An agent does not hold, delay or restart a cut for an item that is not
    on the list. An agent does not ask to add one. It files the issue, tells
    the maintainer in one line if it is a `P1`, and continues.
  - Each open `P1` or `P2` that is not on the list goes under "Known
    issues" in the release notes. Its fix ships in the next minor.
  - A listed item that is not ready when the others are merged is the
    maintainer's decision: wait for it, or remove it from the list. The
    agent asks one time.
  - Two things are always in a cut and need no list entry: a fix for a main
    that does not build or whose gate is red, and a fix for a failure of
    the cut's own release gate.
- From the cut line to the tag, only the items on the cut list merge to
  `main`. From step 1 of the cut to the tag, nothing else merges.
- The release tier runs on the cut runner (`cut.yml`). The tagged tree is
  exactly the gated tree.
- **Local full rerun** (#2569). After a red cut gate, the author runs the
  red steps in full, locally, in release mode: `cargo xtask gate release
  --failed gate-logs/<run>` (the logs of the red run), or `--only "<step>"`.
  They must pass before the cut gate starts again. A local run never
  replaces the cut gate.
- Cuts and tags stay with the maintainer.

**Every cut tag is published.** A cut is not complete until its tag is on
GitHub and `release.yml` has attached the artifact to a GitHub release. A
tag that is only local is an incomplete cut. Never move or push again an
existing tag. A fix after a cut merges to `main` and ships in the next
minor. At the cut, comment `shipped in vX.Y.Z` on each issue closed since
the previous tag.
