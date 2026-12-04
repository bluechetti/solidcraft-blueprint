# Keeping BluePrint Edition up to date with its upstreams

Proposal written 2026-12-04 from analysis only; **adopted the same day** with the decisions in §10 and implemented in `scripts/sync/`, `docs/blueprint/patches.md` and the `blueprint-sync` skill (§8). The measurements below are as of the proposal.
All numbers were measured on the Pro on 2026-12-04, after a `git fetch` of every upstream:
`blueprint-main` = 0e28d2cc92. Conflict predictions come from `git merge-tree --write-tree`
(git 2.54). That counts textual conflicts only. Compile and behaviour breaks are what the gates in
§7 catch.

## 1. Recommendation

1. **Keep the Crafts as non-squashed git subtrees, as they were added.** Take each Craft's upstream
   as its own merge commit:

   ```sh
   git merge --no-ff --no-commit -Xsubtree=crafts/<craft> <remote>/<branch>
   ```

   This is what `git subtree pull` does inside, but it also allows `--no-commit`, rerere and
   `merge-tree` previews. Today's predicted conflicts are small:

   | Craft | Conflicting files | Hunks |
   |---|---|---|
   | CamCraft | 2 | 4 |
   | PCBCraft | 1 | 1 |
   | FieldCraft | 0 | 0 |
   | Dutchman | 0 | 0 |

   No other mechanism in §3 does better for this repo.
2. **SolidCraft core comes in through `origin/scan-gaps`, never straight from tangency-labs.**
   - scan-gaps keeps taking upstream tags one at a time with the `merge-upstream` skill (§2 and §8
     of UPSTREAM-SYNC-PLAN.md: one tag at a time, upstream wins).
   - BluePrint then merges `origin/scan-gaps`.
   - That way the scan fork's conflicts are resolved once, in scan-gaps. BluePrint's own core
     conflicts stay small: it changes 40 upstream-owned files, and its other 20 files are new.
   - Order on every sync: **core first, then the Crafts**: Dutchman, FieldCraft, CamCraft, PCBCraft.
     That goes from the least carried and closest pin to the most.
3. **Classify every fork edit inside `crafts/` as a hook, a link, a port or BluePrint-only.**
   - ~~Send the hooks and the links upstream (§5).~~ Decided against (§10): BluePrint opens no PRs
     at the Crafts' or SolidCraft's upstreams. The classification stays, in the ledger `docs/blueprint/patches.md`.
   - Port patches exist only because a Craft pins an older SolidCraft than the in-tree one. They
     are dropped, upstream winning, as soon as that Craft bumps its pin.
4. **Automate the boring half.**
   - A nightly `scjob` on the Pro, `scripts/sync/sync-check.sh` in §8.1:
     - fetch every upstream;
     - predict the conflicts and name the fork patches they hit;
     - try the merges in a throwaway worktree;
     - build and test.
   - It writes `~/solidcraft-jobs/bp-sync-nightly/report.md` and a `preview.png` for the phone.
   - A Claude Code skill, `blueprint-sync` (§8.4), does the real sync when the report says it is
     worth doing.
   - It pushes a `sync/<date>` branch to `blueprint` and opens a PR against `main` when something new
     merged (§10). It never pushes `main` and never merges.
   - Core: per scan-gaps tag merge.
   - Crafts: weekly, or sooner when the nightly report shows a Craft clean with more than about 150
     upstream commits waiting. CamCraft and PCBCraft each moved about 220 commits in the day since
     they were added. Small, frequent merges keep the hunks small.

## 2. Where things stand (measured)

