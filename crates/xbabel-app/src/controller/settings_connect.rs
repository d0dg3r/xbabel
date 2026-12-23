//! Calendar connect from the Settings onboarding form: the missing-field sentence, the
//! result of the background discovery or browser sign-in, and the new **Account** card.

use super::*;
use xbabel_calendar::google::GOOGLE_CALENDAR_API_BASE;

impl HubController {
    /// The sentence that names the first required value the selected form still lacks.
    /// `None` when nothing is missing, or for a **Provider** whose connect checks its own.
    pub fn settings_onboarding_missing_field(&self) -> Option<String> {
        use OnboardingConnectFieldId::{Secret, Url, Username};
        let kind = self.settings_onboarding_form().kind;
        let required: &[OnboardingConnectFieldId] = match kind {
            OnboardingProviderKind::AppleIcloud
            | OnboardingProviderKind::Nextcloud
            | OnboardingProviderKind::CustomCaldav => &[Url, Username, Secret],
            OnboardingProviderKind::GoogleWorkspace => &[Username],
            OnboardingProviderKind::Ics => &[Url],
            _ => &[],
        };
        let id = required.iter().copied().find(|id| {
            self.settings_onboarding_connect_field_value(*id)
                .trim()
                .is_empty()
        })?;
        Some(self.settings_missing_connect_field(kind, id).into())
    }

    /// Adds the ICS feed of the form with the chosen color and shows its **Account** card.
    pub fn connect_ics_from_onboarding(
        &mut self,
        context: ContextKind,
        color_hex: &str,
    ) -> Result<String, String> {
        if let Some(sentence) = self.settings_onboarding_missing_field() {
            return Err(sentence);
        }
        let typed = self.onboarding_connect_values.name.trim();
        let name = if typed.is_empty() {
            self.settings_ics_default_name().to_string()
        } else {
            typed.to_string()
        };
        let url = self.onboarding_connect_values.url.clone();
        let source_id = self
            .add_ics_source(&name, &url, context, color_hex)
            .map_err(|err| self.settings_shown_message(&err.to_string()))?;
        self.show_connected_account_card(&source_id);
        Ok(self.settings_ics_added(&name))
    }

    /// Takes the result of a CalDAV discovery. Only found calendars create the **Account**.
    pub fn finish_caldav_connect(
        &mut self,
        discovered: Result<Vec<DiscoveredCalendar>, String>,
        display_name: &str,
        username: &str,
        password: &str,
        context: ContextKind,
    ) -> Result<String, String> {
        let calendars = discovered
            .map_err(|err| self.settings_caldav_failed(&self.settings_shown_message(&err)))?;
        if calendars.is_empty() {
            return Err(self.settings_caldav_empty().into());
        }
        let count = calendars.len();
        let source_ids = self
            .add_caldav_sources(display_name, username, password, context, calendars)
            .map_err(|err| {
                self.calendar_save_failed(&self.settings_shown_message(&err.to_string()))
            })?;
        if let Some(source_id) = source_ids.first() {
            self.show_connected_account_card(source_id);
        }
        Ok(self.settings_caldav_connected(count, display_name))
    }

    /// Takes the result of the Google browser sign-in. A cancelled or failed sign-in
    /// creates no **Account**.
    pub fn finish_google_connect(
        &mut self,
        signed_in: Result<(GoogleOAuthSecret, Vec<GoogleCalendarInfo>), String>,
        display_name: &str,
        context: ContextKind,
    ) -> Result<String, String> {
        let (secret, calendars) = signed_in
            .map_err(|err| self.settings_google_oauth_failed(&self.settings_shown_message(&err)))?;
        let count = calendars.len();
        let sources = self
            .add_google_calendar_sources(
                display_name.to_string(),
                None,
                context,
                &secret,
                GOOGLE_CALENDAR_API_BASE,
                calendars,
            )
            .map_err(|err| self.settings_google_save_failed(&err.to_string()))?;
        if let Some(source) = sources.first() {
            self.show_connected_account_card(&source.id);
        }
        Ok(self.settings_google_connected(count, display_name))
    }

    /// Puts the card of the **Account** that owns this source on the right.
    fn show_connected_account_card(&mut self, source_id: &str) {
        let account_id = self
            .config
            .calendar_sources
            .iter()
            .find(|source| source.id == source_id)
            .map(|source| source.account_id.clone());
        if let Some(account_id) = account_id {
            self.select_settings_account(account_id);
        }
    }
}
