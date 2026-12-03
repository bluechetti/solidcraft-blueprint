## #5358 - Maintainer bulk merge

**The order.** The maintainer gave the order on 2026-12-03, in his session,
after he read the proposal: "Bulk merge when possible.. Post-merge can then
test bulks..". The record is the `Maintainer:` line on #681, comment
7374752489. He then ordered this process change with the words "do it".

**What was decided.**

- `AGENTS.md` "Merge law" gets one rule, **Maintainer bulk merge**. A
  `Maintainer:` line on #681 permits a bulk merge on `main`.
- In force, the line lifts three things only: the cap of four PRs in a
  batch, the rule that a PR under the safety floor merges alone, and the
  wait for a green post-merge run before the bulk and between its merges.
- The post-merge run of the last merge commit tests the bulk. A red run is
  a red main, as before.
- Each other condition stays for each PR. Outside PRs stay with the
  maintainer.
- The `merge-ready` skill cites the rule by its name and copies none of it.

**Scope of the line.** The line states its scope: one sweep, or until the
maintainer revokes it. A line without a scope counts for one sweep only.
Recommended and chosen: the sweep that the line names. Why: the line of
2026-12-03 says "For this sweep". A standing permission would lift the
batch cap for all later merges without a new look by the maintainer. The
stricter reading is the default.

**Breaking PRs are not in the bulk.** The maintainer's words are about
batches and the post-merge test. A breaking PR merges at the cut (**When
PRs merge**). That is a release rule, not a batch rule. Thus the line does
not change it.

**Dropped.**

- A standing permission without a scope: dropped, see above.
- A lift of the **Red main hold**: dropped. The maintainer's words say that
  the post-merge run tests the bulk. A red run must still stop the merges.
- A lift of the safety audit or of the maintainer's word for a safety PR:
  dropped. The words are about batching, not about the review.

**Cost to change later.** One rule in `AGENTS.md` and three cross-references
(condition 6, **Merge batches are small**, **Post-merge hold**), and two
lines of the `merge-ready` skill.