| Upstream | Remote / ref | Subtree base | Upstream since base | Fork divergence vs base | Predicted conflicts now |
|---|---|---|---|---|---|
| CamCraft (NeoTech/Camcraft) | `craft-camcraft/main` | f088049df0 (2026-12-03) | 228 commits, 291 files, +13,052/−3,591 | **24 files, +1,472/−83** | 2 files, 4 hunks: `crates/ui/src/egui_app/shell.rs` (2), `crates/ui/src/egui_app/workspace/mod.rs` (2) |
| PCBCraft (tangency-labs/pcbcraft) | `craft-pcbcraft/main` | 3938c34585 | 213 commits, 246 files, +12,450/−1,263 | **14 files, +628/−56** | 1 file, 1 hunk: `crates/app/src/library_workspace.rs` |
| FieldCraft (tangency-labs/fieldcraft) | `craft-fieldcraft/develop` | 5f834a5b12 | 12 commits, 63 files, +5,952/−490 | **23 files, +1,049/−23** | none (4 files are touched by both sides but merge cleanly: `engine/src/catalogue.rs`, `cmd/forms.rs`, `cmd/geometry.rs`, `cmd/mod.rs`) |
| Dutchman (dutchman-cad/dutchman) | `craft-dutchman/main` | 7db42d633d | 9 commits, 145 files, +6,308/−423 | **0 files** | none |
| SolidCraft core via scan-gaps | `origin/scan-gaps` | b00069649a | 0 commits (BluePrint already has it) | 61 files, +9,203/−318. Without Cargo.lock: 20 new files (+5,328), 40 modified upstream files (+1,054/−112) | none |
| SolidCraft tangency-labs | `v0.54.1`, `upstream/main` | v0.54.0 merged | v0.54.1: clean merge. `upstream/main`: 3,008 commits ahead | (as above) | v0.54.1: 0 files. `upstream/main`: 44 files, 36 of them scan-fork only (scan-gaps' job). BluePrint-touched: `Cargo.toml`, `Cargo.lock`, `crates/ui-egui/{Cargo.toml, src/lib.rs, src/prefs.rs, src/toolbar.rs}`, `crates/window-gpu/src/runner.rs`, `tests/kernel-cases/EXEMPT` |

How measured:
- Divergence: `git diff --stat <subtree-split> HEAD:crafts/<craft>`.
- Conflicts: `git merge-tree --write-tree --name-only -Xsubtree=crafts/<craft> HEAD <ref>`.

Because the subtrees were added without `--squash`, `git merge-base HEAD <remote>/<branch>`
returns the last upstream commit taken. The ledger of "what have we got" is therefore free and
always right.

The SolidCraft pin each Craft builds against outside BluePrint:

| Craft | Pin | About |
|---|---|---|
| CamCraft | egui/winit from tangency-labs/solidcraft 93b055fe32 | v0.53.0−1 |
| CamCraft | solidcore from NeoTech/solidcore | its own fork |
| PCBCraft | UI crates at de3c68956e | v0.51 era, 2026-11-26 |
| PCBCraft | solidcore at f8c2d0d9db | 2026-12-01 |
| FieldCraft | tag `v0.54.0` | |
| Dutchman | no SolidCraft crates | it pins `raykholo/solidcraft` tag `scad-2026-12-02` for `solidcraft-scad` only, and `raykholo/cadmpeg` |

The root `[patch]` sections replace all of these with the in-tree crates. So **every Craft whose
pin is older than the in-tree core carries port patches**. Today:
- PCBCraft carries about 150 lines of ui-kit v0.54 ports.
- CamCraft carries about 16 lines of solidcore and theme ports.

Fork commits per Craft (`git log <base>..HEAD -- crafts/<craft>`):

| Craft | Commits |
|---|---|
| CamCraft | P0, P2, P4, P5, P6, P7 |
| PCBCraft | P0, P2, P4, P5, P7 |
| FieldCraft | P1 (15d07ab305), P2, P3, P4, P5 |
| Dutchman | none |

Every P-commit also touches core. That mixing is what makes patches hard to extract later (§6, rule 4).

The cost of non-squashed subtrees: `blueprint-main` is 15,429 commits ahead of `origin/scan-gaps`.
Almost all of them are the four Crafts' histories. That is a one-time size cost; `git subtree split`
is never needed in this workflow.

## 3. Mechanism comparison

Judged on effort per sync, conflict rate, history clarity and tooling, for this repo. That means
one published, merge-based branch; four Crafts; and fork commits that cut across core and Crafts.

| Mechanism | Effort per sync | Conflict rate | History clarity | Tooling | Verdict |
|---|---|---|---|---|---|
| **git subtree pull, non-squash** (= `git merge -Xsubtree=crafts/<c>`) | One command per Craft. Conflicts only where the fork edited (measured above) | Lowest possible for a 3-way merge: base = last upstream commit taken | Every upstream commit is kept, so `git log <remote>/<branch> -- <path>`, bisect and blame work. A file's upstream history is under its upstream path, not `crafts/…` | Built into git; rerere, `merge-tree` and `--no-commit` all work | **Recommended.** It is also what exists. Switching costs a history rewrite |
| git subtree with `--squash` (split/merge) | Same | Same (the base is the previous squash) | One squashed commit per pull; bisect can't go inside an upstream update | `git subtree` only. You can't switch to `--squash` after a non-squash `add` without re-adding the Craft | No: it gains only repo size, and loses bisect |
| Patch queue: stgit, quilt, or a branch rebased per upstream | Re-apply every patch every sync; each patch conflicts on its own | Higher: N patches × M upstream changes, rather than one merge | Cleanest patch series; ideal for PRs | Rebasing a published branch others work on (the Air, agents, worktrees) rewrites their base. stgit and quilt don't handle merges | No for `blueprint-main`. The idea survives as the patch ledger (§6) and `format-patch --relative` extraction (§5.5) |
| git-imerge | Only pays off on huge jumps | Splits one big conflict into pairwise small ones | Can keep a clean merge result | A separate Python tool, rarely updated | Optional for core when a tag jump has 100+ hunks; not for Crafts |
| josh-proxy / git-filter-repo mirrors | Run a proxy service (josh) or re-run a rewrite (filter-repo) per sync | Same merges underneath | josh gives a round-trippable `crafts/<c>` view per Craft; filter-repo gives one-way rewritten mirrors | Extra infrastructure, plus rewritten SHAs to keep straight | No: four Crafts don't justify a service. `format-patch --relative` gives the same PR extraction |
| Submodules + fork branches (bluechetti/<craft>, branch `blueprint`, rebased on upstream) | One rebase per Craft, plus a pointer bump per sync | Patch-queue conflict rate | Craft patches are a real branch on top of upstream, so PRs are trivial | Every cross-cutting change becomes up to five commits in five repos plus pointer bumps; worktrees and agents need `submodule update`; CI must recurse; four more forks | Not now. Reconsider for a Craft whose fork patch has shrunk to near zero after §5, and only if you want that Craft's PR flow to be push-button |
| Vendoring + a recorded patch series (pristine `crafts/<c>` + `patches/*.patch`) | Replace the snapshot, re-apply the series, fix `.rej` files | Worse: patch application is 2-way with fuzz, not a 3-way merge | Pristine vs patched is explicit | Applying patches at build time breaks editing and rust-analyzer; committing the applied state is a subtree without the history | No |

Two subtree rules:
- Always pass `-Xsubtree=crafts/<craft>`. The bare `-s subtree` strategy guesses the prefix.
- Never mix `--squash` into these Crafts' pulls.

## 4. Step-by-step sync procedure

### 4.0 One-time setup (done 2026-12-04)
```sh
cd ~/Projects/SolidCraft-BluePrint
git config rerere.enabled true; git config merge.conflictStyle zdiff3   # already on in scan-gaps' clone
# Fetch only the branch each Craft is followed on (today every remote fetches every branch: Dutchman has about 600):
git config remote.craft-camcraft.fetch   '+refs/heads/main:refs/remotes/craft-camcraft/main'
git config remote.craft-pcbcraft.fetch   '+refs/heads/main:refs/remotes/craft-pcbcraft/main'
git config remote.craft-fieldcraft.fetch '+refs/heads/develop:refs/remotes/craft-fieldcraft/develop'
git config remote.craft-dutchman.fetch   '+refs/heads/main:refs/remotes/craft-dutchman/main'
```
Done: the four refspecs are narrowed, the other remote-tracking branches deleted, and each `craft-*`
remote's push URL is set to `no-push://upstream-craft-blueprint-never-pushes`, so a push there fails.

Sync work happens on a `sync/<date>` branch in its own worktree and target on the ProFixesBuild image
(an APFS sparse bundle on the T7; SolidCraftBuilds is full), never in the main checkout:
```sh
git worktree add -b sync/$(date +%Y%m%d) /Volumes/ProFixesBuild/bp-sync-wt blueprint/main
export CARGO_TARGET_DIR=/Volumes/ProFixesBuild/bp-sync-target
git tag pre-sync-$(date +%Y%m%d) blueprint-main       # the way back
```

### 4.1 SolidCraft core (first, every time)
1. scan-gaps takes the tangency-labs tag first, with the `merge-upstream` skill, one tag at a time,
   upstream winning. That is not BluePrint's job.
2. Preview:
   ```sh
   git merge-tree --write-tree --name-only HEAD origin/scan-gaps
   ```
3. Merge:
   ```sh
   git merge --no-ff --no-commit origin/scan-gaps
   ```
   Resolve by these rules:
   - `Cargo.toml`: keep upstream's sections. Re-append the BluePrint `[patch]` blocks at the end
     unchanged. If upstream added a crate the Crafts reach for, add it to both
     `tangency-labs/solidcraft` blocks: the plain URL and the `.git` one.
   - `Cargo.lock`: take scan-gaps', then let cargo re-resolve (`cargo check -p blueprint-crafts`)
     and run `cargo hakari generate`. Never hand-merge it.
   - BluePrint's modified core files (§5.4): take upstream's code and re-apply the BluePrint hunk.
     Hunks are marked with "BluePrint" in a comment or doc line. The new files
     (`craft_*.rs`, `cam_link.rs`, `pcb_link.rs`, `crates/blueprint-crafts`, `xtask/src/bundle_plugins.rs`)
     never conflict, but may stop compiling.
4. Build gate G1–G2 (§7). If a Craft no longer compiles against the new core, see §6. The fix goes
   in a separate commit, "Port <Craft> to SolidCraft vX.Y".
5. Commit with the message `BluePrint: take scan-gaps (SolidCraft vX.Y.Z)`. List each conflict and
   how it was resolved, as the scan-gaps merges do.

### 4.2 Each Craft (Dutchman, FieldCraft, CamCraft, PCBCraft)
Per Craft `<c>` with remote `<r>` and branch `<b>`:
```sh
BASE=$(git merge-base HEAD <r>/<b>)                       # last upstream commit taken
git log --oneline $BASE..<r>/<b> | wc -l                  # how much is coming
git diff $BASE <r>/<b> -- Cargo.toml '**/Cargo.toml' | grep -E 'tangency-labs/solidcraft|solidcore|egui' \
  && echo "PIN MOVED: read §6 before merging"
git merge-tree --write-tree --name-only -Xsubtree=crafts/<c> HEAD <r>/<b>   # preview
git log --format='%h %s' $BASE..HEAD -- crafts/<c>/<file>                   # fork patches on a conflicting file
```
1. **Choose the target.**
   - Usually `<r>/<b>` itself.
   - If the Craft's pin moved past the in-tree core, take the commit before the pin bump (§6).
   - FieldCraft and Dutchman have release tags (`v0.9.1`, `v0.5.0-rc.2`); CamCraft has `v0.29.0`.
     Prefer a tag only when the branch head is red upstream.
2. **Merge:**
   ```sh
   git merge --no-ff --no-commit -Xsubtree=crafts/<c> <target>
   ```
3. **Resolve, upstream winning:**
   - Take upstream's code and re-apply the BluePrint hunk onto it. Never resolve by dropping
     upstream's side.
   - A port patch whose reason is gone (the Craft bumped its pin) is dropped.
   - The Craft's own `Cargo.lock` under `crafts/<c>/` is not used by the BluePrint build: take
     upstream's.
   - The Craft's `.github/` is inert inside the subtree: take upstream's.
4. **Gates G1–G5 for this Craft** (§7).
5. **Commit.** Use this message and trailers so the history and the report can find it:
   ```
   BluePrint: take <Craft> <short-sha> (<remote>/<branch>, N commits)

   Conflicts: <file>: <how>, ...   Fork patches touched: P2 (8af83bcbae) ...
   Ports dropped: ...   Ports added: ...

   Upstream-Craft: <c>
   Upstream-Commit: <full sha>
   ```
6. Update the ledger, `docs/blueprint/patches.md` (§6, rule 4): rows dropped, rows changed, PR status.

### 4.3 Land
- Run the full gate set (§7) once on the result of all the merges, including the workspace
  screenshots.
- Fast-forward `blueprint-main` to `sync/<date>`.
- Pushing to `blueprint` main is your call, as always.
- Remove the worktree: `git worktree remove /Volumes/ProFixesBuild/bp-sync-wt`.

## 5. Reducing the divergence: upstream PRs

**Decision (§10): no PRs to the upstreams.** This section stays as the classification of the fork's
patches; the live list is `docs/blueprint/patches.md`, whose ids map to the ones below (C1 = CAM1,
P1 = PCB1, F1 = FLD1, S1 = CORE1).

Every edit the fork carries in `crafts/` is one of four kinds:
- **Hook:** a generic "run inside a host" switch or API. Upstreamable.
- **Link:** the RFC 0001 receiving end, the live link from Design. Upstreamable where the Craft's
  owner wants a SolidCraft link.
- **Port:** an edit needed only because of version skew with the in-tree core. Vanishes when the
  Craft bumps its pin.
- **BluePrint-only:** the look and wiring that only make sense in this app. Stays.

Line counts are `+added/−removed` against the subtree base.

### 5.1 CamCraft (NeoTech/Camcraft): 24 files, +1,472/−83

| # | PR | Kind | Files (lines) |
|---|---|---|---|
| C1 | **Embedded host shell**. `EmbeddedShell` beside `shell_window` and `shell_web`: CamCraft drawn into a host's `egui::Ui` on the host's `RenderState`. It comes with a `set_host_chrome` switch: no menu bar, ribbon or status bar; the kit frame is left to the host; the host owns the zoom. Hooks for the host to draw the ribbon and menus from CamCraft's command table. | hook | `crates/ui/src/egui_app/shell_embedded.rs` (+457, new), `panes/host.rs` (+281, new), `shell.rs` (+75/−27), `ui_scale.rs` (+16), `mod.rs` (+6), `panes.rs` (+2/−1), `workspace/mod.rs` (+15: `PaneBody::host_count`, `host_menu`, `Workspace::show_host`), `workspace/cards.rs` (+55), `settings_window.rs` (+41) |
| C2 | **In-process MCP line.** `mcp_host::answer_line`: answer one JSON-RPC line against the window's document without a socket. A ten-line refactor, useful to any embedder or test. | hook | `crates/ui/src/mcp_host.rs` (+10/−2) |
| C3 | **Linked source body.** `SCLINK01`: a body handed over in memory with persistent face names; same checks as a `.sc` model cache. Plus broken picks that block Generate. | link | `crates/kernel/src/solidcraft/mod.rs` (+67), `solidcraft/cache.rs` (`check_vertices` pub(crate)), `crates/geometry/src/solidcraft.rs` (+1/−1), `crates/ui/src/state.rs` (+58), `gen_worker.rs` (+5) |
| C4 | **boa 0.22.** Moves to the icu 2.3 that SolidCraft's Python engine (monty) uses. | port, upstreamable on its own | `Cargo.toml` (+1/−1) |
| — | solidcore API skew: `S::Sweep` arms, `BrepData::from_brep(&k.k, …)`, the theme accent removed in SolidCraft 6872e8e355. | port: drops when CamCraft moves its solidcore and SolidCraft pins forward | `crates/kernel/src/mesh_bound.rs`, `mesh_distance.rs`, `solidcore_import.rs`, `crates/ui-kit/src/theme/skin.rs`, `state_picked.rs` (~16 lines) |
| — | Host look: the browser rows, painted chrome and cards drawn the way SolidCraft draws them. | BluePrint-only, unless CamCraft wants a "host look" theme | `host_look.rs` (+294, new), `browser_pane.rs` (+61/−35), `painted.rs` (+18/−9) |

C1 alone removes about 950 lines from what the fork carries. It also removes both of today's
predicted conflicts, which are in `shell.rs` and `workspace/mod.rs`.

### 5.2 PCBCraft (tangency-labs/pcbcraft): 14 files, +628/−56

| # | PR | Kind | Files (lines) |
|---|---|---|---|
| P1 | **`standalone-window` cargo feature + `embedded` flag.** The feature is on by default in PCBCraft's binaries (logic-only passes, retiring the root window, from PCBCraft's patched eframe) and off for a host. The `embedded` flag hides the app bar and renames About. | hook | `crates/app/Cargo.toml` (+5), `apps/pcbcraft/Cargo.toml` (+1/−1), `crates/app/src/lib.rs` (+19/−2), `home.rs` (+2/−1) |
| P2 | **Host workspace API.** `HostWorkspace`, `HostBoard`, `HostPart`, `HostMenuRow`, `typical_height_mm`: the host drives the schematic/PCB modes, menus and board-outline exchange. `chrome::icon_set()` lets a host lay PCBCraft's icons over its own. Host settings page. | hook + link (board from face / send board) | `crates/app/src/embedded.rs` (+462, new), `crates/chrome/src/lib.rs` (+6), `crates/app/src/preferences.rs` (+36) |
| P3 | **Bump the SolidCraft pin from de3c68956e (v0.51 era) to v0.54.** That is exactly the port BluePrint already did: the `kit::Item` menus, `report_list` columns, `MenuItem`, `navigation_separator`. | port, offered as PCBCraft's own upgrade PR | `crates/chrome/src/part_form.rs`, `pcb_update.rs`, `ribbon_icons.rs`, `canvas_navigation.rs`, `workspace.rs`, `crates/app/src/library_workspace.rs`, `render_workspace/native.rs` (~150 lines) |

