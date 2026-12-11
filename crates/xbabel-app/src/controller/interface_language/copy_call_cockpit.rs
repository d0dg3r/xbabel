//! Visible copy of the **Call** cockpit's companion widgets.

use super::*;

impl HubController {
    /// The name of the calendar companion widget, on its pill and in its panel title.
    pub(crate) fn call_cockpit_calendar_label(&self) -> &'static str {
        match self.interface_language {
            InterfaceLanguage::German => "Kalender",
            InterfaceLanguage::English => "Calendar",
        }
    }
}
