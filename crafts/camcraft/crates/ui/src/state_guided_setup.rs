//! Transient New setup fields and Finish dispatch for our setup guide (#4568).

use camcraft_app::commands::setup::guide::{SetupGuideBlock, SetupGuideDraft};
use camcraft_app::geometry::Point3;
use camcraft_app::machine::library::MachineSource;
use camcraft_app::schema::Location;
use camcraft_app::stock::StockShape;
use camcraft_app::{model, setup, setup_mount};

use super::{ErrorScope, SetupPage, State, StockUi, UiTarget};

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub(crate) enum Step {
    Machine,
    Stock,
    Origin,
    Review,
}

impl Step {
    pub(crate) const ALL: [Self; 4] = [Self::Machine, Self::Stock, Self::Origin, Self::Review];

    pub(crate) fn index(self) -> usize {
        self as usize
    }

    pub(crate) fn title(self) -> &'static str {
        match self {
            Self::Machine => "Machine",
            Self::Stock => "Stock",
            Self::Origin => "Work origin",
            Self::Review => "Review",
        }
    }
}

#[derive(Clone, Debug)]
pub(crate) struct GuidedSetup {
    pub(crate) step: Step,
    pub(crate) focus_step: bool,
    pub(crate) first: bool,
    pub(crate) name: Option<String>,
    pub(crate) machine_names: Vec<String>,
    pub(crate) machine_index: usize,
    pub(crate) document_machine: String,
    machine_sources: Vec<MachineSource>,
    pub(crate) set_block: bool,
    pub(crate) block_size: [f64; 3],
    pub(crate) block_position: Point3,
    pub(crate) set_origin: bool,
    pub(crate) origin: Point3,
    pub(crate) confirm: bool,
    pub(crate) affects_operations: bool,
    pub(crate) finish_error: Option<String>,
    scope_revision: Option<u64>,
    checked: Option<(Check, Result<String, String>)>,
    #[cfg(test)]
    pub(crate) validation_checks: usize,
}

#[derive(Clone, Debug, PartialEq, Eq)]
struct Check {
    revision: u64,
    step: Step,
    machine: usize,
    block: Option<([u64; 3], [u64; 3])>,
    origin: Option<[u64; 3]>,
    confirm: bool,
}

fn point_bits(p: Point3) -> [u64; 3] {
    [p.x, p.y, p.z].map(f64::to_bits)
}

impl GuidedSetup {
    pub(crate) fn new(state: &State, machines: Vec<(String, MachineSource)>) -> Self {
        let first = setup::first(&state.world).is_none();
        let defaults = StockUi::default();
        let mut block_size = [defaults.dx, defaults.dy, defaults.dz];
        let mut block_position = Point3::ZERO;
        let mut origin = Point3::ZERO;
        if first {
            if let Some(entity) = setup::stock_entity(&state.world, None)
                && let Some(StockShape::Box { dx, dy, dz }) =
                    model::stock_def_of(&state.world, &entity)
            {
                block_size = [dx, dy, dz];
                block_position = model::location_of(&state.world, &entity).unwrap_or(Point3::ZERO);
            }
            if let Some(entity) = setup::wcs_entity(&state.world, None) {
                origin = model::location_of(&state.world, &entity).unwrap_or(Point3::ZERO);
            }
        }
        let (names, machine_sources): (Vec<_>, Vec<_>) = machines.into_iter().unzip();
        let mut machine_names = vec!["Follow the document".to_owned()];
        machine_names.extend(names);
        Self {
            step: Step::Machine,
            focus_step: true,
            first,
            name: setup::next_setup_name(&state.world),
            machine_names,
            machine_index: 0,
            document_machine: String::new(),
            machine_sources,
            set_block: false,
            block_size,
            block_position,
            set_origin: false,
            origin,
            confirm: false,
            affects_operations: false,
            finish_error: None,
            scope_revision: None,
            checked: None,
            #[cfg(test)]
            validation_checks: 0,
        }
    }