P3 also removes today's one predicted conflict (`library_workspace.rs`). tangency-labs owns PCBCraft,
FieldCraft and SolidCraft, so P1–P3 have the best odds of being accepted.

### 5.3 FieldCraft (tangency-labs/fieldcraft): 23 files, +1,049/−23

| # | PR | Kind | Files (lines) |
|---|---|---|---|
| F1 | **Design link, RFC 0001's receiving end.** `DesignLink` in the study file (`geometry.link`, additive, `deny_unknown_fields` safe). A `link_inbox`, the `geometry.link` command with the §4 re-resolution (exact, by geometry, split, merged, missing), and a solve refusal while picks are broken. RFC 0001 is tangency-labs' own, so this is the contract they asked for. | link | `crates/io/src/link.rs` (+189, new), `crates/io/src/lib.rs` (+5), `crates/geometry/src/linked.rs` (+132, new), `geometry/src/lib.rs` (+1), `crates/engine/src/cmd/link.rs` (+359, new), `cmd/mod.rs` (+2), `engine/src/lib.rs` (+16), `cmd/file.rs` (link part), `catalogue.rs`, `cmd/forms.rs`, `cmd/geometry.rs`, `io/tests/file.rs` |
| F2 | **Embedded host.** `ModelApp::embedded` + `HostChrome`: no app bar; the host draws the workspace switcher and search, and names the document. `host_bytes`/`host_load`/`mark_kept`: the study kept inside a host file. `host_settings`, `link_auto_update`. | hook | `crates/ui-egui/src/lib.rs` (+57/−3), `toolbar.rs` (+13/−3), `browser.rs` (+6/−2), `document.rs` (+3), `files.rs` (+4), `settings.rs` (+26), `theme.rs` (+6), `crates/engine/src/cmd/file.rs` (+16/−1) |
| F3 | **Offscreen viewport.** `set_wgpu_offscreen` / `gpu::install_offscreen`: draw the model with its own depth and MSAA, then into a pass without depth. Generic for any host, and for the web canvas. | hook | `crates/ui-egui/src/gpu.rs` (+197/−6) |
| F4 | **fontdb `memmap` + handle `Source::SharedFile`.** Robust on its own: any embedder whose fontdb has `memmap` hits it. | port, upstreamable | `Cargo.toml` (+3/−1), `Cargo.lock` (+1), `crates/ui-egui/src/fonts.rs` (+2/−2) |

