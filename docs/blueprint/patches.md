# BluePrint patch ledger

Every change BluePrint carries on top of an upstream, one row per patch, grouped by upstream.
`scripts/sync/sync-check.sh` reads this file to name the patches a predicted conflict hits: it
matches the conflicting path against the backticked paths in the Files column, so keep each path
whole, as it sits in this repo (`crafts/<craft>/...` for a Craft, repo root for core).

Kinds (docs/blueprint/upstream-sync.md §5):
- **hook**: a generic "run inside a host" switch or API.
- **link**: the RFC 0001 receiving end, the live link from Design.
- **port**: an edit needed only because the Craft pins an older SolidCraft than the in-tree core.
  Drop it, upstream winning, when the Craft bumps its pin.
- **BluePrint-only**: look and wiring that only make sense in this app.

No patch is offered upstream: BluePrint opens no PRs at NeoTech/Camcraft, tangency-labs/* or
dutchman-cad/* (decision of 2026-12-04). The proposal's ids (C1, P1, F1, S1, §5) are kept in the
"Proposal" column; ids here carry the Craft's prefix so that they never read as the `BluePrint P<n>`
commits. Commits are the `BluePrint P<n>` commits that touched the files.

Update this file in the same commit as the sync or patch that changes it: add a row for a new
patch, drop a port row when upstream makes it redundant, and move files between rows when a
patch is split.

## CamCraft (`crafts/camcraft`, NeoTech/Camcraft `main`)

| ID | Kind | What | Files | Commits | Proposal | Status |
|---|---|---|---|---|---|---|
| CAM1 | hook | Embedded host shell: `EmbeddedShell`, host chrome switch, host-drawn ribbon (workflow tabs, machine modes) and menus, hosted right-click view menu, host owns zoom, dialogs in CamCraft's area | `crafts/camcraft/crates/ui/src/egui_app/shell_embedded.rs`, `crafts/camcraft/crates/ui/src/egui_app/panes/host.rs`, `crafts/camcraft/crates/ui/src/egui_app/panes.rs`, `crafts/camcraft/crates/ui/src/egui_app/shell.rs`, `crafts/camcraft/crates/ui/src/egui_app/ui_scale.rs`, `crafts/camcraft/crates/ui/src/egui_app/mod.rs`, `crafts/camcraft/crates/ui/src/egui_app/settings_window.rs`, `crafts/camcraft/crates/ui/src/egui_app/window_chrome.rs`, `crafts/camcraft/crates/ui/src/egui_app/kit_window.rs`, `crafts/camcraft/crates/ui/src/egui_app/post_dialog.rs`, `crafts/camcraft/crates/ui/src/egui_app/machine_editor.rs`, `crafts/camcraft/crates/ui/src/state_picked.rs`, `crates/ui-egui/src/craft_workspaces.rs` | P2, P4, P5, P6, P7 | C1 | carried |
| CAM2 | hook | In-process MCP line, `mcp_host::answer_line` | `crafts/camcraft/crates/ui/src/mcp_host.rs` | P6 | C2 | carried |
| CAM3 | link | Linked source body (`SCLINK01`) with persistent face names; broken picks block Generate | `crafts/camcraft/crates/kernel/src/solidcraft/mod.rs`, `crafts/camcraft/crates/kernel/src/solidcraft/cache.rs`, `crafts/camcraft/crates/geometry/src/solidcraft.rs`, `crafts/camcraft/crates/ui/src/state.rs`, `crafts/camcraft/crates/ui/src/state_link.rs`, `crafts/camcraft/crates/ui/src/state_import.rs`, `crafts/camcraft/crates/ui/src/gen_worker.rs` | P5, P6, P7 | C3 | carried |
| CAM4 | port | boa 0.22, for the icu 2.3 that SolidCraft's Python engine uses | `crafts/camcraft/Cargo.toml` | P0 | C4 | carried |
| CAM5 | port | solidcore API skew (`S::Sweep`, `BrepData::from_brep`) and the removed theme accent | `crafts/camcraft/crates/kernel/src/mesh_bound.rs`, `crafts/camcraft/crates/kernel/src/mesh_distance.rs`, `crafts/camcraft/crates/kernel/src/solidcore_import.rs`, `crafts/camcraft/crates/ui-kit/src/theme/skin.rs`, `crafts/camcraft/crates/ui/src/state_picked.rs` | P0, P2, P5 | — | dropped 2026-12-12: CamCraft main builds against this solidcore and theme |
| CAM6 | BluePrint-only | Host look, reduced on CamCraft's kit workspace: the host's view gradient and lit bodies, the host's grid inks (cards, Browser rows and menus are upstream's kit ones). Every path at full ink with nothing selected, only when hosted (standalone keeps CamCraft's pick-to-show law and its tests). The hosted view code lives in `shell/host_view.rs`, so `shell.rs` stays within CamCraft's source-size budget. The Browser's View rows (Tool library, the view switches, the projection, Expand and Collapse all) sit in its card's own "..." menu, advertised by the pane's controller and run where the shell holds the State (`workspace/host_browser.rs`); the strip over the tree stays standalone. No hosted row-menu fallback is needed: since upstream's #5952 the kit's Browser draws every row menu. Deferred: placeholder wording | `crafts/camcraft/crates/ui/src/egui_app/shell.rs`, `crafts/camcraft/crates/ui/src/egui_app/shell/host_view.rs`, `crafts/camcraft/crates/ui/src/egui_app/workspace/host_browser.rs`, `crafts/camcraft/crates/ui/src/egui_app/workspace/engine.rs`, `crafts/camcraft/crates/ui/src/egui_app/workspace/mod.rs`, `crafts/camcraft/crates/ui/src/egui_app/browser_pane.rs`, `crafts/camcraft/crates/ui/src/interact.rs`, `crafts/camcraft/crates/ui/src/viewport.rs`, `crafts/camcraft/crates/ui/src/viewport/render.rs`, `crafts/camcraft/crates/ui/src/viewport/shader.rs`, `crafts/camcraft/crates/ui/src/path_overlay.rs` | P6 | — | carried |
| CAM7 | hook | Posts and machines found in an FHS install (`<prefix>/lib/<exe>/assets`, the Linux packages) | `crafts/camcraft/crates/post/src/data_dir.rs`, `crafts/camcraft/crates/post/src/data_dir_tests.rs` | P16 | — | carried |
| CAM8 | BluePrint-only | The Post dialog's declared options read once per post body (memoized), so it opens at once | `crafts/camcraft/crates/post/src/post/options_parse.rs` | P16 | — | carried |
| CAM9 | hook | `fit_stock` about named part models (`models`), for the setup the host makes for one body | `crafts/camcraft/crates/app/src/stock_fit.rs`, `crafts/camcraft/crates/app/src/mcp/stock_fit_tools.rs` | P17 | — | carried |

## PCBCraft (`crafts/pcbcraft`, tangency-labs/pcbcraft `main`)

| ID | Kind | What | Files | Commits | Proposal | Status |
|---|---|---|---|---|---|---|
| PCB1 | hook | `standalone-window` cargo feature and `embedded` flag (no app bar, About renamed) | `crafts/pcbcraft/crates/app/Cargo.toml`, `crafts/pcbcraft/apps/pcbcraft/Cargo.toml`, `crafts/pcbcraft/crates/app/src/lib.rs`, `crafts/pcbcraft/crates/app/src/home.rs` | P0, P2, P4, P5, P7 | P1 | carried |
| PCB2 | hook + link | Host workspace API (`HostWorkspace`, `HostBoard`, ...), `chrome::icon_set()`, host settings page, board from face / send board | `crafts/pcbcraft/crates/app/src/embedded.rs`, `crafts/pcbcraft/crates/chrome/src/lib.rs`, `crafts/pcbcraft/crates/app/src/preferences.rs` | P2, P4, P5, P7 | P2 | carried |
| PCB3 | port | SolidCraft UI crates v0.51 era -> v0.54: `kit::Item` menus, `report_list` columns, `MenuItem`, `navigation_separator` | `crafts/pcbcraft/crates/chrome/src/part_form.rs`, `crafts/pcbcraft/crates/chrome/src/pcb_update.rs`, `crafts/pcbcraft/crates/chrome/src/ribbon_icons.rs`, `crafts/pcbcraft/crates/chrome/src/canvas_navigation.rs`, `crafts/pcbcraft/crates/chrome/src/workspace.rs`, `crafts/pcbcraft/crates/app/src/library_workspace.rs`, `crafts/pcbcraft/crates/app/src/render_workspace/native.rs` | P0, P2, P4, P5 | P3 | carried; drops when PCBCraft pins SolidCraft v0.54+ |

## FieldCraft (`crafts/fieldcraft`, tangency-labs/fieldcraft `develop`)

| ID | Kind | What | Files | Commits | Proposal | Status |
|---|---|---|---|---|---|---|
| FLD1 | link | Design link (RFC 0001 receiving end): `DesignLink`, `link_inbox`, `geometry.link`, re-resolution, solve refusal on broken picks | `crafts/fieldcraft/crates/io/src/link.rs`, `crafts/fieldcraft/crates/io/src/lib.rs`, `crafts/fieldcraft/crates/io/tests/file.rs`, `crafts/fieldcraft/crates/geometry/src/linked.rs`, `crafts/fieldcraft/crates/geometry/src/lib.rs`, `crafts/fieldcraft/crates/engine/src/cmd/link.rs`, `crafts/fieldcraft/crates/engine/src/cmd/mod.rs`, `crafts/fieldcraft/crates/engine/src/lib.rs`, `crafts/fieldcraft/crates/engine/src/cmd/file.rs`, `crafts/fieldcraft/crates/engine/src/catalogue.rs`, `crafts/fieldcraft/crates/engine/src/cmd/forms.rs`, `crafts/fieldcraft/crates/engine/src/cmd/geometry.rs`, `crafts/fieldcraft/crates/ui-egui/src/files.rs` | P3, P5 | F1 | carried |
| FLD2 | hook | Embedded host: `ModelApp::embedded`, `HostChrome`, study kept in the host file, host settings, `link_auto_update` | `crafts/fieldcraft/crates/ui-egui/src/lib.rs`, `crafts/fieldcraft/crates/ui-egui/src/toolbar.rs`, `crafts/fieldcraft/crates/ui-egui/src/browser.rs`, `crafts/fieldcraft/crates/ui-egui/src/document.rs`, `crafts/fieldcraft/crates/ui-egui/src/settings.rs`, `crafts/fieldcraft/crates/ui-egui/src/theme.rs`, `crafts/fieldcraft/crates/engine/src/cmd/file.rs` | P2, P3, P4, P5 | F2 | carried |
| FLD3 | hook | Offscreen viewport, `set_wgpu_offscreen` / `gpu::install_offscreen` | `crafts/fieldcraft/crates/ui-egui/src/gpu.rs` | P2 | F3 | carried |
| FLD4 | port | fontdb `memmap` and `Source::SharedFile` | `crafts/fieldcraft/Cargo.toml`, `crafts/fieldcraft/Cargo.lock`, `crafts/fieldcraft/crates/ui-egui/src/fonts.rs` | P1, P3 | F4 | carried |
| FLD5 | port | SolidCraft v0.62 under the v0.57 pin: tessellation errors mapped by hand (`tess_error`), the extrude Extent's `to2_ref` and `to_next` | `crafts/fieldcraft/crates/geometry/src/lib.rs`, `crafts/fieldcraft/crates/geometry/src/sample.rs` | — | — | carried |

## Dutchman (`crafts/dutchman`, dutchman-cad/dutchman `main`)

No fork changes. Dutchman is built into a wasm plugin by `xtask/src/bundle_plugins.rs` (see CORE4).

## SolidCraft core (repo root, through `origin/scan-gaps`)

| ID | Kind | What | Files | Commits | Proposal | Status |
|---|---|---|---|---|---|---|
| CORE1 | hook | `ui_text::add_fallback`: other apps' catalogs after the installed ones | `crates/ui-text/src/lib.rs` | P2 | S1 | carried |
| CORE2 | hook | `ui_kit::icons::add_fallback`: another app's icon set under the host's | `crates/ui-kit/src/icons/mod.rs`, `crates/ui-kit/src/icons/svg_tests.rs` | P2 | S2 | carried |
| CORE3 | hook | window-gpu runner keeps a logic-only pass's input for the next UI pass | `crates/window-gpu/src/runner.rs` | P4 | S3 | dropped 2026-12-12: since SolidCraft v0.62 (#25780) a logic-only pass does not run the input hook, so its input waits for the next painted pass |
| CORE4 | hook | Bundled plugins approved by the app; Dutchman as a built-in importer | `crates/engine/src/plugin.rs`, `crates/engine/src/plugin/bundled.rs`, `crates/engine/src/plugin/import.rs`, `crates/engine/src/plugin/import_consent.rs`, `crates/engine/src/plugin/package.rs`, `crates/engine/src/plugin/tests.rs`, `crates/engine/Cargo.toml`, `xtask/src/bundle_plugins.rs`, `xtask/src/main.rs`, `xtask/Cargo.toml`, `docs/plugins.md` | P1, P7 | S4 | carried |
| CORE5 | BluePrint-only | One tree, one kernel, one UI stack: the `[patch]` blocks and the `blueprint-crafts` crate | `Cargo.toml`, `crates/blueprint-crafts/Cargo.toml`, `crates/blueprint-crafts/src/lib.rs` | P0, P2, P3, P6 | — | carried |
| CORE6 | BluePrint-only | Craft workspaces in the switcher, one app bar, settings, start, keep | `crates/ui-egui/src/craft_workspaces.rs`, `crates/ui-egui/src/craft_settings.rs`, `crates/ui-egui/src/craft_start.rs`, `crates/ui-egui/src/craft_keep.rs`, `crates/ui-egui/src/lib.rs`, `crates/ui-egui/src/toolbar.rs`, `crates/ui-egui/src/workspace.rs`, `crates/ui-egui/src/context_menu.rs`, `crates/ui-egui/src/control.rs`, `crates/ui-egui/src/control_params.rs`, `crates/ui-egui/src/prefs.rs`, `crates/ui-egui/src/documents.rs`, `crates/ui-egui/src/save_job.rs`, `crates/ui-egui/src/shortcut_box.rs`, `crates/ui-egui/src/menu_tests.rs`, `crates/ui-egui/tests/window_widths.rs`, `crates/ui-egui/Cargo.toml`, `crates/look/icons/design/requested_icons.txt`, `assets/locales/pending/craft-workspaces.json`, `assets/locales/pending/craft-start.json`, `apps/solidcraft/Cargo.toml`, `apps/solidcraft/src/main.rs`, `apps/solidcraft-cli/src/lib.rs`, `docs/control-protocol.md`, `crates/ui-egui/src/modules/command_search.rs`, `crates/ui-egui/src/modules/status_line.rs` | P1, P2, P4, P5 | — | carried |
| CORE7 | BluePrint-only | Live links from Design: Simulate (`craft_link`), Manufacture (`cam_link`), Electronics (`pcb_link`) | `crates/ui-egui/src/craft_link.rs`, `crates/ui-egui/src/craft_link_tests.rs`, `crates/ui-egui/src/cam_link.rs`, `crates/ui-egui/src/pcb_link.rs`, `crates/ui-egui/src/browser.rs`, `crates/engine/src/cmd/craft_link.rs`, `crates/engine/src/cmd/mod.rs`, `crates/engine/src/schema/craft_link.rs`, `crates/engine/src/schema/mod.rs`, `crates/doc/src/naming.rs`, `assets/locales/pending/craft-link.json`, `assets/locales/pending/cam-link.json`, `assets/locales/pending/pcb-link.json`, `docs/blueprint/shared-model.md`, `tests/kernel-cases/EXEMPT`, `crates/ui-egui/src/context_menu_browser.rs`, `crates/ui-egui/src/context_menu_view.rs` | P3, P4, P5, P6, P7 | — | carried |
| CORE8 | BluePrint-only | Packaging ships the bundled plugins, and CamCraft's posts and machines on every platform | `packaging/linux/nfpm.yaml`, `packaging/linux/package.sh`, `packaging/macos/package.sh`, `packaging/linux/flatpak/io.tangencylabs.solidcraft.bundle.yml`, `packaging/linux/snap/snapcraft.yaml`, `packaging/windows/package.ps1`, `packaging/windows/check-msi-scopes.ps1`, `assets/platforms/windows/solidcraft.wxs` | P1, P15, P16 | — | carried |
| CORE9 | BluePrint-only | The board's parts' 3D models when it is sent to Design (`pcb_models`): the model library setting, KiCad paths to STEP | `crates/ui-egui/src/pcb_models.rs`, `assets/locales/pending/pcb-models.json` | P9 | — | carried |
| CORE10 | hook | Memory relief after the plugin compile: the background Cranelift compile's engine (and its scratch) is swapped for a fresh one off the disk cache, then the allocator gives pages back | `apps/solidcraft/src/memory_relief.rs`, `crates/craft-plugin-wasm/src/lib.rs`, `crates/craft-plugin-wasm/src/native.rs`, `crates/craft-plugin-wasm/src/native/tests.rs`, `crates/engine/src/plugin.rs` | P16 | — | carried |
| CORE11 | BluePrint-only | Linked work out of date made plain in Design (stale notice above the usage notice, browser badges), Send to, the first-visit tour | `crates/ui-egui/src/craft_stale.rs`, `crates/ui-egui/src/craft_send.rs`, `crates/ui-egui/src/craft_tour.rs`, `crates/ui-egui/src/usage_stats.rs`, `assets/locales/pending/craft-send.json`, `assets/locales/pending/craft-p16.json` | P13, P14, P15, P16, P17 | — | carried |
| CORE12 | BluePrint-only | Viewport touches: an untouched window's frame-rate readout reads Idle; the bounds of named bodies (Send Board to Design frames the board with its part) | `crates/ui-egui/src/frame_rate.rs`, `crates/ui-egui/src/viewport.rs`, `assets/locales/pending/craft-p17.json` | P9, P17 | — | carried |
