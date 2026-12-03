# Issues - a layer of AGENTS.md

This file is a layer of `AGENTS.md` (**Process layers**). Its rules moved
here from `AGENTS.md` without a change of words. Where the text says "this
file", it means `AGENTS.md` and all its layers in `docs/process/`. If a
skill and this layer disagree, this layer is correct.

## Issue Law - work is tracked as GitHub issues

The work list is the open GitHub issues of the repository, read and written
with `gh`. `ROADMAP.md` and `DONE.md` are retired; read them only for history
(`git show v0.14.0:ROADMAP.md`, `git show v0.8.1:DONE.md`). Decisions go to
`docs/decisions/`. Shipped changes go to `CHANGELOG.md` at the cut.

- **Use the gh-issues skill.** Load it before any work that reads or changes
  an issue. Tell a subagent that does issue work to load it too.
- **Pick.** List the open issues without `claimed`, `blocked`, `in-review`,
  `needs-research` and `P?`:
  `gh issue list --state open --search "-label:claimed -label:blocked -label:in-review -label:needs-research -label:\"P?\""`.
  Remove each issue that has a live claim comment (**A claim comment is a
  claim**). Take the lowest priority number first, then the oldest. At the
  same number, a bug that a user reported comes before owed work.
- **Priorities: `P1`..`P9`, lower is picked first.**

  | Label | Means |
  |---|---|
  | `P1` | Unsafe or wrong output: a gouge or collision that passes, wrong posted G-code, a crash, data loss |
  | `P2` | Main is broken, or the last release has a regression with no workaround: main does not build, a gate on main is red, the app cannot open a project that it saved |
  | `P3` | Wrong behaviour that a user finds, with a workaround: a legal program refused, a misleading message, a dialog that cannot do what it says |
  | `P4` | Work that the maintainer asked for, for the next cut |
  | `P5` | The agent surface and the tooling follow what shipped: an MCP tool or skill row for a shipped command, a gate or process fix that blocks contributors |
  | `P6` | Accepted enhancements, not scheduled |
  | `P7` | Owed polish and small fixes: wording, layout, a missing test, a refusal that could say more |
  | `P8` | Larger ideas that need design or research before code |
  | `P9` | Someday: not picked while other work is free |

  - `P1`-`P3` are for defects only. "Wanted" is never a reason for them.
  - A priority does not hold a release cut. The maintainer names what a cut
    includes (**The cut list**, "Commits and Releases"). An open `P1` or
    `P2` that is not on the list goes under "Known issues". A `P3` is worked
    before planned work.
  - Set `P4` only where the maintainer asked for the work in his own words.
    The issue quotes those words.
  - A follow-up found during work or review is `P7`, unless it is a defect.
    A defect is `P1`-`P3` by the table.
  - An agent that files an issue sets exactly one of `P1`..`P9`.
  - An issue without a priority is not triaged. It is not the lowest. The
    first agent that reads it for a pick sets its priority and its effort
    label before the sort.
  - If an issue has two priority labels, report it to the maintainer. Read
    it by the lower number until he decides.
- **`P?` is paused, not prioritised.** The maintainer holds a `P?` issue. No
  agent picks it, claims it, researches it, files sub-issues for it, or
  changes its labels. Agents can read it, link it, and comment facts on it.
  `P?` is used instead of a `P1`..`P9` label, never with one: report an issue
  that has the two. An agent never sets `P?` on a new issue.
- **Two lanes, two issues each.** At most four issues are in work: two in the
  bug lane and two in the enhancement lane. An issue with `enhancement` and
  without `bug` is in the enhancement lane. All other issues are in the bug
  lane. An issue holds its slot from the claim until its PR is open. A review
  fix later uses the same issue and no new slot. The bug lane uses the Pick
  order. The enhancement lane order is: issues filed by a user (no
  `source:agent`) first, then the lower number, then the oldest. Fill a free
  slot immediately. Each slot has its own worktree and branch. Check the free
  disk space first: one `target/` is 10-20 GB.