    pub(crate) fn go_to(&mut self, step: Step) {
        self.step = step;
        self.focus_step = true;
        self.confirm = false;
        self.finish_error = None;
    }

    pub(crate) fn refresh_scope(&mut self, state: &State) {
        if self.scope_revision == Some(state.doc_version) {
            return;
        }
        self.scope_revision = Some(state.doc_version);
        self.confirm = false;
        self.document_machine =
            setup_mount::machine_label(&setup_mount::document_machine(&state.world));
        self.affects_operations = self.first
            && setup::operation_order(&state.world)
                .into_iter()
                .any(|(_, entity)| {
                    model::operation_of(&state.world, &entity).is_some_and(|op| op.setup.is_none())
                });
    }

    pub(crate) fn needs_confirmation(&self) -> bool {
        self.affects_operations && (self.machine_index != 0 || self.set_block || self.set_origin)
    }

    fn draft(&self) -> SetupGuideDraft {
        SetupGuideDraft {
            name: self.name.clone(),
            machine: self
                .machine_index
                .checked_sub(1)
                .and_then(|i| self.machine_sources.get(i))
                .cloned(),
            block: (self.step >= Step::Stock && self.set_block).then(|| SetupGuideBlock {
                size: self.block_size,
                location: Location {
                    pos: self.block_position,
                    ..Default::default()
                },
            }),
            origin: (self.step >= Step::Origin && self.set_origin).then_some(self.origin),
            // Earlier steps validate inputs only. Review requires the real acknowledgement.
            confirm_unassigned_operations: self.step != Step::Review || self.confirm,
        }
    }

    fn check(&self, state: &State) -> Check {
        Check {
            revision: state.doc_version,
            step: self.step,
            machine: self.machine_index,
            block: self.set_block.then(|| {
                (
                    self.block_size.map(f64::to_bits),
                    point_bits(self.block_position),
                )
            }),
            origin: self.set_origin.then(|| point_bits(self.origin)),
            confirm: self.confirm,
        }
    }

    pub(crate) fn validation(&mut self, state: &State) -> Result<&str, &str> {
        let check = self.check(state);
        if self
            .checked
            .as_ref()
            .is_none_or(|(previous, _)| *previous != check)
        {
            let _span = crate::frame_cost::span("ui/guided_setup/validate");
            #[cfg(test)]
            {
                self.validation_checks += 1;
            }
            let result = if self.first != setup::first(&state.world).is_none() {
                Err("The first setup changed. Cancel and reopen the guide to check its stock and work origin.".into())
            } else {
                self.draft()
                    .validate(&state.world)
                    .map_err(|err| err.to_string())
            };
            self.checked = Some((check, result));
        }
        match self.checked.as_ref() {
            Some((_, result)) => result.as_deref().map_err(String::as_str),
            None => Err("Review the current draft before finishing."),
        }
    }
}

impl State {
    pub(super) fn finish_guided_setup(&mut self) {
        let Some(mut guide) = self.setups_ui.guide.take() else {
            return;
        };
        if guide.step != Step::Review {
            self.setups_ui.guide = Some(guide);
            return;
        }
        let check = guide.check(self);
        if !guide
            .checked
            .as_ref()
            .is_some_and(|(checked, result)| *checked == check && result.is_ok())
        {
            guide.finish_error = Some("Review the current draft before finishing.".into());
            self.setups_ui.guide = Some(guide);
            return;
        }
        match guide.draft().finish(&self.world, &mut self.history) {
            Ok(name) => {
                self.doc_version += 1;
                self.status = format!("setup {name} created and active");
                crate::actions::target(self, UiTarget::SetupNode(name, SetupPage::Settings));
            }
            Err(error) => {
                let message = format!("Setup not created: {error}");
                self.refuse(ErrorScope::Setup, message.clone());
                guide.finish_error = Some(message);
                guide.checked = None;
                self.setups_ui.guide = Some(guide);
            }
        }
    }
}
