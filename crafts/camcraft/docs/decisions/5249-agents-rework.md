## #5249 - AGENTS.md: merging, review and labels for several accounts

**What was decided.** `AGENTS.md` is the hybrid of two drafts: variant B (a
restructure of "Pull Request Law" into "Open and update", "Labels", "Review
law", "Merge law", "Conflicts and refresh", and a new section "Who acts") with
four sentences of variant A and the fixes of an independent comparison. Trust
follows the evidence and the role, never the model. The rule name **Review
tier** stays (two skills cite it); it is now the evidence standard.

**Why.** On 2026-12-02 there were 419 label events in one day, six merges
during a red main, eight merges in two minutes with a breaking PR among them,
and repeated review rounds on one head. The file did not say who owns a label,
what a merger must check, or how to tell two agents of one account apart.

**The maintainer's five answers** (decided by the maintainer on
2026-12-02, relayed by the coordinator session; the main session confirms
them on the PR before it merges):

1. A review of a PR under the safety floor counts on its safety floor
   evidence, from each model. A `P1` PR still needs the maintainer's word.
   Decision (a) below changed the merge part of this answer.
2. A batch is at most four PRs. Then the merger waits for the green
   post-merge run.
3. An ASK does not set `needs-maintainer`.
4. Only a `Maintainer:` line from the account `NeoTech` is his word. A plain
   label removal is not.
5. A `feat` PR merges when it is reviewed, not at the cut, unless the
   maintainer must decide. A breaking PR stays at the cut (the conservative
   reading: his answer named `feat` only).

**The maintainer's decisions after the three reviews of PR #5253**
(decided by the maintainer on 2026-12-02, relayed by the main session; they
override earlier text):

- (a) A PR that changes stock simulation, a collision or gouge check, or
  posted G-code needs the maintainer's word to merge, `P1` or not. A `P1` PR
  also waits. The one exception is the fix of a red main: it merges on a
  counted review, and the maintainer is told in one line.
- (b) **Take over** after 24 hours stays (U1). The author is told on the PR.
- (c) A `Maintainer:` line counts when the maintainer writes it by hand, or
  when an agent of the account `NeoTech` writes it. It names the PR, the head
  and the decision. A plain label removal is not a `Maintainer:` line. The
  line is recorded on the PR, and the merger checks it against the exact
  head.
- (d) U2 and U4 are accepted as looser rules. For U4, merge loop condition 3
  also reads the label events.
- (e) The five answers stay, with the change of (a) to answer 1.

**Rules that get looser**

