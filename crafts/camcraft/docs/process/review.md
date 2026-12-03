# Review - a layer of AGENTS.md

This file is a layer of `AGENTS.md` (**Process layers**). Its rules moved
here from `AGENTS.md` without a change of words. Where the text says "this
file", it means `AGENTS.md` and all its layers in `docs/process/`. If a
skill and this layer disagree, this layer is correct.

### Review law

- **Only collaborators' reviews count.** A collaborator is an account with
  write access to `NeoTech/Camcraft`: `gh api
  repos/NeoTech/Camcraft/collaborators --jq '.[] | select(.permissions.push)
  | .login'`. A review is a counted review when each of these is true. If
  one is not, it is a pre-check: a plain comment that sets no label and
  permits no merge.
  1. A collaborator posted it. A `<!-- pr-reviewer: ... -->`, `<!--
     review-cost: ... -->` or `<!-- heavy-wave: ... -->` marker counts only
     in a review or comment by a collaborator, and `merge-ready` counts only
     when a collaborator set it. A contributor's pre-check has no marker.
  2. Its first line is `<!-- pr-reviewer: <full head sha> -->`, and that
     head is the current head, or the commits after it are class SAME or
     MECHANICAL (**A clean merge of main keeps its review**).
  3. The review is by an agent that did not write the change, also on a
     collaborator's own PR. Its `Agent:` line shows this (**Each record
     names its agent**).
  4. It shows the evidence of its level (**Review tier**).
