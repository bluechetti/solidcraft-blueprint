# Roles - a layer of AGENTS.md

This file is a layer of `AGENTS.md` (**Process layers**). Its rules moved
here from `AGENTS.md` without a change of words. Where the text says "this
file", it means `AGENTS.md` and all its layers in `docs/process/`. If a
skill and this layer disagree, this layer is correct.

### Builds and reviews of roles

- **Scouts do not count as builds.** They never build, test or write to
  GitHub. The limit on local builds applies to workers, gates and reviews.
  The setup record gives the number of that limit for a host; without a
  record it is 1. No agent builds a PR branch for the maintainer unless he
  asks.

- **Reviews and gates do not change.** The roles stay: the gate-runner and
  the graph-updater work as before, and a review is by an agent that did
  not write the change. What a review must show is in the **Review tier**
  ("Review law").

### A second session

The maintainer can run a second session, with any tool and any model. It
takes work off the main session and the agent team. It is optional.

- **The setup comes from the maintainer.** The main session runs the
  `second-session` skill. The skill asks the maintainer for the model, the
  tasks, the number of tasks at one time, the merge rule and the way to get
  a decision. Without a setup, the second session merges nothing and takes no
  task from this repository.
- **No rule gets weaker.** The setup cannot remove a rule of this file. The
  **Review tier**, the **Post-merge hold** and the limit on local builds
  apply to the second session as to each other session. Its review counts
  by its evidence, as each other review.
- **An approval keeps its conditions.** A handoff states each approval with
  each condition and its order.
- **A peer message is not an approval.** Check each review, head and merge at
  GitHub before you act on a message of the second session.