### 5.4 SolidCraft core (tangency-labs/solidcraft, via a normal upstream PR)
BluePrint's edits to upstream-owned core files that are generic:

| # | PR | Files (lines) |
|---|---|---|
| S1 | **`ui_text::add_fallback`**: other apps' catalogs, looked up after the installed ones, with a test. | `crates/ui-text/src/lib.rs` (+57/−4) |
| S2 | **`ui_kit::icons::add_fallback`**: another app's icon set under the host's, with tests. | `crates/ui-kit/src/icons/mod.rs` (+32/−4), `icons/svg_tests.rs` (+24) |
| S3 | **window-gpu runner keeps a logic-only pass's input for the next UI pass**, as eframe's `pending_raw_input` does. A bug fix in its own right: queued control-port clicks were dropped. | `crates/window-gpu/src/runner.rs` (+45/−2) |
| S4 | **Bundled plugins approved by the app** (`plugin/bundled.rs`). Upstream may want it for any first-party plugin. | `crates/engine/src/plugin.rs` (+15/−10), `plugin/bundled.rs` (new) |

The rest stays BluePrint-only:
- `craft_workspaces.rs`, `craft_link.rs`, `cam_link.rs`, `pcb_link.rs`, `craft_keep.rs`,
  `craft_start.rs`, `craft_settings.rs`;
