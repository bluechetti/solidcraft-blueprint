## #5359 - AGENTS.md is a core file with layers in docs/process/

**The order.** The maintainer ordered this change on 2026-12-03, in his
session, after he read the proposal: "do it".

**What was decided.** `AGENTS.md` keeps the rules that each agent needs at
each start. The other rules moved, without a change of words, into eight
layers in `docs/process/`:

| Layer | Holds |
|---|---|
| `issues.md` | Issue Law (without three bullets that stay in the core) |
| `pull-requests.md` | Pull Request Law: "Open and update", "Labels" |
| `review.md` | "Review law", **Each record names its agent** |
| `merge.md` | "Merge law", "Conflicts and refresh", **Contributor Trust** |
| `code.md` | Everything Is a Command, Assets, Dependencies, Code shape, Knowledge Graph |
| `testing.md` | Testing |
| `release.md` | Commits and Releases |
| `roles.md` | "A second session", **Scouts do not count as builds**, **Reviews and gates do not change** |

The core keeps: What This Is, the goal, the hard rule (**No self-made
rules**), "How to read this file", the Autonomous Work Law with the role
table, the essentials of "Who acts" (**Startup**, **Orders over coor**, **The
maintainer's word**, **ASK, one time, without a stop**), a new section "Hard
prohibitions" with three moved bullets (**`main` is protected on GitHub**,
**Never force-push**, **A worktree agent never touches the main checkout's
HEAD or tree**) and **Process files**, the Clean-Room Protocol, the Prime
Directive, and the new rule **Process layers** with the index.

**Design.**

- One place for each rule. A layer states that it is a layer, and that
  "this file" in it means `AGENTS.md` with all its layers. Thus no moved
  sentence needed new words.
- Each skill and each task agent file has one `Read first:` line that names
  its layers. A skill does not copy a rule.
- `docs/process/` is a process file. The xtask test
  `xtask/tests/process_layers.rs` keeps the list of `AGENTS.md` and its own
  list the same.
- The same test checks that each bold rule name that a skill or an agent
  file cites after `AGENTS.md` exists in the core or a layer, and that no
  rule name is defined two times.

**Verification of the move.** A line-multiset comparison of the old
`AGENTS.md` against the new core plus all layers: no old line is lost. The
added lines are the headings, the layer notes, the rule **Process layers**
and its index. Two lines changed on purpose: **Process files** names
`docs/process/`, and the `PROCESS_VERSION` announcement names
`docs/process/` in the reload list.

**Dropped.**

- A rewrite of the rules into shorter text: dropped. The order was to move
  text, not to change it. A rewrite needs a review of each rule.
- Layers per role (merger, reviewer, worker): dropped. Several roles use
  the same rules. Layers per task keep each rule in one place.
- The copied tables of #5276 stay in the skills. That issue removes them
  separately, with its pinned strings.

**Cost to change later.** The layers are plain text. A rule can move
between the core and a layer in one PR. The test pins the index, the
`Read first:` lines and the process-file list.
