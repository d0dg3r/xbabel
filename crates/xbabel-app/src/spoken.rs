//! What a screen reader gets of the shell. An element with a click and no role does not exist
//! for it, so an own control says id, role and name in one breath: [`Speak::spoken`]. Controls
//! of the toolkit bring their role. Names are catalog texts.

use crate::gpui::InteractiveElement as _;
use crate::gpui::{Div, ElementId, Role, SharedString, Stateful, StatefulInteractiveElement};
use gpui_kit::base::{ObservedElement, TestSupportExt as _};

/// A control that a screen reader reads, and that a test of the window finds by its name.
pub(crate) type Spoken = ObservedElement<Stateful<Div>>;

pub(crate) trait Speak {
    /// This element as a `role` called `name`. A press by the screen reader is its click.
    fn spoken(self, id: impl Into<ElementId>, role: Role, name: impl Into<SharedString>) -> Spoken;
}

impl Speak for Div {
    fn spoken(self, id: impl Into<ElementId>, role: Role, name: impl Into<SharedString>) -> Spoken {
        self.id(id).role(role).aria_label(name).test_support()
    }
}

/// What a test of the window hears. A headless window has no accessibility tree in the published
/// toolkit; its test support keeps role, name and state of each registered control.
#[cfg(test)]
pub(crate) mod heard {
    use gpui::{Bounds, Modifiers, Pixels, Role, VisualTestContext};

    #[derive(Debug, Clone)]
    pub(crate) struct Heard {
        pub role: Role,
        pub name: String,
        pub selected: Option<bool>,
        pub on: Option<bool>,
        pub value: Option<String>,
        pub bounds: Bounds<Pixels>,
    }

    /// Every drawn control with a role, from top to bottom.
    pub(crate) fn heard(window: &mut VisualTestContext) -> Vec<Heard> {
        window.run_until_parked();
        let mut controls: Vec<Heard> = window
            .update(|window, _| gpui_kit::base::test_support::snapshots(window))
            .into_iter()
            .filter(|seen| seen.visible())
            .filter_map(|seen| {
                Some(Heard {
                    role: seen.role()?,
                    name: seen.label().unwrap_or_default().to_string(),
                    selected: seen.selected(),
                    on: seen.checked(),
                    value: seen.value().map(Into::into),
                    bounds: seen.bounds(),
                })
            })
            .collect();
        controls.sort_by(|a, b| {
            (a.bounds.origin.y, a.bounds.origin.x)
                .partial_cmp(&(b.bounds.origin.y, b.bounds.origin.x))
                .expect("no NaN in a layout")
        });
        controls
    }

    pub(crate) fn named(window: &mut VisualTestContext, name: &str, role: Role) -> Vec<Heard> {
        heard(window)
            .into_iter()
            .filter(|control| control.name == name && control.role == role)
            .collect()
    }

    /// Press the one control called `name`.
    pub(crate) fn press(window: &mut VisualTestContext, name: &str) {
        let controls = heard(window);
        let found: Vec<_> = controls.iter().filter(|c| c.name == name).collect();
        let [control] = found[..] else {
            panic!(
                "{} controls are called {name:?}: {controls:#?}",
                found.len()
            );
        };
        window.simulate_click(control.bounds.center(), Modifiers::default());
        window.run_until_parked();
    }
}