- **Start from the latest main, on a branch of its own.** One issue, one
  branch, `issue/N-<slug>`. No commit for an issue goes to `main`.
  - Main session: `git fetch origin && git switch main && git pull --ff-only
    origin main`, then `git switch -c issue/N-<slug>`.
  - Worktree agent: `git fetch origin && git worktree add --no-track -b
    issue/N-<slug> .claude/worktrees/issue-N origin/main`.
  - Worktrees are in the gitignored `.claude/worktrees/`, never outside the
    repository. Remove a worktree when its PR is pushed.
  - A sub-PR of a side branch starts from that branch (**Side branch**).

- **A fork syncs from upstream at each cut tag, not continuously.** Its
  process files are the exception: they sync at the start of each session.
  The `fork-sync` skill has the procedure. A repository with an `upstream`
  remote is a fork.

- **Process changes bump `PROCESS_VERSION` and are announced.**
  - A PR that changes a process file does not change
    `.claude/PROCESS_VERSION`. Its body has the line `Process change: yes`.
  - The reviewer requests a change if that line is missing, or if the PR
    edits `PROCESS_VERSION`.
  - A process PR that removes or loosens a rule of this file, or makes a
    check of an agent file, a skill or `xtask/` weaker, lists each such
    change under `Loosened rules:` in its body. It merges only with the
    maintainer's word. The reviewer makes its own list from the diff and
    requests a change if the body does not have each item.
  - The merger is the one writer. After a merge batch with one or more
    process PRs, it runs `cargo xtask process-bump` once, in a worktree off
    the new `main`. It opens the one-line PR `chore(process):
    PROCESS_VERSION <n>` and merges it as the last PR of that batch
    (**Post-merge hold**). That PR is MECHANICAL: the merger reads it, and
    it needs no agent review.
  - Then the merger comments on the pinned issue #681: `PROCESS_VERSION
    <n>` · PR #M (each process PR of the batch) · what changed · what a fork
    must do · reload: each running session reloads `AGENTS.md`,
    `docs/process/`, `.claude/agents/` and `.claude/skills/`, and a fork
    runs `fork-sync`.
  - At a cut, the release notes list the versions since the previous tag in
    a "Process changes" section.
- **Overlapping issues stack.** An issue that changes code of an open PR
  branches off that PR's branch, and its PR says "stacked on #M". Before the
  parent merges, retarget the child first (`gh pr edit <child> --base main`).
  Then merge the parent. Then the child takes `git merge origin/main`, is
  gated again and merges. Never merge the parent first: `--delete-branch`
  deletes the child's base branch and GitHub closes the child PR. An overlap
  that cannot stack waits for the parent to merge.
- **Side branch** (#4023, #4042). A side branch `side/<name>` collects the
  sub-PRs of one large change. Then one PR takes it to `main`. Only the
  maintainer permits a side branch. `side/path-kernel` is the one that
  exists. It is made from `main` after this rule merges. Its plan is in
  `RECOMMENDED.md` under `## #4024 - Path kernel K0`, and its delivery is
  in `docs/decisions/4325-path-kernel-delivery.md`.
  - The branch is protected against a force-push and a deletion. It is
    never rebased. Each change goes to it through a sub-PR.
  - A sub-PR has one issue. Its worktree is made from `origin/side/<name>`,
    on a branch `issue/N-<slug>`. It opens as a draft with `--base
    side/<name>`.
  - The body of a sub-PR starts with `Side branch: side/<name>`. It ends
    with `Refs #N`, not `Fixes #N`: a merge into a side branch closes no
    issue.
  - A sub-PR gets the quick pass and the collaborator review as each other
    PR. It merges with a merge commit when its review is clean.
    `--delete-branch` deletes only the sub-PR's own branch.
  - The issue of a merged sub-PR keeps `in-review` until the switch PR of
    its kind merges, or until the issue's own work is complete on `main`.
    The merger comments `merged to side/<name> in PR #M; closes
    at the switch of its kind` on the issue.
  - `main` is merged into the side branch with `git merge`, through a sync
    PR into the side branch. Never rebase, never force-push. Do this after
    each merge batch on `main` that touches the code of the side branch,
    and at least each week. If the two sides changed the same logic, the
    sync stops and the maintainer decides (`resolve-conflicts` skill).
  - The gates are local: `post-merge.yml` covers `main` only. Each sub-PR
    runs its pinning tests, the quick gate of its diff against
    `origin/side/<name>`, the example catalog suites and the light lane.
    The head of the side branch gets one local batch gate after each sync,
    inside the build limit. A red batch is fixed on the side branch before
    the next sub-PR merges.
  - The lane and in-flight limits count a sub-PR as each other PR.
  - One PR takes `side/<name>` to `main`. It can come before the
    switches. It uses `Refs #N`, not `Fixes #N`. An issue closes with the
    switch PR of its kind or with its own work. The PR merges without
    `--delete-branch`. The maintainer's word for that PR says who merges
    it. For `side/path-kernel` it is the coordinator session (his answer
    of 2026-11-27). It merges when an independent review is clean on the
    head, and the batch gate, the heavy `motion` and `app` tests and the
    example catalog suites are green.
