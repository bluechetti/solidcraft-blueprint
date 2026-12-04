---
name: blueprint-sync
description: "Use when bringing SolidCraft BluePrint Edition (~/Projects/SolidCraft-BluePrint on the Pro, branch blueprint-main) up to date with SolidCraft core (through origin/scan-gaps) and the four Crafts' upstreams, when resolving a sync conflict, or when acting on a nightly bp-sync report or sync/* PR."
---

# Sync BluePrint with its upstreams

The long form is `docs/blueprint/upstream-sync.md` (§4 procedure, §6 order, §7 gates). Read it and
the latest report first: `~/solidcraft-jobs/bp-sync-nightly/report.md` on the Pro, or the newest
open `sync/*` PR on bluechetti/solidcraft-blueprint. The patch ledger is `docs/blueprint/patches.md`.

**Upstream wins.** On every conflict take upstream's code and re-apply BluePrint's hunk onto it.
Never resolve by dropping upstream's side, and never keep a fork line over an upstream one without
re-reading what upstream changed.

## What follows what
| Upstream | Remote / branch | Prefix |
|---|---|---|
| SolidCraft core | `origin/scan-gaps` only, after scan-gaps has taken the tangency-labs tag | repo root |
| Dutchman | `craft-dutchman/main` | `crafts/dutchman` |
| FieldCraft | `craft-fieldcraft/develop` | `crafts/fieldcraft` |
| CamCraft | `craft-camcraft/main` | `crafts/camcraft` |
| PCBCraft | `craft-pcbcraft/main` | `crafts/pcbcraft` |

Never merge tangency-labs tags or `upstream/*` into BluePrint: scan-gaps takes them, one tag at a
time, with the `merge-upstream` skill in the SolidCraft fork.

## Procedure
1. **Where.** On the Pro, never in the main checkout (other agents build there). Work in a worktree on
   the build image, with its own target:
   ```sh
   cd ~/Projects/SolidCraft-BluePrint && git fetch origin scan-gaps && git fetch blueprint main
   for r in craft-dutchman craft-fieldcraft craft-camcraft craft-pcbcraft; do git fetch --no-tags $r; done
   git worktree add -b sync/$(date +%Y%m%d) /Volumes/ProFixesBuild/bp-sync-wt blueprint/main
   export CARGO_TARGET_DIR=/Volumes/ProFixesBuild/bp-sync-target CARGO_INCREMENTAL=0
   ```
   If the nightly job pushed a `sync/<date>` branch, start from it instead (`git worktree add -b sync/<date>-fix ... blueprint/sync/<date>`): its clean merges are done; only the conflicting upstreams are left.
   Check disk first: the internal disk keeps ≥40 GB free, and the image needs ~90 GB for a cold target.
2. **Core first:** `git merge --no-ff --no-commit origin/scan-gaps`.
   - `Cargo.toml`: upstream's sections, then the BluePrint `[patch]` blocks re-appended unchanged; a new crate the Crafts use goes in both `tangency-labs/solidcraft` blocks.
   - `Cargo.lock`: take scan-gaps', then `cargo check -p blueprint-crafts` and `cargo hakari generate`. Never hand-merge it.
   - Commit `BluePrint: take scan-gaps (SolidCraft vX.Y.Z)`, listing each conflict and its resolution.
3. **Then each Craft, in this order: Dutchman, FieldCraft, CamCraft, PCBCraft.**
   `git merge --no-ff --no-commit -Xsubtree=crafts/<c> <remote>/<branch>`. Always `-Xsubtree`; never `--squash`, never bare `-s subtree`.
   - PIN MOVED in the report: a Craft pinning SolidCraft past scan-gaps is held at the parent of the pin bump (§6.3); a Craft catching up to the in-tree core is taken, and its port rows are dropped (§6.2).
   - Take upstream's `crafts/<c>/Cargo.lock` and `crafts/<c>/.github/`.
   - A port patch whose reason is gone is dropped, not re-applied.
   - Commit per Craft:
     ```
     BluePrint: take <Craft> <short-sha> (<remote>/<branch>, N commits)

     Conflicts: <file>: <how>, ...   Fork patches touched: CAM1 (P4 9a0839ab) ...
     Ports dropped: ...   Ports added: ...

     Upstream-Craft: <c>
     Upstream-Commit: <full sha>
     ```
   - A core move that breaks a Craft gets its own commit, `Port <Craft> to SolidCraft vX.Y`, hunks marked `// BluePrint port (SolidCraft vX.Y)`, and a ledger row of kind port.
4. **Gates (§7), as scjob jobs, never in the foreground:** G1 build, G2 clippy, G3 BluePrint tests after every step; G4 the Craft's own tests after its merge; G5 after a core merge; G6 `cargo xtask bundle-plugins` after a Dutchman or core merge. `scripts/sync/sync-check.sh` runs G0–G4 and G6; `BP_MODE=check` is G0 + `cargo check` only. A Craft test that fails the same way upstream is upstream's failure: say so.
5. **Ledger.** Update `docs/blueprint/patches.md`: rows dropped, rows changed, files moved.
6. **Land.** G7 workspace screenshots on the Pro, then hand the Air a release build for G8. Push `sync/*` to `blueprint` and open a PR against `main` only with the user's yes; the user merges.
7. **Report:** what came in, each conflict and how it was resolved, ports added or dropped, failing tests and whether upstream fails them too.
8. Remove the worktree: `git worktree remove /Volumes/ProFixesBuild/bp-sync-wt`.

## Never
- Push to, or open a PR or issue at, NeoTech/Camcraft, tangency-labs/*, dutchman-cad/* or any other upstream. The Craft remotes' push URLs are disabled on purpose.
- Push `main` on `blueprint`, move `blueprint-main` without the user's yes, or merge a PR.
- Commit, build or change files in the main checkout `~/Projects/SolidCraft-BluePrint`.
- Merge several upstreams in one commit, or resolve by dropping a side unread.
- Run `cargo fmt --all` (it reaches `vendor/` and `crafts/` through the path crates) or the whole test suite.
- Run `scjob stop` on a job you did not start.