- `crates/blueprint-crafts`;
- the `[patch]` blocks;
- the edits to `toolbar.rs`, `workspace.rs`, `context_menu.rs`, `control.rs`, `prefs.rs`.

Upstream's own direction for Crafts is RFC 0015 ("the host draws everything; data in, commands
out"), not in-process egui embedding. So expect upstream to take S1–S3, not an "embed a Craft" API.

S3's file, `window-gpu/src/runner.rs`, conflicts with `upstream/main` today, so landing S3 also
removes a BluePrint core conflict.

### 5.5 Top 3, and how to cut a PR from the subtree
1. **C1, the CamCraft embedded host shell.** About 950 lines and both of today's CamCraft
   conflicts. CamCraft is the fastest-moving Craft, at 228 commits in a day.
2. **F1 + F2 + F3, the FieldCraft design link, embedded flag and offscreen viewport.** About
   1,050 lines. The owner is tangency-labs, and F1 implements their RFC 0001.
3. **P1 + P2 + P3, PCBCraft standalone-window feature, host API and pin bump.** About 680 lines.
   The ~150 port lines vanish for good.

Together these take the Craft patch from +3,149/−162 lines down to about 450 added lines:
- CamCraft's BluePrint-only look (~370 lines);
- CamCraft's link (C3, ~130 lines);
- the small ports, until the pins move.

