//! BluePrint Edition: PCBCraft's status bar, folded into the host's. Embedded, the bar's left
//! end (the project, the board's layer and airwires, DRC, tool hints and errors) is gathered
//! here instead of drawn: the host's status bar shows it when that bar is on, and otherwise it is
//! painted along the canvas's bottom-left edge, level with the navigation bar, as SolidCraft
//! shows a state over its view. The grid and units move into the navigation bar's Grid menu
//! (`pcbcraft_chrome::canvas_navigation`).
use egui::{RichText, Ui};

/// One item of the bar's left end.
#[derive(Clone, Debug)]
enum Note {
    /// The project's (or library's) name: the host's tab names the design, so its bar leaves it out.
    /// With its hover text (where the project is) in PCBCraft's own bar.
    Name(RichText, Option<String>),
    Text(RichText),
    Error(String),
    /// A status warning (its automation key, its text): upstream's lost-net-names line.
    Warning(&'static str, String),
    Truncated(RichText),
    CancelPour,
    /// Upstream's "Add as reference" for a refused driving dimension; in PCBCraft's own bar only.
    AddReference,
}

/// What was clicked in PCBCraft's own bar ([`Notes::show`]).
#[derive(Clone, Copy, Debug, Default)]
pub(crate) struct Clicked {
    pub(crate) cancel_pour: bool,
    pub(crate) add_reference: bool,
}

/// The bar's left end, in order.
#[derive(Clone, Debug, Default)]
pub(crate) struct Notes {
    notes: Vec<Note>,
    /// The pointer's grid coordinates, for the host's bar.
    pointer: Option<String>,
    /// The host's status bar shows the notes ([`crate::PcbApp::set_host_status_bar`]).
    pub(crate) on_host_bar: bool,
    /// Cancel pour was clicked on the canvas; the next frame cancels it.
    cancel: bool,
}

impl Notes {
    pub(crate) fn name(&mut self, text: impl Into<RichText>) {
        self.notes.push(Note::Name(text.into(), None));
    }

    /// [`Self::name`], with `hover` shown over it in PCBCraft's own bar.
    pub(crate) fn name_with_hover(&mut self, text: impl Into<RichText>, hover: String) {
        self.notes.push(Note::Name(text.into(), Some(hover)));
    }

    pub(crate) fn warning(&mut self, key: &'static str, text: &str) {
        self.notes.push(Note::Warning(key, text.to_owned()));
    }

    pub(crate) fn add_reference(&mut self) {
        self.notes.push(Note::AddReference);
    }

    pub(crate) fn label(&mut self, text: impl Into<RichText>) {
        self.notes.push(Note::Text(text.into()));
    }

    pub(crate) fn error(&mut self, text: &str) {
        self.notes.push(Note::Error(text.to_owned()));
    }

    pub(crate) fn truncated(&mut self, text: RichText) {
        self.notes.push(Note::Truncated(text));
    }

    pub(crate) fn cancel_pour(&mut self) {
        self.notes.push(Note::CancelPour);
    }

    /// Keep this frame's `notes` and the pointer's coordinates; the host bar's switch stays.
    pub(crate) fn replace(&mut self, notes: Notes, pointer: Option<String>) {
        self.notes = notes.notes;
        self.pointer = pointer;
    }

    pub(crate) fn take_cancel(&mut self) -> bool {
        std::mem::take(&mut self.cancel)
    }

    /// Draw the notes in PCBCraft's own bar; what was clicked there.
    pub(crate) fn show(&self, ui: &mut Ui, cancelable: bool) -> Clicked {
        let mut clicked = Clicked::default();
        for note in &self.notes {
            match note {
                Note::Name(text, Some(hover)) => drop(ui.label(text.clone()).on_hover_text(hover.as_str())),
                Note::Name(text, None) | Note::Text(text) => drop(ui.label(text.clone())),
                Note::Error(text) => drop(ui.label(pcbcraft_chrome::shell::error(text.as_str()))),
                Note::Warning(key, text) => drop(pcbcraft_chrome::controls::warning(ui, key, text)),
                Note::Truncated(text) => drop(ui.add(egui::Label::new(text.clone()).truncate())),
                Note::CancelPour if cancelable => clicked.cancel_pour = pcbcraft_chrome::controls::small_button(ui, "Cancel pour").clicked(),
                Note::CancelPour => {}
                Note::AddReference => clicked.add_reference = pcbcraft_chrome::controls::small_button(ui, "Add as reference").clicked(),
            }
        }
        clicked
    }

    /// The notes as the host's bar shows them: each text, and whether it is an error. The
    /// project's name is left out: the host's tab names the design.
    pub(crate) fn texts(&self) -> Vec<(String, bool)> {
        self.notes
            .iter()
            .filter_map(|note| match note {
                Note::Text(text) | Note::Truncated(text) => Some((text.text().to_owned(), false)),
                Note::Error(text) | Note::Warning(_, text) => Some((text.clone(), true)),
                Note::Name(..) | Note::CancelPour | Note::AddReference => None,
            })
            .collect()
    }

    pub(crate) fn pointer(&self) -> Option<&str> {
        self.pointer.as_deref()
    }

    /// Paint the notes along the bottom-left of the canvas's free `area`, level with the
    /// navigation bar `bar` (or its row when there is none), in SolidCraft's dim view text and
    /// rules; what does not fit before the bar is left out. Cancel pour is a kit button there
    /// even while the host's bar shows the texts.
    pub(crate) fn paint(&mut self, ui: &mut Ui, area: egui::Rect, bar: Option<egui::Rect>) {
        let texts = if self.on_host_bar { Vec::new() } else { self.texts() };
        let cancel = self.notes.iter().any(|note| matches!(note, Note::CancelPour));
        if pcbcraft_chrome::shell::canvas_notes(ui, area, bar, &texts, cancel) {
            self.cancel = true;
        }
    }
}
