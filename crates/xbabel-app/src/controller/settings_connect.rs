//! Calendar, mail, contacts, and call connect from the Settings onboarding form: the
//! missing-field sentence, the connect or its background result, and the new **Account** card.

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
            | OnboardingProviderKind::CustomCaldav
            | OnboardingProviderKind::Imap
            | OnboardingProviderKind::CardDav
            | OnboardingProviderKind::SipVoip => &[Url, Username, Secret],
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

    /// Connects the IMAP mailbox of the form; the host may carry `:port`.
    pub fn connect_imap_from_onboarding(&mut self, context: ContextKind) -> Result<String, String> {
        let typed = self.complete_connect_values()?;
        let (host, port) = parse_imap_host_port(&typed.url);
        let source_id = self
            .add_imap_mail_source(
                &typed.name,
                &host,
                &typed.username,
                &typed.secret,
                context,
                port,
            )
            .map_err(|err| self.settings_shown_message(&err.to_string()))?;
        self.show_connected_account_card(&source_id);
        Ok(self.settings_imap_connected(&typed.label("IMAP")))
    }

    /// Connects the CardDAV address book of the form.
    pub fn connect_carddav_from_onboarding(
        &mut self,
        context: ContextKind,
    ) -> Result<String, String> {
        let typed = self.complete_connect_values()?;
        let source_id = self
            .add_carddav_address_book(
                &typed.name,
                &typed.url,
                &typed.username,
                &typed.secret,
                context,
            )
            .map_err(|err| self.settings_shown_message(&err.to_string()))?;
        self.show_connected_account_card(&source_id);
        Ok(self.settings_carddav_connected(&typed.label("CardDAV")))
    }

    /// Connects the SIP endpoint of the form over UDP.
    pub fn connect_sip_from_onboarding(&mut self, context: ContextKind) -> Result<String, String> {
        let typed = self.complete_connect_values()?;
        let endpoint_id = self
            .add_sip_account(
                &typed.name,
                &typed.url,
                &typed.username,
                &typed.secret,
                context,
                xbabel_core::SipTransport::Udp,
            )
            .map_err(|err| self.settings_shown_message(&err.to_string()))?;
        self.show_connected_account_card(&endpoint_id);
        Ok(self.settings_sip_connected(&typed.label("SIP")))
    }

    /// The form values once nothing required is missing.
    fn complete_connect_values(&self) -> Result<OnboardingConnectFieldValues, String> {
        match self.settings_onboarding_missing_field() {
            Some(sentence) => Err(sentence),
            None => Ok(self.onboarding_connect_values.clone()),
        }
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
            .map(|source| source.account_id.clone())
            .or_else(|| {
                let mail = &self.config.mail_sources;
                mail.iter()
                    .find(|source| source.id == source_id)
                    .map(|source| source.account_id.clone())
            })
            .or_else(|| {
                let books = &self.config.address_book_sources;
                books
                    .iter()
                    .find(|source| source.id == source_id)
                    .map(|source| source.account_id.clone())
            })
            .or_else(|| {
                let endpoints = &self.config.sip_endpoints;
                endpoints
                    .iter()
                    .find(|endpoint| endpoint.id == source_id)
                    .map(|endpoint| endpoint.account_id.clone())
            });
        if let Some(account_id) = account_id {
            self.select_settings_account(account_id);
        }
    }
}

impl OnboardingConnectFieldValues {
    /// The typed **Hub** name, or `<kind> · <username>` when the name stayed empty.
    fn label(&self, kind: &str) -> String {
        if self.name.is_empty() {
            format!("{kind} · {}", self.username)
        } else {
            self.name.clone()
        }
    }
}

/// Split `host` or `host:port` for IMAP connect (no port stays unset → 993).
fn parse_imap_host_port(raw: &str) -> (String, Option<u16>) {
    let raw = raw.trim();
    if let Some((host, port)) = raw.rsplit_once(':')
        && !host.is_empty()
        && !host.contains(']')
        && let Ok(port) = port.parse::<u16>()
    {
        return (host.to_string(), Some(port));
    }
    (raw.to_string(), None)
}