To cut a PR branch for Craft `<c>`, keeping authorship:
```sh
cd /tmp && git clone https://github.com/<owner>/<craft> pr-<c> && cd pr-<c> && git switch -c blueprint-host <branch>
git -C ~/Projects/SolidCraft-BluePrint format-patch --stdout --relative=crafts/<c> \
    $(git -C ~/Projects/SolidCraft-BluePrint merge-base blueprint-main <remote>/<branch>)..blueprint-main -- crafts/<c> \
  | git am -3
```
The path filter picks only fork commits, because upstream's own commits have their files at the
repo root, not under `crafts/<c>`. Then split or trim to the PR's files. Strip the "BluePrint"
wording to neutral "host" wording: the hooks should read as generic.

## 6. Cadence and order when the core moves

1. **Core goes first, and a Craft never holds it back.** The `[patch]` blocks force one solidcore
   and one egui/winit stack. A Craft can't stay on an old core inside BluePrint, and two copies of
   the kernel are not an option: the in-memory B-rep link depends on one kernel. When a core merge
   breaks a Craft:
   - fix it in a separate commit, `Port <Craft> to SolidCraft vX.Y`;
   - mark each hunk `// BluePrint port (SolidCraft vX.Y)`;
   - add a ledger row of kind *port*.

   PCBCraft today, at v0.51-era UI crates on a v0.54 core, is this case.
2. **A Craft behind the core:** keep the port until the Craft bumps its pin. The sync after that
   bump conflicts on, or duplicates, those lines. Take upstream's and drop the port row. If a port
   grows past about 150 lines, or is semantic, offer it to the Craft as its own "move to SolidCraft
   vX.Y" PR (P3 is one). That is work the owner must do anyway.
3. **A Craft ahead of the core**, for example FieldCraft pinning `v0.55.0` before scan-gaps has
   taken it: don't take the commit that bumps the pin. Sync to its parent, which the script's "PIN
   MOVED" check finds:
   ```sh
   git log --format=%H -1 <r>/<b> -- Cargo.toml
   ```
   Take the rest after scan-gaps has the tag. If the Craft needs a single new core API, a
   cherry-pick into scan-gaps beats waiting. That is your call.
4. **Keep the patches findable.**
   - One commit per Craft per change. A P-commit should not touch core and three Crafts at once;
     split it as `BluePrint P8 (core): …`, `BluePrint P8 (CamCraft): …`. Then
     `git log <base>..HEAD -- crafts/<c>` is that Craft's patch series.
   - Every hunk carries a "BluePrint" marker; this is already mostly true.
   - Keep the ledger, `docs/blueprint/patches.md`, with one row per patch: id, Craft, kind
     (hook, link, port or BluePrint-only), what, files, commits and status. The sync report
     names conflicting patches from it.
5. **Cadence.**
   - Nightly dry run.
   - Real Craft syncs weekly, or when a Craft shows clean with more than ~150 commits waiting.
   - A core sync whenever scan-gaps takes a tag, roughly every two days lately (v0.52.0 11-28,
     v0.53.0 11-30, v0.54.0 12-02). Do it as the first step of that week's sync.
   - Don't let a Craft fall more than about 500 commits behind. CamCraft and PCBCraft reach that
     in two to three days, so their conflicts grow fast.

## 7. Verification gates per sync

Crafts are excluded from the root workspace (`exclude = [..., "crafts"]`). As a result,
`cargo clippy --workspace` and `cargo xtask fast` never lint or test Craft code, and each gate
below names them explicitly. Run everything on the Pro with the sync worktree's own
`CARGO_TARGET_DIR`. Never run the full 29k-test suite.

