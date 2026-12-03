//! The icons that SolidCraft's kit paints inside its own controls (#655,
//! decision 655-solidcraft-ui-kit): the drop-down chevron (`chevron`) and
//! the closed disclosure chevron (`chevron_right`). The kit resolves them
//! from the icon set that the host installs; with none installed it paints
//! nothing, and a kit drop-down looked like a number field. CamCraft
//! installs a set of its own with only these two masters, not SolidCraft's
//! icon artwork.
//! Provenance: the Tabler Icons `chevron-down` / `chevron-right` geometry
//! (MIT, assets/ui/LICENSES.md), drawn through SolidCraft's public kit
//! icon API (decision 655). `icons.rs` lists these masters (`KIT_GLYPHS`)
//! and re-exports the install, so it references every icon of the UI.

use solidcraft_ui_kit::icons::{self, IconData, IconSet};

use crate::egui_app::icons::KIT_GLYPHS;

/// The masters, by the names the kit asks for, on the kit's 64-unit grid
/// (the kit scales a master by `px / 64`). `currentColor` is the kit's
/// `line` role; the kit's ink finish tints it.
const CHEVRON: &str = r#"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 64 64"><path d="M16 24L32 40L48 24" fill="none" stroke="currentColor" stroke-width="5" stroke-linejoin="round" stroke-linecap="round"/></svg>"#;
const CHEVRON_RIGHT: &str = r#"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 64 64"><path d="M24 16L40 32L24 48" fill="none" stroke="currentColor" stroke-width="5" stroke-linejoin="round" stroke-linecap="round"/></svg>"#;

/// CamCraft's kit icon data: one colour role (`line`, the stroke of both
/// masters) and the two masters. The role's light and dark values only
/// show where a caller paints without an ink; the kit's controls pass one.
const DATA: IconData = IconData {
    role_names: &["line"],
    role_source_hex: &["#000000"],
    palette: [&[[60, 64, 72]], &[[200, 204, 212]]],
    accent_names: &[],
    accents: &[],
    accent_variants: &[],
    masters: &[(KIT_GLYPHS[0], "flat", CHEVRON), (KIT_GLYPHS[1], "flat", CHEVRON_RIGHT)],
    aliases: &[],
    icon_accents: &[],
    danger_accent: "",
};

static KIT_ICONS: IconSet = IconSet::new(DATA);

/// Install the set before the kit paints its first control. The kit's
/// install is process-wide and keeps the first set, so one call covers
/// every window and every test context, and a later call does nothing.
pub(crate) fn ensure_installed() {
    icons::install(&KIT_ICONS);
}

#[cfg(test)]
mod tests {
    use std::sync::{Arc, Mutex};

    use egui::{Rect, Shape, TextureId, Vec2};
    use solidcraft_ui_kit::icons::Look;

    use super::*;
    use crate::egui_app::test_harness::Harness;

    /// Each master resolves in our set and paints pixels at the size the
    /// kit draws it (an empty role or a wrong grid paints none).
    #[test]
    fn the_kit_chevrons_resolve_and_paint_pixels() {
        ensure_installed();
        for name in ["chevron", "chevron_right"] {
            let r = icons::resolve(name);
            assert!(!r.placeholder, "{name} resolves to the placeholder");
            for dark in [false, true] {
                let doc = icons::doc_for(r.master, 16).unwrap_or_else(|| panic!("{name} has no master"));
                let look = Look::themed(dark, r.accent, solidcraft_theme::ColorVision::default());
                let pm = icons::render(doc, look, 16).unwrap_or_else(|| panic!("{name} does not render"));
                let inked = pm.pixels().iter().filter(|p| p.alpha() > 0).count();
                assert!(inked >= 16, "{name} (dark {dark}) paints {inked} pixels of 256");
            }
        }
    }

    /// Every textured mesh (not the font atlas) that the frame painted.
    fn icon_meshes<S>(h: &Harness<'_, S>) -> Vec<Rect> {
        fn walk(shape: &Shape, out: &mut Vec<Rect>) {
            match shape {
                Shape::Vec(v) => v.iter().for_each(|s| walk(s, out)),
                Shape::Mesh(m) if m.texture_id != TextureId::default() => out.push(m.calc_bounds()),
                _ => {}
            }
        }
        let mut out = Vec::new();
        for c in &h.output().shapes {
            walk(&c.shape, &mut out);
        }
        out
    }

    /// The user saw "Flood" and "6.0 mm" in the same box: the seam's kit
    /// drop-down had no chevron. It now paints one inside its own rect.
    #[test]
    fn a_seam_drop_down_paints_its_chevron() {
        let field = Arc::new(Mutex::new(Rect::NOTHING));
        let seen = Arc::clone(&field);
        let mut h = Harness::builder().with_size(Vec2::new(300.0, 120.0)).build_ui(move |ui| {
            let mut selected = 1;
            let r = super::super::kit_dropdown(ui, "coolant", &mut selected, &["Off", "Flood", "Mist"], 140.0);
            if let Ok(mut f) = seen.lock() {
                *f = r.rect;
            }
        });
        h.run_steps(2);
        let field = field.lock().map(|f| *f).unwrap_or(Rect::NOTHING);
        assert!(field.is_positive(), "the drop-down was laid out");
        let meshes = icon_meshes(&h);
        assert!(
            meshes.iter().any(|m| field.expand(1.0).contains_rect(*m) && m.center().x > field.center().x),
            "no chevron painted in the right half of the drop-down {field:?}; icon meshes: {meshes:?}"
        );
    }
}