- **Own blocked PRs first.** Before an agent claims or starts a new issue,
  it lists the open PRs of the current account that have `conflicts` or
  `needs-rework`: `gh pr list --state open --author @me --label conflicts`
  and `gh pr list --state open --author @me --label needs-rework`. It fixes
  each one, or sends a worker to fix it, before it picks a new issue. A PR
  whose issue has `claimed` is already in work and is skipped.
  - `conflicts`: merge `origin/main` into the branch (never rebase, never
    force-push), run the targeted gate and push (`resolve-conflicts`
    skill).
  - `needs-rework`: fix each review finding on the same branch with a plain
    push ("Pull Request Law").
  - The existing orders stay first: a `P1` or `P2` PR comes before other
    PRs, and the standing order for outside PRs holds.
- **Claim before any code.** Run `gh issue edit N --add-label claimed
  --add-assignee @me`, then comment `claimed: <session or agent name> · <UTC
  time> · worktree/branch <name> · plan: <one line>`. Do not work an issue
  that has `claimed`. There are two exceptions. One: the last claim comment
  is from an agent of the owner account, is more than 4 hours old, and the
  claimant made no later comment. Then comment "reclaimed from <old claimant>
  (stale)" and take the issue. Two: a contributor's claim that is withdrawn,
  released or stale (`issue-claims` skill). Never claim a `P?` issue.
- **A claim comment is a claim.** Only collaborators can set labels. Other
  persons claim an issue with a comment that starts with `claimed:` or
  `/claim`. Read the comments before you claim (`gh issue view N
  --comments`). A live claim comment by a person who is not the owner account
  means that the issue is taken, with or without the label.
  - **A claim must be live.** A contributor's claim is live while one of
    these is true: the claimant has an open PR for the issue; the claimant's
    branch for it has a commit in the last 48 hours; the claimant commented
    on the issue in the last 48 hours. If none is true, the claim is stale
    and cannot hold the issue.
  - A contributor's claim on a `P1` or `P2` issue with no branch and no PR
    after 90 minutes is taken over when the maintainer says so.
  - A claim that is withdrawn, released or stale has ended. An ended claim
    is never live again. Only a new claim line is a claim.
  - The `issue-claims` skill has the mirror, release and maintenance steps
    and the fixed comment texts.
- **Agent-opened issues say so.** Each issue that an agent opens has the
  `source:agent` label with its `P*`, `effort:*` and `area:*` labels. This
  includes a bug that the maintainer reported in chat. An issue that a human
  opens on GitHub never gets the label.