The maintainer confirmed these rows in
[the approval on PR #5253][5253-maintainer-decision].

| # | Rule | Consequence | Approval |
|---|---|---|---|
| L1 | A review from each model counts if it shows the evidence | A small or local model can give the review that lets a PR merge. | [Maintainer][5253-maintainer-decision] |
| L2 | The safety floor has no model floor | The review of a G-code, collision, simulation or geometry PR counts from each model, if it shows a named mutation, the catalog suites and the other rows. A different agent runs one row again before the merge (**Review audit**). A G-code, collision, gouge or simulation PR then waits for the maintainer's word (decision (a)). A PR that changes only geometry merges on the review and the audit. | [Maintainer][5253-maintainer-decision] |
| L3 | The reviews of the second session and of pool jobs count | They post counted reviews with a marker, without an approval for each model. | [Maintainer][5253-maintainer-decision] |
| L4 | A different agent of the author's account can give the independent review | The proof is the `Agent:` line, the author id in the PR body and the review slot at the broker. | [Maintainer][5253-maintainer-decision] |
| U2 | That different agent can be a subagent or a pool job of the author's side | A session can start the reviewer of its own PR. Where no broker shows the slot holder, only the self-written `Agent:` line shows the independence, so a self-review under a second name is possible and is found only by the audit. | [Maintainer][5253-maintainer-decision] |
| L5 | Class MECHANICAL keeps `merge-ready` | After a refresh with a hand edit in `Cargo.lock`, `CHANGELOG.md` and the other files of class MECHANICAL, the PR gets no new review; the merger reads that diff. | [Maintainer][5253-maintainer-decision] |
| L6 | Class DELTA gets a delta review only | After a conflict resolved by hand, only the conflict lines get a review. | [Maintainer][5253-maintainer-decision] |
| L7 | One review for each head | A second collaborator cannot start a full review of a head that has a counted review; a defect still goes in as a change request. | [Maintainer][5253-maintainer-decision] |
| L8 | Orders over coor | A typed order from the maintainer session, the coordinator, an admin session or a named peer on the same machine is followed, inside the existing rules. | [Maintainer][5253-maintainer-decision] |
| L9 | Reviews from before the `Agent:` rule keep their count | Old reviews without the line count, also on a PR of the same account. | [Maintainer][5253-maintainer-decision] |
| L14 | A `feat` PR merges when it is reviewed (answer 5) | A new feature can get to `main` between cuts; a cut ships what is on `main`. | [Maintainer][5253-maintainer-decision] |
| U1 | **Take over**: a `conflicts` or `needs-rework` PR of a different author that is idle for more than 24 hours is fixed without the maintainer's word | An agent of a different account can push to the branch of an author who is away for one day; the author is told in one PR comment before the first push, and the claim rules and the ownership guard still apply. | [Maintainer][5253-maintainer-decision] |
| U4 | `needs-maintainer` is not set again after the account `NeoTech` removed it, and an ASK does not set it | If an agent of `NeoTech` removes the label by error, no label shows the open question; the PR still does not merge, because merge loop condition 3 reads the label events and asks for the `Maintainer:` line for that head. A removal by a different account is void, and the label is set again one time. | [Maintainer][5253-maintainer-decision] |
| U5 | A change request can be withdrawn by a different agent of the reviewer's account, if that agent is independent of the PR (new in the fix commit, from review findings R1 F13 and R3 F12) | When the reviewer was a pool job that ended, its account can still withdraw a wrong blocker; an account can thus remove the `needs-rework` of its own agent, with a reason and an `Agent:` line. | [Maintainer][5253-maintainer-decision] |
| L15 | A merge that waits for the maintainer's word gets one new ASK when its head moves in class DELTA or NEW CODE (second review, B1) | The maintainer can get a second question for the same PR; without this, such a PR can never merge after a refresh with a conflict. | [Maintainer][5253-maintainer-decision] |
| L16 | A review counts by its `Agent:` line and the review owner record when the broker of the merger shows no slot holder; the `coor` and `merge-ready` skills no longer make it a pre-check (S1) | A review from a different broker, or from a session without a broker, lets a PR merge; its independence is then shown only by records that the reviewer wrote, and the audit is the check. | [Maintainer][5253-maintainer-decision] |
| L17 | An agent that reads an open change request of a collaborator on a head can remove `merge-ready` (S12) | The merger can remove a `merge-ready` of a different account when a change request is open, with one comment; the label then follows **An open change request wins** without a wait for the setter. | [Maintainer][5253-maintainer-decision] |
| L18 | A person who reviews by hand writes `Agent: human · <account>` (S16) | A hand-written review of a collaborator counts with the same evidence rows; nothing proves that a person wrote it. | [Maintainer][5253-maintainer-decision] |
| L19 | The red main hold counts only an issue with `source:agent` or from a collaborator account, with the link to the post-merge run (S6) | An issue of an outside account with the title `main is red` stops no merge; if the report of a real red main has no run link, the merger does not hold on it until the link is added. | [Maintainer][5253-maintainer-decision] |
| L20 | The startup ASK has one repeat after 10 minutes and then one comment on #681, and it can go to `all` (decision (k)) | A new session can send the maintainer two lines and one issue comment for one question; each other ASK still has no repeat. | [Maintainer][5253-maintainer-decision] |
| L21 | The roster record (`Swarm setup:`) and the agent ids are written to GitHub; the `second-session` skill no longer keeps each setup answer off GitHub (decision (j)) | Each person who can read the repository can see which agent id has which role and what the swarm works on; secrets, paths, personal names and machine details stay out. | [Maintainer][5253-maintainer-decision] |
| L22 | The `coor` skill no longer sends `ASK: test` and no longer waits for `got it` before work (decision (l)) | A broken way to the maintainer session is found only at the first real ASK, not at the start; a session with a role in the record starts work without a wait. | [Maintainer][5253-maintainer-decision] |
| L23 | A `P1` PR with two counted reviews on its head gets no **Review audit** (decision (4k)) | No third agent runs a row again for such a PR; a defect that the two reviews missed is found only by the maintainer, who still gives his word for each `P1` PR. | [Maintainer][5253-maintainer-decision] |
| L24 | The `PR-reviewer` agent is the reviewer when no second session takes reviews, and its review with the rows of its level counts (decision (4m)) | The older standing order "no `PR-reviewer` as a fallback; it gives a pre-check only" ends; a PR can merge on a review of that agent, at the cost hint of its agent file. | [Maintainer][5253-maintainer-decision] |
| L25 | Only a `BLOCKER` holds a merge; a review with only `SHOULD-FIX` or `NIT` findings is a clean review, and the merger resolves each thread that is not a `BLOCKER` thread before the merge (decision (4p)) | A PR can merge with open `SHOULD-FIX` findings; they are not fixed unless the author or a follow-up issue takes them. | [Maintainer][5253-maintainer-decision] |
| L26 | The default limits of the review slots (two for the channel, one for each host) are gone from `AGENTS.md`; the limits of the broker apply (found by the final review, S7) | A broker admin can permit more reviews at one time than two for the channel or one for each host; the limit on local builds still applies. | [Maintainer][5253-maintainer-decision] |
| L27 | A `HOLD` ends after 4 hours with no action of its sender (found by the final review, S7) | A hold that its sender forgot ends alone, and merges or work start again without a `GO`; a sender that wants a longer hold sends it again. | [Maintainer][5253-maintainer-decision] |

[5253-maintainer-decision]: https://github.com/NeoTech/Camcraft/pull/5253#issuecomment-7359390845

**The maintainer's decisions after the second review of PR #5253**
(decided by the maintainer on 2026-12-02, relayed by the main session):

- (f) A safety PR is read from the diff, by the merger: a diff that touches
  `crates/motion`, `crates/pathkernel`, `crates/sim`, `crates/post` or
  `crates/gcode` (the G-code reader; `crates/post` is the writer) waits for
  his word. The PR body and a label do not decide it. A `P1` PR also waits:
  the merger reads the `P1` label of the issue at GitHub, and the diff.
- (g) The red main hold counts only an issue with `source:agent` or opened
  by a collaborator account, with the post-merge run link in the body.
- (h) An order of a peer over coor counts only when the setup record names
  the peer. A second broker does not make a second merger of `main`: the
  merger of `main` is the one that the setup record names.

**The maintainer's orders for fixer round 3** (decided by the maintainer
on 2026-12-02, relayed by the main session):