| Gate | Command | When |
|---|---|---|
| G0 predict | `git merge-tree --write-tree --name-only [-Xsubtree=crafts/<c>] HEAD <ref>` | every night |
| G1 build | `cargo check -p solidcraft -p blueprint-crafts --all-targets` | every merge step |
| G2 clippy (fork code) | `cargo clippy -p blueprint-crafts -p solidcraft-ui-egui -p solidcraft-ui-text -p solidcraft-ui-kit -p solidcraft-window-gpu -p solidcraft-engine --all-targets -- -D warnings` | every merge step |
| G3 BluePrint tests | `cargo test -p solidcraft-ui-egui --lib -- workspace craft_ cam_link pcb_link`. Also `cargo test -p solidcraft-engine --lib plugin`, `cargo test -p solidcraft-ui-text` and `cargo test -p solidcraft-ui-kit icons`. These are the runs the P-commits recorded: 670–674 workspace tests and 241 plugin tests. | every sync |
| G4 Craft tests on the in-tree core | From each Craft's own workspace, with BluePrint's patches given as a cargo config (§8.1 generates `bp-patch.toml`): `cargo test --config bp-patch.toml -p <crates>`. The crates per Craft are listed after this table. | after that Craft's merge |
| G5 core gates | `cargo xtask fast`, `cargo xtask layers`, `cargo xtask lists`, and the scan tests from `merge-upstream` | after a core merge |
| G6 plugin bundle | `cargo xtask bundle-plugins` (builds Dutchman's wasm importer in Dutchman's own workspace) | after a Dutchman or core merge |
| G7 workspace screenshots | Release app with `--control`: open a built-in sample, then for each workspace (`design`, `manufacture`, `electronics`, `simulate`), `ui.workspace {workspace}` then `ui.screenshot {path}`. Compare against the last accepted set, and put a contact sheet in `~/solidcraft-jobs/bp-sync/preview.png` for the phone (§8.2) | before landing |
| G8 smoke on the Air | One release build on the Air: switch through all workspaces, and send a body to Simulate and Manufacture. The Air is the typical-user performance bar | before pushing |

G4 crates per Craft:
- CamCraft: `camcraft-ui camcraft-kernel camcraft-geometry`
- PCBCraft: `pcbcraft-app pcbcraft-chrome`
- FieldCraft: `fieldcraft-engine fieldcraft-io fieldcraft-geometry fieldcraft-ui-egui`
- Dutchman: `dutchman-solidcraft`

G4 is the one gate that proves a Craft's own behaviour survived the in-tree core. Cargo gives a
`[patch]` in `--config` precedence over the Craft manifest's own. It re-resolves the Craft's
`Cargo.lock`, so it runs in the throwaway worktree only, and the lock is restored after. It is
untested; the first nightly run proves it.

A failing Craft test that fails the same way on the Craft's upstream (check its CI) goes in the
report as upstream's failure, not ours.

## 8. Automation design

**Split of work:**
- The **Pro** does everything heavy, as a nightly `scjob` started by launchd.
- **Claude Code** does conflict resolution on request, with a skill.
- **GitHub** is only told things if you allow it (§10).
- Cloud scheduled agents and GitHub-hosted runners can't build this workspace in reasonable time
  (Metal/wgpu, 40k-commit history, large target), and gain nothing over the Pro.

### 8.1 `scripts/sync/sync-check.sh`
Run on the Pro, always through `scjob`. In order:
1. **Lock** (`~/solidcraft-jobs/bp-sync-state/lock`): one sync at a time.
2. **Fetch** `origin scan-gaps`, `blueprint main`, `upstream --tags` (for the pin check) and each
   `craft-*` remote's one branch.
3. **G0 predict** against `blueprint/main`, in the order core, Dutchman, FieldCraft, CamCraft,
   PCBCraft: commits waiting, then `git merge-tree --write-tree --name-only [-Xsubtree=crafts/<c>]`.
   Each conflicting file is listed with its hunk count, the ledger rows whose Files column names it,
   and the `BluePrint P<n>` commits that touched it.
4. **Pin check (§6).** When a Craft's upstream moves a SolidCraft `rev`/`tag` that `origin/scan-gaps`
   does not contain, the Craft is held at the parent of that bump. A pin moving to something
   scan-gaps already has is taken, with a note to drop the ports it makes redundant.
5. **Disk guard.** The worktree and target live on `/Volumes/ProFixesBuild`, not the internal
   disk. Each run deletes `incremental/` and builds with `CARGO_INCREMENTAL=0`. A target over
   80 GB is wiped. The trial and gates are skipped, with a line in the report, when the image has
   under 90 GB free for a cold target (30 GB warm), or the internal disk under 50 GB (it keeps
   ≥40 GB).
6. **Trial merges** in a fresh detached worktree, `/Volumes/ProFixesBuild/bp-sync-wt`, in the same
   order. Each upstream is merged with the §4.2 message and trailers (`Upstream-Craft`,
   `Upstream-Commit`); one that conflicts is aborted and left out, and the rest go on.
7. **Gates (§7)** on what merged: `BP_MODE=check` runs G1 only; `full` (the nightly) runs G1, G2,
   G3, G4 (with a generated `bp-patch.toml` of the root `[patch]` blocks) and G6. If the merges
   moved `Cargo.lock`, cargo's resolution plus `cargo hakari generate` is committed on top.
