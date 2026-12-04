//! SolidCraft: BluePrint Edition: links every Craft into the one app.
//!
//! Each Craft keeps its own crates under `crafts/`. This crate is where the app reaches them, so the
//! workspaces (Manufacture, Electronics, Simulate, Import) have one place to depend on.

pub use camcraft_ui as cam;
pub use camcraft_geometry as cam_geometry;
pub use dutchman_solidcraft as import;
pub use fieldcraft_ui_egui as sim;
/// FieldCraft below its interface, for the live link from Design to Simulate.
pub mod sim_core {
    pub use fieldcraft_engine as engine;
    pub use fieldcraft_geometry as geometry;
    pub use fieldcraft_io as io;
    pub use fieldcraft_model as model;
}
pub use pcbcraft_app as pcb;

/// The Crafts in this build, in the order the workspace switcher shows them.
pub const CRAFTS: [&str; 4] = ["Manufacture", "Electronics", "Simulate", "Import"];