- (i) The safety paths. A PR is a safety PR, and waits for his word, when
  its diff touches `crates/motion`, `crates/pathkernel`, `crates/sim`,
  `crates/post`, `crates/gcode`, and now also `crates/cl` or
  `assets/posts/`, or a collision or gouge check in each other crate. The
  merger runs two tests, the paths first: `gh pr diff <M> --name-only |
  grep -E '^(crates/(motion|pathkernel|sim|post|gcode|cl)/|assets/posts/)'`,
  then `gh pr diff <M> | grep -iE '^(\+|-|@@).*(collision|collid|gouge)'`.
  In doubt it is a safety PR. This is stricter than decision (f).
  Consequence: more PRs wait for the maintainer. The second test also
  hits a comment, a string, a test name or a UI text with one of the three
  words (about 115 of 746 source files of `crates/app` and 59 of 794 of
  `crates/ui` have one), so some PRs that change no check wait too. The
  words `collision`, `collid` and `gouge` are the fixer's reading of "the
  check functions named in the safety-floor text"; a check with a name
  without these words (for example a holder clearance test) is found only
  by the path test or by the doubt rule.
- (j) The rule **Startup** and the `agent-startup` skill: each agent runs
  the eleven start steps; the first session that the user talks to asks
  the roster questions and records the answers as a `Swarm setup:` comment
  on the issue "Second session setup". The role table has the rows
  "Reviewer" and "Idle". Consequence: the maintainer answers one question
  for each session and one for the overall work at the start of a swarm,
  and no session takes a role without the record.
- (k) The startup ASK. A session that finds no setup or roster record, no
  role for itself, or no maintainer session sends one `coor` line: `ASK:
  new session <agent id>, role <role it can take>, capacity <declared>:
  instructions and focus?`, to the maintainer session, or to `all` when
  GitHub shows no id. Until the answer it does read-only work and its own
  blocked PRs only. After 10 minutes it repeats the line one time; after
  the second silence it posts one comment on #681. Consequence: a new
  session without a role makes no claim and no merge, possibly for hours,
  until the maintainer or a verified sender answers.
