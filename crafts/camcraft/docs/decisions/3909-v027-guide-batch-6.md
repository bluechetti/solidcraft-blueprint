## #3909 - v0.27 guide batch 6 takes the three items disjoint from open PR #5316

- **What was decided:** Batch 6 documents `#3857`, `#3887` and `#3905` in `site/content/guide/operations/operations-3d.md` and `site/content/guide/automate/cli.md`, leaving the eight remaining `#3909` items (`#3837`, `#3855`, `#3858`, `#3860`, `#3862`, `#3872`, `#3875`, `#3890`) for batch 7.
- **Why:** Batch 5 (PR #5316) is open in review and edits `operations-2d.md`, `mcp.md`, `refusals.md` and `troubleshooting.md`. All eight deferred items edit those same pages, while `#3857`, `#3887` and `#3905` live cleanly in `operations-3d.md` and `cli.md` with zero file overlap against PR #5316. Splitting them lets batch 6 land independently and keeps batch 7 at the standard eight-item batch size once PR #5316 merges.
- **What was considered and dropped:**
  - Stacking batch 6 onto PR #5316's fork branch: a cross-fork PR into `NeoTech/Camcraft` cannot target a fork head branch as its GitHub base, so stacking would duplicate batch 5's diff until PR #5316 merges.
  - Adding `troubleshooting.md` or `refusals.md` rows for `#3887` or `#3905` in batch 6: those files are modified by open PR #5316, so keeping batch 6 in `operations-3d.md` and `cli.md` avoids merge conflicts; batch 7 or a follow-up can add refusal/troubleshooting cross-entries if wanted after PR #5316 lands.
- **Cost to change later:** Low; a small markdown edit adds cross-entries in `refusals.md` or `troubleshooting.md` after PR #5316 merges.