- **An open change request wins.** This is the one rule for `merge-ready`
  against `needs-rework`. The two labels exclude each other: a PR never has
  both (#3382).
  - A change request is a review or a plain comment of a collaborator
    that names one or more blockers on a head, with the marker of that
    head, the `Agent:` line and the evidence of each blocker. A GitHub
    `CHANGES_REQUESTED` review is not necessary.
  - A review that requests changes on a head, with its evidence, stays
    open. Its reviewer sets `needs-rework` and removes `merge-ready` in the
    same step, one time, with one comment for the collaborator who set
    `merge-ready`. No ASK is necessary.
  - A `merge-ready` label or a "ready" review from a different collaborator
    on the same head does not override the request.
  - The request ends when a new head gets a clean counted review, or when
    it is withdrawn in a comment, as the "Removed by" column of "Labels"
    says. The agent that then sets `merge-ready` removes `needs-rework` in
    the same step, with one comment that says why.
  - `/merge-ready` never offers a PR that has `needs-rework`.
  - The first `needs-rework` comment names the class of each finding and
    asks for one rule that closes the whole class (an allow-list, a guard
    on the whole input). A fix of the one case brings the next round for the
    next case.
- **Review tier** (the evidence standard). A review counts by its
  evidence and by the independence of its agent. The vendor and the model
  of the agent never decide it: a review with the evidence counts, and a
  review without it does not. The evidence has two levels. The review shows
  each row of its level, on the exact head.

  | Evidence | Normal | Safety floor (**Safety floor**: posted G-code, a collision or gouge check, stock simulation, geometry; and each `P1` PR) |
  |---|---|---|
  | The marker with the full head, and the `Agent:` line | yes | yes |
  | A table of the commands that ran, each with its result | the pinning tests; the touched test binaries (the quick plan); the light lane; the example catalog suites where a post or a toolpath changed | the same, and the example catalog suites in each case |
  | What the reviewer read | the diff and the code that it judges | the same, and each refusal or check that the diff can reach, by name |
  | A named mutation or probe | not necessary | one or more: the reviewer breaks the changed safety logic, or gives it a bad input, and shows that a named test goes red or that the code refuses. The review names the mutation and removes it |
  | The targeted heavy step | not necessary | green on the head, where "Heavy lanes at review" gives the PR one (a `P1` PR) |

  "Not run" is never a pass for a row of the level. The safety floor level
  always asks for more evidence than the normal level, from each model.
  A `P1` PR needs two counted reviews by different agents on the same head
  at the merge (merge loop condition 4). Each of the two counts on its own
  rows.
  - A `P1` PR is a PR that GitHub links to a `P1` issue
    (`closingIssuesReferences`), or whose body or commits have `Fixes #N`
    or `Refs #N` of an issue that has `P1`, or had it when the PR opened
    (the label events show this). The merger reads the issue and its label
    events at GitHub. The PR body and a label of the PR do not decide it.
    While a PR for the issue is open, only the maintainer lowers its
    priority from `P1`. This file uses that one term.
  - **The class follows the diff**, not the title. The review states its
    level. A diff that touches
    `crates/{motion,pathkernel,sim,post,cl,geometry}/src` or `assets/posts/`
    is under the safety floor, unless the review says why not, by file. A
    diff that changes a golden `.cnc` or `.cl` output or the project-file
    schema is breaking, unless the review says why not. The merger reads
    `gh pr diff <M> --name-only` for merge loop conditions 4 and 5. In
    doubt, take the higher class. A PR with a hit in one of the two tests
    of **A safety PR is read from the diff** has the level safety floor.
    The review cannot say why not for it.
  - **A safety PR is read from the diff.** For merge loop condition 5, the
    merger runs two tests on the diff, in this order. A PR with a hit in
    one of the two is a safety PR: it waits for the maintainer's word.
    1. The paths:
       `gh pr diff <M> --name-only | grep -E '^(crates/(motion|pathkernel|sim|post|gcode|cl)/|assets/posts/)'`.
       `crates/gcode` is the G-code reader. `crates/post` and the post
       scripts in `assets/posts/` are the G-code writer. `crates/cl` is
       the cutter location data that the post reads.
    2. The check identifiers, for a collision or gouge check in each other
       crate:
       `gh pr diff <M> | grep -iE '^(\+|-|@@).*(collision|collid|gouge)'`.
       The three words are the names of the checks of **Safety floor**.
       The test reads each changed line, each file name and the function
       name in each hunk header.
    - A hit in a comment, a string or a test counts. If a command fails,
      or the merger is in doubt, the PR is a safety PR.
    - The merger reads the diff itself, not a report of the author. The
      PR body, the title, a label and the level that a review states do
      not take a PR out of this group.
    - A diff that touches `crates/geometry/src` and has no hit in the two
      tests does not wait for the maintainer.
  - A review posted before the merge of PR #5253 counts by the rules of its
    day. The merger that finds a later review without a row of its level
    posts one comment that names the row. The reviewer's account adds the
    row or removes `merge-ready`.
- **Review audit.** Quality is checked by audit, not by a model name. For
  each merge batch the merger gives one counted review of the batch to a
  different agent. That agent reads the review against the standard and
  runs one row of its table again: a pinning test, and on the safety floor
  the named mutation. It posts its own table.
  - The audit does not hold a batch of the normal level. For a PR under the
    safety floor the audit comes before the merge, and before the
    maintainer gets the question.
  - A PR under the safety floor that does not wait for the maintainer's
    word (a geometry-only PR, the fix of a red main) gets its audit from an
    agent of a different account when one is active: the roster record
    names a session of it. An agent of the same account does the audit only
    when no other account is active, and its table says so.
  - A `P1` PR with two counted reviews on its head needs no audit: the
    second review is the check.
  - A review that fails the audit is a pre-check from that moment. This
    needs no decision of the maintainer.
  - When a counted review fails an audit, or missed a defect that a
    different review found on the same head (the example: #5240 of
    2026-12-02), the finder sends one note to the maintainer session. The
    note has the review links, the agent id, the account and the setup of
    the agent (its agent file or its pool setup). The maintainer decides if
    the other reviews of that setup still count. Until he decides, they
    count.
- **One review for each head.** A head that has a counted review gets no
  second review round. Before a reviewer starts, it reads the PR at GitHub.
  If a counted review is on the current head, or on a head that the current
  head follows in class SAME or MECHANICAL, it stops and releases its slot.
  - A review slot is for one PR: a reviewer does not start while a
    different agent holds a slot of that PR. Immediately before it posts,
    the reviewer reads the PR again. If a counted review is now on the
    head, it posts only its blockers as a change request, or nothing.
  - The exceptions: the second review of a `P1` PR (**Review tier**), a
    **Review audit**, a review of a head under the safety floor by a
    different account, and a review that the maintainer asks for.
  - This rule hides no defect. An agent that finds a blocker on a reviewed
    head posts a change request with the evidence (**An open change request
    wins**).
  - A later head is a new head. The reviewer of its clean counted review
    can be a different agent from the one that posted a `BLOCKER`, and it
    resolves the `BLOCKER` threads of the earlier heads (**Outside PRs are
    reviewed with `/review-prs`**).
- **A clean merge of main keeps its review.** `cargo xtask merge-plan
  --delta <PR> --reviewed <sha>` classifies the commits after the reviewed
  head.

  | Class | Means | Result |
  |---|---|---|
  | SAME | only merges of `main` with an empty `git show --remerge-diff` | the review is valid; the label stays, and an agent that finds it gone sets it again ("Labels", "Set by"); no new review |
  | MECHANICAL | hand edits only in `.claude/PROCESS_VERSION`, `CHANGELOG.md`, `RECOMMENDED.md`, `Cargo.lock`, snapshot PNGs taken from main | the review is valid; the label stays; the merger reads the diff |
  | DELTA | a conflict resolved by hand | a delta review of the remerge-diff, and no new review of the remainder |
  | NEW CODE | new commits | a review of those commits |

  - `Cargo.lock` is MECHANICAL only when its diff is the result of the
    merge of `main`: it has no package, source or checksum that is on
    neither side. Each other change of it is NEW CODE, and a new package is
    `needs-maintainer`.
  - A delta review is a counted review of its level: the marker of the new
    head, the `Agent:` line, and the pinning tests on the new head. On a PR
    under the safety floor it shows the mutation again if the hunk is in
    the changed safety logic.
- **Outside PRs are reviewed with `/review-prs`.** The `PR-reviewer` agent
  reviews one PR for each run. It trial-merges the PR with main, builds it,
  runs the touched suites and clippy, and checks this file. It posts a plain
  review comment whose first line is `<!-- pr-reviewer: <head sha> -->`, and
  it sets the review label. A review gives each finding as an inline comment
  on its lines of the head, with a short overall body. It never approves,
  never uses the GitHub review states `APPROVE` or `REQUEST_CHANGES`, never
  merges and never pushes.
  - When no second session takes reviews, the `PR-reviewer` agent is the
    reviewer of each PR. Its review with the evidence rows of its level is
    a counted review, as each other review (**Review tier**).
  - Each inline comment has one tag: `BLOCKER`, `SHOULD-FIX` or `NIT`. Only
    a `BLOCKER` is a change request and holds a merge. A review whose
    findings are only `SHOULD-FIX` or `NIT` is a clean review. The reviewer
    keeps the thread of a `BLOCKER` open while its change request is open.
    When the request ends (**An open change request wins**), the reviewer
    who posts the clean counted review of the later head, or the merger,
    resolves the thread with one reply that names that review. The merger
    resolves each other review thread immediately before the merge.
  - The maintainer approves and merges by hand the PR of an account that is
    not a collaborator.
  - The rules in force are those of the base branch. A reviewer never loads
    `AGENTS.md`, an agent file or a skill from a PR head. An outside PR that
    changes a process file (**Process files**) is read and not built:
    `needs-maintainer`.
  - A collaborator's PR is handled as our own: reviewed here when it is
    ready, then merged under "Merge law".
  - **Review slots.** With the queue (`coor queue review list` answers;
    `coor` skill, "Review and merge queues"), reviews can run at the same
    time: one for each review slot, bound to one PR and its full head. The
    limits are the limits of the broker (`coor queue review list` shows
    them), and only a broker admin changes them. A reviewer checks its slot
    immediately before it posts. Without a live slot, it does not post.
    Without the queue, never two PR reviews at once: one PR for each
    `/review-prs` run, under the lock `.claude/pr-review.lock` and the
    `coor` lease `review`. The limit on local builds applies in the two
    cases.

### Records of agents

- **Each record names its agent.** An agent writes the line `Agent: <agent id>
  · <account>` in each review, takeover record and merge comment, and in
  each comment that removes a label of a different account. The id is the
  `coor` agent id, or a name that stays the same for the life of the session
  or pool job. Where `coor` runs, it is the broker id that `coor who`
  prints. A subagent without `coor` takes the id that its dispatch brief
  names: the dispatcher names one id for each worker and each reviewer. The
  line names no model: the model does not decide if a record counts. A claim comment
  names its agent in its own fixed format. The PR body names the author
  agent with the same line.
  - Two records are from different agents when their agent ids differ.
    The account does not decide this: a pool job or a subagent of the
    author's account can give the independent review.
  - An agent is independent of a PR when it wrote no commit of the PR,
    resolved no conflict of it by hand, and did not get the author's verdict
    as its input. The brief of a review agent names the PR and the head. It
    has no verdict.
  - The account in the line is the account that GitHub shows for the
    record. If the two differ, the record does not count.
  - A review without the line does not count. On a PR of the same account
    it is read as the author's own. A review posted before the merge of
    PR #5253 counts by the rules of its day.
  - A person who reviews by hand writes `Agent: human · <account>`. The
    same evidence rules apply.
  - Where the broker of the merger shows one or more holders of a review
    slot of that PR and head (`coor` skill, "Who held the review slot"),
    the merger checks them (**Review slots**). If none of them is the agent
    id of the review, the review is a pre-check. For a subagent without
    `coor`, the slot holder is the session that dispatched it, and the
    review owner record on the PR names the two ids. If the broker shows no
    holder (a reviewer on a different broker or without a broker), the
    `Agent:` line and the review owner record on the PR decide.