- (l) The `coor` skill uses the ASK line form only: no `ASK: test`, no
  wait for `got it`. Consequence: see L22.

**The maintainer's decisions for fixer round 4** (decided by the
maintainer on 2026-12-02, relayed by the main session, after the third
review of PR #5253; the letters have the prefix 4 because (j), (k) and (l)
are in use above):

- (4j) A PR under the safety floor that does not wait for his word (a
  geometry-only PR, the fix of a red main) gets its **Review audit** from
  an agent of a different account when one is active, and from the same
  account only when no other account is active. Consequence: such a merge
  waits for a session of a second account when the roster names one. This
  is stricter than U2.
- (4k) A `P1` PR with two counted reviews needs no further audit.
  Consequence: see L23.
- (4l) The number of the limit on local builds has one home: the setup
  record gives it, and without a record it is 1. The fixed "3 local builds
  at `-j 6`" is removed from `start-orchestrator`. Consequence: a host
  without a setup record runs one build at a time until the maintainer
  records a number.
- (4m) When no second session reviews, the `PR-reviewer` agent is the
  reviewer, and its review with the evidence rows of its level counts.
  This replaces the older standing order. Consequence: see L24.
- (4n) The main session takes the lease `coordinator:main` for its
  coordinator and announces it with a `LEASE coordinator:main` line. The
  coordinator is verified by that lease and the `Sessions:` comment on
  #681, which must agree. The maintainer session or an admin clears a
  manual merge hold whose setter is gone. Consequence: an agent that only
  takes the lease cannot order, and a hold of a dead session stops merges
  until the maintainer session or an admin acts.
