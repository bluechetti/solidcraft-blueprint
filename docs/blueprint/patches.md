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
| CAM1 | hook | Embedded host shell: `EmbeddedShell`, host chrome switch, host-drawn ribbon and menus, host owns zoom | `crafts/camcraft/crates/ui/src/egui_app/shell_embedded.rs`, `crafts/camcraft/crates/ui/src/egui_app/panes/host.rs`, `crafts/camcraft/crates/ui/src/egui_app/shell.rs`, `crafts/camcraft/crates/ui/src/egui_app/ui_scale.rs`, `crafts/camcraft/crates/ui/src/egui_app/mod.rs`, `crafts/camcraft/crates/ui/src/egui_app/panes.rs`, `crafts/camcraft/crates/ui/src/egui_app/workspace/mod.rs`, `crafts/camcraft/crates/ui/src/egui_app/workspace/cards.rs`, `crafts/camcraft/crates/ui/src/egui_app/settings_window.rs` | P2, P4, P5, P6, P7 | C1 | carried |
| CAM2 | hook | In-process MCP line, `mcp_host::answer_line` | `crafts/camcraft/crates/ui/src/mcp_host.rs` | P6 | C2 | carried |
| CAM3 | link | Linked source body (`SCLINK01`) with persistent face names; broken picks block Generate | `crafts/camcraft/crates/kernel/src/solidcraft/mod.rs`, `crafts/camcraft/crates/kernel/src/solidcraft/cache.rs`, `crafts/camcraft/crates/geometry/src/solidcraft.rs`, `crafts/camcraft/crates/ui/src/state.rs`, `crafts/camcraft/crates/ui/src/gen_worker.rs` | P5, P6, P7 | C3 | carried |
| CAM4 | port | boa 0.22, for the icu 2.3 that SolidCraft's Python engine uses | `crafts/camcraft/Cargo.toml` | P0 | C4 | carried |
| CAM5 | port | solidcore API skew (`S::Sweep`, `BrepData::from_brep`) and the removed theme accent | `crafts/camcraft/crates/kernel/src/mesh_bound.rs`, `crafts/camcraft/crates/kernel/src/mesh_distance.rs`, `crafts/camcraft/crates/kernel/src/solidcore_import.rs`, `crafts/camcraft/crates/ui-kit/src/theme/skin.rs`, `crafts/camcraft/crates/ui/src/state_picked.rs` | P0, P2, P5 | — | carried; drops when CamCraft moves its solidcore and SolidCraft pins |
| CAM6 | BluePrint-only | Host look: browser rows, painted chrome and cards drawn the SolidCraft way | `crafts/camcraft/crates/ui/src/egui_app/host_look.rs`, `crafts/camcraft/crates/ui/src/egui_app/browser_pane.rs`, `crafts/camcraft/crates/ui/src/egui_app/painted.rs` | P6 | — | carried |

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

## Dutchman (`crafts/dutchman`, dutchman-cad/dutchman `main`)

No fork changes. Dutchman is built into a wasm plugin by `xtask/src/bundle_plugins.rs` (see CORE4).

## SolidCraft core (repo root, through `origin/scan-gaps`)

| ID | Kind | What | Files | Commits | Proposal | Status |
|---|---|---|---|---|---|---|
| CORE1 | hook | `ui_text::add_fallback`: other apps' catalogs after the installed ones | `crates/ui-text/src/lib.rs` | P2 | S1 | carried |
| CORE2 | hook | `ui_kit::icons::add_fallback`: another app's icon set under the host's | `crates/ui-kit/src/icons/mod.rs`, `crates/ui-kit/src/icons/svg_tests.rs` | P2 | S2 | carried |
| CORE3 | hook | window-gpu runner keeps a logic-only pass's input for the next UI pass | `crates/window-gpu/src/runner.rs` | P4 | S3 | carried |
| CORE4 | hook | Bundled plugins approved by the app; Dutchman as a built-in importer | `crates/engine/src/plugin.rs`, `crates/engine/src/plugin/bundled.rs`, `crates/engine/src/plugin/import.rs`, `crates/engine/src/plugin/import_consent.rs`, `crates/engine/src/plugin/package.rs`, `crates/engine/src/plugin/tests.rs`, `crates/engine/Cargo.toml`, `xtask/src/bundle_plugins.rs`, `xtask/src/main.rs`, `xtask/Cargo.toml`, `docs/plugins.md` | P1, P7 | S4 | carried |
| CORE5 | BluePrint-only | One tree, one kernel, one UI stack: the `[patch]` blocks and the `blueprint-crafts` crate | `Cargo.toml`, `crates/blueprint-crafts/Cargo.toml`, `crates/blueprint-crafts/src/lib.rs` | P0, P2, P3, P6 | — | carried |
| CORE6 | BluePrint-only | Craft workspaces in the switcher, one app bar, settings, start, keep | `crates/ui-egui/src/craft_workspaces.rs`, `crates/ui-egui/src/craft_settings.rs`, `crates/ui-egui/src/craft_start.rs`, `crates/ui-egui/src/craft_keep.rs`, `crates/ui-egui/src/lib.rs`, `crates/ui-egui/src/toolbar.rs`, `crates/ui-egui/src/workspace.rs`, `crates/ui-egui/src/context_menu.rs`, `crates/ui-egui/src/control.rs`, `crates/ui-egui/src/control_params.rs`, `crates/ui-egui/src/prefs.rs`, `crates/ui-egui/src/documents.rs`, `crates/ui-egui/src/save_job.rs`, `crates/ui-egui/src/shortcut_box.rs`, `crates/ui-egui/src/menu_tests.rs`, `crates/ui-egui/tests/window_widths.rs`, `crates/ui-egui/Cargo.toml`, `crates/look/icons/design/requested_icons.txt`, `assets/locales/pending/craft-workspaces.json`, `assets/locales/pending/craft-start.json`, `apps/solidcraft/Cargo.toml`, `apps/solidcraft/src/main.rs`, `apps/solidcraft-cli/src/lib.rs`, `docs/control-protocol.md` | P1, P2, P4, P5 | — | carried |
| CORE7 | BluePrint-only | Live links from Design: Simulate (`craft_link`), Manufacture (`cam_link`), Electronics (`pcb_link`) | `crates/ui-egui/src/craft_link.rs`, `crates/ui-egui/src/craft_link_tests.rs`, `crates/ui-egui/src/cam_link.rs`, `crates/ui-egui/src/pcb_link.rs`, `crates/ui-egui/src/browser.rs`, `crates/engine/src/cmd/craft_link.rs`, `crates/engine/src/cmd/mod.rs`, `crates/engine/src/schema/craft_link.rs`, `crates/engine/src/schema/mod.rs`, `crates/doc/src/naming.rs`, `assets/locales/pending/craft-link.json`, `assets/locales/pending/cam-link.json`, `assets/locales/pending/pcb-link.json`, `docs/blueprint/shared-model.md`, `tests/kernel-cases/EXEMPT` | P3, P4, P5, P6, P7 | — | carried |
| CORE8 | BluePrint-only | Packaging ships the bundled plugins | `packaging/linux/nfpm.yaml`, `packaging/linux/package.sh`, `packaging/macos/package.sh` | P1 | — | carried |