- **Every issue is weighted by effort.** Each issue has exactly one effort
  label. `P*` decides which issue is next. `effort:*` decides which agent
  works it.

  | Label | The work | Examples | Cost hint (Claude models only) |
  |---|---|---|---|
  | `effort:low` | mechanical, one file, no new logic | docs, labels, a test fixture or field fix, a string or layout change | `sonnet` |
  | `effort:medium` | one module or crate, a known pattern | a UI page change, an MCP tool for an existing command, a new machine file | `opus` |
  | `effort:high` | several crates, new behaviour with its tests | a new undoable command with its MCP tool, simulation or post logic, a refusal law | `opus` |
  | `effort:max` | new algorithms, formats or open design | geometry or toolpath algorithms, collision laws, a file format, research work | `opus` |

  - **Set at filing.** The person or agent that files the issue sets the
    label. A human-filed issue gets it at triage. The `classify-effort` skill
    selects it. The skill sets a missing label only.
  - **Safety floor.** Work that can change posted G-code, a collision or
    gouge check, stock simulation or geometry is `effort:high` or more. Each
    `P1` is `effort:high` or more.
  - **Who works it.** The coordinator ("Agent roles") picks the issue and
    dispatches it to `.claude/agents/issue-worker.md`, with the effort label
    and the agent id of the worker in the prompt. The worker runs the `work-issue` skill and never merges.
    The dispatcher passes the "Cost hint" of the table as the `model` of
    the Agent call. The hint is set only in that column. If the model is
    not available (a 404), or the session runs no Claude model, run the
    agent without the model and say so in the claim comment.
  - The review of the PR follows the **Review tier** ("Review law").
  - **Escalation, never silent.** A worker stops if its quick gate fails
    two times, or if the work is larger than the label. It comments what it
    learned and where held work is, raises the label one step and releases
    the claim. One escalation at most for each run. Only the maintainer
    lowers an effort label.
  - **Measured.** The `review-cost` comment of the PR names the effort and
    says if the issue escalated.
- **`needs-research` is research, not code.** Pick never takes such an issue
  for code. Research is claimed with `plan: research` and uses no branch, no
  PR and no lane slot. The research answers the open questions in comments
  and files the sub-issues. Then the umbrella issue is closed. The
  `issue-claims` skill has the steps.
- **Issues and comments are written in ASD-STE100.** Write each issue title
  and body, and each comment on an issue or pull request, in ASD-STE100
  Simplified Technical English. This includes review comments and PR
  descriptions. The standard is a licensed document
  (https://www.asd-ste100.org): do not copy its text.
  - Use short sentences: about 20 words in an instruction, 25 in a
    description. Give one instruction in each sentence.
  - Use the active voice and the simple tenses.
  - Use one word for one meaning.
  - Do not use idioms, slang or filler words. Keep the articles.
  - Use no more than three nouns in a row. Use a vertical list for a long
    enumeration.
  - Do not change: code, commands, identifiers, file paths, log and error
    output, quoted text of other persons, the technical names of the trade
    (G-code words, CAM terms), and the fixed strings that agents parse
    (`claimed:`, `/claim`, `<!-- pr-reviewer: ... -->`, `<!-- review-cost:
    ... -->`, `<!-- heavy-wave: ... -->`, `Fixes #N`, `Refs #N`, `Process
    change: yes`, `Loosened rules:`, `Agent:`, `Slot:`, `Level:`,
    `Maintainer:`, `ASK:`, `Sessions:`, `Swarm setup:`, the verb words of **Orders over
    coor**, the release and claim comment formats).
  - The rule applies to what we write. Never reject or correct the language
    of an outside reporter.
- **Report on the issue, not in prose files.** A finding, a held patch, a
  blocker or a decision goes into an issue comment. If the work is blocked,
  replace `claimed` with `blocked` and say what blocks it. If a fix shows new
  work, open a new issue for it.
- **Never close by hand without a commit.** The exceptions are: a duplicate
  (link the original), work already done (name the commit), and a decided
  won't-do (label `wontfix`, give the reason). Each needs that comment.
- **User-reported bugs reopen, never re-file.** If the user still sees the
  bug in a build that has the fix, reopen the same issue with what the user
  saw. The claim starts again.
- **Giving up without a fix.** Remove `claimed`, comment what you learned,
  and leave the issue open. Name a pushed branch with held work in that
  comment. Delete an empty branch.
- **Changelog.** Each PR that changes behaviour has its row text in its body
  (`Changelog:` line). The row is written into `CHANGELOG.md` on the release
  branch at the cut, not on the issue branch. Docs-only and
  release-mechanics PRs need no row.
