//! The label on the accent fill (#659, mkinney's review of PR #5342): the
//! face that draws it matches the contrast tier that grades its ink.
//! Regular text is body text (4.5:1); only a semibold or bold label may
//! take the 3:1 tier (decision 659, "Contrast rule").
//! Provenance: our own tests; no HSMWorks material.

use egui::{FontFamily, RawInput};

use super::accent_label;
use crate::egui_app::contrast;
use crate::egui_app::theme::Tokens;

/// The tier that a label in `family` must clear.
fn tier(family: &FontFamily) -> f64 {
    if *family == FontFamily::Proportional { contrast::BODY } else { contrast::DIM }
}

fn one_pass(ctx: &egui::Context) {
    ctx.run_ui(RawInput::default(), |_| {}).drop_without_applying_deltas();
}

#[test]
fn the_accent_label_is_semibold_where_its_ink_takes_the_bold_tier() {
    let ctx = egui::Context::default();
    solidcraft_look::fonts::install(&ctx);
    one_pass(&ctx);
    let semibold = FontFamily::Name(solidcraft_ui_kit::type_face::SEMIBOLD_FAMILY.into());
    for t in [Tokens::DARK, Tokens::LIGHT] {
        let (font, ink) = accent_label(&ctx, &t, 13.0);
        assert_eq!(font.family, semibold, "the accent label is drawn semibold");
        let r = contrast::ratio(ink, t.accent);
        assert!(r >= tier(&font.family), "{r:.2}:1 for {:?}", font.family);
        // White on the built-in accent is under the body tier: the
        // semibold face is what makes it pass.
        assert!(r < contrast::BODY, "{r:.2}:1 now clears 4.5:1; the face rule may relax");
    }
}

#[test]
fn a_regular_accent_label_takes_the_body_tier() {
    // No theme fonts: the semibold family is not bound, so the label is
    // regular and its ink must read as body text.
    let ctx = egui::Context::default();
    one_pass(&ctx);
    for t in [Tokens::DARK, Tokens::LIGHT] {
        let (font, ink) = accent_label(&ctx, &t, 13.0);
        assert_eq!(font.family, FontFamily::Proportional);
        let r = contrast::ratio(ink, t.accent);
        assert!(r >= tier(&font.family), "{r:.2}:1 regular on the accent");
    }
}