8. **Report** `report.md`, gate logs `G*.log`, and `preview.png` (a status card rendered with Quick
   Look) in `~/solidcraft-jobs/<job>/`.
9. **Push and PR, only with `BP_PUSH=1`** (the nightly sets it), and only when the gates ran and an
   upstream merged with commits not already in the last sync PR (`bp-sync-state/last-pushed`):
   `git push blueprint HEAD:refs/heads/sync/<date>`, then `gh pr create -R
   bluechetti/solidcraft-blueprint -B main`. The body is the report: conflicts left out, with the
   fork patches they hit, and the gates. The push refuses any remote but
   bluechetti/solidcraft-blueprint and any branch outside `sync/`. Nothing is ever merged, and
   `main` is never pushed.
10. **Clean up:** the worktree is removed (`BP_KEEP_WT=1` keeps it) and `incremental/` deleted.

Modes and knobs (environment): `BP_MODE=predict|check|full`, `BP_PUSH=0|1`, `BP_JOB` (output folder
name), `BP_VOL`, `BP_WT`, `BP_TARGET`, `BP_BASE` (default `blueprint/main`), `BP_CORE` (default
`origin/scan-gaps`), `BP_COLD_NEED_GB`, `BP_WARM_NEED_GB`, `BP_MIN_INTERNAL_GB`, `BP_TARGET_MAX_GB`.

A dry run that never pushes:
```sh
~/solidcraft-jobs/bin/scjob run bp-sync-dryrun --cwd ~/Projects/SolidCraft-BluePrint -- \
  /usr/bin/env BP_JOB=bp-sync-dryrun BP_MODE=check BP_PUSH=0 /bin/bash scripts/sync/sync-check.sh
```

### 8.2 Workspace screenshots (G7): not automated
The nightly `preview.png` is a status card, not app screenshots: G7 needs a release build (a second
large target) and a presented frame. G7 stays a manual step of the `blueprint-sync` skill before
landing, as proposed: release app with `--control`, `ui.workspace` and `ui.screenshot` per workspace.

### 8.3 Nightly schedule on the Pro
launchd agent `com.bluechetti.bp-sync-nightly`, daily at 03:30, from
`scripts/sync/com.bluechetti.bp-sync-nightly.plist` (installed in `~/Library/LaunchAgents/`). It
runs `scripts/sync/nightly.sh`, which starts the scjob job `bp-sync-nightly` with `BP_MODE=full
BP_PUSH=1`. Jobs run in the tmux server sc-keepalive starts from launchd, which can read the login
keychain, so `git push` and `gh` (keyring token, `repo` scope) work unattended.
```sh
launchctl bootstrap gui/$(id -u) ~/Library/LaunchAgents/com.bluechetti.bp-sync-nightly.plist
launchctl kickstart gui/$(id -u)/com.bluechetti.bp-sync-nightly     # run now
launchctl bootout gui/$(id -u)/com.bluechetti.bp-sync-nightly       # stop scheduling
```

From the phone:
- `scjob remote pro-local ls` shows the night's job.
- `scjob remote pro-local tail bp-sync-nightly 60` shows the report's end.
- `~/solidcraft-jobs/bp-sync-nightly/preview.png` is the status card.

### 8.4 The `blueprint-sync` skill
`.claude/skills/blueprint-sync/SKILL.md` in this repo: the §4 procedure for a real sync, upstream
winning, core only through scan-gaps, Crafts in order, gates as scjob jobs, the ledger, and the
never-list (no pushes or PRs upstream, no push to `main`, no merging, nothing in the main checkout).

## 9. What this costs, per sync (estimate)
- **Nightly dry run:** unattended, about 20–40 minutes of Pro time with a warm target. The first
  G4 run is longer.
- **Weekly Craft sync, today's divergence:**
  - about 1 hour with Claude: 4–5 hunks, gates, ledger;
  - plus one Air release build.
- **After C1, F1+F2 and P1–P3 are upstream:** mostly zero conflicts. The sync becomes a
  green-report-then-merge routine.
- **Core sync:** BluePrint's share is the ~40 modified core files. Today `upstream/main` touches 8 of
  them. The scan fork's share stays with scan-gaps' merge.

## 10. Decisions (2026-12-04)
1. **Core path:** SolidCraft core comes only through `origin/scan-gaps`, after scan-gaps has taken the
   tangency-labs tag. BluePrint never merges tangency-labs tags or `upstream/*` itself.
2. **Upstream PRs:** none. Nothing is opened or pushed at NeoTech/Camcraft, tangency-labs/* or
   dutchman-cad/*; the `craft-*` remotes' push URLs are disabled.
3. **Automation reach:** the nightly job may push `sync/*` branches to `blueprint` and open PRs
   against bluechetti/solidcraft-blueprint `main`, naming the conflicts and the fork's patches in the
   body. It never pushes `main` and never merges.
4. **Fetch refspecs:** narrowed to the one followed branch per Craft; the rest pruned (§4.0).
5. **Branches followed:** FieldCraft `develop`; CamCraft `main`, PCBCraft `main`, Dutchman `main`.
6. **Patch list:** `docs/blueprint/patches.md`, one row per patch, read by the nightly report.
