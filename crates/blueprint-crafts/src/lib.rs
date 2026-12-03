//! SolidCraft: BluePrint Edition: links every Craft into the one app.
//!
//! Each Craft keeps its own crates under `crafts/`. This crate is where the app reaches them, so the
//! workspaces (Manufacture, Electronics, Simulate, Import) have one place to depend on.

pub use camcraft_app as cam;
pub use dutchman_solidcraft as import;
pub use fieldcraft_ui_egui as sim;
pub use pcbcraft_app as pcb;

/// The Crafts in this build, in the order the workspace switcher shows them.
pub const CRAFTS: [&str; 4] = ["Manufacture", "Electronics", "Simulate", "Import"];
