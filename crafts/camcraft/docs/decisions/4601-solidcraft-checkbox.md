## #4601 - Stage one SolidCraft checkbox locally

Use SolidCraft only for Contour → Feeds → Climb milling. Keep the Camcraft
form row, its clickable caption, and the draft and command path. Put the
adapter in `camcraft-ui` because the full kit also depends on its viewport
crates. Keep the native form row as the fallback if the kit cannot be shared
or verified. A controls-only package could let us move the adapter into
`camcraft-ui-kit` later. Leave #4602 for a separate staging step.

### Local inputs

Superseded on 2026-11-29 by `docs/decisions/655-solidcraft-ui-kit.md`: the
SolidCraft crates now come from a pinned git rev of the public repository.
The two patched archives are gone: `egui_kittest` comes from the same rev and
`egui_dock` is the unchanged crates.io release (decision `658-egui-037.md`).
The rest of this section is the history of the local pilot.

This commit is for local verification. The manifest paths need the clean
SolidCraft checkout at `76270f287431560d5d62555e933b4ca63493c4a4`, outside
Camcraft. Provision `.local-solidcraft/` from the tested pilot snapshot;
keep its two public packages untracked and retain their license notices:

| Public crates.io archive | Archive SHA-256 | Local change |
| --- | --- | --- |
| `egui_dock-0.22.0.crate` (MIT) | `96c26ec38a0fa7191158a6917ccccb1d1d53a39f3b916500f8df4a8c7b75d7dd` | `src/widgets/dock_area/show/separator.rs`: give dock and floating resize handles accessible names. Retain `LICENSE`. |
| `egui_kittest-0.37.0.crate` (MIT or Apache-2.0) | `0979c2e37860fcf13a2bea77508607f067a9a6a84ba9bd47b5e298582fb59b86` | `src/wgpu.rs`: wrap the selected adapter in `Some`, as required by the patched renderer. Retain `LICENSE-APACHE` and `LICENSE-MIT` from the pilot snapshot. |

The 63-file snapshot checksum is
`8a780754be8190577f3fed995c2dc693ebc028159f36995478c52a6f357bfae0`.
To reproduce it, sort the `.local-solidcraft/` paths and hash the manifest
of per-file SHA-256 checksums and relative paths.

### Staging and verification

Port the tested scratch diff from `eccebb867cde9e2ae2477559469f915d963074cd`
to `4479ca1dfc41ff52e174a087f6ff84e174f4c124`. Four paths changed on both
bases. `Cargo.toml` and `Cargo.lock` keep the new Camcraft path-kernel entry.
`crates/ui/src/egui_app/tests.rs` keeps the new holder test modules.
`crates/ui/src/egui_app/tool_library_dialog/holders.rs` keeps the new holder
file commands and applies the pilot's egui role change to the search field.
The hunks merged without conflicts. The other 30 pilot paths had no base
changes. Draft PR #4609 overlaps the accessibility work and is not part of
this staging tree.

Run the native desktop build, the 26 pilot tests and the WCS accessibility
subset on the exact staging tree. Check the checkbox in both themes at
1366×768. Before any publication, record access and redistribution terms for
the pinned SolidCraft dependencies and establish a reproducible source for
authorized contributors and runners.