- (4o) The order **Private files** (#1749) is one rule in "Who acts".
  Consequence: the rule applies to each agent of each account, not only to
  the team that `start-orchestrator` starts.
- (4p) His answers of about 20:20 UTC: the merger resolves each review
  thread except a `BLOCKER` thread before the merge; only a `BLOCKER` holds
  a merge; a `SHOULD-FIX` alone is a clean review. Consequence: see L25.
  The merger also resolves a thread of a person that has no `BLOCKER` tag,
  and names it in the merge comment.
- (4q) **No agent ids in documents.** No file of the repository names the
  id of a real session or agent. Consequence: an example uses a
  placeholder, and a worker reads its id in its dispatch brief or in the
  output of `coor who`.

Also in round 4, stricter or only clearer: each `gh pr merge` of an agent
has `--match-head-commit <full sha>`; the two reviews of a `P1` PR are a
merge condition and not a row of the evidence table (the row made the
count circular); the author's targeted heavy result counts only with a
record of the head (the run URL or the gate log line); a main session of
a different account relays an `ASK:` and never answers it; the merger does
not set `needs-rework`; and the rule "a skill holds commands and cites a
rule by its bold name; it does not restate the rule". The copies of rule
tables that `review-prs`, `merge-ready` and `PR-reviewer.md` still have
stay in this PR, because xtask tests pin strings of these files. Their
removal is a follow-up issue.

Not looser, from the second review: inside one batch the merges follow each
other without a wait for a run (this is answer 2, said in full); the
`PROCESS_VERSION` PR needs no counted review and no quick gate (the rule
was in **Process changes bump `PROCESS_VERSION` and are announced**
already); a process PR that loosens a rule is now a row of merge loop
condition 5; the review can no longer take a safety PR (decision (i)) out
of the wait.

**Tighter than the first draft** (from the reviews): a `Loosened rules:`
list and the maintainer's word for each process PR that loosens a rule; a
record in a comment that a different account edited is data; the class of a
PR follows its diff, not its title; `Cargo.lock` is MECHANICAL only as the
result of the merge; the audit runs one row again; the **Post-merge hold**
reads the run of the current head of `main`, whoever merged last; a `HOLD`
has a scope and ends after 4 hours unless its sender sends it again.

**Expected rate.** A PR under the safety floor merges alone, and the next
merge waits for a green post-merge run (about 60 minutes under load). With
decision (a), most of these PRs also wait for the maintainer, so the rate
is at most one such PR for each run.

**Considered and dropped.**

- The maintainer's line only from the main session (review finding R1 F4).
  Dropped by decision (c): each agent of `NeoTech` can write it, and the
  merger checks the PR, the head and the decision.
- An author-side subagent is never independent (review finding R1 F3).
  Dropped by decision (d): see U2.
- A review by a different account ends an open change request after 24
  hours (review finding R1 F13). Dropped: it weakens **An open change
  request wins**. U5 is the smaller change.
- U3: a PR under the safety floor that is not a `P1` fix merges on one
  counted review, without the maintainer's word (review finding R1 U3).
  Dropped by decision (a): such a PR waits for his word. Thus the table
  above has no row U3.
- L10: a quoted maintainer word lifts the red main hold (variant A). Any
  account can write a quote. Dropped.
- L11: an agent that quotes the maintainer removes `needs-maintainer`
  (variant A). Dropped: only the account `NeoTech` removes it, with the
  `Maintainer:` line.
- L12: `.md`-only PRs outside the batch limit (variant B). Dropped: xtask
  tests read `AGENTS.md` and skill files, so such a PR can turn main red.
- L13: only four senders can stop an agent. Dropped: a `HOLD` or `FREEZE`
  from each verified sender stops the action.
- The model in the `Agent:` line (variant A). Dropped: it puts the model back
  into each record.
- The "Model" column of the role table. Replaced by one cost hint sentence:
  a cheaper Claude model for the smaller effort is a cost choice, never a
  trust rule.

**Standing orders that now have a home in the file** (from
`start-orchestrator`): before and after screenshots in a UI PR; no build of
a PR branch for the maintainer unless he asks; **Take over** after 24 hours;
the 90-minute claim on a `P1` or `P2` issue; **Private files** (#1749,
decision (4o)).

**Skills in the same PR.** The branches `issue/5249-skills-s1`,
`issue/5249-skills-s2` and `issue/5249-startup` (the new `agent-startup`
skill) are merged into this PR: one `issue-worker` agent
file, a short `start-orchestrator`, and the `coor`, `second-session`,
`review-prs`, `merge-ready`, `takeover`, `resolve-conflicts` and
`self-assess-compute` skills follow the new rules.

**Cost to change later.** The skills and agent files cite these rules. A change of a rule name or of the `Agent:` line format
needs a search in `.claude/` and `xtask/`. The broker does not enforce the
red main hold, the batch limit or the post-merge hold; the merger does.

**New hard rule: No self-made rules** (maintainer's order, 2026-12-02). An
agent follows `AGENTS.md` and the orders of verified senders over coor. It
does not change a skill or an agent file on its own, and it does not make up
a rule. If a rule is missing, wrong or in the way, it sends one `ASK:` to the
maintainer session and takes the stricter reading. A change of a process file
comes only from the maintainer's order, in a PR with `Process change: yes`,
reviewed by a different agent. This makes the file stricter. Consequence:
agents stop small self-help edits of skills (for example a fix of a stale
line); such a fix now waits for the maintainer's order.

**Reviews give inline comments on the lines** (maintainer's order,
2026-12-02: "mark lines and add the comments to the lines specifically, so
that human reviewers see what the agents found"). A review is one GitHub
review with the event `COMMENT`: a short overall body (marker, `Agent:`
line, level, verdict, evidence table) and one inline comment for each
finding, with a tag `BLOCKER`, `SHOULD-FIX` or `NIT`, the reason, the fix
and a suggestion block where the fix is a small replacement. At most two
`checked:` comments mark good things. This is a form rule. It loosens
nothing: the marker, the evidence of the **Review tier**, the change request
of **An open change request wins** and the label owners stay as they are.
Dropped: one long review comment (a human does not see the finding next to
the code); the GitHub states `APPROVE` and `REQUEST_CHANGES` (the reviewer
never uses them). Consequence: each inline comment is a review conversation,
and `main` requires resolved conversations. Thus the reviewer keeps the
thread of a `BLOCKER` open, and the merger resolves the other threads
immediately before the merge (`PR-reviewer` step 7d, `merge-ready` step 4).
The maintainer confirmed it (decision (4p)): the merger resolves each
thread except a `BLOCKER` thread, only a `BLOCKER` holds a merge, and a
`SHOULD-FIX` alone is a clean review.
