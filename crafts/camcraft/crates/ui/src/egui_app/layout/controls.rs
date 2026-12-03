//! Basic form controls routed through the layout seam (#1122): buttons,
//! check boxes, read-only list rows and notes, radio choices and number
//! fields, so pages do not call raw `ui.button` / `ui.small_button` /
//! `ui.checkbox` / `ui.label` / `ui.add` / `ui.radio_value` directly and a
//! future look or kit can restyle them in one place.
//!
//! Provenance: our own thin wrappers over egui's `Ui` controls (vendored
//! egui 0.36 docs) and SolidCraft's public kit number field; no vendor
//! material involved.

use std::ops::RangeInclusive;

use egui::emath::Numeric;
use egui::{Button, Label, Response, RichText, Ui, Vec2, WidgetText};

use crate::egui_app::fields::numeric::{self, Field};

/// A form action button (e.g. "Detect holes").
pub fn button(ui: &mut Ui, label: impl Into<WidgetText>) -> Response {
    super::kit_button(ui, true, false, label)
}

/// A form action button that is greyed out while `enabled` is false
/// (e.g. "Add skim" at the skim limit).
pub fn button_enabled(ui: &mut Ui, enabled: bool, label: impl Into<WidgetText>) -> Response {
    super::kit_button(ui, enabled, false, label)
}

/// A compact inline button that is greyed out while `enabled` is false.
pub fn small_button_enabled(ui: &mut Ui, enabled: bool, label: impl Into<WidgetText>) -> Response {
    super::kit_button(ui, enabled, true, label)
}

/// A check box with its own caption, for a box that is not a property
/// row (a group header's switch); a row uses `check_row`.
pub fn checkbox(ui: &mut Ui, v: &mut bool, label: impl Into<WidgetText>) -> Response {
    super::kit_checkbox(ui, v, label)
}

/// A compact inline button inside a list or row (e.g. "Remove 1").
pub fn small_button(ui: &mut Ui, label: impl Into<WidgetText>) -> Response {
    super::kit_button(ui, true, true, label)
}

/// One read-only text row in a form list (e.g. a detected hole entry).
pub fn list_row(ui: &mut Ui, text: impl Into<WidgetText>) -> Response {
    ui.label(text)
}

/// [`list_row`] cut to the width it has, with an ellipsis (a picked
/// edge's long name in a list).
pub fn list_row_truncated(ui: &mut Ui, text: impl Into<WidgetText>) -> Response {
    ui.add(Label::new(text).truncate())
}

/// A dimmed line that wraps, standing alone in a group (e.g. why a group
/// is not taken). A line under a row uses `consequence`.
pub fn note(ui: &mut Ui, text: impl Into<String>) -> Response {
    ui.add(Label::new(RichText::new(text).weak()).wrap())
}

/// A number field inside a `prop_row`, at its own width: the kit number
/// field under the seam's commit policy (`fields::numeric`, #5038), so
/// focus that leaves without typing writes nothing. It joins the pane's
/// Tab / Enter ring (#2516) and is named by the row's label (#1119).
pub(in crate::egui_app) fn drag_row<T: Numeric>(ui: &mut Ui, v: &mut T, range: RangeInclusive<T>, field: Field<'_>) -> Response {
    let r = numeric::add(ui, v, range, field);
    seam_field(ui, r)
}

/// [`drag_row`] at the control column's width (`CTRL_W`).
pub(in crate::egui_app) fn drag_sized_row<T: Numeric>(ui: &mut Ui, v: &mut T, range: RangeInclusive<T>, field: Field<'_>) -> Response {
    let size = Vec2::new(super::CTRL_W, ui.spacing().interact_size.y);
    drag_row(ui, v, range, Field { size: Some(size), ..field })
}

fn seam_field(ui: &Ui, r: Response) -> Response {
    super::field_ring::register(ui, r.id);
    super::name_by_row(ui, r)
}

/// One radio choice inside a `prop_row` or stacked group.
pub fn radio_value<V: PartialEq>(
    ui: &mut Ui,
    current: &mut V,
    value: V,
    label: impl Into<WidgetText>,
) -> Response {
    ui.radio_value(current, value, label)
}

/// Two mutually exclusive radio choices laid out in order (inside a
/// right-to-left `prop_row`, `first` sits to the right of `second`).
pub fn radio_pair<V: PartialEq>(ui: &mut Ui, current: &mut V, first: (V, &str), second: (V, &str)) {
    radio_value(ui, current, first.0, first.1);
    radio_value(ui, current, second.0, second.1);
}

/// [`list_row`] that wraps at the width it has (a long reason line).
pub fn list_row_wrapped(ui: &mut Ui, text: impl Into<WidgetText>) -> Response {
    ui.add(Label::new(text).wrap())
}

/// A read-out that the user cannot select (an echo of a derived value).
pub fn readout(ui: &mut Ui, text: impl Into<WidgetText>) -> Response {
    ui.add(Label::new(text).selectable(false))
}

/// A compact button that shows if its choice is `selected` and is greyed
/// out while `enabled` is false (a role choice in a list row).
pub fn choice_button_enabled(ui: &mut Ui, enabled: bool, selected: bool, label: impl Into<WidgetText>) -> Response {
    ui.add_enabled(enabled, Button::selectable(selected, label))
}
