use super::*;

pub use xbabel_core::InterfaceLanguage;

const TEAMS_BROWSER_TARGET_MISSING_DE: &str = "Kein aktives Teams-Browser-Target gefunden";
const TEAMS_BINARY_MISSING_DE: &str = "Kein Chromium/Chrome-Binary für Teams-Session gefunden";
const TEAMS_PAGE_NOT_READY_DE: &str = "Teams-Seite nicht bereit";
const TEAMS_PRESENCE_MISSING_DE: &str = "Teams-Presence fehlt";
const TEAMS_CALL_FAILED_DE: &str = "Teams-Anruf fehlgeschlagen";
const TEAMS_CALL_STATUS_MISSING_DE: &str = "Teams-Call-Status fehlt";
const TEAMS_COMMAND_FAILED_DE: &str = "Teams-Befehl fehlgeschlagen";
const OAUTH_CALLBACK_REQUEST_INVALID_DE: &str = "Ungültiger OAuth-Callback-HTTP-Request";
const OAUTH_STATE_MISMATCH_DE: &str = "OAuth State-Parameter stimmt nicht überein (CSRF-Schutz)";
const OAUTH_CALLBACK_MISSING_CODE_DE: &str = "OAuth-Callback enthält keinen Authorization Code";
const GOOGLE_OAUTH_TIMEOUT_DE: &str = "Zeitüberschreitung beim Warten auf Google OAuth-Callback";
const INVALID_START_TIMESTAMP_DE: &str = "Ungültiger Start-Timestamp";
const INVALID_END_TIMESTAMP_DE: &str = "Ungültiger End-Timestamp";
const CALDAV_HOME_SET_MISSING: &str = "CalDAV server did not return calendar-home-set";
const CALDAV_PRINCIPAL_MISSING: &str = "CalDAV server did not return current-user-principal";
const CALDAV_DISCOVERY_401_HINT_DE: &str = " (bei iCloud: primäre Apple-ID + 19-stelliges App-Passwort xxxx-xxxx-xxxx-xxxx von account.apple.com nutzen)";
const TEAMS_GRAPH_TOKEN_CONNECT_SUFFIX_DE: &str = " aktiv (bitte Teams-Session verbinden)";

/// Visible copy for the **InterfaceLanguage** control.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct InterfaceLanguageControl {
    pub label: String,
    pub german_option: String,
    pub english_option: String,
}

impl HubController {
    /// Resolves the active **InterfaceLanguage**.
    ///
    /// A saved choice wins. Otherwise a system code that starts with `de` selects German, and every other code selects English.
    pub fn resolve_interface_language(&mut self, system_language: &str) {
        self.interface_language = if let Some(saved) = self.config.interface_language {
            saved
        } else if system_language.starts_with("de") {
            InterfaceLanguage::German
        } else {
            InterfaceLanguage::English
        };
    }

    pub fn interface_language(&self) -> InterfaceLanguage {
        self.interface_language
    }

    /// The Hub error sentence when one or more Accounts reject a Presence choice.
    fn settings_presence_choice_rejected(&self, named: &str) -> String {
        let labels: Vec<&str> = named.split('\n').filter(|line| !line.is_empty()).collect();
        let joined = match labels.as_slice() {
            [] => String::new(),
            [one] => (*one).to_string(),
            [head @ .., last] => {
                let and = match self.interface_language {
                    InterfaceLanguage::German => "und",
                    InterfaceLanguage::English => "and",
                };
                format!("{} {and} {last}", head.join(", "))
            }
        };
        match self.interface_language {
            InterfaceLanguage::German => format!("Erreichbarkeit für {joined} fehlgeschlagen"),
            InterfaceLanguage::English => format!("Presence for {joined} failed"),
        }
    }

    /// Label for the tray Quit row. German is Beenden. English is Quit.
    pub fn tray_quit_label(&self) -> &'static str {
        match self.interface_language {
            InterfaceLanguage::German => "Beenden",
            InterfaceLanguage::English => "Quit",
        }
    }

    /// Copy for the language control in the active **InterfaceLanguage**.
    pub fn interface_language_control(&self) -> InterfaceLanguageControl {
        let (label, german_option, english_option) = match self.interface_language {
            InterfaceLanguage::German => ("Sprache", "Deutsch", "Englisch"),
            InterfaceLanguage::English => ("Language", "German", "English"),
        };
        InterfaceLanguageControl {
            label: label.into(),
            german_option: german_option.into(),
            english_option: english_option.into(),
        }
    }

    pub fn set_interface_language(
        &mut self,
        language: InterfaceLanguage,
    ) -> Result<(), StoreError> {
        self.interface_language = language;
        self.config.interface_language = Some(language);
        self.persist_config()
    }

    #[cfg_attr(not(test), allow(dead_code))]
    pub fn areas_heading(&self) -> &'static str {
        match self.interface_language {
            InterfaceLanguage::German => "BEREICHE",
            InterfaceLanguage::English => "AREAS",
        }
    }

    /// Copy control on a CodeBlock card in the active **InterfaceLanguage**.
    pub fn code_block_copy_label(&self) -> &'static str {
        match self.interface_language {
            InterfaceLanguage::German => "Kopieren",
            InterfaceLanguage::English => "Copy",
        }
    }

    pub fn settings_rail_label(&self) -> String {
        match self.interface_language {
            InterfaceLanguage::German => "Accounts & Einstellungen",
            InterfaceLanguage::English => "Accounts & Settings",
        }
        .into()
    }

    /// Work or personal context choice in the active **InterfaceLanguage**.
    pub fn context_choice_label(&self, context: ContextKind) -> &'static str {
        match (self.interface_language, context) {
            (InterfaceLanguage::English, ContextKind::Work) => "Context: Work",
            (InterfaceLanguage::English, ContextKind::Personal) => "Context: Personal",
            (InterfaceLanguage::German, ContextKind::Work) => "Kontext: Arbeit",
            (InterfaceLanguage::German, ContextKind::Personal) => "Kontext: Privat",
        }
    }

    /// Babelfish card heading in the active **InterfaceLanguage**.
    #[cfg_attr(not(test), allow(dead_code))]
    pub fn settings_babelfish_card(&self) -> &'static str {
        match self.interface_language {
            InterfaceLanguage::German => "Babelfish (lokal, opt-in)",
            InterfaceLanguage::English => "Babelfish (local, opt-in)",
        }
    }

    /// Hub **Settings** card heading in the active **InterfaceLanguage**.
    #[cfg_attr(not(test), allow(dead_code))]
    pub fn settings_hub_card(&self) -> &'static str {
        match self.interface_language {
            InterfaceLanguage::German => "Einstellungen (Standard-Kalender, Quiet Hours & Jitsi)",
            InterfaceLanguage::English => "Settings (default calendars, quiet hours & Jitsi)",
        }
    }

    /// Calendar source access badge in the active **InterfaceLanguage**.
    pub fn settings_access_label(&self, writable: bool) -> &'static str {
        match (self.interface_language, writable) {
            (InterfaceLanguage::English, true) => "Writable",
            (InterfaceLanguage::English, false) => "Read only",
            (InterfaceLanguage::German, true) => "Schreibbar",
            (InterfaceLanguage::German, false) => "Nur Lesen",
        }
    }

    /// Password field example in the active **InterfaceLanguage**.
    pub fn settings_password_placeholder(&self) -> &'static str {
        match self.interface_language {
            InterfaceLanguage::German => "App-spezifisches Passwort",
            InterfaceLanguage::English => "App-specific password",
        }
    }

    /// Username field example in the active **InterfaceLanguage**.
    pub fn settings_username_placeholder(&self) -> &'static str {
        match self.interface_language {
            InterfaceLanguage::German => "Apple-ID / Benutzername",
            InterfaceLanguage::English => "Apple ID / username",
        }
    }

    /// Account name example in the active **InterfaceLanguage**.
    pub fn settings_name_placeholder(&self) -> &'static str {
        match self.interface_language {
            InterfaceLanguage::German => "z. B. iCloud Privat",
            InterfaceLanguage::English => "e.g. iCloud Personal",
        }
    }

    /// Google connect button in the active **InterfaceLanguage**.
    pub fn settings_start_google_oauth(&self) -> &'static str {
        match self.interface_language {
            InterfaceLanguage::German => "Google OAuth starten",
            InterfaceLanguage::English => "Start Google OAuth",
        }
    }

    /// ICS submit button in the active **InterfaceLanguage**.
    pub fn settings_add_ics(&self) -> &'static str {
        match self.interface_language {
            InterfaceLanguage::German => "ICS-Abo hinzufügen",
            InterfaceLanguage::English => "Add ICS subscription",
        }
    }

    /// CalDAV connect button in the active **InterfaceLanguage**.
    pub fn settings_discover_calendars(&self) -> &'static str {
        match self.interface_language {
            InterfaceLanguage::German => "Verbinden & Kalender entdecken",
            InterfaceLanguage::English => "Connect & discover calendars",
        }
    }

    /// Chat plugin preset in the active **InterfaceLanguage**.
    pub fn settings_chat_plugin_preset(&self) -> &'static str {
        match self.interface_language {
            InterfaceLanguage::German => "Chat-Plugin",
            InterfaceLanguage::English => "Chat plugin",
        }
    }

    /// ICS feed preset in the active **InterfaceLanguage**.
    pub fn settings_ics_preset(&self) -> &'static str {
        match self.interface_language {
            InterfaceLanguage::German => "ICS-Abo",
            InterfaceLanguage::English => "ICS subscription",
        }
    }

    /// Default Teams account name in the active **InterfaceLanguage**.
    pub fn teams_account_preset(&self, kind: TeamsAccountKind) -> &'static str {
        match (self.interface_language, kind) {
            (InterfaceLanguage::English, TeamsAccountKind::Personal) => "Teams Personal",
            (InterfaceLanguage::German, TeamsAccountKind::Personal) => "Teams Privat",
            (_, TeamsAccountKind::Org) => "Teams Org",
        }
    }

    /// SIP account label. The product name is shared.
    pub fn settings_sip_account_line(&self, username: &str) -> String {
        match self.interface_language {
            InterfaceLanguage::German | InterfaceLanguage::English => format!("SIP · {username}"),
        }
    }

    /// Chat-plugin account label. The product name is shared.
    pub fn settings_plugin_account_line(&self, name: &str) -> String {
        match self.interface_language {
            InterfaceLanguage::German | InterfaceLanguage::English => format!("Plugin · {name}"),
        }
    }

    /// Talk account label. The product name is shared.
    pub fn settings_talk_account_line(&self, username: &str) -> String {
        match self.interface_language {
            InterfaceLanguage::German | InterfaceLanguage::English => {
                format!("Talk · {username}")
            }
        }
    }

    /// Slack account label. The product name is shared.
    pub fn settings_slack_account_line(&self, name: &str) -> String {
        match self.interface_language {
            InterfaceLanguage::German | InterfaceLanguage::English => format!("Slack · {name}"),
        }
    }

    /// Matrix account label. The product name is shared.
    pub fn settings_matrix_account_line(&self, name: &str) -> String {
        match self.interface_language {
            InterfaceLanguage::German | InterfaceLanguage::English => format!("Matrix · {name}"),
        }
    }

    /// CardDAV account label. The product name is shared.
    pub fn settings_carddav_account_line(&self, username: &str) -> String {
        match self.interface_language {
            InterfaceLanguage::German | InterfaceLanguage::English => {
                format!("CardDAV · {username}")
            }
        }
    }

    /// IMAP account label. The product name is shared.
    pub fn settings_imap_account_line(&self, username: &str) -> String {
        match self.interface_language {
            InterfaceLanguage::German | InterfaceLanguage::English => format!("IMAP · {username}"),
        }
    }

    /// Empty Babelfish translation target.
    pub fn settings_babelfish_translation_required(&self) -> &'static str {
        match self.interface_language {
            InterfaceLanguage::German => "Babelfish-Übersetzungsziel darf nicht leer sein",
            InterfaceLanguage::English => "Babelfish translation target must not be empty",
        }
    }

    /// Empty Babelfish model.
    pub fn settings_babelfish_model_required(&self) -> &'static str {
        match self.interface_language {
            InterfaceLanguage::German => "Babelfish-Modell darf nicht leer sein",
            InterfaceLanguage::English => "Babelfish model must not be empty",
        }
    }

    /// Empty Ollama base URL.
    pub fn settings_ollama_url_required(&self) -> &'static str {
        match self.interface_language {
            InterfaceLanguage::German => "Ollama Basis-URL darf nicht leer sein",
            InterfaceLanguage::English => "Ollama base URL must not be empty",
        }
    }

    /// Empty Jitsi base URL.
    pub fn settings_jitsi_url_required(&self) -> &'static str {
        match self.interface_language {
            InterfaceLanguage::German => "Jitsi Basis-URL darf nicht leer sein",
            InterfaceLanguage::English => "Jitsi base URL must not be empty",
        }
    }

    /// Missing account the user tried to remove.
    pub fn settings_account_not_found(&self, account_id: &str) -> String {
        match self.interface_language {
            InterfaceLanguage::German => format!("Konto '{account_id}' nicht gefunden"),
            InterfaceLanguage::English => format!("Account '{account_id}' not found"),
        }
    }

    /// Missing CardDAV URL, username, or password.
    pub fn settings_carddav_credentials_required(&self) -> &'static str {
        match self.interface_language {
            InterfaceLanguage::German => "CardDAV URL, username und Passwort sind Pflicht",
            InterfaceLanguage::English => "CardDAV URL, username, and password are required",
        }
    }

    /// Missing chat-plugin command.
    pub fn settings_plugin_command_required(&self) -> &'static str {
        match self.interface_language {
            InterfaceLanguage::German => "Plugin-Command ist Pflicht",
            InterfaceLanguage::English => "Plugin command is required",
        }
    }

    /// Missing Talk base URL, username, or app password.
    pub fn settings_talk_credentials_required(&self) -> &'static str {
        match self.interface_language {
            InterfaceLanguage::German => "Talk base URL, username und App-Passwort sind Pflicht",
            InterfaceLanguage::English => "Talk base URL, username, and app password are required",
        }
    }

    /// Missing Slack team id, user id, or token.
    pub fn settings_slack_credentials_required(&self) -> &'static str {
        match self.interface_language {
            InterfaceLanguage::German => "Slack team_id, user_id und Token sind Pflicht",
            InterfaceLanguage::English => "Slack team_id, user_id, and token are required",
        }
    }

    /// Missing IMAP host, username, or password.
    pub fn settings_imap_credentials_required(&self) -> &'static str {
        match self.interface_language {
            InterfaceLanguage::German => "IMAP host, username und Passwort sind Pflicht",
            InterfaceLanguage::English => "IMAP host, username, and password are required",
        }
    }

    /// Event end the calendar could not turn into a timestamp.
    pub fn settings_invalid_end_timestamp(&self) -> &'static str {
        match self.interface_language {
            InterfaceLanguage::German => INVALID_END_TIMESTAMP_DE,
            InterfaceLanguage::English => "End timestamp is invalid",
        }
    }

    /// Event start the calendar could not turn into a timestamp.
    pub fn settings_invalid_start_timestamp(&self) -> &'static str {
        match self.interface_language {
            InterfaceLanguage::German => INVALID_START_TIMESTAMP_DE,
            InterfaceLanguage::English => "Start timestamp is invalid",
        }
    }

    /// Google OAuth callback that did not arrive in time.
    pub fn settings_google_oauth_timeout(&self) -> &'static str {
        match self.interface_language {
            InterfaceLanguage::German => GOOGLE_OAUTH_TIMEOUT_DE,
            InterfaceLanguage::English => "Timed out waiting for the Google OAuth callback",
        }
    }

    /// OAuth callback that arrived without an authorization code.
    pub fn settings_oauth_callback_missing_code(&self) -> &'static str {
        match self.interface_language {
            InterfaceLanguage::German => OAUTH_CALLBACK_MISSING_CODE_DE,
            InterfaceLanguage::English => "OAuth callback contains no authorization code",
        }
    }

    /// Browser page after Slack OAuth failed.
    pub fn settings_slack_oauth_failed_page(&self) -> &'static str {
        match self.interface_language {
            InterfaceLanguage::German => "Slack OAuth fehlgeschlagen.",
            InterfaceLanguage::English => "Slack OAuth failed.",
        }
    }

    /// Browser page after Google OAuth failed.
    pub fn settings_google_oauth_failed_page(&self) -> &'static str {
        match self.interface_language {
            InterfaceLanguage::German => "Google OAuth fehlgeschlagen.",
            InterfaceLanguage::English => "Google OAuth failed.",
        }
    }

    /// Browser page after Slack OAuth connected.
    pub fn settings_slack_oauth_connected_page(&self) -> &'static str {
        match self.interface_language {
            InterfaceLanguage::German => "Slack verbunden. Dieses Fenster kann geschlossen werden.",
            InterfaceLanguage::English => "Slack is connected. This window can be closed.",
        }
    }

    /// Browser page after Google OAuth connected.
    pub fn settings_google_oauth_connected_page(&self) -> &'static str {
        match self.interface_language {
            InterfaceLanguage::German => {
                "Google Calendar verbunden. Dieses Fenster kann geschlossen werden."
            }
            InterfaceLanguage::English => {
                "Google Calendar is connected. This window can be closed."
            }
        }
    }

    /// People URL the mail sync could not parse.
    pub fn settings_people_url_invalid(&self, error: &str) -> String {
        match self.interface_language {
            InterfaceLanguage::German => format!("People-URL ungültig: {error}"),
            InterfaceLanguage::English => format!("people URL invalid: {error}"),
        }
    }

    /// HTTP client the mail sync could not build.
    pub fn settings_mail_http_client_failed(&self, error: &str) -> String {
        match self.interface_language {
            InterfaceLanguage::German => format!("HTTP-Client fehlgeschlagen: {error}"),
            InterfaceLanguage::English => format!("HTTP client failed: {error}"),
        }
    }

    /// People HTTP the mail sync could not send.
    pub fn settings_people_http_failed(&self, error: &str) -> String {
        match self.interface_language {
            InterfaceLanguage::German => format!("People HTTP fehlgeschlagen: {error}"),
            InterfaceLanguage::English => format!("People HTTP failed: {error}"),
        }
    }

    /// People response the mail sync could not read.
    pub fn settings_people_read_failed(&self, error: &str) -> String {
        match self.interface_language {
            InterfaceLanguage::German => format!("People lesen fehlgeschlagen: {error}"),
            InterfaceLanguage::English => format!("People read failed: {error}"),
        }
    }

    /// People HTTP status the mail sync received.
    pub fn settings_people_http_status(&self, status: &str, body: &str) -> String {
        match self.interface_language {
            InterfaceLanguage::German => format!("People HTTP {status}: {body}"),
            InterfaceLanguage::English => format!("People HTTP {status}: {body}"),
        }
    }

    /// People JSON the mail sync could not parse.
    pub fn settings_people_json_invalid(&self, error: &str) -> String {
        match self.interface_language {
            InterfaceLanguage::German => format!("People JSON ungültig: {error}"),
            InterfaceLanguage::English => format!("People JSON invalid: {error}"),
        }
    }

    /// Gmail list URL the mail sync could not parse.
    pub fn settings_gmail_list_url_invalid(&self, error: &str) -> String {
        match self.interface_language {
            InterfaceLanguage::German => format!("Gmail-Listen-URL ungültig: {error}"),
            InterfaceLanguage::English => format!("gmail list URL invalid: {error}"),
        }
    }

    /// Gmail list request the mail sync could not send.
    pub fn settings_gmail_list_http_failed(&self, error: &str) -> String {
        match self.interface_language {
            InterfaceLanguage::German => format!("Gmail-Liste HTTP fehlgeschlagen: {error}"),
            InterfaceLanguage::English => format!("Gmail list HTTP failed: {error}"),
        }
    }

    /// Gmail list body the mail sync could not read.
    pub fn settings_gmail_list_read_failed(&self, error: &str) -> String {
        match self.interface_language {
            InterfaceLanguage::German => format!("Gmail-Liste lesen fehlgeschlagen: {error}"),
            InterfaceLanguage::English => format!("Gmail list read failed: {error}"),
        }
    }

    /// Gmail list HTTP status the mail sync received. The response body stays off screen.
    pub fn settings_gmail_list_http_status(&self, status: &str, _body: &str) -> String {
        match self.interface_language {
            InterfaceLanguage::German => format!("Gmail laden fehlgeschlagen (HTTP {status})"),
            InterfaceLanguage::English => format!("Could not load Gmail (HTTP {status})"),
        }
    }

    /// Gmail list JSON the mail sync could not parse.
    pub fn settings_gmail_list_json_invalid(&self, error: &str) -> String {
        match self.interface_language {
            InterfaceLanguage::German => format!("Gmail-Liste JSON ungültig: {error}"),
            InterfaceLanguage::English => format!("Gmail list JSON invalid: {error}"),
        }
    }

    /// Gmail metadata request the mail sync could not send.
    pub fn settings_gmail_meta_http_failed(&self, error: &str) -> String {
        match self.interface_language {
            InterfaceLanguage::German => format!("Gmail-Metadaten HTTP fehlgeschlagen: {error}"),
            InterfaceLanguage::English => format!("Gmail meta HTTP failed: {error}"),
        }
    }

    /// Gmail metadata body the mail sync could not read.
    pub fn settings_gmail_meta_read_failed(&self, error: &str) -> String {
        match self.interface_language {
            InterfaceLanguage::German => format!("Gmail-Metadaten lesen fehlgeschlagen: {error}"),
            InterfaceLanguage::English => format!("Gmail meta read failed: {error}"),
        }
    }

    /// Gmail metadata HTTP status the mail sync received.
    pub fn settings_gmail_meta_http_status(&self, status: &str, body: &str) -> String {
        match self.interface_language {
            InterfaceLanguage::German => format!("Gmail-Metadaten HTTP {status}: {body}"),
            InterfaceLanguage::English => format!("Gmail meta HTTP {status}: {body}"),
        }
    }

    /// Gmail metadata JSON the mail sync could not parse.
    pub fn settings_gmail_meta_json_invalid(&self, error: &str) -> String {
        match self.interface_language {
            InterfaceLanguage::German => format!("Gmail-Metadaten JSON ungültig: {error}"),
            InterfaceLanguage::English => format!("Gmail meta JSON invalid: {error}"),
        }
    }

    /// Gmail body request the mail sync could not send.
    pub fn settings_gmail_body_http_failed(&self, error: &str) -> String {
        match self.interface_language {
            InterfaceLanguage::German => format!("Gmail-Inhalt HTTP fehlgeschlagen: {error}"),
            InterfaceLanguage::English => format!("Gmail body HTTP failed: {error}"),
        }
    }

    /// Gmail body the mail sync could not read.
    pub fn settings_gmail_body_read_failed(&self, error: &str) -> String {
        match self.interface_language {
            InterfaceLanguage::German => format!("Gmail-Inhalt lesen fehlgeschlagen: {error}"),
            InterfaceLanguage::English => format!("Gmail body read failed: {error}"),
        }
    }

    /// Gmail body JSON the mail sync could not parse.
    pub fn settings_gmail_body_json_invalid(&self, error: &str) -> String {
        match self.interface_language {
            InterfaceLanguage::German => format!("Gmail-Inhalt JSON ungültig: {error}"),
            InterfaceLanguage::English => format!("Gmail body JSON invalid: {error}"),
        }
    }

    /// Contacts URL the mail sync could not parse.
    pub fn settings_contacts_url_invalid(&self, error: &str) -> String {
        match self.interface_language {
            InterfaceLanguage::German => format!("Kontakte-URL ungültig: {error}"),
            InterfaceLanguage::English => format!("contacts URL invalid: {error}"),
        }
    }

    /// Graph contacts request the mail sync could not send.
    pub fn settings_graph_contacts_http_failed(&self, error: &str) -> String {
        match self.interface_language {
            InterfaceLanguage::German => format!("Graph-Kontakte HTTP fehlgeschlagen: {error}"),
            InterfaceLanguage::English => format!("Graph contacts HTTP failed: {error}"),
        }
    }

    /// Graph contacts body the mail sync could not read.
    pub fn settings_graph_contacts_read_failed(&self, error: &str) -> String {
        match self.interface_language {
            InterfaceLanguage::German => format!("Graph-Kontakte lesen fehlgeschlagen: {error}"),
            InterfaceLanguage::English => format!("Graph contacts read failed: {error}"),
        }
    }

    /// Graph contacts HTTP status the mail sync received.
    pub fn settings_graph_contacts_http_status(&self, status: &str, body: &str) -> String {
        match self.interface_language {
            InterfaceLanguage::German => format!("Graph-Kontakte HTTP {status}: {body}"),
            InterfaceLanguage::English => format!("Graph contacts HTTP {status}: {body}"),
        }
    }

    /// Graph contacts JSON the mail sync could not parse.
    pub fn settings_graph_contacts_json_invalid(&self, error: &str) -> String {
        match self.interface_language {
            InterfaceLanguage::German => format!("Graph-Kontakte JSON ungültig: {error}"),
            InterfaceLanguage::English => format!("Graph contacts JSON invalid: {error}"),
        }
    }

    /// Messages URL the mail sync could not parse.
    pub fn settings_messages_url_invalid(&self, error: &str) -> String {
        match self.interface_language {
            InterfaceLanguage::German => format!("Nachrichten-URL ungültig: {error}"),
            InterfaceLanguage::English => format!("messages URL invalid: {error}"),
        }
    }

    /// Graph mail request the mail sync could not send.
    pub fn settings_graph_mail_http_failed(&self, error: &str) -> String {
        match self.interface_language {
            InterfaceLanguage::German => format!("Graph-Mail HTTP fehlgeschlagen: {error}"),
            InterfaceLanguage::English => format!("Graph mail HTTP failed: {error}"),
        }
    }

    /// Graph mail body the mail sync could not read.
    pub fn settings_graph_mail_read_failed(&self, error: &str) -> String {
        match self.interface_language {
            InterfaceLanguage::German => format!("Graph-Mail lesen fehlgeschlagen: {error}"),
            InterfaceLanguage::English => format!("Graph mail read failed: {error}"),
        }
    }

    /// Graph mail HTTP status the mail sync received.
    pub fn settings_graph_mail_http_status(&self, status: &str, body: &str) -> String {
        match self.interface_language {
            InterfaceLanguage::German => format!("Graph-Mail HTTP {status}: {body}"),
            InterfaceLanguage::English => format!("Graph mail HTTP {status}: {body}"),
        }
    }

    /// Graph mail JSON the mail sync could not parse.
    pub fn settings_graph_mail_json_invalid(&self, error: &str) -> String {
        match self.interface_language {
            InterfaceLanguage::German => format!("Graph-Mail JSON ungültig: {error}"),
            InterfaceLanguage::English => format!("Graph mail JSON invalid: {error}"),
        }
    }

    /// Graph body request the mail sync could not send.
    pub fn settings_graph_body_http_failed(&self, error: &str) -> String {
        match self.interface_language {
            InterfaceLanguage::German => format!("Graph-Inhalt HTTP fehlgeschlagen: {error}"),
            InterfaceLanguage::English => format!("Graph body HTTP failed: {error}"),
        }
    }

    /// Graph body the mail sync could not read.
    pub fn settings_graph_body_read_failed(&self, error: &str) -> String {
        match self.interface_language {
            InterfaceLanguage::German => format!("Graph-Inhalt lesen fehlgeschlagen: {error}"),
            InterfaceLanguage::English => format!("Graph body read failed: {error}"),
        }
    }

    /// Graph body JSON the mail sync could not parse.
    pub fn settings_graph_body_json_invalid(&self, error: &str) -> String {
        match self.interface_language {
            InterfaceLanguage::German => format!("Graph-Inhalt JSON ungültig: {error}"),
            InterfaceLanguage::English => format!("Graph body JSON invalid: {error}"),
        }
    }

    /// TLS setup the mail sync could not finish.
    pub fn settings_tls_setup_failed(&self, error: &str) -> String {
        match self.interface_language {
            InterfaceLanguage::German => format!("TLS-Einrichtung fehlgeschlagen: {error}"),
            InterfaceLanguage::English => format!("TLS setup failed: {error}"),
        }
    }

    /// IMAP connection the mail sync could not open.
    pub fn settings_imap_connect_failed(&self, error: &str) -> String {
        match self.interface_language {
            InterfaceLanguage::German => format!("IMAP-Verbindung fehlgeschlagen: {error}"),
            InterfaceLanguage::English => format!("IMAP connect failed: {error}"),
        }
    }

    /// IMAP login the mail sync could not finish.
    pub fn settings_imap_login_failed(&self, error: &str) -> String {
        match self.interface_language {
            InterfaceLanguage::German => format!("IMAP-Anmeldung fehlgeschlagen: {error}"),
            InterfaceLanguage::English => format!("IMAP login failed: {error}"),
        }
    }

    /// IMAP SELECT the mail sync could not finish.
    pub fn settings_imap_select_failed(&self, error: &str) -> String {
        match self.interface_language {
            InterfaceLanguage::German => format!("IMAP SELECT fehlgeschlagen: {error}"),
            InterfaceLanguage::English => format!("IMAP SELECT failed: {error}"),
        }
    }

    /// IMAP SEARCH the mail sync could not finish.
    pub fn settings_imap_search_failed(&self, error: &str) -> String {
        match self.interface_language {
            InterfaceLanguage::German => format!("IMAP SEARCH fehlgeschlagen: {error}"),
            InterfaceLanguage::English => format!("IMAP SEARCH failed: {error}"),
        }
    }

    /// IMAP FETCH the mail sync could not finish.
    pub fn settings_imap_fetch_failed(&self, error: &str) -> String {
        match self.interface_language {
            InterfaceLanguage::German => format!("IMAP FETCH fehlgeschlagen: {error}"),
            InterfaceLanguage::English => format!("IMAP FETCH failed: {error}"),
        }
    }

    /// IMAP body FETCH the mail sync could not finish.
    pub fn settings_imap_body_fetch_failed(&self, error: &str) -> String {
        match self.interface_language {
            InterfaceLanguage::German => format!("IMAP body FETCH fehlgeschlagen: {error}"),
            InterfaceLanguage::English => format!("IMAP body FETCH failed: {error}"),
        }
    }

    /// CardDAV HTTP client the mail sync could not build.
    pub fn settings_carddav_http_client_failed(&self, error: &str) -> String {
        match self.interface_language {
            InterfaceLanguage::German => format!("CardDAV-HTTP-Client: {error}"),
            InterfaceLanguage::English => format!("CardDAV HTTP client: {error}"),
        }
    }

    /// CardDAV REPORT the mail sync could not send.
    pub fn settings_carddav_report_failed(&self, error: &str) -> String {
        match self.interface_language {
            InterfaceLanguage::German => format!("CardDAV REPORT fehlgeschlagen: {error}"),
            InterfaceLanguage::English => format!("CardDAV REPORT failed: {error}"),
        }
    }

    /// CardDAV REPORT HTTP status the mail sync received.
    pub fn settings_carddav_report_http_status(&self, status: &str) -> String {
        match self.interface_language {
            InterfaceLanguage::German => format!("CardDAV REPORT HTTP {status}"),
            InterfaceLanguage::English => format!("CardDAV REPORT HTTP {status}"),
        }
    }

    /// CardDAV REPORT body the mail sync could not read.
    pub fn settings_carddav_report_body_failed(&self, error: &str) -> String {
        match self.interface_language {
            InterfaceLanguage::German => format!("CardDAV-REPORT-Inhalt: {error}"),
            InterfaceLanguage::English => format!("CardDAV REPORT body: {error}"),
        }
    }

    /// Keyring write the account save could not finish.
    pub fn settings_keyring_write_failed(&self, error: &str) -> String {
        match self.interface_language {
            InterfaceLanguage::German => format!("Keyring-Schreiben fehlgeschlagen: {error}"),
            InterfaceLanguage::English => format!("keyring write failed: {error}"),
        }
    }

    /// Keyring delete the account delete could not finish.
    pub fn settings_keyring_delete_failed(&self, error: &str) -> String {
        match self.interface_language {
            InterfaceLanguage::German => format!("Keyring-Löschen fehlgeschlagen: {error}"),
            InterfaceLanguage::English => format!("keyring delete failed: {error}"),
        }
    }

    /// IMAP password the mail sync does not have.
    pub fn settings_imap_password_missing(&self) -> String {
        match self.interface_language {
            InterfaceLanguage::German => "IMAP-Passwort fehlt im Secret-Store".to_string(),
            InterfaceLanguage::English => "missing IMAP password in secret store".to_string(),
        }
    }

    /// CardDAV password the mail sync does not have.
    pub fn settings_carddav_password_missing(&self) -> String {
        match self.interface_language {
            InterfaceLanguage::German => "CardDAV-Passwort fehlt im Secret-Store".to_string(),
            InterfaceLanguage::English => "missing CardDAV password in secret store".to_string(),
        }
    }

    /// Graph access token the mail sync does not have.
    pub fn settings_mail_graph_token_missing(&self) -> String {
        match self.interface_language {
            InterfaceLanguage::German => "Graph-Access-Token fehlt".to_string(),
            InterfaceLanguage::English => "missing Graph access token".to_string(),
        }
    }

    /// Google access token the mail sync does not have.
    pub fn settings_mail_google_token_missing(&self) -> String {
        match self.interface_language {
            InterfaceLanguage::German => "Google-Access-Token fehlt".to_string(),
            InterfaceLanguage::English => "missing Google access token".to_string(),
        }
    }

    /// Config directory the account save could not create.
    pub fn settings_config_dir_failed(&self, error: &str) -> String {
        match self.interface_language {
            InterfaceLanguage::German => {
                format!("Konfigurationsverzeichnis erstellen fehlgeschlagen: {error}")
            }
            InterfaceLanguage::English => format!("create config dir failed: {error}"),
        }
    }

    /// Config the account save could not serialize.
    pub fn settings_config_serialize_failed(&self, error: &str) -> String {
        match self.interface_language {
            InterfaceLanguage::German => {
                format!("Konfiguration serialisieren fehlgeschlagen: {error}")
            }
            InterfaceLanguage::English => format!("serialize config failed: {error}"),
        }
    }

    /// Config file the account save could not write.
    pub fn settings_config_write_failed(&self, path: &str, error: &str) -> String {
        match self.interface_language {
            InterfaceLanguage::German => {
                format!("Konfiguration {path} schreiben fehlgeschlagen: {error}")
            }
            InterfaceLanguage::English => format!("write config {path} failed: {error}"),
        }
    }

    /// Conversations the account delete could not remove.
    pub fn settings_delete_conversations_failed(&self, error: &str) -> String {
        match self.interface_language {
            InterfaceLanguage::German => format!("Konversationen löschen fehlgeschlagen: {error}"),
            InterfaceLanguage::English => format!("delete conversations failed: {error}"),
        }
    }

    /// Event the account delete could not remove.
    pub fn settings_delete_event_failed(&self, error: &str) -> String {
        match self.interface_language {
            InterfaceLanguage::German => format!("Ereignis löschen fehlgeschlagen: {error}"),
            InterfaceLanguage::English => format!("delete event failed: {error}"),
        }
    }

    /// Event search row the account delete could not remove.
    pub fn settings_delete_event_search_failed(&self, error: &str) -> String {
        match self.interface_language {
            InterfaceLanguage::German => format!("Ereignissuche löschen fehlgeschlagen: {error}"),
            InterfaceLanguage::English => format!("delete event search failed: {error}"),
        }
    }

    /// Event range the account delete could not prepare.
    pub fn settings_prepare_range_failed(&self, error: &str) -> String {
        match self.interface_language {
            InterfaceLanguage::German => {
                format!("Bereichsabfrage vorbereiten fehlgeschlagen: {error}")
            }
            InterfaceLanguage::English => format!("prepare range query failed: {error}"),
        }
    }

    /// Event range the account delete could not query.
    pub fn settings_query_range_failed(&self, error: &str) -> String {
        match self.interface_language {
            InterfaceLanguage::German => format!("Bereichsabfrage fehlgeschlagen: {error}"),
            InterfaceLanguage::English => format!("query range failed: {error}"),
        }
    }

    /// Store row the account delete could not read.
    pub fn settings_row_decode_failed(&self, error: &str) -> String {
        match self.interface_language {
            InterfaceLanguage::German => format!("Zeile lesen fehlgeschlagen: {error}"),
            InterfaceLanguage::English => format!("row decode failed: {error}"),
        }
    }

    /// Account list the account delete could not serialize.
    pub fn settings_serialize_accounts_failed(&self, error: &str) -> String {
        match self.interface_language {
            InterfaceLanguage::German => format!("Accounts serialisieren fehlgeschlagen: {error}"),
            InterfaceLanguage::English => format!("serialize accounts failed: {error}"),
        }
    }

    /// Meeting links the account delete could not serialize.
    pub fn settings_serialize_links_failed(&self, error: &str) -> String {
        match self.interface_language {
            InterfaceLanguage::German => format!("Links serialisieren fehlgeschlagen: {error}"),
            InterfaceLanguage::English => format!("serialize links failed: {error}"),
        }
    }

    /// Source ids the account delete could not serialize.
    pub fn settings_serialize_source_ids_failed(&self, error: &str) -> String {
        match self.interface_language {
            InterfaceLanguage::German => {
                format!("Source-IDs serialisieren fehlgeschlagen: {error}")
            }
            InterfaceLanguage::English => format!("serialize source_ids failed: {error}"),
        }
    }

    /// RSVP status the account delete could not serialize.
    pub fn settings_serialize_rsvp_failed(&self, error: &str) -> String {
        match self.interface_language {
            InterfaceLanguage::German => format!("RSVP serialisieren fehlgeschlagen: {error}"),
            InterfaceLanguage::English => format!("serialize rsvp failed: {error}"),
        }
    }

    /// Event the account delete could not store.
    pub fn settings_upsert_event_failed(&self, error: &str) -> String {
        match self.interface_language {
            InterfaceLanguage::German => format!("Ereignis speichern fehlgeschlagen: {error}"),
            InterfaceLanguage::English => format!("upsert event failed: {error}"),
        }
    }

    /// Search row the account delete could not clear.
    pub fn settings_delete_stale_fts_failed(&self, error: &str) -> String {
        match self.interface_language {
            InterfaceLanguage::German => {
                format!("Veraltete Suchzeile löschen fehlgeschlagen: {error}")
            }
            InterfaceLanguage::English => format!("delete stale fts row failed: {error}"),
        }
    }

    /// Search row the account delete could not insert.
    pub fn settings_insert_fts_failed(&self, error: &str) -> String {
        match self.interface_language {
            InterfaceLanguage::German => format!("Suchzeile einfügen fehlgeschlagen: {error}"),
            InterfaceLanguage::English => format!("insert fts row failed: {error}"),
        }
    }

    /// XDG directories the Hub could not resolve.
    pub fn settings_xdg_dirs_missing(&self) -> String {
        match self.interface_language {
            InterfaceLanguage::German => {
                "XDG-Projektverzeichnisse konnten nicht aufgelöst werden".to_string()
            }
            InterfaceLanguage::English => "unable to resolve XDG project directories".to_string(),
        }
    }

    /// Config file the Hub could not parse.
    pub fn settings_parse_config_failed(&self, path: &str, error: &str) -> String {
        match self.interface_language {
            InterfaceLanguage::German => {
                format!("Konfiguration {path} analysieren fehlgeschlagen: {error}")
            }
            InterfaceLanguage::English => format!("parse config {path} failed: {error}"),
        }
    }

    /// Config file the Hub could not read.
    pub fn settings_read_config_failed(&self, path: &str, error: &str) -> String {
        match self.interface_language {
            InterfaceLanguage::German => {
                format!("Konfiguration {path} lesen fehlgeschlagen: {error}")
            }
            InterfaceLanguage::English => format!("read config {path} failed: {error}"),
        }
    }

    /// Database directory the store could not create.
    pub fn settings_db_dir_failed(&self, error: &str) -> String {
        match self.interface_language {
            InterfaceLanguage::German => {
                format!("Datenbankverzeichnis erstellen fehlgeschlagen: {error}")
            }
            InterfaceLanguage::English => format!("create db dir failed: {error}"),
        }
    }

    /// SQLite database the store could not open.
    pub fn settings_sqlite_open_failed(&self, error: &str) -> String {
        match self.interface_language {
            InterfaceLanguage::German => format!("SQLite öffnen fehlgeschlagen: {error}"),
            InterfaceLanguage::English => format!("open sqlite failed: {error}"),
        }
    }

    /// In-memory SQLite database the store could not open.
    pub fn settings_sqlite_memory_open_failed(&self, error: &str) -> String {
        match self.interface_language {
            InterfaceLanguage::German => {
                format!("SQLite im Speicher öffnen fehlgeschlagen: {error}")
            }
            InterfaceLanguage::English => format!("open in-memory sqlite failed: {error}"),
        }
    }

    /// SQLite schema the store could not create.
    pub fn settings_schema_init_failed(&self, error: &str) -> String {
        match self.interface_language {
            InterfaceLanguage::German => format!("Schema initialisieren fehlgeschlagen: {error}"),
            InterfaceLanguage::English => format!("init schema failed: {error}"),
        }
    }

    /// SQLite table info the store could not read.
    pub fn settings_pragma_table_info_failed(&self, error: &str) -> String {
        match self.interface_language {
            InterfaceLanguage::German => format!("PRAGMA table_info fehlgeschlagen: {error}"),
            InterfaceLanguage::English => format!("pragma table_info failed: {error}"),
        }
    }

    /// SQLite table info query the store could not run.
    pub fn settings_query_table_info_failed(&self, error: &str) -> String {
        match self.interface_language {
            InterfaceLanguage::German => format!("table_info abfragen fehlgeschlagen: {error}"),
            InterfaceLanguage::English => format!("query table_info failed: {error}"),
        }
    }

    /// SQLite table info the store could not collect.
    pub fn settings_collect_table_info_failed(&self, error: &str) -> String {
        match self.interface_language {
            InterfaceLanguage::German => format!("table_info sammeln fehlgeschlagen: {error}"),
            InterfaceLanguage::English => format!("collect table_info failed: {error}"),
        }
    }

    /// SQLite column the store could not migrate.
    pub fn settings_migrate_column_failed(&self, col: &str, error: &str) -> String {
        match self.interface_language {
            InterfaceLanguage::German => format!("Spalte {col} migrieren fehlgeschlagen: {error}"),
            InterfaceLanguage::English => format!("migrate column {col} failed: {error}"),
        }
    }

    /// Conversations the store could not migrate.
    pub fn settings_migrate_conversations_failed(&self, error: &str) -> String {
        match self.interface_language {
            InterfaceLanguage::German => {
                format!("Konversationen migrieren fehlgeschlagen: {error}")
            }
            InterfaceLanguage::English => format!("migrate conversations failed: {error}"),
        }
    }

    /// Channel and meeting chat the store does not keep.
    pub fn settings_channels_not_stored(&self) -> String {
        match self.interface_language {
            InterfaceLanguage::German => {
                "Kanäle und Meeting-Chats werden nicht gespeichert".to_string()
            }
            InterfaceLanguage::English => "channels and meeting chats are not stored".to_string(),
        }
    }

    /// Conversation the chat cache could not store.
    pub fn settings_upsert_conversation_failed(&self, error: &str) -> String {
        match self.interface_language {
            InterfaceLanguage::German => format!("Konversation speichern fehlgeschlagen: {error}"),
            InterfaceLanguage::English => format!("upsert conversation failed: {error}"),
        }
    }

    /// Conversation list the chat cache could not prepare.
    pub fn settings_prepare_conversation_list_failed(&self, error: &str) -> String {
        match self.interface_language {
            InterfaceLanguage::German => {
                format!("Konversationsliste vorbereiten fehlgeschlagen: {error}")
            }
            InterfaceLanguage::English => format!("prepare conversation list failed: {error}"),
        }
    }

    /// Conversations the chat cache could not query.
    pub fn settings_query_conversations_failed(&self, error: &str) -> String {
        match self.interface_language {
            InterfaceLanguage::German => format!("Konversationen abfragen fehlgeschlagen: {error}"),
            InterfaceLanguage::English => format!("query conversations failed: {error}"),
        }
    }

    /// FTS search the store could not prepare.
    pub fn settings_prepare_fts_search_failed(&self, error: &str) -> String {
        match self.interface_language {
            InterfaceLanguage::German => format!("FTS-Suche vorbereiten fehlgeschlagen: {error}"),
            InterfaceLanguage::English => format!("prepare fts search failed: {error}"),
        }
    }

    /// FTS search the store could not run.
    pub fn settings_fts_search_failed(&self, error: &str) -> String {
        match self.interface_language {
            InterfaceLanguage::German => format!("FTS-Suche fehlgeschlagen: {error}"),
            InterfaceLanguage::English => format!("fts search failed: {error}"),
        }
    }

    /// DraftProposal the store could not create.
    pub fn settings_create_draft_proposal_failed(&self, error: &str) -> String {
        match self.interface_language {
            InterfaceLanguage::German => {
                format!("DraftProposal erstellen fehlgeschlagen: {error}")
            }
            InterfaceLanguage::English => format!("create DraftProposal failed: {error}"),
        }
    }

    /// DraftProposal list the store could not prepare.
    pub fn settings_prepare_draft_proposal_list_failed(&self, error: &str) -> String {
        match self.interface_language {
            InterfaceLanguage::German => {
                format!("DraftProposal-Liste vorbereiten fehlgeschlagen: {error}")
            }
            InterfaceLanguage::English => format!("prepare DraftProposal list failed: {error}"),
        }
    }

    /// DraftProposals the store could not query.
    pub fn settings_query_draft_proposals_failed(&self, error: &str) -> String {
        match self.interface_language {
            InterfaceLanguage::German => {
                format!("DraftProposals abfragen fehlgeschlagen: {error}")
            }
            InterfaceLanguage::English => format!("query DraftProposals failed: {error}"),
        }
    }

    /// DraftProposal the store could not discard.
    pub fn settings_discard_draft_proposal_failed(&self, error: &str) -> String {
        match self.interface_language {
            InterfaceLanguage::German => {
                format!("DraftProposal verwerfen fehlgeschlagen: {error}")
            }
            InterfaceLanguage::English => format!("discard DraftProposal failed: {error}"),
        }
    }

    /// DraftProposal kind the store does not know.
    pub fn settings_unknown_draft_proposal_kind(&self, kind: &str) -> String {
        match self.interface_language {
            InterfaceLanguage::German => format!("Unbekannte DraftProposal-Art {kind}"),
            InterfaceLanguage::English => format!("unknown DraftProposal kind {kind}"),
        }
    }

    /// Context the store does not know.
    pub fn settings_unknown_stored_context(&self, kind: &str) -> String {
        match self.interface_language {
            InterfaceLanguage::German => format!("Unbekannter Kontext {kind}"),
            InterfaceLanguage::English => format!("unknown context {kind}"),
        }
    }

    /// Conversation kind the store does not know.
    pub fn settings_unknown_conversation_kind(&self, kind: &str) -> String {
        match self.interface_language {
            InterfaceLanguage::German => format!("Unbekannte Konversationsart {kind}"),
            InterfaceLanguage::English => format!("unknown conversation kind {kind}"),
        }
    }

    /// Matrix Session the chat could not use.
    pub fn settings_matrix_session_offline(&self) -> String {
        match self.interface_language {
            InterfaceLanguage::German => "Matrix-Session ist offline".to_string(),
            InterfaceLanguage::English => "Matrix Session offline".to_string(),
        }
    }

    /// Matrix MXID the chat could not read.
    pub fn settings_matrix_mxid_failed(&self, error: &str) -> String {
        match self.interface_language {
            InterfaceLanguage::German => format!("Matrix-MXID: {error}"),
            InterfaceLanguage::English => format!("matrix MXID: {error}"),
        }
    }

    /// Matrix client the chat could not lock.
    pub fn settings_matrix_client_lock(&self) -> String {
        match self.interface_language {
            InterfaceLanguage::German => "Matrix-Client gesperrt".to_string(),
            InterfaceLanguage::English => "matrix client lock".to_string(),
        }
    }

    /// Matrix client the chat could not build.
    pub fn settings_matrix_client_failed(&self, error: &str) -> String {
        match self.interface_language {
            InterfaceLanguage::German => format!("Matrix-Client: {error}"),
            InterfaceLanguage::English => format!("matrix client: {error}"),
        }
    }

    /// Matrix homeserver URL the chat could not parse.
    pub fn settings_matrix_homeserver_url_failed(&self, error: &str) -> String {
        match self.interface_language {
            InterfaceLanguage::German => format!("Matrix-Homeserver-URL: {error}"),
            InterfaceLanguage::English => format!("matrix homeserver URL: {error}"),
        }
    }

    /// Matrix mark_read the chat could not finish.
    pub fn settings_matrix_mark_read_failed(&self, error: &str) -> String {
        match self.interface_language {
            InterfaceLanguage::German => format!("Matrix mark_read: {error}"),
            InterfaceLanguage::English => format!("matrix mark_read: {error}"),
        }
    }

    /// Matrix messages the chat could not read.
    pub fn settings_matrix_messages_failed(&self, error: &str) -> String {
        match self.interface_language {
            InterfaceLanguage::German => format!("Matrix-Nachrichten: {error}"),
            InterfaceLanguage::English => format!("matrix messages: {error}"),
        }
    }

    /// Matrix ping the chat could not finish.
    pub fn settings_matrix_ping_failed(&self) -> String {
        match self.interface_language {
            InterfaceLanguage::German => "Matrix-Ping fehlgeschlagen".to_string(),
            InterfaceLanguage::English => "matrix ping failed".to_string(),
        }
    }

    /// Matrix Session the chat could not restore.
    pub fn settings_matrix_restore_session_failed(&self, error: &str) -> String {
        match self.interface_language {
            InterfaceLanguage::German => format!("Matrix restore_session: {error}"),
            InterfaceLanguage::English => format!("matrix restore_session: {error}"),
        }
    }

    /// Matrix room id the chat could not parse.
    pub fn settings_matrix_room_id_failed(&self, error: &str) -> String {
        match self.interface_language {
            InterfaceLanguage::German => format!("Matrix-Raum-ID: {error}"),
            InterfaceLanguage::English => format!("matrix room id: {error}"),
        }
    }

    /// Matrix room the chat has not joined.
    pub fn settings_matrix_room_not_joined(&self) -> String {
        match self.interface_language {
            InterfaceLanguage::German => "Matrix-Raum nicht beigetreten".to_string(),
            InterfaceLanguage::English => "matrix room not joined".to_string(),
        }
    }

    /// Matrix send the chat could not finish.
    pub fn settings_matrix_send_failed(&self, error: &str) -> String {
        match self.interface_language {
            InterfaceLanguage::German => format!("Matrix-Senden: {error}"),
            InterfaceLanguage::English => format!("matrix send: {error}"),
        }
    }

    /// Matrix whoami the chat could not finish.
    pub fn settings_matrix_whoami_failed(&self, error: &str) -> String {
        match self.interface_language {
            InterfaceLanguage::German => format!("Matrix whoami: {error}"),
            InterfaceLanguage::English => format!("matrix whoami: {error}"),
        }
    }

    /// Slack Session the chat could not use.
    pub fn settings_slack_session_offline(&self) -> String {
        match self.interface_language {
            InterfaceLanguage::German => "Slack-Session ist offline".to_string(),
            InterfaceLanguage::English => "Slack Session offline".to_string(),
        }
    }

    /// Slack OAuth HTTP status the chat received.
    pub fn settings_slack_oauth_http_status(&self, status: &str, body: &str) -> String {
        match self.interface_language {
            InterfaceLanguage::German => format!("Slack OAuth HTTP {status}: {body}"),
            InterfaceLanguage::English => format!("slack oauth HTTP {status}: {body}"),
        }
    }

    /// Slack OAuth body the chat could not read.
    pub fn settings_slack_oauth_body_failed(&self, error: &str) -> String {
        match self.interface_language {
            InterfaceLanguage::German => format!("Slack-OAuth-Inhalt: {error}"),
            InterfaceLanguage::English => format!("slack oauth body: {error}"),
        }
    }

    /// Slack OAuth client the chat could not build.
    pub fn settings_slack_oauth_client_failed(&self, error: &str) -> String {
        match self.interface_language {
            InterfaceLanguage::German => format!("Slack-OAuth-Client: {error}"),
            InterfaceLanguage::English => format!("slack oauth client: {error}"),
        }
    }

    /// Slack OAuth exchange the chat could not finish.
    pub fn settings_slack_oauth_exchange_failed(&self, error: &str) -> String {
        match self.interface_language {
            InterfaceLanguage::German => format!("Slack-OAuth-Austausch: {error}"),
            InterfaceLanguage::English => format!("slack oauth exchange: {error}"),
        }
    }

    /// Slack OAuth JSON the chat could not parse.
    pub fn settings_slack_oauth_json_failed(&self, error: &str) -> String {
        match self.interface_language {
            InterfaceLanguage::German => format!("Slack OAuth JSON: {error}"),
            InterfaceLanguage::English => format!("slack oauth json: {error}"),
        }
    }

    /// Slack OAuth response without an access token.
    pub fn settings_slack_oauth_token_missing(&self) -> String {
        match self.interface_language {
            InterfaceLanguage::German => "Slack OAuth ohne Access-Token".to_string(),
            InterfaceLanguage::English => "slack oauth missing access_token".to_string(),
        }
    }

    /// Slack OAuth response without an authed user.
    pub fn settings_slack_oauth_user_missing(&self) -> String {
        match self.interface_language {
            InterfaceLanguage::German => "Slack OAuth ohne authed_user".to_string(),
            InterfaceLanguage::English => "slack oauth missing authed_user".to_string(),
        }
    }

    /// Slack OAuth response without a team.
    pub fn settings_slack_oauth_team_missing(&self) -> String {
        match self.interface_language {
            InterfaceLanguage::German => "Slack OAuth ohne Team".to_string(),
            InterfaceLanguage::English => "slack oauth missing team".to_string(),
        }
    }

    /// Slack OAuth access the chat could not finish.
    pub fn settings_slack_oauth_access_failed(&self) -> String {
        match self.interface_language {
            InterfaceLanguage::German => "oauth.v2.access fehlgeschlagen".to_string(),
            InterfaceLanguage::English => "oauth.v2.access failed".to_string(),
        }
    }

    /// Slack method body the chat could not read.
    pub fn settings_slack_method_body_failed(&self, target: &str, error: &str) -> String {
        match self.interface_language {
            InterfaceLanguage::German => format!("Slack {target} Inhalt: {error}"),
            InterfaceLanguage::English => format!("slack {target} body: {error}"),
        }
    }

    /// Slack method JSON the chat could not parse.
    pub fn settings_slack_method_json_failed(&self, target: &str, error: &str) -> String {
        match self.interface_language {
            InterfaceLanguage::German => format!("Slack {target} JSON: {error}"),
            InterfaceLanguage::English => format!("slack {target} json: {error}"),
        }
    }

    /// Slack method HTTP status the chat received.
    pub fn settings_slack_method_http_status(
        &self,
        target: &str,
        status: &str,
        body: &str,
    ) -> String {
        match self.interface_language {
            InterfaceLanguage::German => format!("Slack {target} HTTP {status}: {body}"),
            InterfaceLanguage::English => format!("slack {target} HTTP {status}: {body}"),
        }
    }

    /// Slack method the chat could not call.
    pub fn settings_slack_method_failed(&self, target: &str, error: &str) -> String {
        match self.interface_language {
            InterfaceLanguage::German => format!("Slack {target}: {error}"),
            InterfaceLanguage::English => format!("slack {target}: {error}"),
        }
    }

    /// Slack conversation list the chat could not read.
    pub fn settings_slack_list_failed(&self) -> String {
        match self.interface_language {
            InterfaceLanguage::German => "conversations.list fehlgeschlagen".to_string(),
            InterfaceLanguage::English => "conversations.list failed".to_string(),
        }
    }

    /// Slack history the chat could not read.
    pub fn settings_slack_history_failed(&self) -> String {
        match self.interface_language {
            InterfaceLanguage::German => "conversations.history fehlgeschlagen".to_string(),
            InterfaceLanguage::English => "conversations.history failed".to_string(),
        }
    }

    /// Slack post the chat could not send.
    pub fn settings_slack_post_failed(&self) -> String {
        match self.interface_language {
            InterfaceLanguage::German => "chat.postMessage fehlgeschlagen".to_string(),
            InterfaceLanguage::English => "chat.postMessage failed".to_string(),
        }
    }

    /// Slack mark-read the chat could not finish.
    pub fn settings_slack_mark_failed(&self) -> String {
        match self.interface_language {
            InterfaceLanguage::German => "conversations.mark fehlgeschlagen".to_string(),
            InterfaceLanguage::English => "conversations.mark failed".to_string(),
        }
    }

    /// Talk Session the chat could not use.
    pub fn settings_talk_session_offline(&self) -> String {
        match self.interface_language {
            InterfaceLanguage::German => "Talk-Session ist offline".to_string(),
            InterfaceLanguage::English => "Talk Session offline".to_string(),
        }
    }

    /// Talk GET body the chat could not read.
    pub fn settings_talk_get_body_failed(&self, target: &str, error: &str) -> String {
        match self.interface_language {
            InterfaceLanguage::German => format!("Talk GET {target} Inhalt: {error}"),
            InterfaceLanguage::English => format!("talk GET {target} body: {error}"),
        }
    }

    /// Talk GET JSON the chat could not parse.
    pub fn settings_talk_get_json_failed(&self, target: &str, error: &str) -> String {
        match self.interface_language {
            InterfaceLanguage::German => format!("Talk GET {target} JSON: {error}"),
            InterfaceLanguage::English => format!("talk GET {target} json: {error}"),
        }
    }

    /// Talk GET HTTP status the chat received.
    pub fn settings_talk_get_http_status(&self, target: &str, status: &str, body: &str) -> String {
        match self.interface_language {
            InterfaceLanguage::German => format!("Talk GET {target} HTTP {status}: {body}"),
            InterfaceLanguage::English => format!("talk GET {target} HTTP {status}: {body}"),
        }
    }

    /// Talk GET the chat could not finish.
    pub fn settings_talk_get_failed(&self, target: &str, error: &str) -> String {
        match self.interface_language {
            InterfaceLanguage::German => format!("Talk GET {target} fehlgeschlagen: {error}"),
            InterfaceLanguage::English => format!("talk GET {target}: {error}"),
        }
    }

    /// Talk POST body the chat could not encode.
    pub fn settings_talk_post_encode_failed(&self, target: &str, error: &str) -> String {
        match self.interface_language {
            InterfaceLanguage::German => {
                format!("Talk POST {target} kodieren fehlgeschlagen: {error}")
            }
            InterfaceLanguage::English => format!("talk POST {target} encode: {error}"),
        }
    }

    /// Talk POST body the chat could not read.
    pub fn settings_talk_post_body_failed(&self, target: &str, error: &str) -> String {
        match self.interface_language {
            InterfaceLanguage::German => format!("Talk POST {target} Inhalt: {error}"),
            InterfaceLanguage::English => format!("talk POST {target} body: {error}"),
        }
    }

    /// Talk POST JSON the chat could not parse.
    pub fn settings_talk_post_json_failed(&self, target: &str, error: &str) -> String {
        match self.interface_language {
            InterfaceLanguage::German => format!("Talk POST {target} JSON: {error}"),
            InterfaceLanguage::English => format!("talk POST {target} json: {error}"),
        }
    }

    /// Talk POST HTTP status the chat received.
    pub fn settings_talk_post_http_status(&self, target: &str, status: &str, body: &str) -> String {
        match self.interface_language {
            InterfaceLanguage::German => format!("Talk POST {target} HTTP {status}: {body}"),
            InterfaceLanguage::English => format!("talk POST {target} HTTP {status}: {body}"),
        }
    }

    /// Talk POST the chat could not finish.
    pub fn settings_talk_post_failed(&self, target: &str, error: &str) -> String {
        match self.interface_language {
            InterfaceLanguage::German => format!("Talk POST {target} fehlgeschlagen: {error}"),
            InterfaceLanguage::English => format!("talk POST {target}: {error}"),
        }
    }

    /// Talk chat history OCS status the chat received.
    pub fn settings_talk_history_status(&self, status: &str) -> String {
        match self.interface_language {
            InterfaceLanguage::German => format!("Talk-Chatverlauf OCS-Status {status}"),
            InterfaceLanguage::English => format!("talk chat history OCS status {status}"),
        }
    }

    /// Talk mark-read OCS status the chat received.
    pub fn settings_talk_mark_status(&self, status: &str) -> String {
        match self.interface_language {
            InterfaceLanguage::German => format!("Talk mark-read OCS-Status {status}"),
            InterfaceLanguage::English => format!("talk mark-read OCS status {status}"),
        }
    }

    /// Talk room list OCS status the chat received.
    pub fn settings_talk_room_list_status(&self, status: &str) -> String {
        match self.interface_language {
            InterfaceLanguage::German => format!("Talk-Raumliste OCS-Status {status}"),
            InterfaceLanguage::English => format!("talk room list OCS status {status}"),
        }
    }

    /// Talk send OCS status the chat received.
    pub fn settings_talk_send_status(&self, status: &str) -> String {
        match self.interface_language {
            InterfaceLanguage::German => format!("Talk-Senden OCS-Status {status}"),
            InterfaceLanguage::English => format!("talk send OCS status {status}"),
        }
    }

    /// Plugin list the chat could not decode.
    pub fn settings_plugin_list_decode_failed(&self, error: &str) -> String {
        match self.interface_language {
            InterfaceLanguage::German => format!("Plugin-Liste dekodieren: {error}"),
            InterfaceLanguage::English => format!("plugin list decode: {error}"),
        }
    }

    /// Plugin messages the chat could not decode.
    pub fn settings_plugin_messages_decode_failed(&self, error: &str) -> String {
        match self.interface_language {
            InterfaceLanguage::German => format!("Plugin-Nachrichten dekodieren: {error}"),
            InterfaceLanguage::English => format!("plugin messages decode: {error}"),
        }
    }

    /// Plugin RPC the chat could not decode.
    pub fn settings_plugin_rpc_decode_failed(&self, error: &str) -> String {
        match self.interface_language {
            InterfaceLanguage::German => format!("Plugin-RPC dekodieren: {error}"),
            InterfaceLanguage::English => format!("plugin rpc decode: {error}"),
        }
    }

    /// Plugin RPC the chat saw end of input.
    pub fn settings_plugin_rpc_eof(&self) -> String {
        match self.interface_language {
            InterfaceLanguage::German => "Plugin-RPC-Ende".to_string(),
            InterfaceLanguage::English => "plugin rpc eof".to_string(),
        }
    }

    /// Plugin RPC the chat could not flush.
    pub fn settings_plugin_rpc_flush_failed(&self, error: &str) -> String {
        match self.interface_language {
            InterfaceLanguage::German => format!("Plugin-RPC leeren: {error}"),
            InterfaceLanguage::English => format!("plugin rpc flush: {error}"),
        }
    }

    /// Plugin RPC id the chat did not expect.
    pub fn settings_plugin_rpc_id_mismatch(&self, expected: &str, got: &str) -> String {
        match self.interface_language {
            InterfaceLanguage::German => {
                format!("Plugin-RPC-ID stimmt nicht: erwartet {expected}, erhalten {got}")
            }
            InterfaceLanguage::English => {
                format!("plugin rpc id mismatch: expected {expected}, got {got}")
            }
        }
    }

    /// Plugin RPC response without an id.
    pub fn settings_plugin_rpc_missing_id(&self) -> String {
        match self.interface_language {
            InterfaceLanguage::German => "Plugin-RPC ohne ID".to_string(),
            InterfaceLanguage::English => "plugin rpc missing id".to_string(),
        }
    }

    /// Plugin RPC response without a result.
    pub fn settings_plugin_rpc_missing_result(&self) -> String {
        match self.interface_language {
            InterfaceLanguage::German => "Plugin-RPC ohne Resultat".to_string(),
            InterfaceLanguage::English => "plugin rpc missing result".to_string(),
        }
    }

    /// Plugin RPC error without a message.
    pub fn settings_plugin_rpc_error(&self) -> String {
        match self.interface_language {
            InterfaceLanguage::German => "Plugin-RPC-Fehler".to_string(),
            InterfaceLanguage::English => "plugin rpc error".to_string(),
        }
    }

    /// Plugin RPC the chat could not read.
    pub fn settings_plugin_rpc_read_failed(&self, error: &str) -> String {
        match self.interface_language {
            InterfaceLanguage::German => format!("Plugin-RPC lesen: {error}"),
            InterfaceLanguage::English => format!("plugin rpc read: {error}"),
        }
    }

    /// Plugin RPC the chat could not write.
    pub fn settings_plugin_rpc_write_failed(&self, error: &str) -> String {
        match self.interface_language {
            InterfaceLanguage::German => format!("Plugin-RPC schreiben: {error}"),
            InterfaceLanguage::English => format!("plugin rpc write: {error}"),
        }
    }

    /// Plugin process the chat could not start.
    pub fn settings_plugin_spawn_failed(&self, name: &str, error: &str) -> String {
        match self.interface_language {
            InterfaceLanguage::German => format!("Plugin starten '{name}': {error}"),
            InterfaceLanguage::English => format!("plugin spawn '{name}': {error}"),
        }
    }

    /// Plugin process without stdin.
    pub fn settings_plugin_spawn_stdin_missing(&self) -> String {
        match self.interface_language {
            InterfaceLanguage::German => "Plugin-Start ohne stdin".to_string(),
            InterfaceLanguage::English => "plugin spawn missing stdin".to_string(),
        }
    }

    /// Plugin process without stdout.
    pub fn settings_plugin_spawn_stdout_missing(&self) -> String {
        match self.interface_language {
            InterfaceLanguage::German => "Plugin-Start ohne stdout".to_string(),
            InterfaceLanguage::English => "plugin spawn missing stdout".to_string(),
        }
    }

    /// Ollama chat body Babelfish could not read.
    pub fn settings_ollama_chat_body_failed(&self, error: &str) -> String {
        match self.interface_language {
            InterfaceLanguage::German => format!("Ollama-Chat-Inhalt: {error}"),
            InterfaceLanguage::English => format!("ollama chat body: {error}"),
        }
    }

    /// Ollama chat JSON Babelfish could not parse.
    pub fn settings_ollama_chat_json_failed(&self, error: &str) -> String {
        match self.interface_language {
            InterfaceLanguage::German => format!("Ollama-Chat JSON: {error}"),
            InterfaceLanguage::English => format!("ollama chat json: {error}"),
        }
    }

    /// Ollama chat HTTP status Babelfish received.
    pub fn settings_ollama_chat_http_status(&self, status: &str, body: &str) -> String {
        match self.interface_language {
            InterfaceLanguage::German => format!("Ollama-Chat HTTP {status}: {body}"),
            InterfaceLanguage::English => format!("ollama chat HTTP {status}: {body}"),
        }
    }

    /// Ollama chat Babelfish could not finish.
    pub fn settings_ollama_chat_failed(&self, error: &str) -> String {
        match self.interface_language {
            InterfaceLanguage::German => format!("Ollama-Chat: {error}"),
            InterfaceLanguage::English => format!("ollama chat: {error}"),
        }
    }

    /// CDP target list JSON the stage could not parse.
    pub fn settings_cdp_json_list_failed(&self, error: &str) -> String {
        match self.interface_language {
            InterfaceLanguage::German => format!("CDP /json/list JSON ungültig: {error}"),
            InterfaceLanguage::English => format!("CDP /json/list JSON is invalid: {error}"),
        }
    }

    /// CDP error object the stage received.
    pub fn settings_cdp_error_object(&self, error: &str) -> String {
        match self.interface_language {
            InterfaceLanguage::German => format!("CDP Fehler: {error}"),
            InterfaceLanguage::English => format!("CDP error: {error}"),
        }
    }

    /// CDP HTTP response the stage could not read.
    pub fn settings_cdp_http_read_failed(&self, error: &str) -> String {
        match self.interface_language {
            InterfaceLanguage::German => format!("CDP HTTP-Antwort lesen fehlgeschlagen: {error}"),
            InterfaceLanguage::English => format!("Could not read the CDP HTTP response: {error}"),
        }
    }

    /// CDP HTTP response without a header end.
    pub fn settings_cdp_http_headers_incomplete(&self) -> String {
        match self.interface_language {
            InterfaceLanguage::German => {
                "CDP HTTP-Antwort unvollständig (Header-Ende fehlt)".to_string()
            }
            InterfaceLanguage::English => {
                "CDP HTTP response is incomplete (header end is missing)".to_string()
            }
        }
    }

    /// CDP HTTP body the stage could not read.
    pub fn settings_cdp_http_body_failed(&self, error: &str) -> String {
        match self.interface_language {
            InterfaceLanguage::German => format!("CDP HTTP-Body lesen fehlgeschlagen: {error}"),
            InterfaceLanguage::English => format!("Could not read the CDP HTTP body: {error}"),
        }
    }

    /// CDP HTTP request the stage could not send.
    pub fn settings_cdp_http_request_failed(&self, error: &str) -> String {
        match self.interface_language {
            InterfaceLanguage::German => format!("CDP HTTP-Request fehlgeschlagen: {error}"),
            InterfaceLanguage::English => format!("CDP HTTP request failed: {error}"),
        }
    }

    /// CDP HTTP connection the stage could not open.
    pub fn settings_cdp_http_connect_failed(&self, error: &str) -> String {
        match self.interface_language {
            InterfaceLanguage::German => format!("CDP HTTP-Verbindung fehlgeschlagen: {error}"),
            InterfaceLanguage::English => format!("CDP HTTP connection failed: {error}"),
        }
    }

    /// CDP JSON the stage could not parse.
    pub fn settings_cdp_json_failed(&self, error: &str) -> String {
        match self.interface_language {
            InterfaceLanguage::German => format!("CDP JSON-Antwort ungültig: {error}"),
            InterfaceLanguage::English => format!("CDP JSON response is invalid: {error}"),
        }
    }

    /// CDP WebSocket the stage saw close.
    pub fn settings_cdp_websocket_closed(&self) -> String {
        match self.interface_language {
            InterfaceLanguage::German => "CDP WebSocket vor Antwort geschlossen".to_string(),
            InterfaceLanguage::English => "CDP WebSocket closed before a response".to_string(),
        }
    }

    /// CDP WebSocket the stage could not open.
    pub fn settings_cdp_websocket_connect_failed(&self, error: &str) -> String {
        match self.interface_language {
            InterfaceLanguage::German => {
                format!("CDP WebSocket-Verbindung fehlgeschlagen: {error}")
            }
            InterfaceLanguage::English => format!("CDP WebSocket connection failed: {error}"),
        }
    }

    /// CDP reply the stage could not read.
    pub fn settings_cdp_reply_read_failed(&self, error: &str) -> String {
        match self.interface_language {
            InterfaceLanguage::German => format!("CDP-Antwort lesen fehlgeschlagen: {error}"),
            InterfaceLanguage::English => format!("Could not read the CDP reply: {error}"),
        }
    }

    /// CDP command the stage could not send.
    pub fn settings_cdp_command_failed(&self, error: &str) -> String {
        match self.interface_language {
            InterfaceLanguage::German => format!("CDP-Befehl senden fehlgeschlagen: {error}"),
            InterfaceLanguage::English => format!("Could not send the CDP command: {error}"),
        }
    }

    /// CDP port the stage could not read.
    pub fn settings_cdp_port_read_failed(&self, error: &str) -> String {
        match self.interface_language {
            InterfaceLanguage::German => format!("CDP-Port lesen fehlgeschlagen: {error}"),
            InterfaceLanguage::English => format!("Could not read the CDP port: {error}"),
        }
    }

    /// CDP port the stage could not bind.
    pub fn settings_cdp_port_bind_failed(&self, error: &str) -> String {
        match self.interface_language {
            InterfaceLanguage::German => format!("Freien CDP-Port binden fehlgeschlagen: {error}"),
            InterfaceLanguage::English => format!("Could not bind a free CDP port: {error}"),
        }
    }

    /// Process the stage could not start.
    pub fn settings_process_start_failed(&self, name: &str, error: &str) -> String {
        match self.interface_language {
            InterfaceLanguage::German => {
                format!("Prozess '{name}' starten fehlgeschlagen: {error}")
            }
            InterfaceLanguage::English => format!("Could not start process '{name}': {error}"),
        }
    }

    /// URL the stage could not open.
    pub fn settings_url_open_failed(&self, error: &str) -> String {
        match self.interface_language {
            InterfaceLanguage::German => format!("URL öffnen fehlgeschlagen: {error}"),
            InterfaceLanguage::English => format!("Could not open the URL: {error}"),
        }
    }

    /// MeetingStage mute without a running stage.
    pub fn settings_stage_mute_without_stage(&self) -> String {
        match self.interface_language {
            InterfaceLanguage::German => "Keine aktive MeetingStage zum Stummschalten".to_string(),
            InterfaceLanguage::English => "No active MeetingStage to mute".to_string(),
        }
    }

    /// Stage profile directory the stage could not create.
    pub fn settings_stage_profile_dir_failed(&self, name: &str, error: &str) -> String {
        match self.interface_language {
            InterfaceLanguage::German => {
                format!("Stage-Profilverzeichnis '{name}' erstellen fehlgeschlagen: {error}")
            }
            InterfaceLanguage::English => {
                format!("Could not create stage profile directory '{name}': {error}")
            }
        }
    }

    /// Native call the embedded MeetingStage does not open.
    pub fn settings_stage_native_call_unsupported(&self) -> String {
        match self.interface_language {
            InterfaceLanguage::German => {
                "SIP/NativeCall wird noch nicht über die Embedded MeetingStage geöffnet".to_string()
            }
            InterfaceLanguage::English => {
                "SIP/NativeCall is not opened in the embedded MeetingStage yet".to_string()
            }
        }
    }

    /// Chromium binary the MeetingStage could not find.
    pub fn settings_stage_chromium_binary_missing(&self) -> String {
        match self.interface_language {
            InterfaceLanguage::German => {
                "Kein Chromium/Chrome-Binary gefunden (/usr/bin/chromium, google-chrome)"
                    .to_string()
            }
            InterfaceLanguage::English => {
                "No Chromium/Chrome binary found (/usr/bin/chromium, google-chrome)".to_string()
            }
        }
    }

    /// Running Session the MeetingStage cannot show.
    pub fn settings_stage_borrowed_session_unsupported(&self) -> String {
        match self.interface_language {
            InterfaceLanguage::German => {
                "Laufende Session kann nicht als MeetingStage gezeigt werden".to_string()
            }
            InterfaceLanguage::English => {
                "The running Session cannot be shown as a MeetingStage".to_string()
            }
        }
    }

    /// SIP password the call could not find.
    pub fn settings_sip_password_missing_runtime(&self) -> String {
        match self.interface_language {
            InterfaceLanguage::German => "SIP password fehlt".to_string(),
            InterfaceLanguage::English => "SIP password is missing".to_string(),
        }
    }

    /// SIP registrar and username the call requires.
    pub fn settings_sip_registrar_required_runtime(&self) -> String {
        match self.interface_language {
            InterfaceLanguage::German => "SIP registrar und username sind Pflicht".to_string(),
            InterfaceLanguage::English => "SIP registrar and username are required".to_string(),
        }
    }

    /// SIP target the call does not have.
    pub fn settings_sip_target_missing(&self) -> String {
        match self.interface_language {
            InterfaceLanguage::German => "SIP-Ziel fehlt".to_string(),
            InterfaceLanguage::English => "SIP target is missing".to_string(),
        }
    }

    /// Matrix room the chat cannot decrypt.
    pub fn settings_matrix_encrypted_fallback(&self) -> String {
        match self.interface_language {
            InterfaceLanguage::German => "verschlüsselt — in Element öffnen".to_string(),
            InterfaceLanguage::English => "encrypted — open in Element".to_string(),
        }
    }

    /// Babelfish action while Babelfish is off.
    pub fn settings_babelfish_disabled(&self) -> String {
        match self.interface_language {
            InterfaceLanguage::German => "Babelfish ist deaktiviert".to_string(),
            InterfaceLanguage::English => "Babelfish is disabled".to_string(),
        }
    }

    /// Babelfish summary without an open Conversation.
    pub fn settings_babelfish_thread_missing(&self) -> String {
        match self.interface_language {
            InterfaceLanguage::German => "Keine offene Conversation".to_string(),
            InterfaceLanguage::English => "No open Conversation".to_string(),
        }
    }

    /// Babelfish summary without a selected event.
    pub fn settings_babelfish_event_missing(&self) -> String {
        match self.interface_language {
            InterfaceLanguage::German => "Kein ausgewähltes Ereignis".to_string(),
            InterfaceLanguage::English => "No event selected".to_string(),
        }
    }

    /// Babelfish event without an account.
    pub fn settings_babelfish_event_account_missing(&self) -> String {
        match self.interface_language {
            InterfaceLanguage::German => "Ereignis ohne Account".to_string(),
            InterfaceLanguage::English => "Event has no account".to_string(),
        }
    }

    /// CDP page target the stage did not find.
    pub fn settings_cdp_page_target_missing(&self) -> String {
        match self.interface_language {
            InterfaceLanguage::German => "kein CDP page target gefunden".to_string(),
            InterfaceLanguage::English => "no CDP page target found".to_string(),
        }
    }

    /// CDP page target the stage is still waiting for.
    pub fn settings_cdp_page_target_pending(&self) -> String {
        match self.interface_language {
            InterfaceLanguage::German => "CDP liefert noch kein page target".to_string(),
            InterfaceLanguage::English => "CDP has no page target yet".to_string(),
        }
    }

    /// Keyring entry the calendar sync could not open.
    pub fn settings_keyring_entry_failed(&self, error: &str) -> String {
        match self.interface_language {
            InterfaceLanguage::German => format!("Keyring-Eintrag fehlgeschlagen: {error}"),
            InterfaceLanguage::English => format!("keyring entry failed: {error}"),
        }
    }

    /// Keyring read the calendar sync could not finish.
    pub fn settings_keyring_read_failed(&self, error: &str) -> String {
        match self.interface_language {
            InterfaceLanguage::German => format!("Keyring-Lesen fehlgeschlagen: {error}"),
            InterfaceLanguage::English => format!("keyring read failed: {error}"),
        }
    }

    /// CalDAV principal body the client could not read.
    pub fn settings_caldav_principal_read_failed(&self, error: &str) -> String {
        match self.interface_language {
            InterfaceLanguage::German => {
                format!("Principal-Antwort lesen fehlgeschlagen: {error}")
            }
            InterfaceLanguage::English => format!("read principal response failed: {error}"),
        }
    }

    /// CalDAV XML the client could not parse.
    pub fn settings_caldav_xml_invalid(&self, error: &str) -> String {
        match self.interface_language {
            InterfaceLanguage::German => format!("CalDAV-XML analysieren fehlgeschlagen: {error}"),
            InterfaceLanguage::English => format!("parse CalDAV XML failed: {error}"),
        }
    }

    /// CalDAV calendar list body the client could not read.
    pub fn settings_caldav_list_read_failed(&self, error: &str) -> String {
        match self.interface_language {
            InterfaceLanguage::German => format!("Kalenderliste lesen fehlgeschlagen: {error}"),
            InterfaceLanguage::English => format!("read calendar list failed: {error}"),
        }
    }

    /// CalDAV calendar-home-set body the client could not read.
    pub fn settings_caldav_home_set_read_failed(&self, error: &str) -> String {
        match self.interface_language {
            InterfaceLanguage::German => {
                format!("calendar-home-set-Antwort lesen fehlgeschlagen: {error}")
            }
            InterfaceLanguage::English => format!("read home-set response failed: {error}"),
        }
    }

    /// CalDAV href the client could not resolve.
    pub fn settings_caldav_href_resolve_failed(
        &self,
        href: &str,
        base: &str,
        error: &str,
    ) -> String {
        match self.interface_language {
            InterfaceLanguage::German => {
                format!("Href {href} gegen {base} auflösen fehlgeschlagen: {error}")
            }
            InterfaceLanguage::English => {
                format!("resolve href {href} against {base} failed: {error}")
            }
        }
    }

    /// Base URL a CalDAV href could not use.
    pub fn settings_caldav_base_url_invalid(&self, url: &str, error: &str) -> String {
        match self.interface_language {
            InterfaceLanguage::German => format!("Ungültige Basis-URL {url}: {error}"),
            InterfaceLanguage::English => format!("invalid base URL {url}: {error}"),
        }
    }

    /// CalDAV URL the client could not parse.
    pub fn settings_caldav_url_invalid(&self, url: &str, error: &str) -> String {
        match self.interface_language {
            InterfaceLanguage::German => format!("Ungültige CalDAV-URL {url}: {error}"),
            InterfaceLanguage::English => format!("invalid CalDAV URL {url}: {error}"),
        }
    }

    /// ICS feed body the client could not read.
    pub fn settings_ics_feed_read_failed(&self, error: &str) -> String {
        match self.interface_language {
            InterfaceLanguage::German => format!("ICS-Feed lesen fehlgeschlagen: {error}"),
            InterfaceLanguage::English => format!("read ICS feed body failed: {error}"),
        }
    }

    /// CalDAV REPORT XML the client could not parse.
    pub fn settings_caldav_report_xml_invalid(&self, error: &str) -> String {
        match self.interface_language {
            InterfaceLanguage::German => {
                format!("Kalenderantwort lesen fehlgeschlagen: {error}")
            }
            InterfaceLanguage::English => format!("Could not read the calendar reply: {error}"),
        }
    }

    /// CalDAV REPORT body the client could not read.
    pub fn settings_caldav_report_read_failed(&self, error: &str) -> String {
        match self.interface_language {
            InterfaceLanguage::German => format!("REPORT-Antwort lesen fehlgeschlagen: {error}"),
            InterfaceLanguage::English => format!("read REPORT response failed: {error}"),
        }
    }

    /// HTTP client the calendar fetch could not build.
    pub fn settings_http_client_build_failed(&self, error: &str) -> String {
        match self.interface_language {
            InterfaceLanguage::German => format!("HTTP-Client erstellen fehlgeschlagen: {error}"),
            InterfaceLanguage::English => format!("build http client failed: {error}"),
        }
    }

    /// RSVP the source kind does not implement yet.
    pub fn settings_rsvp_unimplemented(&self, kind: &str) -> String {
        match self.interface_language {
            InterfaceLanguage::German => {
                format!("RSVP ist für {kind} noch nicht möglich")
            }
            InterfaceLanguage::English => format!("RSVP is not available for {kind} yet"),
        }
    }

    /// Calendar write the source kind does not implement yet.
    pub fn settings_write_event_unimplemented(&self, kind: &str) -> String {
        match self.interface_language {
            InterfaceLanguage::German => {
                format!("Dieses Ereignis lässt sich für {kind} noch nicht speichern")
            }
            InterfaceLanguage::English => {
                format!("Saving this event is not available for {kind} yet")
            }
        }
    }

    /// Teams account with no live Graph token.
    pub fn settings_teams_graph_token_missing(&self, account: &str) -> String {
        match self.interface_language {
            InterfaceLanguage::German => {
                format!("Kein Laufzeit-Graph-Token für Teams-Konto {account} aktiv")
            }
            InterfaceLanguage::English => {
                format!("No live Graph token is active for Teams account {account}")
            }
        }
    }

    /// Teams account with no live Graph token, asking for a session.
    pub fn settings_teams_graph_token_missing_connect(&self, account: &str) -> String {
        match self.interface_language {
            InterfaceLanguage::German => format!(
                "Kein Laufzeit-Graph-Token für Teams-Konto {account}{TEAMS_GRAPH_TOKEN_CONNECT_SUFFIX_DE}"
            ),
            InterfaceLanguage::English => format!(
                "No live Graph token is active for Teams account {account} (connect a Teams session)"
            ),
        }
    }

    /// Outlook/Teams source URL the hub could not split.
    pub fn settings_outlook_source_url_invalid(&self, url: &str) -> String {
        match self.interface_language {
            InterfaceLanguage::German => format!("Ungültige Outlook/Teams Source-URL '{url}'"),
            InterfaceLanguage::English => format!("Outlook/Teams source URL '{url}' is invalid"),
        }
    }

    /// Calendar source that cannot write an Outlook/Teams calendar.
    pub fn settings_calendar_source_not_outlook(&self, name: &str) -> String {
        match self.interface_language {
            InterfaceLanguage::German => {
                format!("CalendarSource '{name}' unterstützt keinen Outlook/Teams-Kalender-Write")
            }
            InterfaceLanguage::English => {
                format!("CalendarSource '{name}' does not support an Outlook/Teams calendar write")
            }
        }
    }

    /// Outlook RSVP answered with an HTTP status.
    pub fn settings_outlook_rsvp_http_status(&self, status: &str, body: &str) -> String {
        match self.interface_language {
            InterfaceLanguage::German => format!("Outlook RSVP HTTP {status}: {body}"),
            InterfaceLanguage::English => format!("Outlook RSVP HTTP {status}: {body}"),
        }
    }

    /// Outlook RSVP request the client could not reach.
    pub fn settings_outlook_rsvp_http_failed(&self, error: &str) -> String {
        match self.interface_language {
            InterfaceLanguage::German => format!("Outlook RSVP HTTP fehlgeschlagen: {error}"),
            InterfaceLanguage::English => format!("Outlook RSVP HTTP failed: {error}"),
        }
    }

    /// Outlook event-write JSON the client could not parse.
    pub fn settings_outlook_event_write_json_invalid(&self, error: &str) -> String {
        match self.interface_language {
            InterfaceLanguage::German => format!("Outlook Event-Write JSON ungültig: {error}"),
            InterfaceLanguage::English => format!("Outlook event write JSON is invalid: {error}"),
        }
    }

    /// Outlook event write answered with an HTTP status.
    pub fn settings_outlook_event_write_http_status(&self, status: &str, body: &str) -> String {
        match self.interface_language {
            InterfaceLanguage::German => format!("Outlook Event-Write HTTP {status}: {body}"),
            InterfaceLanguage::English => format!("Outlook event write HTTP {status}: {body}"),
        }
    }

    /// Outlook event-write body the client could not read.
    pub fn settings_outlook_event_write_read_failed(&self, error: &str) -> String {
        match self.interface_language {
            InterfaceLanguage::German => {
                format!("Outlook Event-Write lesen fehlgeschlagen: {error}")
            }
            InterfaceLanguage::English => {
                format!("Could not read the Outlook event write: {error}")
            }
        }
    }

    /// Outlook event write the request could not reach.
    pub fn settings_outlook_event_write_http_failed(&self, error: &str) -> String {
        match self.interface_language {
            InterfaceLanguage::German => {
                format!("Outlook Event-Write HTTP fehlgeschlagen: {error}")
            }
            InterfaceLanguage::English => format!("Outlook event write HTTP failed: {error}"),
        }
    }

    /// Outlook calendarView JSON the client could not parse.
    pub fn settings_outlook_calendar_view_json_invalid(&self, error: &str) -> String {
        match self.interface_language {
            InterfaceLanguage::German => format!("Outlook calendarView JSON ungültig: {error}"),
            InterfaceLanguage::English => {
                format!("Outlook calendarView JSON is invalid: {error}")
            }
        }
    }

    /// Outlook calendarView answered with an HTTP status.
    pub fn settings_outlook_calendar_view_http_status(&self, status: &str, body: &str) -> String {
        match self.interface_language {
            InterfaceLanguage::German => format!("Outlook calendarView HTTP {status}: {body}"),
            InterfaceLanguage::English => format!("Outlook calendarView HTTP {status}: {body}"),
        }
    }

    /// Outlook calendarView body the client could not read.
    pub fn settings_outlook_calendar_view_read_failed(&self, error: &str) -> String {
        match self.interface_language {
            InterfaceLanguage::German => {
                format!("Outlook calendarView Antwort lesen fehlgeschlagen: {error}")
            }
            InterfaceLanguage::English => {
                format!("Could not read the Outlook calendarView response: {error}")
            }
        }
    }

    /// Outlook calendarView request the client could not reach.
    pub fn settings_outlook_calendar_view_http_failed(&self, error: &str) -> String {
        match self.interface_language {
            InterfaceLanguage::German => {
                format!("Outlook calendarView HTTP fehlgeschlagen: {error}")
            }
            InterfaceLanguage::English => format!("Outlook calendarView HTTP failed: {error}"),
        }
    }

    /// Outlook calendarView URL the client could not build.
    pub fn settings_outlook_calendar_view_url_invalid(&self, error: &str) -> String {
        match self.interface_language {
            InterfaceLanguage::German => format!("Outlook calendarView URL ungültig: {error}"),
            InterfaceLanguage::English => format!("Outlook calendarView URL is invalid: {error}"),
        }
    }

    /// ICS feed answered with an HTTP status.
    pub fn settings_ics_feed_http_status(&self, status: &str) -> String {
        match self.interface_language {
            InterfaceLanguage::German => format!("ICS-Feed HTTP {status}"),
            InterfaceLanguage::English => format!("ICS feed HTTP {status}"),
        }
    }

    /// ICS feed the client could not fetch.
    pub fn settings_ics_feed_get_failed(&self, url: &str, error: &str) -> String {
        match self.interface_language {
            InterfaceLanguage::German => format!("ICS-Feed GET {url} fehlgeschlagen: {error}"),
            InterfaceLanguage::English => format!("ICS feed GET {url} failed: {error}"),
        }
    }

    /// CalDAV password the keyring does not hold.
    pub fn settings_caldav_credential_missing(&self, account: &str) -> String {
        match self.interface_language {
            InterfaceLanguage::German => {
                format!("CalDAV-Credential fehlt im Keyring für {account}")
            }
            InterfaceLanguage::English => {
                format!("missing CalDAV credential in keyring for {account}")
            }
        }
    }

    /// CalDAV server that omitted current-user-principal.
    pub fn settings_caldav_principal_missing(&self) -> &'static str {
        match self.interface_language {
            InterfaceLanguage::German => {
                "Der CalDAV-Server hat kein current-user-principal zurückgegeben"
            }
            InterfaceLanguage::English => CALDAV_PRINCIPAL_MISSING,
        }
    }

    /// CalDAV discovery answered with an HTTP status.
    pub fn settings_caldav_discovery_http_status(&self, status: &str) -> String {
        match self.interface_language {
            InterfaceLanguage::German => format!("CalDAV-Erkennung HTTP {status}"),
            InterfaceLanguage::English => format!("CalDAV discovery HTTP {status}"),
        }
    }

    /// CalDAV discovery rejected the credentials, including the iCloud hint.
    pub fn settings_caldav_discovery_unauthorized(&self, resolved: &str) -> String {
        match self.interface_language {
            InterfaceLanguage::German => {
                format!("CalDAV discovery HTTP 401 auf {resolved}{CALDAV_DISCOVERY_401_HINT_DE}")
            }
            InterfaceLanguage::English => format!(
                "CalDAV discovery HTTP 401 on {resolved} (for iCloud: use the primary Apple ID and a 19-character app-specific password xxxx-xxxx-xxxx-xxxx from account.apple.com)"
            ),
        }
    }

    /// CalDAV PUT answered with an HTTP status.
    pub fn settings_caldav_put_http_status(&self, status: &str) -> String {
        match self.interface_language {
            InterfaceLanguage::German => format!("CalDAV PUT HTTP {status}"),
            InterfaceLanguage::English => format!("CalDAV PUT HTTP {status}"),
        }
    }

    /// CalDAV REPORT answered with an HTTP status.
    pub fn settings_caldav_report_http_status(&self, status: &str) -> String {
        match self.interface_language {
            InterfaceLanguage::German => format!("CalDAV REPORT HTTP {status}"),
            InterfaceLanguage::English => format!("CalDAV REPORT HTTP {status}"),
        }
    }

    /// CalDAV calendar list answered with an HTTP status.
    pub fn settings_caldav_list_http_status(&self, status: &str) -> String {
        match self.interface_language {
            InterfaceLanguage::German => format!("CalDAV-Liste HTTP {status}"),
            InterfaceLanguage::English => format!("CalDAV list HTTP {status}"),
        }
    }

    /// CalDAV server that omitted calendar-home-set.
    pub fn settings_caldav_home_set_missing(&self) -> &'static str {
        match self.interface_language {
            InterfaceLanguage::German => {
                "Der CalDAV-Server hat kein calendar-home-set zurückgegeben"
            }
            InterfaceLanguage::English => CALDAV_HOME_SET_MISSING,
        }
    }

    /// CalDAV calendar-home-set answered with an HTTP status.
    pub fn settings_caldav_home_set_http_status(&self, status: &str) -> String {
        match self.interface_language {
            InterfaceLanguage::German => format!("CalDAV calendar-home-set HTTP {status}"),
            InterfaceLanguage::English => format!("CalDAV calendar-home-set HTTP {status}"),
        }
    }

    /// CalDAV client that followed too many redirects.
    pub fn settings_caldav_too_many_redirects(&self, url: &str) -> String {
        match self.interface_language {
            InterfaceLanguage::German => format!("Zu viele Weiterleitungen für {url}"),
            InterfaceLanguage::English => format!("too many redirects for {url}"),
        }
    }

    /// CalDAV request the client could not complete.
    pub fn settings_caldav_request_failed(&self, method: &str, url: &str, error: &str) -> String {
        match self.interface_language {
            InterfaceLanguage::German => {
                format!("CalDAV-Anfrage {method} {url} fehlgeschlagen: {error}")
            }
            InterfaceLanguage::English => {
                format!("CalDAV request {method} {url} failed: {error}")
            }
        }
    }

    /// Stored Google OAuth secret the hub could not parse.
    pub fn settings_google_oauth_secret_invalid(&self, error: &str) -> String {
        match self.interface_language {
            InterfaceLanguage::German => format!("Google OAuth-Secret ungültig: {error}"),
            InterfaceLanguage::English => format!("Google OAuth secret is invalid: {error}"),
        }
    }

    /// Google OAuth credential the keyring does not hold.
    pub fn settings_google_oauth_credential_missing(&self, account: &str) -> String {
        match self.interface_language {
            InterfaceLanguage::German => {
                format!("Google OAuth-Credential fehlt im Keyring für {account}")
            }
            InterfaceLanguage::English => {
                format!("missing Google OAuth credential in keyring for {account}")
            }
        }
    }

    /// Google Calendar source URL the hub could not split.
    pub fn settings_google_calendar_source_url_invalid(&self, url: &str) -> String {
        match self.interface_language {
            InterfaceLanguage::German => format!("Ungültige Google Calendar Source-URL '{url}'"),
            InterfaceLanguage::English => {
                format!("Google Calendar source URL '{url}' is invalid")
            }
        }
    }

    /// Calendar source that is not a writable Google Calendar API.
    pub fn settings_calendar_source_not_google_api(&self, name: &str) -> String {
        match self.interface_language {
            InterfaceLanguage::German => format!(
                "CalendarSource '{name}' unterstützt keine beschreibbare Google Calendar API"
            ),
            InterfaceLanguage::English => {
                format!("CalendarSource '{name}' does not support a writable Google Calendar API")
            }
        }
    }

    /// Calendar source that cannot answer an RSVP.
    pub fn settings_calendar_source_rsvp_readonly(&self, name: &str) -> String {
        match self.interface_language {
            InterfaceLanguage::German => {
                format!("CalendarSource '{name}' ist schreibgeschützt und unterstützt kein RSVP")
            }
            InterfaceLanguage::English => {
                format!("CalendarSource '{name}' is read-only and does not support RSVP")
            }
        }
    }

    /// Calendar source the user cannot change.
    pub fn settings_calendar_source_readonly(&self, name: &str) -> String {
        match self.interface_language {
            InterfaceLanguage::German => {
                format!(
                    "CalendarSource '{name}' ist schreibgeschützt und kann nicht geändert werden"
                )
            }
            InterfaceLanguage::English => {
                format!("CalendarSource '{name}' is read-only and cannot be modified")
            }
        }
    }

    /// Google RSVP answered with an HTTP status.
    pub fn settings_google_rsvp_http_status(&self, status: &str, body: &str) -> String {
        match self.interface_language {
            InterfaceLanguage::German => format!("Google RSVP HTTP {status}: {body}"),
            InterfaceLanguage::English => format!("Google RSVP HTTP {status}: {body}"),
        }
    }

    /// Google RSVP request the client could not reach.
    pub fn settings_google_rsvp_http_failed(&self, error: &str) -> String {
        match self.interface_language {
            InterfaceLanguage::German => format!("Google RSVP HTTP fehlgeschlagen: {error}"),
            InterfaceLanguage::English => format!("Google RSVP HTTP failed: {error}"),
        }
    }

    /// Google event-write JSON the client could not parse.
    pub fn settings_google_event_write_json_invalid(&self, error: &str) -> String {
        match self.interface_language {
            InterfaceLanguage::German => format!("Google Event-Write JSON ungültig: {error}"),
            InterfaceLanguage::English => format!("Google event write JSON is invalid: {error}"),
        }
    }

    /// Google event write answered with an HTTP status.
    pub fn settings_google_event_write_http_status(&self, status: &str, body: &str) -> String {
        match self.interface_language {
            InterfaceLanguage::German => format!("Google Event-Write HTTP {status}: {body}"),
            InterfaceLanguage::English => format!("Google event write HTTP {status}: {body}"),
        }
    }

    /// Google event-write body the client could not read.
    pub fn settings_google_event_write_read_failed(&self, error: &str) -> String {
        match self.interface_language {
            InterfaceLanguage::German => {
                format!("Google Event-Write lesen fehlgeschlagen: {error}")
            }
            InterfaceLanguage::English => format!("Could not read the Google event write: {error}"),
        }
    }

    /// Google event write the request could not reach.
    pub fn settings_google_event_write_http_failed(&self, error: &str) -> String {
        match self.interface_language {
            InterfaceLanguage::German => {
                format!("Google Event-Write HTTP fehlgeschlagen: {error}")
            }
            InterfaceLanguage::English => format!("Google event write HTTP failed: {error}"),
        }
    }

    /// Google events JSON the client could not parse.
    pub fn settings_google_events_json_invalid(&self, error: &str) -> String {
        match self.interface_language {
            InterfaceLanguage::German => format!("Google Events JSON ungültig: {error}"),
            InterfaceLanguage::English => format!("Google events JSON is invalid: {error}"),
        }
    }

    /// Google events answered with an HTTP status.
    pub fn settings_google_events_http_status(&self, status: &str, body: &str) -> String {
        match self.interface_language {
            InterfaceLanguage::German => format!("Google Events HTTP {status}: {body}"),
            InterfaceLanguage::English => format!("Google events HTTP {status}: {body}"),
        }
    }

    /// Google events body the client could not read.
    pub fn settings_google_events_read_failed(&self, error: &str) -> String {
        match self.interface_language {
            InterfaceLanguage::German => format!("Google Events lesen fehlgeschlagen: {error}"),
            InterfaceLanguage::English => format!("Could not read the Google events: {error}"),
        }
    }

    /// Google events endpoint the request could not reach.
    pub fn settings_google_events_http_failed(&self, error: &str) -> String {
        match self.interface_language {
            InterfaceLanguage::German => format!("Google Events HTTP fehlgeschlagen: {error}"),
            InterfaceLanguage::English => format!("Google events HTTP failed: {error}"),
        }
    }

    /// Google events URL the client could not build.
    pub fn settings_google_events_url_invalid(&self, error: &str) -> String {
        match self.interface_language {
            InterfaceLanguage::German => format!("Google Events-URL ungültig: {error}"),
            InterfaceLanguage::English => format!("Google events URL is invalid: {error}"),
        }
    }

    /// Google CalendarList JSON the client could not parse.
    pub fn settings_google_calendar_list_json_invalid(&self, error: &str) -> String {
        match self.interface_language {
            InterfaceLanguage::German => format!("Google CalendarList JSON ungültig: {error}"),
            InterfaceLanguage::English => format!("Google CalendarList JSON is invalid: {error}"),
        }
    }

    /// Google CalendarList answered with an HTTP status.
    pub fn settings_google_calendar_list_http_status(&self, status: &str, body: &str) -> String {
        match self.interface_language {
            InterfaceLanguage::German => format!("Google CalendarList HTTP {status}: {body}"),
            InterfaceLanguage::English => format!("Google CalendarList HTTP {status}: {body}"),
        }
    }

    /// Google CalendarList body the client could not read.
    pub fn settings_google_calendar_list_read_failed(&self, error: &str) -> String {
        match self.interface_language {
            InterfaceLanguage::German => {
                format!("Google CalendarList lesen fehlgeschlagen: {error}")
            }
            InterfaceLanguage::English => {
                format!("Could not read the Google CalendarList: {error}")
            }
        }
    }

    /// Google CalendarList endpoint the request could not reach.
    pub fn settings_google_calendar_list_http_failed(&self, error: &str) -> String {
        match self.interface_language {
            InterfaceLanguage::German => {
                format!("Google CalendarList HTTP fehlgeschlagen: {error}")
            }
            InterfaceLanguage::English => format!("Google CalendarList HTTP failed: {error}"),
        }
    }

    /// Google refresh JSON the client could not parse.
    pub fn settings_google_refresh_json_invalid(&self, error: &str) -> String {
        match self.interface_language {
            InterfaceLanguage::German => format!("Google Refresh-JSON ungültig: {error}"),
            InterfaceLanguage::English => format!("Google refresh JSON is invalid: {error}"),
        }
    }

    /// Google token refresh answered with an HTTP status.
    pub fn settings_google_token_refresh_http_status(&self, status: &str, text: &str) -> String {
        match self.interface_language {
            InterfaceLanguage::German => format!("Google Token-Refresh HTTP {status}: {text}"),
            InterfaceLanguage::English => format!("Google token refresh HTTP {status}: {text}"),
        }
    }

    /// Google refresh response body the client could not read.
    pub fn settings_google_refresh_response_read_failed(&self, error: &str) -> String {
        match self.interface_language {
            InterfaceLanguage::German => {
                format!("Google Refresh-Antwort lesen fehlgeschlagen: {error}")
            }
            InterfaceLanguage::English => {
                format!("Could not read the Google refresh response: {error}")
            }
        }
    }

    /// Google token endpoint the refresh request could not reach.
    pub fn settings_google_access_token_refresh_http_failed(&self, error: &str) -> String {
        match self.interface_language {
            InterfaceLanguage::German => {
                format!("Google Access-Token Refresh HTTP fehlgeschlagen: {error}")
            }
            InterfaceLanguage::English => {
                format!("Google access token refresh HTTP failed: {error}")
            }
        }
    }

    /// Google token JSON the client could not parse.
    pub fn settings_google_token_json_invalid(&self, error: &str) -> String {
        match self.interface_language {
            InterfaceLanguage::German => format!("Google Token-JSON ungültig: {error}"),
            InterfaceLanguage::English => format!("Google token JSON is invalid: {error}"),
        }
    }

    /// Google token endpoint answered with an HTTP status.
    pub fn settings_google_token_exchange_http_status(&self, status: &str, text: &str) -> String {
        match self.interface_language {
            InterfaceLanguage::German => {
                format!("Google Token-Exchange HTTP {status}: {text}")
            }
            InterfaceLanguage::English => {
                format!("Google token exchange HTTP {status}: {text}")
            }
        }
    }

    /// Google token response body the client could not read.
    pub fn settings_google_token_response_read_failed(&self, error: &str) -> String {
        match self.interface_language {
            InterfaceLanguage::German => {
                format!("Google Token-Antwort lesen fehlgeschlagen: {error}")
            }
            InterfaceLanguage::English => {
                format!("Could not read the Google token response: {error}")
            }
        }
    }

    /// Google token endpoint the exchange request could not reach.
    pub fn settings_google_token_exchange_http_failed(&self, error: &str) -> String {
        match self.interface_language {
            InterfaceLanguage::German => {
                format!("Google Token-Exchange HTTP fehlgeschlagen: {error}")
            }
            InterfaceLanguage::English => format!("Google token exchange HTTP failed: {error}"),
        }
    }

    /// HTTP client the Google calls could not start.
    pub fn settings_http_client_failed(&self, error: &str) -> String {
        match self.interface_language {
            InterfaceLanguage::German => {
                format!("HTTP-Client initialisieren fehlgeschlagen: {error}")
            }
            InterfaceLanguage::English => format!("Could not initialize the HTTP client: {error}"),
        }
    }

    /// OAuth state that does not match the login that started it.
    pub fn settings_oauth_state_mismatch(&self) -> &'static str {
        match self.interface_language {
            InterfaceLanguage::German => OAUTH_STATE_MISMATCH_DE,
            InterfaceLanguage::English => "OAuth state parameter does not match (CSRF protection)",
        }
    }

    /// Google OAuth the user or Google cancelled.
    pub fn settings_oauth_cancelled(&self, error: &str) -> String {
        match self.interface_language {
            InterfaceLanguage::German => {
                format!("Google OAuth abgebrochen oder fehlgeschlagen: {error}")
            }
            InterfaceLanguage::English => format!("Google OAuth was cancelled or failed: {error}"),
        }
    }

    /// OAuth callback URL the listener could not parse.
    pub fn settings_oauth_callback_url_invalid(&self, error: &str) -> String {
        match self.interface_language {
            InterfaceLanguage::German => format!("OAuth-Callback-URL ungültig: {error}"),
            InterfaceLanguage::English => format!("OAuth callback URL is invalid: {error}"),
        }
    }

    /// OAuth callback request the listener could not parse.
    pub fn settings_oauth_callback_request_invalid(&self) -> &'static str {
        match self.interface_language {
            InterfaceLanguage::German => OAUTH_CALLBACK_REQUEST_INVALID_DE,
            InterfaceLanguage::English => "Invalid OAuth callback HTTP request",
        }
    }

    /// Accepting the OAuth loopback callback failed.
    pub fn settings_oauth_callback_accept_failed(&self, error: &str) -> String {
        match self.interface_language {
            InterfaceLanguage::German => {
                format!("OAuth-Callback-Accept fehlgeschlagen: {error}")
            }
            InterfaceLanguage::English => format!("Could not accept the OAuth callback: {error}"),
        }
    }

    /// Serializing a Google OAuth secret failed.
    pub fn settings_google_secret_serialize_failed(&self, error: &str) -> String {
        match self.interface_language {
            InterfaceLanguage::German => {
                format!("Google-Geheimnis serialisieren fehlgeschlagen: {error}")
            }
            InterfaceLanguage::English => format!("serialize google secret failed: {error}"),
        }
    }

    /// Chromium profile another launcher already holds.
    pub fn settings_chromium_profile_open(&self, partition: &str) -> String {
        match self.interface_language {
            InterfaceLanguage::German => {
                format!("Chromium-Profil '{partition}' ist bereits geöffnet")
            }
            InterfaceLanguage::English => {
                format!("Chromium profile '{partition}' is already open")
            }
        }
    }

    /// Reading the OAuth loopback port failed.
    pub fn settings_oauth_loopback_address_failed(&self, error: &str) -> String {
        match self.interface_language {
            InterfaceLanguage::German => format!("Loopback-Port lesen fehlgeschlagen: {error}"),
            InterfaceLanguage::English => format!("Could not read the loopback port: {error}"),
        }
    }

    /// Setting the OAuth loopback socket to nonblocking failed.
    pub fn settings_oauth_loopback_socket_failed(&self, error: &str) -> String {
        match self.interface_language {
            InterfaceLanguage::German => {
                format!("Loopback-Socket nonblocking fehlgeschlagen: {error}")
            }
            InterfaceLanguage::English => {
                format!("Could not set the loopback socket to nonblocking: {error}")
            }
        }
    }

    /// Binding the OAuth loopback port failed.
    pub fn settings_oauth_loopback_port_failed(&self, error: &str) -> String {
        match self.interface_language {
            InterfaceLanguage::German => {
                format!("Loopback-Callback-Port binden fehlgeschlagen: {error}")
            }
            InterfaceLanguage::English => {
                format!("Could not bind the loopback callback port: {error}")
            }
        }
    }

    /// Teams command the page did not run.
    pub fn settings_teams_command_failed(&self) -> &'static str {
        match self.interface_language {
            InterfaceLanguage::German => TEAMS_COMMAND_FAILED_DE,
            InterfaceLanguage::English => "Teams command failed",
        }
    }

    /// Teams call state the page did not return.
    pub fn settings_teams_call_status_missing(&self) -> &'static str {
        match self.interface_language {
            InterfaceLanguage::German => TEAMS_CALL_STATUS_MISSING_DE,
            InterfaceLanguage::English => "Teams call status is missing",
        }
    }

    /// Teams call the page did not start.
    pub fn settings_teams_call_failed(&self) -> &'static str {
        match self.interface_language {
            InterfaceLanguage::German => TEAMS_CALL_FAILED_DE,
            InterfaceLanguage::English => "Teams call failed",
        }
    }

    /// Teams presence the page did not return.
    pub fn settings_teams_presence_missing(&self) -> &'static str {
        match self.interface_language {
            InterfaceLanguage::German => TEAMS_PRESENCE_MISSING_DE,
            InterfaceLanguage::English => "Teams presence is missing",
        }
    }

    /// Teams page bridge is not ready.
    pub fn settings_teams_page_not_ready(&self) -> &'static str {
        match self.interface_language {
            InterfaceLanguage::German => TEAMS_PAGE_NOT_READY_DE,
            InterfaceLanguage::English => "Teams page is not ready",
        }
    }

    /// Creating the Teams profile directory failed.
    pub fn settings_teams_profile_dir_create_failed(&self, path: &str, error: &str) -> String {
        match self.interface_language {
            InterfaceLanguage::German => {
                format!("Teams-Profilverzeichnis '{path}' erstellen fehlgeschlagen: {error}")
            }
            InterfaceLanguage::English => {
                format!("Could not create Teams profile directory '{path}': {error}")
            }
        }
    }

    /// Chromium binary missing for a Teams session.
    pub fn settings_teams_binary_missing(&self) -> &'static str {
        match self.interface_language {
            InterfaceLanguage::German => TEAMS_BINARY_MISSING_DE,
            InterfaceLanguage::English => "No Chromium/Chrome binary found for the Teams session",
        }
    }

    /// Teams Session that is not running for this Account.
    pub fn settings_teams_running_session_missing(&self, account: &str) -> String {
        match self.interface_language {
            InterfaceLanguage::German => format!("Keine laufende Teams-Session für {account}"),
            InterfaceLanguage::English => format!("No running Teams Session for {account}"),
        }
    }

    /// Teams page target the shell cannot attach to.
    pub fn settings_teams_browser_target_missing(&self) -> &'static str {
        match self.interface_language {
            InterfaceLanguage::German => TEAMS_BROWSER_TARGET_MISSING_DE,
            InterfaceLanguage::English => "No active Teams browser target found",
        }
    }

    /// Catalog sentence for a transport Call failure code (`xbabel_core::call_messages`).
    fn call_failure_sentence(&self, code: &str) -> Option<&'static str> {
        use xbabel_core::call_messages as codes;
        let german = self.interface_language == InterfaceLanguage::German;
        Some(match code {
            codes::RING_INACTIVE if german => "Eingehender Call ist nicht mehr aktiv",
            codes::RING_INACTIVE => "Incoming call is no longer active",
            codes::ALREADY_ACTIVE if german => "Auf diesem Konto läuft bereits ein Call",
            codes::ALREADY_ACTIVE => "A call is already active on this account",
            codes::NO_INCOMING_TO_ANSWER if german => "Kein eingehender Call zum Annehmen",
            codes::NO_INCOMING_TO_ANSWER => "No incoming call to answer",
            codes::NO_INCOMING_TO_DECLINE if german => "Kein eingehender Call zum Ablehnen",
            codes::NO_INCOMING_TO_DECLINE => "No incoming call to decline",
            codes::TRANSPORT_NOT_CONNECTED if german => "Calling-Transport nicht verbunden",
            codes::TRANSPORT_NOT_CONNECTED => "Calling transport not connected",
            _ => return None,
        })
    }

    /// Provider text the shell shows. Known sentences come from the catalog.
    pub fn settings_shown_message(&self, message: &str) -> String {
        if let Some(sentence) = self.call_failure_sentence(message) {
            return sentence.to_string();
        }
        if let Some(named) = message.strip_prefix("presence choice rejected:\n") {
            return self.settings_presence_choice_rejected(named);
        }
        if message == TEAMS_BROWSER_TARGET_MISSING_DE {
            return self.settings_teams_browser_target_missing().to_string();
        }
        if let Some(account) = message.strip_prefix("Keine laufende Teams-Session für ") {
            return self.settings_teams_running_session_missing(account);
        }
        if message == TEAMS_BINARY_MISSING_DE {
            return self.settings_teams_binary_missing().to_string();
        }
        if message == TEAMS_PAGE_NOT_READY_DE {
            return self.settings_teams_page_not_ready().to_string();
        }
        if message == TEAMS_PRESENCE_MISSING_DE {
            return self.settings_teams_presence_missing().to_string();
        }
        if message == TEAMS_CALL_FAILED_DE {
            return self.settings_teams_call_failed().to_string();
        }
        if message == TEAMS_CALL_STATUS_MISSING_DE {
            return self.settings_teams_call_status_missing().to_string();
        }
        if message == TEAMS_COMMAND_FAILED_DE {
            return self.settings_teams_command_failed().to_string();
        }
        if let Some(error) = message.strip_prefix("Loopback-Callback-Port binden fehlgeschlagen: ")
        {
            return self.settings_oauth_loopback_port_failed(error);
        }
        if let Some(error) = message.strip_prefix("Loopback-Socket nonblocking fehlgeschlagen: ") {
            return self.settings_oauth_loopback_socket_failed(error);
        }
        if let Some(error) = message.strip_prefix("Loopback-Port lesen fehlgeschlagen: ") {
            return self.settings_oauth_loopback_address_failed(error);
        }
        if let Some(error) = message.strip_prefix("OAuth-Callback-Accept fehlgeschlagen: ") {
            return self.settings_oauth_callback_accept_failed(error);
        }
        if message == OAUTH_CALLBACK_REQUEST_INVALID_DE {
            return self.settings_oauth_callback_request_invalid().to_string();
        }
        if let Some(error) = message.strip_prefix("OAuth-Callback-URL ungültig: ") {
            return self.settings_oauth_callback_url_invalid(error);
        }
        if let Some(error) = message.strip_prefix("Google OAuth abgebrochen oder fehlgeschlagen: ")
        {
            return self.settings_oauth_cancelled(error);
        }
        if message == OAUTH_STATE_MISMATCH_DE {
            return self.settings_oauth_state_mismatch().to_string();
        }
        if message == OAUTH_CALLBACK_MISSING_CODE_DE {
            return self.settings_oauth_callback_missing_code().to_string();
        }
        if message == GOOGLE_OAUTH_TIMEOUT_DE {
            return self.settings_google_oauth_timeout().to_string();
        }
        if message == INVALID_START_TIMESTAMP_DE {
            return self.settings_invalid_start_timestamp().to_string();
        }
        if message == INVALID_END_TIMESTAMP_DE {
            return self.settings_invalid_end_timestamp().to_string();
        }
        if let Some(error) = message.strip_prefix("HTTP-Client initialisieren fehlgeschlagen: ") {
            return self.settings_http_client_failed(error);
        }
        if let Some(error) = message.strip_prefix("Google Token-Exchange HTTP fehlgeschlagen: ") {
            return self.settings_google_token_exchange_http_failed(error);
        }
        if let Some(error) = message.strip_prefix("Google Token-Antwort lesen fehlgeschlagen: ") {
            return self.settings_google_token_response_read_failed(error);
        }
        if let Some(rest) = message.strip_prefix("Google Token-Exchange HTTP ")
            && let Some((status, text)) = rest.split_once(": ")
        {
            return self.settings_google_token_exchange_http_status(status, text);
        }
        if let Some(error) = message.strip_prefix("Google Token-JSON ungültig: ") {
            return self.settings_google_token_json_invalid(error);
        }
        if let Some(error) =
            message.strip_prefix("Google Access-Token Refresh HTTP fehlgeschlagen: ")
        {
            return self.settings_google_access_token_refresh_http_failed(error);
        }
        if let Some(error) = message.strip_prefix("Google Refresh-Antwort lesen fehlgeschlagen: ") {
            return self.settings_google_refresh_response_read_failed(error);
        }
        if let Some(rest) = message.strip_prefix("Google Token-Refresh HTTP ")
            && let Some((status, text)) = rest.split_once(": ")
        {
            return self.settings_google_token_refresh_http_status(status, text);
        }
        if let Some(error) = message.strip_prefix("Google Refresh-JSON ungültig: ") {
            return self.settings_google_refresh_json_invalid(error);
        }
        if let Some(error) = message.strip_prefix("Google CalendarList HTTP fehlgeschlagen: ") {
            return self.settings_google_calendar_list_http_failed(error);
        }
        if let Some(error) = message.strip_prefix("Google CalendarList lesen fehlgeschlagen: ") {
            return self.settings_google_calendar_list_read_failed(error);
        }
        if let Some(rest) = message.strip_prefix("Google CalendarList HTTP ")
            && let Some((status, body)) = rest.split_once(": ")
        {
            return self.settings_google_calendar_list_http_status(status, body);
        }
        if let Some(error) = message.strip_prefix("Google CalendarList JSON ungültig: ") {
            return self.settings_google_calendar_list_json_invalid(error);
        }
        if let Some(error) = message.strip_prefix("Google Events-URL ungültig: ") {
            return self.settings_google_events_url_invalid(error);
        }
        if let Some(error) = message.strip_prefix("Google Events HTTP fehlgeschlagen: ") {
            return self.settings_google_events_http_failed(error);
        }
        if let Some(error) = message.strip_prefix("Google Events lesen fehlgeschlagen: ") {
            return self.settings_google_events_read_failed(error);
        }
        if let Some(rest) = message.strip_prefix("Google Events HTTP ")
            && let Some((status, body)) = rest.split_once(": ")
        {
            return self.settings_google_events_http_status(status, body);
        }
        if let Some(error) = message.strip_prefix("Google Events JSON ungültig: ") {
            return self.settings_google_events_json_invalid(error);
        }
        if let Some(error) = message.strip_prefix("Google Event-Write HTTP fehlgeschlagen: ") {
            return self.settings_google_event_write_http_failed(error);
        }
        if let Some(error) = message.strip_prefix("Google Event-Write lesen fehlgeschlagen: ") {
            return self.settings_google_event_write_read_failed(error);
        }
        if let Some(rest) = message.strip_prefix("Google Event-Write HTTP ")
            && let Some((status, body)) = rest.split_once(": ")
        {
            return self.settings_google_event_write_http_status(status, body);
        }
        if let Some(error) = message.strip_prefix("Google Event-Write JSON ungültig: ") {
            return self.settings_google_event_write_json_invalid(error);
        }
        if let Some(error) = message.strip_prefix("Google RSVP HTTP fehlgeschlagen: ") {
            return self.settings_google_rsvp_http_failed(error);
        }
        if let Some(rest) = message.strip_prefix("Google RSVP HTTP ")
            && let Some((status, body)) = rest.split_once(": ")
        {
            return self.settings_google_rsvp_http_status(status, body);
        }
        if let Some(rest) = message.strip_prefix("CalendarSource '")
            && let Some(name) = rest.strip_suffix("' is read-only and cannot be modified")
        {
            return self.settings_calendar_source_readonly(name);
        }
        if let Some(rest) = message.strip_prefix("CalendarSource '")
            && let Some(name) = rest.strip_suffix("' is read-only and does not support RSVP")
        {
            return self.settings_calendar_source_rsvp_readonly(name);
        }
        if let Some(rest) = message.strip_prefix("CalendarSource '")
            && let Some(name) =
                rest.strip_suffix("' unterstützt keine beschreibbare Google Calendar API")
        {
            return self.settings_calendar_source_not_google_api(name);
        }
        if let Some(rest) = message.strip_prefix("Ungültige Google Calendar Source-URL '")
            && let Some(url) = rest.strip_suffix("'")
        {
            return self.settings_google_calendar_source_url_invalid(url);
        }
        if let Some(account) =
            message.strip_prefix("missing Google OAuth credential in keyring for ")
        {
            return self.settings_google_oauth_credential_missing(account);
        }
        if let Some(error) = message.strip_prefix("Google OAuth-Secret ungültig: ") {
            return self.settings_google_oauth_secret_invalid(error);
        }
        if let Some(rest) = message.strip_prefix("CalDAV request ")
            && let Some((target, error)) = rest.split_once(" failed: ")
            && let Some((method, url)) = target.split_once(' ')
        {
            return self.settings_caldav_request_failed(method, url, error);
        }
        if let Some(url) = message.strip_prefix("too many redirects for ") {
            return self.settings_caldav_too_many_redirects(url);
        }
        if let Some(status) = message.strip_prefix("CalDAV calendar-home-set HTTP ") {
            return self.settings_caldav_home_set_http_status(status);
        }
        if message == CALDAV_HOME_SET_MISSING {
            return self.settings_caldav_home_set_missing().to_string();
        }
        if let Some(status) = message.strip_prefix("CalDAV list HTTP ") {
            return self.settings_caldav_list_http_status(status);
        }
        if let Some(status) = message.strip_prefix("CalDAV REPORT HTTP ") {
            return self.settings_caldav_report_http_status(status);
        }
        if let Some(status) = message.strip_prefix("CalDAV PUT HTTP ") {
            return self.settings_caldav_put_http_status(status);
        }
        if let Some(rest) = message.strip_prefix("CalDAV discovery HTTP 401 auf ")
            && let Some(resolved) = rest.strip_suffix(CALDAV_DISCOVERY_401_HINT_DE)
        {
            return self.settings_caldav_discovery_unauthorized(resolved);
        }
        if let Some(status) = message.strip_prefix("CalDAV discovery HTTP ") {
            return self.settings_caldav_discovery_http_status(status);
        }
        if message == CALDAV_PRINCIPAL_MISSING {
            return self.settings_caldav_principal_missing().to_string();
        }
        if let Some(account) = message.strip_prefix("missing CalDAV credential in keyring for ") {
            return self.settings_caldav_credential_missing(account);
        }
        if let Some(rest) = message.strip_prefix("ICS feed GET ")
            && let Some((url, error)) = rest.split_once(" failed: ")
        {
            return self.settings_ics_feed_get_failed(url, error);
        }
        if let Some(status) = message.strip_prefix("ICS feed HTTP ") {
            return self.settings_ics_feed_http_status(status);
        }
        if let Some(error) = message.strip_prefix("Outlook calendarView URL ungültig: ") {
            return self.settings_outlook_calendar_view_url_invalid(error);
        }
        if let Some(error) = message.strip_prefix("Outlook calendarView HTTP fehlgeschlagen: ") {
            return self.settings_outlook_calendar_view_http_failed(error);
        }
        if let Some(error) =
            message.strip_prefix("Outlook calendarView Antwort lesen fehlgeschlagen: ")
        {
            return self.settings_outlook_calendar_view_read_failed(error);
        }
        if let Some(rest) = message.strip_prefix("Outlook calendarView HTTP ")
            && let Some((status, body)) = rest.split_once(": ")
        {
            return self.settings_outlook_calendar_view_http_status(status, body);
        }
        if let Some(error) = message.strip_prefix("Outlook calendarView JSON ungültig: ") {
            return self.settings_outlook_calendar_view_json_invalid(error);
        }
        if let Some(error) = message.strip_prefix("Outlook Event-Write HTTP fehlgeschlagen: ") {
            return self.settings_outlook_event_write_http_failed(error);
        }
        if let Some(error) = message.strip_prefix("Outlook Event-Write lesen fehlgeschlagen: ") {
            return self.settings_outlook_event_write_read_failed(error);
        }
        if let Some(rest) = message.strip_prefix("Outlook Event-Write HTTP ")
            && let Some((status, body)) = rest.split_once(": ")
        {
            return self.settings_outlook_event_write_http_status(status, body);
        }
        if let Some(error) = message.strip_prefix("Outlook Event-Write JSON ungültig: ") {
            return self.settings_outlook_event_write_json_invalid(error);
        }
        if let Some(error) = message.strip_prefix("Outlook RSVP HTTP fehlgeschlagen: ") {
            return self.settings_outlook_rsvp_http_failed(error);
        }
        if let Some(rest) = message.strip_prefix("Outlook RSVP HTTP ")
            && let Some((status, body)) = rest.split_once(": ")
        {
            return self.settings_outlook_rsvp_http_status(status, body);
        }
        if let Some(rest) = message.strip_prefix("CalendarSource '")
            && let Some(name) =
                rest.strip_suffix("' unterstützt keinen Outlook/Teams-Kalender-Write")
        {
            return self.settings_calendar_source_not_outlook(name);
        }
        if let Some(rest) = message.strip_prefix("Ungültige Outlook/Teams Source-URL '")
            && let Some(url) = rest.strip_suffix("'")
        {
            return self.settings_outlook_source_url_invalid(url);
        }
        if let Some(rest) = message.strip_prefix("Kein Laufzeit-Graph-Token für Teams-Konto ")
            && let Some(account) = rest.strip_suffix(TEAMS_GRAPH_TOKEN_CONNECT_SUFFIX_DE)
        {
            return self.settings_teams_graph_token_missing_connect(account);
        }
        if let Some(rest) = message.strip_prefix("Kein Laufzeit-Graph-Token für Teams-Konto ")
            && let Some(account) = rest.strip_suffix(" aktiv")
        {
            return self.settings_teams_graph_token_missing(account);
        }
        if let Some(kind) = message.strip_prefix("write_event_to_source not yet implemented for ") {
            return self.settings_write_event_unimplemented(kind);
        }
        if let Some(kind) = message.strip_prefix("rsvp_on_source not yet implemented for ") {
            return self.settings_rsvp_unimplemented(kind);
        }
        if let Some(error) = message.strip_prefix("build http client failed: ") {
            return self.settings_http_client_build_failed(error);
        }
        if let Some(error) = message.strip_prefix("read REPORT response failed: ") {
            return self.settings_caldav_report_read_failed(error);
        }
        if let Some(error) = message.strip_prefix("parse REPORT XML failed: ") {
            return self.settings_caldav_report_xml_invalid(error);
        }
        if let Some(error) = message.strip_prefix("read ICS feed body failed: ") {
            return self.settings_ics_feed_read_failed(error);
        }
        if let Some(rest) = message.strip_prefix("invalid CalDAV URL ")
            && let Some((url, error)) = rest.split_once(": ")
        {
            return self.settings_caldav_url_invalid(url, error);
        }
        if let Some(rest) = message.strip_prefix("invalid base URL ")
            && let Some((url, error)) = rest.split_once(": ")
        {
            return self.settings_caldav_base_url_invalid(url, error);
        }
        if let Some(rest) = message.strip_prefix("resolve href ")
            && let Some((target, error)) = rest.split_once(" failed: ")
            && let Some((href, base)) = target.split_once(" against ")
        {
            return self.settings_caldav_href_resolve_failed(href, base, error);
        }
        if let Some(error) = message.strip_prefix("read home-set response failed: ") {
            return self.settings_caldav_home_set_read_failed(error);
        }
        if let Some(error) = message.strip_prefix("read calendar list failed: ") {
            return self.settings_caldav_list_read_failed(error);
        }
        if let Some(error) = message.strip_prefix("parse CalDAV XML failed: ") {
            return self.settings_caldav_xml_invalid(error);
        }
        if let Some(error) = message.strip_prefix("read principal response failed: ") {
            return self.settings_caldav_principal_read_failed(error);
        }
        if let Some(error) = message.strip_prefix("people URL invalid: ") {
            return self.settings_people_url_invalid(error);
        }
        if let Some(error) = message.strip_prefix("HTTP client failed: ") {
            return self.settings_mail_http_client_failed(error);
        }
        if let Some(error) = message.strip_prefix("People HTTP failed: ") {
            return self.settings_people_http_failed(error);
        }
        if let Some(error) = message.strip_prefix("People read failed: ") {
            return self.settings_people_read_failed(error);
        }
        if let Some(rest) = message.strip_prefix("People HTTP ")
            && let Some((status, body)) = rest.split_once(": ")
        {
            return self.settings_people_http_status(status, body);
        }
        if let Some(error) = message.strip_prefix("People JSON invalid: ") {
            return self.settings_people_json_invalid(error);
        }
        if let Some(error) = message.strip_prefix("gmail list URL invalid: ") {
            return self.settings_gmail_list_url_invalid(error);
        }
        if let Some(error) = message.strip_prefix("Gmail list HTTP failed: ") {
            return self.settings_gmail_list_http_failed(error);
        }
        if let Some(error) = message.strip_prefix("Gmail list read failed: ") {
            return self.settings_gmail_list_read_failed(error);
        }
        if let Some(rest) = message.strip_prefix("Gmail list HTTP ")
            && let Some((status, body)) = rest.split_once(": ")
        {
            return self.settings_gmail_list_http_status(status, body);
        }
        if let Some(error) = message.strip_prefix("Gmail list JSON invalid: ") {
            return self.settings_gmail_list_json_invalid(error);
        }
        if let Some(error) = message.strip_prefix("Gmail meta HTTP failed: ") {
            return self.settings_gmail_meta_http_failed(error);
        }
        if let Some(error) = message.strip_prefix("Gmail meta read failed: ") {
            return self.settings_gmail_meta_read_failed(error);
        }
        if let Some(rest) = message.strip_prefix("Gmail meta HTTP ")
            && let Some((status, body)) = rest.split_once(": ")
        {
            return self.settings_gmail_meta_http_status(status, body);
        }
        if let Some(error) = message.strip_prefix("Gmail meta JSON invalid: ") {
            return self.settings_gmail_meta_json_invalid(error);
        }
        if let Some(error) = message.strip_prefix("Gmail body HTTP failed: ") {
            return self.settings_gmail_body_http_failed(error);
        }
        if let Some(error) = message.strip_prefix("Gmail body read failed: ") {
            return self.settings_gmail_body_read_failed(error);
        }
        if let Some(error) = message.strip_prefix("Gmail body JSON invalid: ") {
            return self.settings_gmail_body_json_invalid(error);
        }
        if let Some(error) = message.strip_prefix("contacts URL invalid: ") {
            return self.settings_contacts_url_invalid(error);
        }
        if let Some(error) = message.strip_prefix("Graph contacts HTTP failed: ") {
            return self.settings_graph_contacts_http_failed(error);
        }
        if let Some(error) = message.strip_prefix("Graph contacts read failed: ") {
            return self.settings_graph_contacts_read_failed(error);
        }
        if let Some(rest) = message.strip_prefix("Graph contacts HTTP ")
            && let Some((status, body)) = rest.split_once(": ")
        {
            return self.settings_graph_contacts_http_status(status, body);
        }
        if let Some(error) = message.strip_prefix("Graph contacts JSON invalid: ") {
            return self.settings_graph_contacts_json_invalid(error);
        }
        if let Some(error) = message.strip_prefix("messages URL invalid: ") {
            return self.settings_messages_url_invalid(error);
        }
        if let Some(error) = message.strip_prefix("Graph mail HTTP failed: ") {
            return self.settings_graph_mail_http_failed(error);
        }
        if let Some(error) = message.strip_prefix("Graph mail read failed: ") {
            return self.settings_graph_mail_read_failed(error);
        }
        if let Some(rest) = message.strip_prefix("Graph mail HTTP ")
            && let Some((status, body)) = rest.split_once(": ")
        {
            return self.settings_graph_mail_http_status(status, body);
        }
        if let Some(error) = message.strip_prefix("Graph mail JSON invalid: ") {
            return self.settings_graph_mail_json_invalid(error);
        }
        if let Some(error) = message.strip_prefix("Graph body HTTP failed: ") {
            return self.settings_graph_body_http_failed(error);
        }
        if let Some(error) = message.strip_prefix("Graph body read failed: ") {
            return self.settings_graph_body_read_failed(error);
        }
        if let Some(error) = message.strip_prefix("Graph body JSON invalid: ") {
            return self.settings_graph_body_json_invalid(error);
        }
        if let Some(error) = message.strip_prefix("TLS setup failed: ") {
            return self.settings_tls_setup_failed(error);
        }
        if let Some(error) = message.strip_prefix("IMAP connect failed: ") {
            return self.settings_imap_connect_failed(error);
        }
        if let Some(error) = message.strip_prefix("IMAP login failed: ") {
            return self.settings_imap_login_failed(error);
        }
        if let Some(error) = message.strip_prefix("IMAP SELECT failed: ") {
            return self.settings_imap_select_failed(error);
        }
        if let Some(error) = message.strip_prefix("IMAP SEARCH failed: ") {
            return self.settings_imap_search_failed(error);
        }
        if let Some(error) = message.strip_prefix("IMAP FETCH failed: ") {
            return self.settings_imap_fetch_failed(error);
        }
        if let Some(error) = message.strip_prefix("IMAP body FETCH failed: ") {
            return self.settings_imap_body_fetch_failed(error);
        }
        if let Some(error) = message.strip_prefix("CardDAV HTTP client: ") {
            return self.settings_carddav_http_client_failed(error);
        }
        if let Some(error) = message.strip_prefix("CardDAV REPORT failed: ") {
            return self.settings_carddav_report_failed(error);
        }
        if let Some(status) = message.strip_prefix("CardDAV REPORT HTTP ") {
            return self.settings_carddav_report_http_status(status);
        }
        if let Some(error) = message.strip_prefix("CardDAV REPORT body: ") {
            return self.settings_carddav_report_body_failed(error);
        }
        if let Some(error) = message.strip_prefix("keyring write failed: ") {
            return self.settings_keyring_write_failed(error);
        }
        if let Some(error) = message.strip_prefix("keyring delete failed: ") {
            return self.settings_keyring_delete_failed(error);
        }
        if message == "missing Google access token" {
            return self.settings_mail_google_token_missing();
        }
        if message == "missing Graph access token" {
            return self.settings_mail_graph_token_missing();
        }
        if message == "missing CardDAV password in secret store" {
            return self.settings_carddav_password_missing();
        }
        if message == "missing IMAP password in secret store" {
            return self.settings_imap_password_missing();
        }
        if let Some(error) = message.strip_prefix("create config dir failed: ") {
            return self.settings_config_dir_failed(error);
        }
        if let Some(error) = message.strip_prefix("serialize config failed: ") {
            return self.settings_config_serialize_failed(error);
        }
        if let Some(rest) = message.strip_prefix("write config ")
            && let Some((path, error)) = rest.split_once(" failed: ")
        {
            return self.settings_config_write_failed(path, error);
        }
        if let Some(error) = message.strip_prefix("delete conversations failed: ") {
            return self.settings_delete_conversations_failed(error);
        }
        if let Some(error) = message.strip_prefix("delete event failed: ") {
            return self.settings_delete_event_failed(error);
        }
        if let Some(error) = message.strip_prefix("delete event search failed: ") {
            return self.settings_delete_event_search_failed(error);
        }
        if let Some(error) = message.strip_prefix("prepare range query failed: ") {
            return self.settings_prepare_range_failed(error);
        }
        if let Some(error) = message.strip_prefix("query range failed: ") {
            return self.settings_query_range_failed(error);
        }
        if let Some(error) = message.strip_prefix("row decode failed: ") {
            return self.settings_row_decode_failed(error);
        }
        if let Some(error) = message.strip_prefix("serialize accounts failed: ") {
            return self.settings_serialize_accounts_failed(error);
        }
        if let Some(error) = message.strip_prefix("serialize links failed: ") {
            return self.settings_serialize_links_failed(error);
        }
        if let Some(error) = message.strip_prefix("serialize source_ids failed: ") {
            return self.settings_serialize_source_ids_failed(error);
        }
        if let Some(error) = message.strip_prefix("serialize rsvp failed: ") {
            return self.settings_serialize_rsvp_failed(error);
        }
        if let Some(error) = message.strip_prefix("upsert event failed: ") {
            return self.settings_upsert_event_failed(error);
        }
        if let Some(error) = message.strip_prefix("delete stale fts row failed: ") {
            return self.settings_delete_stale_fts_failed(error);
        }
        if let Some(error) = message.strip_prefix("insert fts row failed: ") {
            return self.settings_insert_fts_failed(error);
        }
        if message == "unable to resolve XDG project directories" {
            return self.settings_xdg_dirs_missing();
        }
        if let Some(rest) = message.strip_prefix("parse config ")
            && let Some((path, error)) = rest.split_once(" failed: ")
        {
            return self.settings_parse_config_failed(path, error);
        }
        if let Some(rest) = message.strip_prefix("read config ")
            && let Some((path, error)) = rest.split_once(" failed: ")
        {
            return self.settings_read_config_failed(path, error);
        }
        if let Some(error) = message.strip_prefix("create db dir failed: ") {
            return self.settings_db_dir_failed(error);
        }
        if let Some(error) = message.strip_prefix("open sqlite failed: ") {
            return self.settings_sqlite_open_failed(error);
        }
        if let Some(error) = message.strip_prefix("open in-memory sqlite failed: ") {
            return self.settings_sqlite_memory_open_failed(error);
        }
        if let Some(error) = message.strip_prefix("init schema failed: ") {
            return self.settings_schema_init_failed(error);
        }
        if let Some(error) = message.strip_prefix("pragma table_info failed: ") {
            return self.settings_pragma_table_info_failed(error);
        }
        if let Some(error) = message.strip_prefix("query table_info failed: ") {
            return self.settings_query_table_info_failed(error);
        }
        if let Some(error) = message.strip_prefix("collect table_info failed: ") {
            return self.settings_collect_table_info_failed(error);
        }
        if let Some(rest) = message.strip_prefix("migrate column ")
            && let Some((col, error)) = rest.split_once(" failed: ")
        {
            return self.settings_migrate_column_failed(col, error);
        }
        if let Some(error) = message.strip_prefix("migrate conversations failed: ") {
            return self.settings_migrate_conversations_failed(error);
        }
        if message == "channels and meeting chats are not stored" {
            return self.settings_channels_not_stored();
        }
        if let Some(error) = message.strip_prefix("upsert conversation failed: ") {
            return self.settings_upsert_conversation_failed(error);
        }
        if let Some(error) = message.strip_prefix("prepare conversation list failed: ") {
            return self.settings_prepare_conversation_list_failed(error);
        }
        if let Some(error) = message.strip_prefix("query conversations failed: ") {
            return self.settings_query_conversations_failed(error);
        }
        if let Some(error) = message.strip_prefix("prepare fts search failed: ") {
            return self.settings_prepare_fts_search_failed(error);
        }
        if let Some(error) = message.strip_prefix("fts search failed: ") {
            return self.settings_fts_search_failed(error);
        }
        if let Some(error) = message.strip_prefix("create draft failed: ") {
            return self.settings_create_draft_proposal_failed(error);
        }
        if let Some(error) = message.strip_prefix("prepare draft list failed: ") {
            return self.settings_prepare_draft_proposal_list_failed(error);
        }
        if let Some(error) = message.strip_prefix("query drafts failed: ") {
            return self.settings_query_draft_proposals_failed(error);
        }
        if let Some(error) = message.strip_prefix("discard draft failed: ") {
            return self.settings_discard_draft_proposal_failed(error);
        }
        if let Some(kind) = message.strip_prefix("unknown draft kind ") {
            return self.settings_unknown_draft_proposal_kind(kind);
        }
        if let Some(kind) = message.strip_prefix("unknown context ") {
            return self.settings_unknown_stored_context(kind);
        }
        if let Some(kind) = message.strip_prefix("unknown conversation kind ") {
            return self.settings_unknown_conversation_kind(kind);
        }
        if message == "Matrix Session offline" {
            return self.settings_matrix_session_offline();
        }
        if let Some(error) = message.strip_prefix("matrix MXID: ") {
            return self.settings_matrix_mxid_failed(error);
        }
        if message == "matrix client lock" {
            return self.settings_matrix_client_lock();
        }
        if let Some(error) = message.strip_prefix("matrix client: ") {
            return self.settings_matrix_client_failed(error);
        }
        if let Some(error) = message.strip_prefix("matrix homeserver URL: ") {
            return self.settings_matrix_homeserver_url_failed(error);
        }
        if let Some(error) = message.strip_prefix("matrix mark_read: ") {
            return self.settings_matrix_mark_read_failed(error);
        }
        if let Some(error) = message.strip_prefix("matrix messages: ") {
            return self.settings_matrix_messages_failed(error);
        }
        if message == "matrix ping failed" {
            return self.settings_matrix_ping_failed();
        }
        if let Some(error) = message.strip_prefix("matrix restore_session: ") {
            return self.settings_matrix_restore_session_failed(error);
        }
        if let Some(error) = message.strip_prefix("matrix room id: ") {
            return self.settings_matrix_room_id_failed(error);
        }
        if message == "matrix room not joined" {
            return self.settings_matrix_room_not_joined();
        }
        if let Some(error) = message.strip_prefix("matrix send: ") {
            return self.settings_matrix_send_failed(error);
        }
        if let Some(error) = message.strip_prefix("matrix whoami: ") {
            return self.settings_matrix_whoami_failed(error);
        }
        if message == "Slack Session offline" {
            return self.settings_slack_session_offline();
        }
        if let Some(rest) = message.strip_prefix("slack oauth HTTP ")
            && let Some((status, body)) = rest.split_once(": ")
        {
            return self.settings_slack_oauth_http_status(status, body);
        }
        if let Some(error) = message.strip_prefix("slack oauth body: ") {
            return self.settings_slack_oauth_body_failed(error);
        }
        if let Some(error) = message.strip_prefix("slack oauth client: ") {
            return self.settings_slack_oauth_client_failed(error);
        }
        if let Some(error) = message.strip_prefix("slack oauth exchange: ") {
            return self.settings_slack_oauth_exchange_failed(error);
        }
        if let Some(error) = message.strip_prefix("slack oauth json: ") {
            return self.settings_slack_oauth_json_failed(error);
        }
        if message == "slack oauth missing access_token" {
            return self.settings_slack_oauth_token_missing();
        }
        if message == "slack oauth missing authed_user" {
            return self.settings_slack_oauth_user_missing();
        }
        if message == "slack oauth missing team" {
            return self.settings_slack_oauth_team_missing();
        }
        if message == "oauth.v2.access failed" {
            return self.settings_slack_oauth_access_failed();
        }
        if let Some(rest) = message.strip_prefix("slack ")
            && let Some((target, error)) = rest.split_once(" body: ")
        {
            return self.settings_slack_method_body_failed(target, error);
        }
        if let Some(rest) = message.strip_prefix("slack ")
            && let Some((target, error)) = rest.split_once(" json: ")
        {
            return self.settings_slack_method_json_failed(target, error);
        }
        if let Some(rest) = message.strip_prefix("slack ")
            && let Some((target, rest)) = rest.split_once(" HTTP ")
            && let Some((status, body)) = rest.split_once(": ")
        {
            return self.settings_slack_method_http_status(target, status, body);
        }
        if let Some(rest) = message.strip_prefix("slack ")
            && let Some((target, error)) = rest.split_once(": ")
        {
            return self.settings_slack_method_failed(target, error);
        }
        if message == "conversations.list failed" {
            return self.settings_slack_list_failed();
        }
        if message == "conversations.history failed" {
            return self.settings_slack_history_failed();
        }
        if message == "chat.postMessage failed" {
            return self.settings_slack_post_failed();
        }
        if message == "conversations.mark failed" {
            return self.settings_slack_mark_failed();
        }
        if message == "Talk Session offline" {
            return self.settings_talk_session_offline();
        }
        if let Some(rest) = message.strip_prefix("talk GET ")
            && let Some((target, error)) = rest.split_once(" body: ")
        {
            return self.settings_talk_get_body_failed(target, error);
        }
        if let Some(rest) = message.strip_prefix("talk GET ")
            && let Some((target, error)) = rest.split_once(" json: ")
        {
            return self.settings_talk_get_json_failed(target, error);
        }
        if let Some(rest) = message.strip_prefix("talk GET ")
            && let Some((target, rest)) = rest.split_once(" HTTP ")
            && let Some((status, body)) = rest.split_once(": ")
        {
            return self.settings_talk_get_http_status(target, status, body);
        }
        if let Some(rest) = message.strip_prefix("talk GET ")
            && let Some((target, error)) = rest.split_once(": ")
        {
            return self.settings_talk_get_failed(target, error);
        }
        if let Some(rest) = message.strip_prefix("talk POST ")
            && let Some((target, error)) = rest.split_once(" encode: ")
        {
            return self.settings_talk_post_encode_failed(target, error);
        }
        if let Some(rest) = message.strip_prefix("talk POST ")
            && let Some((target, error)) = rest.split_once(" body: ")
        {
            return self.settings_talk_post_body_failed(target, error);
        }
        if let Some(rest) = message.strip_prefix("talk POST ")
            && let Some((target, error)) = rest.split_once(" json: ")
        {
            return self.settings_talk_post_json_failed(target, error);
        }
        if let Some(rest) = message.strip_prefix("talk POST ")
            && let Some((target, rest)) = rest.split_once(" HTTP ")
            && let Some((status, body)) = rest.split_once(": ")
        {
            return self.settings_talk_post_http_status(target, status, body);
        }
        if let Some(rest) = message.strip_prefix("talk POST ")
            && let Some((target, error)) = rest.split_once(": ")
        {
            return self.settings_talk_post_failed(target, error);
        }
        if let Some(status) = message.strip_prefix("talk chat history OCS status ") {
            return self.settings_talk_history_status(status);
        }
        if let Some(status) = message.strip_prefix("talk mark-read OCS status ") {
            return self.settings_talk_mark_status(status);
        }
        if let Some(status) = message.strip_prefix("talk room list OCS status ") {
            return self.settings_talk_room_list_status(status);
        }
        if let Some(status) = message.strip_prefix("talk send OCS status ") {
            return self.settings_talk_send_status(status);
        }
        if let Some(error) = message.strip_prefix("plugin list decode: ") {
            return self.settings_plugin_list_decode_failed(error);
        }
        if let Some(error) = message.strip_prefix("plugin messages decode: ") {
            return self.settings_plugin_messages_decode_failed(error);
        }
        if let Some(error) = message.strip_prefix("plugin rpc decode: ") {
            return self.settings_plugin_rpc_decode_failed(error);
        }
        if message == "plugin rpc eof" {
            return self.settings_plugin_rpc_eof();
        }
        if let Some(error) = message.strip_prefix("plugin rpc flush: ") {
            return self.settings_plugin_rpc_flush_failed(error);
        }
        if let Some(rest) = message.strip_prefix("plugin rpc id mismatch: expected ")
            && let Some((expected, got)) = rest.split_once(", got ")
        {
            return self.settings_plugin_rpc_id_mismatch(expected, got);
        }
        if message == "plugin rpc missing id" {
            return self.settings_plugin_rpc_missing_id();
        }
        if message == "plugin rpc missing result" {
            return self.settings_plugin_rpc_missing_result();
        }
        if message == "plugin rpc error" {
            return self.settings_plugin_rpc_error();
        }
        if let Some(error) = message.strip_prefix("plugin rpc read: ") {
            return self.settings_plugin_rpc_read_failed(error);
        }
        if let Some(error) = message.strip_prefix("plugin rpc write: ") {
            return self.settings_plugin_rpc_write_failed(error);
        }
        if let Some(rest) = message.strip_prefix("plugin spawn '")
            && let Some((name, error)) = rest.split_once("': ")
        {
            return self.settings_plugin_spawn_failed(name, error);
        }
        if message == "plugin spawn missing stdin" {
            return self.settings_plugin_spawn_stdin_missing();
        }
        if message == "plugin spawn missing stdout" {
            return self.settings_plugin_spawn_stdout_missing();
        }
        if let Some(error) = message.strip_prefix("ollama chat body: ") {
            return self.settings_ollama_chat_body_failed(error);
        }
        if let Some(error) = message.strip_prefix("ollama chat json: ") {
            return self.settings_ollama_chat_json_failed(error);
        }
        if let Some(rest) = message.strip_prefix("ollama chat HTTP ")
            && let Some((status, body)) = rest.split_once(": ")
        {
            return self.settings_ollama_chat_http_status(status, body);
        }
        if let Some(error) = message.strip_prefix("ollama chat: ") {
            return self.settings_ollama_chat_failed(error);
        }
        if let Some(error) = message.strip_prefix("CDP /json/list JSON ungültig: ") {
            return self.settings_cdp_json_list_failed(error);
        }
        if let Some(error) = message.strip_prefix("CDP Fehler: ") {
            return self.settings_cdp_error_object(error);
        }
        if let Some(error) = message.strip_prefix("CDP HTTP-Antwort lesen fehlgeschlagen: ") {
            return self.settings_cdp_http_read_failed(error);
        }
        if message == "CDP HTTP-Antwort unvollständig (Header-Ende fehlt)" {
            return self.settings_cdp_http_headers_incomplete();
        }
        if let Some(error) = message.strip_prefix("CDP HTTP-Body lesen fehlgeschlagen: ") {
            return self.settings_cdp_http_body_failed(error);
        }
        if let Some(error) = message.strip_prefix("CDP HTTP-Request fehlgeschlagen: ") {
            return self.settings_cdp_http_request_failed(error);
        }
        if let Some(error) = message.strip_prefix("CDP HTTP-Verbindung fehlgeschlagen: ") {
            return self.settings_cdp_http_connect_failed(error);
        }
        if let Some(error) = message.strip_prefix("CDP JSON-Antwort ungültig: ") {
            return self.settings_cdp_json_failed(error);
        }
        if message == "CDP WebSocket vor Antwort geschlossen" {
            return self.settings_cdp_websocket_closed();
        }
        if let Some(error) = message.strip_prefix("CDP WebSocket-Verbindung fehlgeschlagen: ") {
            return self.settings_cdp_websocket_connect_failed(error);
        }
        if let Some(error) = message.strip_prefix("CDP-Antwort lesen fehlgeschlagen: ") {
            return self.settings_cdp_reply_read_failed(error);
        }
        if let Some(error) = message.strip_prefix("CDP-Befehl senden fehlgeschlagen: ") {
            return self.settings_cdp_command_failed(error);
        }
        if let Some(error) = message.strip_prefix("CDP-Port lesen fehlgeschlagen: ") {
            return self.settings_cdp_port_read_failed(error);
        }
        if let Some(error) = message.strip_prefix("Freien CDP-Port binden fehlgeschlagen: ") {
            return self.settings_cdp_port_bind_failed(error);
        }
        if let Some(rest) = message.strip_prefix("Prozess '")
            && let Some((name, error)) = rest.split_once("' starten fehlgeschlagen: ")
        {
            return self.settings_process_start_failed(name, error);
        }
        if let Some(error) = message.strip_prefix("URL öffnen fehlgeschlagen: ") {
            return self.settings_url_open_failed(error);
        }
        if message == "Keine aktive MeetingStage zum Stummschalten" {
            return self.settings_stage_mute_without_stage();
        }
        if let Some(rest) = message.strip_prefix("Stage-Profilverzeichnis '")
            && let Some((name, error)) = rest.split_once("' erstellen fehlgeschlagen: ")
        {
            return self.settings_stage_profile_dir_failed(name, error);
        }
        if message == "SIP/NativeCall wird noch nicht über die Embedded MeetingStage geöffnet" {
            return self.settings_stage_native_call_unsupported();
        }
        if message == "Kein Chromium/Chrome-Binary gefunden (/usr/bin/chromium, google-chrome)" {
            return self.settings_stage_chromium_binary_missing();
        }
        if message == "Laufende Session kann nicht als MeetingStage gezeigt werden" {
            return self.settings_stage_borrowed_session_unsupported();
        }
        if message == "SIP password fehlt" {
            return self.settings_sip_password_missing_runtime();
        }
        if message == "SIP registrar und username sind Pflicht" {
            return self.settings_sip_registrar_required_runtime();
        }
        if message == "SIP-Ziel fehlt" {
            return self.settings_sip_target_missing();
        }
        if message == "verschlüsselt — in Element öffnen" {
            return self.settings_matrix_encrypted_fallback();
        }
        if message == "Babelfish ist deaktiviert" {
            return self.settings_babelfish_disabled();
        }
        if message == "Keine offene Conversation" {
            return self.settings_babelfish_thread_missing();
        }
        if message == "Kein ausgewähltes Ereignis" {
            return self.settings_babelfish_event_missing();
        }
        if message == "Ereignis ohne Account" {
            return self.settings_babelfish_event_account_missing();
        }
        if message == "kein CDP page target gefunden" {
            return self.settings_cdp_page_target_missing();
        }
        if message == "CDP liefert noch kein page target" {
            return self.settings_cdp_page_target_pending();
        }
        if let Some(error) = message.strip_prefix("keyring read failed: ") {
            return self.settings_keyring_read_failed(error);
        }
        if let Some(error) = message.strip_prefix("keyring entry failed: ") {
            return self.settings_keyring_entry_failed(error);
        }
        if let Some(rest) = message.strip_prefix("Chromium-Profil '")
            && let Some(partition) = rest.strip_suffix("' ist bereits geöffnet")
        {
            return self.settings_chromium_profile_open(partition);
        }
        if let Some(rest) = message.strip_prefix("Teams-Profilverzeichnis '")
            && let Some((path, error)) = rest.split_once("' erstellen fehlgeschlagen: ")
        {
            return self.settings_teams_profile_dir_create_failed(path, error);
        }
        if looks_like_raw_json_or_http_body(message) {
            return self
                .settings_account_sync_failed_cache_available()
                .to_string();
        }
        message.to_string()
    }

    /// Sync/auth failure banner when the Provider returned raw JSON or an HTTP body.
    pub fn settings_account_sync_failed_cache_available(&self) -> &'static str {
        match self.interface_language {
            InterfaceLanguage::German => {
                "Anmeldung oder Sync fehlgeschlagen. Zwischengespeicherte Daten bleiben verfügbar."
            }
            InterfaceLanguage::English => "Sign-in or sync failed. Cached data stays available.",
        }
    }

    /// Read-only event the editor cannot change.
    pub fn settings_event_readonly(&self) -> &'static str {
        match self.interface_language {
            InterfaceLanguage::German => {
                "Ereignis ist schreibgeschützt und kann nicht geändert werden"
            }
            InterfaceLanguage::English => "Event is read-only and cannot be modified",
        }
    }

    /// Calendar event the editor cannot find.
    pub fn settings_event_missing(&self, event_id: &str) -> String {
        match self.interface_language {
            InterfaceLanguage::German => format!("Ereignis {event_id} nicht gefunden"),
            InterfaceLanguage::English => format!("event {event_id} not found"),
        }
    }

    /// Teams launch without a runtime.
    pub fn settings_teams_session_missing(&self) -> &'static str {
        match self.interface_language {
            InterfaceLanguage::German => "Keine Teams-Session",
            InterfaceLanguage::English => "No Teams session",
        }
    }

    /// Teams launch for an account the Hub does not know.
    pub fn settings_teams_account_missing(&self) -> &'static str {
        match self.interface_language {
            InterfaceLanguage::German => "Teams-Account nicht gefunden",
            InterfaceLanguage::English => "Teams account not found",
        }
    }

    /// Dial action with no number.
    pub fn settings_dial_target_missing(&self) -> &'static str {
        match self.interface_language {
            InterfaceLanguage::German => "Wählziel fehlt",
            InterfaceLanguage::English => "Dial target is missing",
        }
    }

    /// Account with no call provider.
    pub fn settings_call_provider_missing(&self) -> &'static str {
        match self.interface_language {
            InterfaceLanguage::German => "Kein Call-Provider für dieses Konto",
            InterfaceLanguage::English => "No call provider for this account",
        }
    }

    /// SIP endpoint missing while placing a call.
    pub fn settings_sip_endpoint_missing(&self) -> &'static str {
        match self.interface_language {
            InterfaceLanguage::German => "SIP-Endpoint nicht gefunden",
            InterfaceLanguage::English => "SIP endpoint not found",
        }
    }

    /// SIP call while the endpoint or media is unavailable.
    pub fn settings_sip_call_unavailable(&self) -> &'static str {
        match self.interface_language {
            InterfaceLanguage::German => {
                "SIP-Anruf nicht möglich (Endpoint offline oder Media belegt)"
            }
            InterfaceLanguage::English => {
                "SIP call is not possible (endpoint offline or media busy)"
            }
        }
    }

    /// Call placed outside a Teams Org 1:1 or group chat.
    pub fn settings_call_only_teams_org_direct(&self) -> &'static str {
        match self.interface_language {
            InterfaceLanguage::German => {
                "Anrufen geht nur im 1:1- oder Gruppen-Chat eines Teams-Org-Kontos"
            }
            InterfaceLanguage::English => {
                "Calling works only in a 1:1 or group chat of a Teams Org account"
            }
        }
    }

    /// Account with no chat provider.
    pub fn settings_chat_provider_missing(&self) -> &'static str {
        match self.interface_language {
            InterfaceLanguage::German => "Kein Chat-Provider für dieses Konto",
            InterfaceLanguage::English => "No chat provider for this account",
        }
    }

    /// Encrypting a HubBackup with AES-256-GCM failed.
    pub fn settings_hub_backup_aes_failed(&self, error: &str) -> String {
        match self.interface_language {
            InterfaceLanguage::German => format!("AES-256-GCM fehlgeschlagen: {error}"),
            InterfaceLanguage::English => format!("AES-256-GCM failed: {error}"),
        }
    }

    /// Chat the shell cannot find.
    pub fn settings_conversation_missing(&self) -> &'static str {
        match self.interface_language {
            InterfaceLanguage::German => "Conversation nicht gefunden",
            InterfaceLanguage::English => "Conversation not found",
        }
    }

    /// The Teams Session is not on the Teams client.
    pub fn settings_session_not_on_teams_client(&self) -> &'static str {
        match self.interface_language {
            InterfaceLanguage::German => "Session ist nicht im Teams-Client",
            InterfaceLanguage::English => "Session is not on the Teams client",
        }
    }

    /// Tray hang-up with no call on screen.
    pub fn settings_no_call_to_hang_up(&self) -> &'static str {
        match self.interface_language {
            InterfaceLanguage::German => "Kein Anruf zum Beenden",
            InterfaceLanguage::English => "No call to hang up",
        }
    }

    /// Tray mute with no call on screen.
    pub fn settings_no_call_to_mute(&self) -> &'static str {
        match self.interface_language {
            InterfaceLanguage::German => "Kein Anruf zum Stummschalten",
            InterfaceLanguage::English => "No call to mute",
        }
    }

    /// Tray decline with no call on screen.
    pub fn settings_no_call_to_decline(&self) -> &'static str {
        match self.interface_language {
            InterfaceLanguage::German => "Kein Anruf zum Ablehnen",
            InterfaceLanguage::English => "No call to decline",
        }
    }

    /// Tray answer with no call on screen.
    pub fn settings_no_call_to_answer(&self) -> &'static str {
        match self.interface_language {
            InterfaceLanguage::German => "Kein Anruf zum Annehmen",
            InterfaceLanguage::English => "No call to answer",
        }
    }

    /// No hotkey surface is bound.
    pub fn settings_hotkey_surface_missing(&self) -> &'static str {
        match self.interface_language {
            InterfaceLanguage::German => "Keine Hotkey-Oberfläche gebunden",
            InterfaceLanguage::English => "No hotkey surface is bound",
        }
    }

    /// No tray service is bound.
    pub fn settings_tray_service_missing(&self) -> &'static str {
        match self.interface_language {
            InterfaceLanguage::German => "Kein Tray-Dienst gebunden",
            InterfaceLanguage::English => "No tray service is bound",
        }
    }

    /// Building the AES-256-GCM key for a HubBackup failed.
    pub fn settings_hub_backup_aes_key_failed(&self, error: &str) -> String {
        match self.interface_language {
            InterfaceLanguage::German => format!("AES-256-GCM-Schlüssel fehlgeschlagen: {error}"),
            InterfaceLanguage::English => format!("AES-256-GCM key failed: {error}"),
        }
    }

    /// Deriving a HubBackup key with Argon2id failed.
    pub fn settings_hub_backup_argon_failed(&self, error: &str) -> String {
        match self.interface_language {
            InterfaceLanguage::German => format!("Argon2id fehlgeschlagen: {error}"),
            InterfaceLanguage::English => format!("Argon2id failed: {error}"),
        }
    }

    /// Building Argon2id parameters for a HubBackup failed.
    pub fn settings_hub_backup_argon_params_failed(&self, error: &str) -> String {
        match self.interface_language {
            InterfaceLanguage::German => format!("Argon2id-Parameter fehlgeschlagen: {error}"),
            InterfaceLanguage::English => format!("Argon2id parameters failed: {error}"),
        }
    }

    /// Reading a Teams profile directory entry failed.
    pub fn settings_hub_backup_profile_entry_failed(&self, error: &str) -> String {
        match self.interface_language {
            InterfaceLanguage::German => format!("Teams-Profil lesen fehlgeschlagen: {error}"),
            InterfaceLanguage::English => format!("Could not read the Teams profile: {error}"),
        }
    }

    /// Reading a Teams profile file while building a HubBackup failed.
    pub fn settings_hub_backup_profile_read_failed(&self, path: &str, error: &str) -> String {
        match self.interface_language {
            InterfaceLanguage::German => {
                format!("Teams-Profil '{path}' lesen fehlgeschlagen: {error}")
            }
            InterfaceLanguage::English => format!("Could not read Teams profile '{path}': {error}"),
        }
    }

    /// Writing a Teams profile file while restoring a HubBackup failed.
    pub fn settings_hub_backup_profile_write_failed(&self, path: &str, error: &str) -> String {
        match self.interface_language {
            InterfaceLanguage::German => {
                format!("Teams-Profil '{path}' schreiben fehlgeschlagen: {error}")
            }
            InterfaceLanguage::English => {
                format!("Could not write Teams profile '{path}': {error}")
            }
        }
    }

    /// Creating a Teams profile while restoring a HubBackup failed.
    pub fn settings_hub_backup_profile_create_failed(&self, path: &str, error: &str) -> String {
        match self.interface_language {
            InterfaceLanguage::German => {
                format!("Teams-Profil '{path}' anlegen fehlgeschlagen: {error}")
            }
            InterfaceLanguage::English => {
                format!("Could not create Teams profile '{path}': {error}")
            }
        }
    }

    /// Replacing a Teams profile while restoring a HubBackup failed.
    pub fn settings_hub_backup_profile_replace_failed(&self, path: &str, error: &str) -> String {
        match self.interface_language {
            InterfaceLanguage::German => {
                format!("Teams-Profil '{path}' ersetzen fehlgeschlagen: {error}")
            }
            InterfaceLanguage::English => {
                format!("Could not replace Teams profile '{path}': {error}")
            }
        }
    }

    /// Removing a Teams profile while restoring a HubBackup failed.
    pub fn settings_hub_backup_profile_remove_failed(&self, path: &str, error: &str) -> String {
        match self.interface_language {
            InterfaceLanguage::German => {
                format!("Teams-Profil '{path}' entfernen fehlgeschlagen: {error}")
            }
            InterfaceLanguage::English => {
                format!("Could not remove Teams profile '{path}': {error}")
            }
        }
    }

    /// Reading a HubBackup file failed.
    pub fn settings_hub_backup_read_failed(&self, path: &str, error: &str) -> String {
        match self.interface_language {
            InterfaceLanguage::German => {
                format!("HubBackup '{path}' lesen fehlgeschlagen: {error}")
            }
            InterfaceLanguage::English => format!("Could not read HubBackup '{path}': {error}"),
        }
    }

    /// Copying a HubBackup file failed.
    pub fn settings_hub_backup_copy_failed(&self, path: &str, error: &str) -> String {
        match self.interface_language {
            InterfaceLanguage::German => {
                format!("HubBackup '{path}' kopieren fehlgeschlagen: {error}")
            }
            InterfaceLanguage::English => format!("Could not copy HubBackup '{path}': {error}"),
        }
    }

    /// Creating the directory a HubBackup is copied into failed.
    pub fn settings_hub_backup_destination_create_failed(&self, error: &str) -> String {
        match self.interface_language {
            InterfaceLanguage::German => {
                format!("Zielverzeichnis anlegen fehlgeschlagen: {error}")
            }
            InterfaceLanguage::English => {
                format!("Could not create the destination directory: {error}")
            }
        }
    }

    /// Deleting a HubBackup file failed.
    pub fn settings_hub_backup_delete_failed(&self, path: &str, error: &str) -> String {
        match self.interface_language {
            InterfaceLanguage::German => {
                format!("HubBackup '{path}' löschen fehlgeschlagen: {error}")
            }
            InterfaceLanguage::English => format!("Could not delete HubBackup '{path}': {error}"),
        }
    }

    /// Building the HubBackup payload failed.
    pub fn settings_hub_backup_payload_failed(&self, error: &str) -> String {
        match self.interface_language {
            InterfaceLanguage::German => {
                format!("HubBackup-Payload bauen fehlgeschlagen: {error}")
            }
            InterfaceLanguage::English => format!("Could not build the HubBackup payload: {error}"),
        }
    }

    /// Serializing the Hub configuration into a HubBackup failed.
    pub fn settings_hub_backup_serialize_failed(&self, error: &str) -> String {
        match self.interface_language {
            InterfaceLanguage::German => {
                format!("Hub-Konfiguration serialisieren fehlgeschlagen: {error}")
            }
            InterfaceLanguage::English => {
                format!("Could not serialize the Hub configuration: {error}")
            }
        }
    }

    /// Writing the sealed HubBackup file failed.
    pub fn settings_hub_backup_write_failed(&self, name: &str, error: &str) -> String {
        match self.interface_language {
            InterfaceLanguage::German => {
                format!("HubBackup '{name}' schreiben fehlgeschlagen: {error}")
            }
            InterfaceLanguage::English => format!("Could not write HubBackup '{name}': {error}"),
        }
    }

    /// Creating the HubBackup directory failed.
    pub fn settings_hub_backup_directory_create_failed(&self, error: &str) -> String {
        match self.interface_language {
            InterfaceLanguage::German => {
                format!("HubBackup-Verzeichnis anlegen fehlgeschlagen: {error}")
            }
            InterfaceLanguage::English => {
                format!("Could not create the HubBackup directory: {error}")
            }
        }
    }

    /// HubBackup name that is not on disk.
    pub fn settings_hub_backup_missing(&self, name: &str) -> String {
        match self.interface_language {
            InterfaceLanguage::German => format!("HubBackup '{name}' fehlt"),
            InterfaceLanguage::English => format!("HubBackup '{name}' is missing"),
        }
    }

    /// HubBackup name that is already used.
    pub fn settings_hub_backup_exists(&self, name: &str) -> String {
        match self.interface_language {
            InterfaceLanguage::German => format!("HubBackup '{name}' gibt es schon"),
            InterfaceLanguage::English => format!("HubBackup '{name}' already exists"),
        }
    }

    /// Calendar source the shell cannot find.
    pub fn settings_unknown_source(&self, source_id: &str) -> String {
        match self.interface_language {
            InterfaceLanguage::German => format!("Unbekannte Quelle {source_id}"),
            InterfaceLanguage::English => format!("unknown source {source_id}"),
        }
    }

    /// Commit of source removal when nothing is armed.
    pub fn settings_source_removal_not_armed(&self) -> &'static str {
        match self.interface_language {
            InterfaceLanguage::German => "Keine Quellen-Trennung vorbereitet",
            InterfaceLanguage::English => "no source removal is armed",
        }
    }

    /// **CalendarSource** that cannot become the default of a **Context**.
    pub fn settings_default_calendar_not_eligible(&self) -> &'static str {
        match self.interface_language {
            InterfaceLanguage::German => {
                "Nur eine eingeschaltete, beschreibbare Quelle dieses Kontexts darf Standard sein"
            }
            InterfaceLanguage::English => {
                "Only a switched-on, writable source of this Context may be the default"
            }
        }
    }

    /// Missing chat-plugin account.
    pub fn settings_plugin_account_not_found(&self, plugin_id: &str) -> String {
        match self.interface_language {
            InterfaceLanguage::German => format!("Plugin-Account '{plugin_id}' nicht gefunden"),
            InterfaceLanguage::English => format!("Plugin account '{plugin_id}' not found"),
        }
    }

    /// Missing Talk account.
    pub fn settings_talk_account_not_found(&self, talk_id: &str) -> String {
        match self.interface_language {
            InterfaceLanguage::German => format!("Talk-Account '{talk_id}' nicht gefunden"),
            InterfaceLanguage::English => format!("Talk account '{talk_id}' not found"),
        }
    }

    /// Missing Slack account.
    pub fn settings_slack_account_not_found(&self, slack_id: &str) -> String {
        match self.interface_language {
            InterfaceLanguage::German => format!("Slack-Account '{slack_id}' nicht gefunden"),
            InterfaceLanguage::English => format!("Slack account '{slack_id}' not found"),
        }
    }

    /// Missing Matrix account.
    pub fn settings_matrix_account_not_found(&self, matrix_id: &str) -> String {
        match self.interface_language {
            InterfaceLanguage::German => format!("Matrix-Account '{matrix_id}' nicht gefunden"),
            InterfaceLanguage::English => format!("Matrix account '{matrix_id}' not found"),
        }
    }

    /// SIP password missing from the SecretStore.
    pub fn settings_sip_password_missing(&self) -> &'static str {
        match self.interface_language {
            InterfaceLanguage::German => "SIP-Passwort fehlt im SecretStore",
            InterfaceLanguage::English => "SIP password is missing from the SecretStore",
        }
    }

    /// Missing SIP endpoint.
    pub fn settings_sip_endpoint_not_found(&self, endpoint_id: &str) -> String {
        match self.interface_language {
            InterfaceLanguage::German => format!("SIP-Endpoint '{endpoint_id}' nicht gefunden"),
            InterfaceLanguage::English => format!("SIP endpoint '{endpoint_id}' not found"),
        }
    }

    /// Teams calendar source name. Existing stored names stay as written.
    pub fn settings_teams_calendar_name(&self, display_name: &str) -> String {
        match self.interface_language {
            InterfaceLanguage::German => format!("{display_name} Kalender"),
            InterfaceLanguage::English => format!("{display_name} Calendar"),
        }
    }

    /// Teams profile path that would leave the profile directory.
    pub fn settings_hub_backup_profile_path_invalid(&self) -> &'static str {
        match self.interface_language {
            InterfaceLanguage::German => "Teams-Profilpfad ist ungültig",
            InterfaceLanguage::English => "Teams profile path is invalid",
        }
    }

    /// Teams profile bytes inside a HubBackup that cannot be read.
    pub fn settings_hub_backup_profile_damaged(&self) -> &'static str {
        match self.interface_language {
            InterfaceLanguage::German => "Teams-Profil im HubBackup ist beschädigt",
            InterfaceLanguage::English => "Teams profile in the HubBackup is damaged",
        }
    }

    /// File that is not a HubBackup.
    pub fn settings_hub_backup_not_a_file(&self) -> &'static str {
        match self.interface_language {
            InterfaceLanguage::German => "Datei ist kein HubBackup",
            InterfaceLanguage::English => "File is not a HubBackup",
        }
    }

    /// Confirm was pressed with no waiting HubBackup import.
    pub fn settings_hub_backup_import_not_waiting(&self) -> &'static str {
        match self.interface_language {
            InterfaceLanguage::German => "Kein HubBackup-Import wartet auf Bestätigung",
            InterfaceLanguage::English => "No HubBackup import is waiting for confirmation",
        }
    }

    /// Missing directory for a HubBackup.
    pub fn settings_hub_backup_directory_missing(&self) -> &'static str {
        match self.interface_language {
            InterfaceLanguage::German => "Kein Hub-Verzeichnis für HubBackup",
            InterfaceLanguage::English => "No hub directory for HubBackup",
        }
    }

    /// HubBackup passphrase that does not open the file.
    pub fn settings_hub_backup_passphrase_wrong(&self) -> &'static str {
        match self.interface_language {
            InterfaceLanguage::German => "HubBackup-Passphrase stimmt nicht",
            InterfaceLanguage::English => "HubBackup passphrase does not match",
        }
    }

    /// HubBackup passphrases that do not match.
    pub fn settings_hub_backup_passphrase_mismatch(&self) -> &'static str {
        match self.interface_language {
            InterfaceLanguage::German => "HubBackup-Passphrasen stimmen nicht überein",
            InterfaceLanguage::English => "HubBackup passphrases do not match",
        }
    }

    /// Empty HubBackup passphrase.
    pub fn settings_hub_backup_passphrase_empty(&self) -> &'static str {
        match self.interface_language {
            InterfaceLanguage::German => "HubBackup-Passphrase ist leer",
            InterfaceLanguage::English => "HubBackup passphrase is empty",
        }
    }

    /// Empty HubBackup name.
    pub fn settings_hub_backup_name_empty(&self) -> &'static str {
        match self.interface_language {
            InterfaceLanguage::German => "HubBackup-Name ist leer",
            InterfaceLanguage::English => "HubBackup name is empty",
        }
    }

    /// Missing Google OAuth client id.
    pub fn settings_google_client_id_missing(&self) -> &'static str {
        match self.interface_language {
            InterfaceLanguage::German => {
                "Google OAuth Client-ID fehlt (im Feld eingeben oder XBABEL_GOOGLE_CLIENT_ID setzen)"
            }
            InterfaceLanguage::English => {
                "Google OAuth client id is missing (enter it in the field or set XBABEL_GOOGLE_CLIENT_ID)"
            }
        }
    }

    /// Missing SIP registrar, username, or password.
    pub fn settings_sip_credentials_required(&self) -> &'static str {
        match self.interface_language {
            InterfaceLanguage::German => "SIP registrar, username und Passwort sind Pflicht",
            InterfaceLanguage::English => "SIP registrar, username, and password are required",
        }
    }

    /// Account delete failure in the active **InterfaceLanguage**.
    ///
    /// The provider error stays as returned.
    pub fn settings_delete_failed(&self, error: &str) -> String {
        let error = self.settings_shown_message(error);
        match self.interface_language {
            InterfaceLanguage::German => format!("Löschen fehlgeschlagen: {error}"),
            InterfaceLanguage::English => format!("Delete failed: {error}"),
        }
    }

    /// Chat account removed notice in the active **InterfaceLanguage**.
    pub fn settings_chat_account_deleted(&self) -> &'static str {
        match self.interface_language {
            InterfaceLanguage::German => "Chat-Konto gelöscht.",
            InterfaceLanguage::English => "Chat account deleted.",
        }
    }

    /// Account removed notice in the active **InterfaceLanguage**.
    pub fn settings_account_deleted(&self) -> &'static str {
        match self.interface_language {
            InterfaceLanguage::German => "Konto gelöscht.",
            InterfaceLanguage::English => "Account deleted.",
        }
    }

    /// Connected chat accounts heading in the active **InterfaceLanguage**.
    pub fn settings_connected_chats(&self) -> &'static str {
        match self.interface_language {
            InterfaceLanguage::German => "Verbundene Chat-Accounts",
            InterfaceLanguage::English => "Connected chat accounts",
        }
    }

    /// `+ Connect account or service` in the active **InterfaceLanguage**.
    pub fn settings_connect_account_or_service(&self) -> &'static str {
        match self.interface_language {
            InterfaceLanguage::German => "+ Account oder Dienst verbinden",
            InterfaceLanguage::English => "+ Connect account or service",
        }
    }

    /// **CalendarSource** list heading in the active **InterfaceLanguage**.
    pub fn settings_calendar_sources_heading(&self, count: usize) -> String {
        match self.interface_language {
            InterfaceLanguage::German => format!("Kalenderquellen ({count})"),
            InterfaceLanguage::English => format!("CalendarSources ({count})"),
        }
    }

    /// **MailSource** list heading in the active **InterfaceLanguage**.
    pub fn settings_mail_sources_heading(&self, count: usize) -> String {
        match self.interface_language {
            InterfaceLanguage::German => format!("Mailquellen ({count})"),
            InterfaceLanguage::English => format!("MailSources ({count})"),
        }
    }

    /// **AddressBookSource** list heading in the active **InterfaceLanguage**.
    pub fn settings_address_book_sources_heading(&self, count: usize) -> String {
        match self.interface_language {
            InterfaceLanguage::German => format!("Adressbuchquellen ({count})"),
            InterfaceLanguage::English => format!("AddressBookSources ({count})"),
        }
    }

    /// Shown when «Erneut anmelden» has no secret it can replace.
    pub fn settings_reauthentication_unavailable(&self) -> &'static str {
        match self.interface_language {
            InterfaceLanguage::German => "Kein ersetzbares Geheimnis für dieses Konto",
            InterfaceLanguage::English => "This Account has no replaceable secret",
        }
    }

    /// Armed removal question. Names the **Hub** label and the three losses.
    pub fn settings_account_removal_prompt(&self, label: &str) -> String {
        match self.interface_language {
            InterfaceLanguage::German => format!(
                "«{label}»: Quellen, Schlüsselbund-Geheimnisse und die lokale Historie dieses Kontos gehen verloren."
            ),
            InterfaceLanguage::English => format!(
                "«{label}»: sources, keyring secrets, and the local history of this Account will go away."
            ),
        }
    }

    /// Armed source-removal question. Names the source and the loss of its local stock.
    pub fn settings_source_removal_prompt(&self, label: &str) -> String {
        match self.interface_language {
            InterfaceLanguage::German => {
                format!("«{label}»: der lokale Bestand dieser Quelle geht verloren.")
            }
            InterfaceLanguage::English => {
                format!("«{label}»: the local stock of this source will go away.")
            }
        }
    }

    /// Extra clause when committing would drop a source-only **Account**.
    pub fn settings_source_removal_account_leaves_clause(&self, account_label: &str) -> String {
        match self.interface_language {
            InterfaceLanguage::German => format!(
                " Das Konto «{account_label}» verlässt die Liste und seine Geheimnisse gehen verloren."
            ),
            InterfaceLanguage::English => {
                format!(" The Account «{account_label}» leaves the list and its secrets go.")
            }
        }
    }

    /// Extra clause when the source is the default of its **Context**. Names no successor.
    pub fn settings_source_removal_default_goes_clause(&self) -> &'static str {
        match self.interface_language {
            InterfaceLanguage::German => " Der Standard dieses Kontexts geht verloren.",
            InterfaceLanguage::English => " The default of this Context will go.",
        }
    }

    /// Remove-account button in the active **InterfaceLanguage**.
    pub fn settings_delete_account(&self) -> &'static str {
        match self.interface_language {
            InterfaceLanguage::German => "Konto löschen",
            InterfaceLanguage::English => "Delete account",
        }
    }

    /// Remove-source button that arms the source-removal question.
    pub fn settings_remove_source(&self) -> &'static str {
        match self.interface_language {
            InterfaceLanguage::German => "Entfernen",
            InterfaceLanguage::English => "Remove",
        }
    }

    /// Empty calendar-source list in the active **InterfaceLanguage**.
    pub fn settings_empty_sources(&self) -> &'static str {
        match self.interface_language {
            InterfaceLanguage::German => "Noch keine Quellen konfiguriert.",
            InterfaceLanguage::English => "No sources configured yet.",
        }
    }

    /// Rail line that counts calendar sources.
    #[cfg_attr(not(test), allow(dead_code))]
    pub fn rail_source_count(&self, total: usize, active: usize) -> String {
        match self.interface_language {
            InterfaceLanguage::German => format!("Quellen: {total} ({active} aktiv)"),
            InterfaceLanguage::English => format!("Sources: {total} ({active} active)"),
        }
    }

    /// Rail button that opens the command palette.
    pub fn palette_rail_label(&self) -> &'static str {
        match self.interface_language {
            InterfaceLanguage::German => "Suche / Befehle (Ctrl+K)",
            InterfaceLanguage::English => "Search / commands (Ctrl+K)",
        }
    }

    /// Rail heading above the context filters.
    #[cfg_attr(not(test), allow(dead_code))]
    pub fn context_heading(&self) -> &'static str {
        match self.interface_language {
            InterfaceLanguage::German => "KONTEXT",
            InterfaceLanguage::English => "CONTEXT",
        }
    }

    /// Context filter the rail shows, in the active **InterfaceLanguage**.
    pub fn context_filter_label(&self, filter: ContextFilter) -> &'static str {
        match filter {
            ContextFilter::All => match self.interface_language {
                InterfaceLanguage::German => "Alle",
                InterfaceLanguage::English => "All",
            },
            ContextFilter::Work => self.calendar_context_work(),
            ContextFilter::Personal => self.calendar_context_personal(),
        }
    }

    /// On/off switch in the active **InterfaceLanguage**.
    pub fn settings_switch_label(&self, enabled: bool) -> &'static str {
        match (self.interface_language, enabled) {
            (InterfaceLanguage::English, true) => "On",
            (InterfaceLanguage::English, false) => "Off",
            (InterfaceLanguage::German, true) => "An",
            (InterfaceLanguage::German, false) => "Aus",
        }
    }

    /// Save button in the active **InterfaceLanguage**.
    #[cfg_attr(not(test), allow(dead_code))]
    pub fn settings_save_label(&self) -> &'static str {
        match self.interface_language {
            InterfaceLanguage::German => "Speichern",
            InterfaceLanguage::English => "Save",
        }
    }

    /// Settings failure the user can see, in the active **InterfaceLanguage**.
    pub fn visible_failure(&self, message: &str) -> String {
        let message = self.settings_shown_message(message);
        let message = self.known_hub_backup_failure(&message);
        match self.interface_language {
            InterfaceLanguage::German => format!("Fehler: {message}"),
            InterfaceLanguage::English => format!("Error: {message}"),
        }
    }

    /// Known **HubBackup** failures, mapped when English is active.
    fn known_hub_backup_failure(&self, message: &str) -> String {
        if self.interface_language != InterfaceLanguage::English {
            return message.to_string();
        }
        if let Some(name) = hub_backup_quoted_name(message, "' gibt es schon") {
            return format!("HubBackup '{name}' already exists");
        }
        if let Some(name) = hub_backup_quoted_name(message, "' fehlt") {
            return format!("HubBackup '{name}' is missing");
        }
        match message {
            "HubBackup-Name ist leer" => "HubBackup name is empty",
            "HubBackup-Passphrase ist leer" => "HubBackup passphrase is empty",
            "HubBackup-Passphrasen stimmen nicht überein" => "HubBackup passphrases do not match",
            "HubBackup-Passphrase stimmt nicht" => "HubBackup passphrase is wrong",
            "Datei ist kein HubBackup" => "File is not a HubBackup",
            "Kein HubBackup-Import wartet auf Bestätigung" => {
                "No HubBackup import is waiting for confirmation"
            }
            "Kein Hub-Verzeichnis für HubBackup" => "No Hub directory for a HubBackup",
            other => other,
        }
        .to_string()
    }

    /// Teams sign-in button in the active **InterfaceLanguage**.
    pub fn settings_open_teams_sign_in(&self) -> &'static str {
        match self.interface_language {
            InterfaceLanguage::German => "Teams-Anmeldung öffnen",
            InterfaceLanguage::English => "Open Teams sign-in",
        }
    }

    /// Stage status the user can see, in the active **InterfaceLanguage**.
    pub fn visible_notice(&self, message: &str) -> String {
        match self.interface_language {
            InterfaceLanguage::German => format!("Hinweis: {message}"),
            InterfaceLanguage::English => format!("Notice: {message}"),
        }
    }

    /// Title of the open Hub section in the active **InterfaceLanguage**.
    pub fn section_heading(&self) -> String {
        match self.section {
            HubSection::Today => self.today_heading().into(),
            HubSection::Calendar => self.calendar_heading().into(),
            HubSection::Chats => self.chats_heading().into(),
            HubSection::Groups => match self.interface_language {
                InterfaceLanguage::German => "Gruppen",
                InterfaceLanguage::English => "Groups",
            }
            .into(),
            HubSection::Channels => match self.interface_language {
                InterfaceLanguage::German => "Kanäle",
                InterfaceLanguage::English => "Channels",
            }
            .into(),
            HubSection::Personen => match self.interface_language {
                InterfaceLanguage::German => "Personen",
                InterfaceLanguage::English => "People",
            }
            .into(),
            HubSection::Calls => self.calls_heading().into(),
            HubSection::Drafts => self.drafts_heading().into(),
            HubSection::Settings => self.settings_rail_label(),
        }
    }
}

fn looks_like_raw_json_or_http_body(message: &str) -> bool {
    let trimmed = message.trim();
    if trimmed.starts_with('{') || trimmed.starts_with('[') {
        return true;
    }
    trimmed.contains("\"error\"") && trimmed.contains('{')
}

fn hub_backup_quoted_name<'a>(message: &'a str, suffix: &str) -> Option<&'a str> {
    message
        .strip_prefix("HubBackup '")
        .and_then(|rest| rest.strip_suffix(suffix))
}

#[cfg(test)]
mod tests {
    use super::*;
    use xbabel_store::SqliteHubStore;

    fn english_hub() -> HubController {
        let store = SqliteHubStore::open_in_memory().expect("store");
        let mut hub = HubController::boot(HubConfig::default(), Box::new(store)).expect("boot");
        hub.resolve_interface_language("en");
        hub
    }

    #[test]
    fn english_hub_shows_call_failure_codes_as_english_sentences() {
        use xbabel_core::call_messages as codes;

        let mut hub = english_hub();
        for (code, english) in [
            (codes::RING_INACTIVE, "Incoming call is no longer active"),
            (
                codes::ALREADY_ACTIVE,
                "A call is already active on this account",
            ),
            (codes::NO_INCOMING_TO_ANSWER, "No incoming call to answer"),
            (codes::NO_INCOMING_TO_DECLINE, "No incoming call to decline"),
            (
                codes::TRANSPORT_NOT_CONNECTED,
                "Calling transport not connected",
            ),
        ] {
            assert_eq!(hub.settings_shown_message(code), english);
        }
        // Failed-call path: the transport event carries the code, the shell shows the sentence.
        hub.apply_call_event(
            xbabel_core::AccountId("a".into()),
            xbabel_core::CallEvent::Failed(codes::RING_INACTIVE.into()),
        );
        let shown = hub.settings_shown_message(hub.chat_error().expect("failed call visible"));
        assert_eq!(shown, "Incoming call is no longer active");
    }

    #[test]
    fn english_google_token_exchange_http_error_names_the_failure() {
        let hub = english_hub();
        assert_eq!(
            hub.settings_google_token_exchange_http_failed("denied"),
            "Google token exchange HTTP failed: denied"
        );
    }

    #[test]
    fn english_google_token_response_read_error_names_the_failure() {
        let hub = english_hub();
        assert_eq!(
            hub.settings_google_token_response_read_failed("eof"),
            "Could not read the Google token response: eof"
        );
    }

    #[test]
    fn english_google_token_exchange_status_keeps_the_response() {
        let hub = english_hub();
        assert_eq!(
            hub.settings_google_token_exchange_http_status("400", "invalid_grant"),
            "Google token exchange HTTP 400: invalid_grant"
        );
    }

    #[test]
    fn english_google_token_json_error_names_the_failure() {
        let hub = english_hub();
        assert_eq!(
            hub.settings_google_token_json_invalid("eof"),
            "Google token JSON is invalid: eof"
        );
    }

    #[test]
    fn english_google_access_token_refresh_http_error_names_the_failure() {
        let hub = english_hub();
        assert_eq!(
            hub.settings_google_access_token_refresh_http_failed("denied"),
            "Google access token refresh HTTP failed: denied"
        );
    }

    #[test]
    fn english_google_refresh_response_read_error_names_the_failure() {
        let hub = english_hub();
        assert_eq!(
            hub.settings_google_refresh_response_read_failed("eof"),
            "Could not read the Google refresh response: eof"
        );
    }

    #[test]
    fn english_google_token_refresh_status_keeps_the_response() {
        let hub = english_hub();
        assert_eq!(
            hub.settings_google_token_refresh_http_status("401", "invalid_token"),
            "Google token refresh HTTP 401: invalid_token"
        );
    }

    #[test]
    fn english_google_refresh_json_error_names_the_failure() {
        let hub = english_hub();
        assert_eq!(
            hub.settings_google_refresh_json_invalid("eof"),
            "Google refresh JSON is invalid: eof"
        );
    }

    #[test]
    fn english_google_calendar_list_http_error_names_the_failure() {
        let hub = english_hub();
        assert_eq!(
            hub.settings_google_calendar_list_http_failed("denied"),
            "Google CalendarList HTTP failed: denied"
        );
    }

    #[test]
    fn english_google_calendar_list_read_error_names_the_failure() {
        let hub = english_hub();
        assert_eq!(
            hub.settings_google_calendar_list_read_failed("eof"),
            "Could not read the Google CalendarList: eof"
        );
    }

    #[test]
    fn english_google_calendar_list_status_keeps_the_body() {
        let hub = english_hub();
        assert_eq!(
            hub.settings_google_calendar_list_http_status("403", "forbidden: scope"),
            "Google CalendarList HTTP 403: forbidden: scope"
        );
    }

    #[test]
    fn english_google_calendar_list_json_error_names_the_failure() {
        let hub = english_hub();
        assert_eq!(
            hub.settings_google_calendar_list_json_invalid("eof"),
            "Google CalendarList JSON is invalid: eof"
        );
    }

    #[test]
    fn english_google_events_url_error_names_the_failure() {
        let hub = english_hub();
        assert_eq!(
            hub.settings_google_events_url_invalid("empty host"),
            "Google events URL is invalid: empty host"
        );
    }

    #[test]
    fn english_google_events_http_error_names_the_failure() {
        let hub = english_hub();
        assert_eq!(
            hub.settings_google_events_http_failed("denied"),
            "Google events HTTP failed: denied"
        );
    }

    #[test]
    fn english_google_events_read_error_names_the_failure() {
        let hub = english_hub();
        assert_eq!(
            hub.settings_google_events_read_failed("eof"),
            "Could not read the Google events: eof"
        );
    }

    #[test]
    fn english_google_events_status_keeps_the_body() {
        let hub = english_hub();
        assert_eq!(
            hub.settings_google_events_http_status("404", "missing: id"),
            "Google events HTTP 404: missing: id"
        );
    }

    #[test]
    fn english_google_events_json_error_names_the_failure() {
        let hub = english_hub();
        assert_eq!(
            hub.settings_google_events_json_invalid("eof"),
            "Google events JSON is invalid: eof"
        );
    }

    #[test]
    fn english_google_event_write_http_error_names_the_failure() {
        let hub = english_hub();
        assert_eq!(
            hub.settings_google_event_write_http_failed("denied"),
            "Google event write HTTP failed: denied"
        );
    }

    #[test]
    fn english_google_event_write_read_error_names_the_failure() {
        let hub = english_hub();
        assert_eq!(
            hub.settings_google_event_write_read_failed("eof"),
            "Could not read the Google event write: eof"
        );
    }

    #[test]
    fn english_google_event_write_status_keeps_the_body() {
        let hub = english_hub();
        assert_eq!(
            hub.settings_google_event_write_http_status("409", "conflict: etag"),
            "Google event write HTTP 409: conflict: etag"
        );
    }

    #[test]
    fn english_google_event_write_json_error_names_the_failure() {
        let hub = english_hub();
        assert_eq!(
            hub.settings_google_event_write_json_invalid("eof"),
            "Google event write JSON is invalid: eof"
        );
    }

    #[test]
    fn english_google_rsvp_http_error_names_the_failure() {
        let hub = english_hub();
        assert_eq!(
            hub.settings_google_rsvp_http_failed("denied"),
            "Google RSVP HTTP failed: denied"
        );
    }

    #[test]
    fn english_google_rsvp_status_keeps_the_body() {
        let hub = english_hub();
        assert_eq!(
            hub.settings_google_rsvp_http_status("412", "precondition: etag"),
            "Google RSVP HTTP 412: precondition: etag"
        );
    }

    #[test]
    fn english_calendar_source_readonly_names_the_source() {
        let hub = english_hub();
        assert_eq!(
            hub.settings_calendar_source_readonly("Feiertage"),
            "CalendarSource 'Feiertage' is read-only and cannot be modified"
        );
    }

    #[test]
    fn english_calendar_source_rsvp_readonly_names_the_source() {
        let hub = english_hub();
        assert_eq!(
            hub.settings_calendar_source_rsvp_readonly("Feiertage"),
            "CalendarSource 'Feiertage' is read-only and does not support RSVP"
        );
    }

    #[test]
    fn english_google_oauth_connected_page_names_the_window() {
        let hub = english_hub();
        assert_eq!(
            hub.settings_google_oauth_connected_page(),
            "Google Calendar is connected. This window can be closed."
        );
    }

    #[test]
    fn english_slack_oauth_connected_page_does_not_name_google_calendar() {
        let hub = english_hub();
        assert_eq!(
            hub.settings_slack_oauth_connected_page(),
            "Slack is connected. This window can be closed."
        );
    }

    #[test]
    fn german_slack_oauth_connected_page_names_slack() {
        let store = SqliteHubStore::open_in_memory().expect("store");
        let mut hub = HubController::boot(HubConfig::default(), Box::new(store)).expect("boot");
        hub.resolve_interface_language("de");
        assert_eq!(
            hub.settings_slack_oauth_connected_page(),
            "Slack verbunden. Dieses Fenster kann geschlossen werden."
        );
    }

    #[test]
    fn english_google_oauth_failed_page_names_the_failure() {
        let hub = english_hub();
        assert_eq!(
            hub.settings_google_oauth_failed_page(),
            "Google OAuth failed."
        );
    }

    #[test]
    fn english_slack_oauth_failed_page_names_slack() {
        let hub = english_hub();
        assert_eq!(
            hub.settings_slack_oauth_failed_page(),
            "Slack OAuth failed."
        );
    }

    #[test]
    fn german_slack_oauth_failed_page_names_slack() {
        let store = SqliteHubStore::open_in_memory().expect("store");
        let mut hub = HubController::boot(HubConfig::default(), Box::new(store)).expect("boot");
        hub.resolve_interface_language("de");
        assert_eq!(
            hub.settings_slack_oauth_failed_page(),
            "Slack OAuth fehlgeschlagen."
        );
    }

    #[test]
    fn english_oauth_callback_missing_code_names_the_failure() {
        let hub = english_hub();
        assert_eq!(
            hub.settings_oauth_callback_missing_code(),
            "OAuth callback contains no authorization code"
        );
    }

    #[test]
    fn english_google_oauth_timeout_names_the_wait() {
        let hub = english_hub();
        assert_eq!(
            hub.settings_google_oauth_timeout(),
            "Timed out waiting for the Google OAuth callback"
        );
    }

    #[test]
    fn english_invalid_start_timestamp_names_the_failure() {
        let hub = english_hub();
        assert_eq!(
            hub.settings_invalid_start_timestamp(),
            "Start timestamp is invalid"
        );
    }

    #[test]
    fn english_invalid_end_timestamp_names_the_failure() {
        let hub = english_hub();
        assert_eq!(
            hub.settings_invalid_end_timestamp(),
            "End timestamp is invalid"
        );
    }

    #[test]
    fn english_calendar_source_not_google_api_names_the_source() {
        let hub = english_hub();
        assert_eq!(
            hub.settings_calendar_source_not_google_api("Feiertage"),
            "CalendarSource 'Feiertage' does not support a writable Google Calendar API"
        );
    }

    #[test]
    fn english_google_calendar_source_url_names_the_failure() {
        let hub = english_hub();
        assert_eq!(
            hub.settings_google_calendar_source_url_invalid("not a url"),
            "Google Calendar source URL 'not a url' is invalid"
        );
    }

    #[test]
    fn english_google_oauth_credential_missing_names_the_account() {
        let hub = english_hub();
        assert_eq!(
            hub.settings_google_oauth_credential_missing("acc-1"),
            "missing Google OAuth credential in keyring for acc-1"
        );
    }

    #[test]
    fn english_google_oauth_secret_invalid_names_the_failure() {
        let hub = english_hub();
        assert_eq!(
            hub.settings_google_oauth_secret_invalid("eof"),
            "Google OAuth secret is invalid: eof"
        );
    }

    #[test]
    fn english_caldav_request_error_names_the_failure() {
        let hub = english_hub();
        assert_eq!(
            hub.settings_caldav_request_failed("PROPFIND", "https://cal.example/dav", "timeout"),
            "CalDAV request PROPFIND https://cal.example/dav failed: timeout"
        );
    }

    #[test]
    fn english_caldav_redirect_limit_names_the_url() {
        let hub = english_hub();
        assert_eq!(
            hub.settings_caldav_too_many_redirects("https://cal.example/dav"),
            "too many redirects for https://cal.example/dav"
        );
    }

    #[test]
    fn english_caldav_home_set_status_keeps_the_code() {
        let hub = english_hub();
        assert_eq!(
            hub.settings_caldav_home_set_http_status("404"),
            "CalDAV calendar-home-set HTTP 404"
        );
    }

    #[test]
    fn english_caldav_home_set_missing_names_the_failure() {
        let hub = english_hub();
        assert_eq!(
            hub.settings_caldav_home_set_missing(),
            "CalDAV server did not return calendar-home-set"
        );
    }

    #[test]
    fn english_caldav_list_status_keeps_the_code() {
        let hub = english_hub();
        assert_eq!(
            hub.settings_caldav_list_http_status("403"),
            "CalDAV list HTTP 403"
        );
    }

    #[test]
    fn english_caldav_report_status_keeps_the_code() {
        let hub = english_hub();
        assert_eq!(
            hub.settings_caldav_report_http_status("207"),
            "CalDAV REPORT HTTP 207"
        );
    }

    #[test]
    fn english_caldav_put_status_keeps_the_code() {
        let hub = english_hub();
        assert_eq!(
            hub.settings_caldav_put_http_status("412"),
            "CalDAV PUT HTTP 412"
        );
    }

    #[test]
    fn english_caldav_discovery_unauthorized_names_icloud() {
        let hub = english_hub();
        assert_eq!(
            hub.settings_caldav_discovery_unauthorized("https://caldav.icloud.com/"),
            "CalDAV discovery HTTP 401 on https://caldav.icloud.com/ (for iCloud: use the primary Apple ID and a 19-character app-specific password xxxx-xxxx-xxxx-xxxx from account.apple.com)"
        );
    }

    #[test]
    fn english_caldav_discovery_status_keeps_the_code() {
        let hub = english_hub();
        assert_eq!(
            hub.settings_caldav_discovery_http_status("500"),
            "CalDAV discovery HTTP 500"
        );
    }

    #[test]
    fn english_caldav_principal_missing_names_the_failure() {
        let hub = english_hub();
        assert_eq!(
            hub.settings_caldav_principal_missing(),
            "CalDAV server did not return current-user-principal"
        );
    }

    #[test]
    fn english_caldav_credential_missing_names_the_account() {
        let hub = english_hub();
        assert_eq!(
            hub.settings_caldav_credential_missing("acc-1"),
            "missing CalDAV credential in keyring for acc-1"
        );
    }

    #[test]
    fn english_ics_feed_get_error_names_the_failure() {
        let hub = english_hub();
        assert_eq!(
            hub.settings_ics_feed_get_failed("https://example.test/cal.ics", "timeout"),
            "ICS feed GET https://example.test/cal.ics failed: timeout"
        );
    }

    #[test]
    fn english_ics_feed_status_keeps_the_code() {
        let hub = english_hub();
        assert_eq!(
            hub.settings_ics_feed_http_status("404"),
            "ICS feed HTTP 404"
        );
    }

    #[test]
    fn english_outlook_calendar_view_url_error_names_the_failure() {
        let hub = english_hub();
        assert_eq!(
            hub.settings_outlook_calendar_view_url_invalid("empty host"),
            "Outlook calendarView URL is invalid: empty host"
        );
    }

    #[test]
    fn english_outlook_calendar_view_http_error_names_the_failure() {
        let hub = english_hub();
        assert_eq!(
            hub.settings_outlook_calendar_view_http_failed("denied"),
            "Outlook calendarView HTTP failed: denied"
        );
    }

    #[test]
    fn english_outlook_calendar_view_read_error_names_the_failure() {
        let hub = english_hub();
        assert_eq!(
            hub.settings_outlook_calendar_view_read_failed("eof"),
            "Could not read the Outlook calendarView response: eof"
        );
    }

    #[test]
    fn english_outlook_calendar_view_status_keeps_the_body() {
        let hub = english_hub();
        assert_eq!(
            hub.settings_outlook_calendar_view_http_status("403", "forbidden: scope"),
            "Outlook calendarView HTTP 403: forbidden: scope"
        );
    }

    #[test]
    fn english_outlook_calendar_view_json_error_names_the_failure() {
        let hub = english_hub();
        assert_eq!(
            hub.settings_outlook_calendar_view_json_invalid("eof"),
            "Outlook calendarView JSON is invalid: eof"
        );
    }

    #[test]
    fn english_outlook_event_write_http_error_names_the_failure() {
        let hub = english_hub();
        assert_eq!(
            hub.settings_outlook_event_write_http_failed("denied"),
            "Outlook event write HTTP failed: denied"
        );
    }

    #[test]
    fn english_outlook_event_write_read_error_names_the_failure() {
        let hub = english_hub();
        assert_eq!(
            hub.settings_outlook_event_write_read_failed("eof"),
            "Could not read the Outlook event write: eof"
        );
    }

    #[test]
    fn english_outlook_event_write_status_keeps_the_body() {
        let hub = english_hub();
        assert_eq!(
            hub.settings_outlook_event_write_http_status("409", "conflict: etag"),
            "Outlook event write HTTP 409: conflict: etag"
        );
    }

    #[test]
    fn english_outlook_event_write_json_error_names_the_failure() {
        let hub = english_hub();
        assert_eq!(
            hub.settings_outlook_event_write_json_invalid("eof"),
            "Outlook event write JSON is invalid: eof"
        );
    }

    #[test]
    fn english_outlook_rsvp_http_error_names_the_failure() {
        let hub = english_hub();
        assert_eq!(
            hub.settings_outlook_rsvp_http_failed("denied"),
            "Outlook RSVP HTTP failed: denied"
        );
    }

    #[test]
    fn english_outlook_rsvp_status_keeps_the_body() {
        let hub = english_hub();
        assert_eq!(
            hub.settings_outlook_rsvp_http_status("412", "precondition: etag"),
            "Outlook RSVP HTTP 412: precondition: etag"
        );
    }

    #[test]
    fn english_calendar_source_not_outlook_names_the_source() {
        let hub = english_hub();
        assert_eq!(
            hub.settings_calendar_source_not_outlook("Feiertage"),
            "CalendarSource 'Feiertage' does not support an Outlook/Teams calendar write"
        );
    }

    #[test]
    fn english_outlook_source_url_names_the_failure() {
        let hub = english_hub();
        assert_eq!(
            hub.settings_outlook_source_url_invalid("not a url"),
            "Outlook/Teams source URL 'not a url' is invalid"
        );
    }

    #[test]
    fn english_teams_graph_token_missing_asks_for_a_session() {
        let hub = english_hub();
        assert_eq!(
            hub.settings_teams_graph_token_missing_connect("acc-1"),
            "No live Graph token is active for Teams account acc-1 (connect a Teams session)"
        );
    }

    #[test]
    fn english_teams_graph_token_missing_names_the_account() {
        let hub = english_hub();
        assert_eq!(
            hub.settings_teams_graph_token_missing("acc-1"),
            "No live Graph token is active for Teams account acc-1"
        );
    }

    #[test]
    fn english_write_event_unimplemented_names_the_kind() {
        let hub = english_hub();
        assert_eq!(
            hub.settings_write_event_unimplemented("IcsFeed"),
            "Saving this event is not available for IcsFeed yet"
        );
    }

    #[test]
    fn german_write_event_unimplemented_names_the_kind() {
        let store = SqliteHubStore::open_in_memory().expect("store");
        let mut hub = HubController::boot(HubConfig::default(), Box::new(store)).expect("boot");
        hub.resolve_interface_language("de");
        assert_eq!(
            hub.settings_write_event_unimplemented("IcsFeed"),
            "Dieses Ereignis lässt sich für IcsFeed noch nicht speichern"
        );
    }

    #[test]
    fn english_rsvp_unimplemented_names_the_kind() {
        let hub = english_hub();
        assert_eq!(
            hub.settings_rsvp_unimplemented("IcsFeed"),
            "RSVP is not available for IcsFeed yet"
        );
    }

    #[test]
    fn german_rsvp_unimplemented_names_the_kind() {
        let store = SqliteHubStore::open_in_memory().expect("store");
        let mut hub = HubController::boot(HubConfig::default(), Box::new(store)).expect("boot");
        hub.resolve_interface_language("de");
        assert_eq!(
            hub.settings_rsvp_unimplemented("IcsFeed"),
            "RSVP ist für IcsFeed noch nicht möglich"
        );
    }

    #[test]
    fn english_http_client_build_error_names_the_failure() {
        let hub = english_hub();
        assert_eq!(
            hub.settings_http_client_build_failed("tls"),
            "build http client failed: tls"
        );
    }

    #[test]
    fn english_caldav_report_read_error_names_the_failure() {
        let hub = english_hub();
        assert_eq!(
            hub.settings_caldav_report_read_failed("eof"),
            "read REPORT response failed: eof"
        );
    }

    #[test]
    fn english_caldav_report_xml_error_names_the_failure() {
        let hub = english_hub();
        assert_eq!(
            hub.settings_caldav_report_xml_invalid("eof"),
            "Could not read the calendar reply: eof"
        );
    }

    #[test]
    fn german_caldav_report_xml_error_names_the_failure() {
        let store = SqliteHubStore::open_in_memory().expect("store");
        let mut hub = HubController::boot(HubConfig::default(), Box::new(store)).expect("boot");
        hub.resolve_interface_language("de");
        assert_eq!(
            hub.settings_caldav_report_xml_invalid("eof"),
            "Kalenderantwort lesen fehlgeschlagen: eof"
        );
    }

    #[test]
    fn english_ics_feed_read_error_names_the_failure() {
        let hub = english_hub();
        assert_eq!(
            hub.settings_ics_feed_read_failed("eof"),
            "read ICS feed body failed: eof"
        );
    }

    #[test]
    fn english_caldav_url_error_names_the_failure() {
        let hub = english_hub();
        assert_eq!(
            hub.settings_caldav_url_invalid("https://cal.example", "empty host"),
            "invalid CalDAV URL https://cal.example: empty host"
        );
    }

    #[test]
    fn english_caldav_base_url_error_names_the_failure() {
        let hub = english_hub();
        assert_eq!(
            hub.settings_caldav_base_url_invalid("not a url", "relative URL without a base"),
            "invalid base URL not a url: relative URL without a base"
        );
    }

    #[test]
    fn english_caldav_href_resolve_error_names_the_failure() {
        let hub = english_hub();
        assert_eq!(
            hub.settings_caldav_href_resolve_failed("/cal", "https://cal.example", "not a base"),
            "resolve href /cal against https://cal.example failed: not a base"
        );
    }

    #[test]
    fn english_caldav_home_set_read_error_names_the_failure() {
        let hub = english_hub();
        assert_eq!(
            hub.settings_caldav_home_set_read_failed("eof"),
            "read home-set response failed: eof"
        );
    }

    #[test]
    fn english_caldav_list_read_error_names_the_failure() {
        let hub = english_hub();
        assert_eq!(
            hub.settings_caldav_list_read_failed("eof"),
            "read calendar list failed: eof"
        );
    }

    #[test]
    fn english_caldav_xml_error_names_the_failure() {
        let hub = english_hub();
        assert_eq!(
            hub.settings_caldav_xml_invalid("eof"),
            "parse CalDAV XML failed: eof"
        );
    }

    #[test]
    fn english_caldav_principal_read_error_names_the_failure() {
        let hub = english_hub();
        assert_eq!(
            hub.settings_caldav_principal_read_failed("eof"),
            "read principal response failed: eof"
        );
    }

    #[test]
    fn english_keyring_read_error_names_the_failure() {
        let hub = english_hub();
        assert_eq!(
            hub.settings_keyring_read_failed("locked"),
            "keyring read failed: locked"
        );
    }

    #[test]
    fn english_keyring_entry_error_names_the_failure() {
        let hub = english_hub();
        assert_eq!(
            hub.settings_keyring_entry_failed("locked"),
            "keyring entry failed: locked"
        );
    }

    #[test]
    fn english_mail_http_client_error_names_the_failure() {
        let hub = english_hub();
        assert_eq!(
            hub.settings_mail_http_client_failed("denied"),
            "HTTP client failed: denied"
        );
    }

    #[test]
    fn english_people_url_error_names_the_failure() {
        let hub = english_hub();
        assert_eq!(
            hub.settings_people_url_invalid("bad"),
            "people URL invalid: bad"
        );
    }

    #[test]
    fn english_people_http_error_names_the_failure() {
        let hub = english_hub();
        assert_eq!(
            hub.settings_people_http_failed("timeout"),
            "People HTTP failed: timeout"
        );
    }

    #[test]
    fn english_people_read_error_names_the_failure() {
        let hub = english_hub();
        assert_eq!(
            hub.settings_people_read_failed("denied"),
            "People read failed: denied"
        );
    }

    #[test]
    fn english_people_http_status_keeps_the_body() {
        let hub = english_hub();
        assert_eq!(
            hub.settings_people_http_status("401", "nope"),
            "People HTTP 401: nope"
        );
    }

    #[test]
    fn english_people_json_error_names_the_failure() {
        let hub = english_hub();
        assert_eq!(
            hub.settings_people_json_invalid("denied"),
            "People JSON invalid: denied"
        );
    }

    #[test]
    fn english_gmail_list_url_error_names_the_failure() {
        let hub = english_hub();
        assert_eq!(
            hub.settings_gmail_list_url_invalid("denied"),
            "gmail list URL invalid: denied"
        );
    }

    #[test]
    fn english_gmail_list_http_error_names_the_failure() {
        let hub = english_hub();
        assert_eq!(
            hub.settings_gmail_list_http_failed("denied"),
            "Gmail list HTTP failed: denied"
        );
    }

    #[test]
    fn english_gmail_list_read_error_names_the_failure() {
        let hub = english_hub();
        assert_eq!(
            hub.settings_gmail_list_read_failed("denied"),
            "Gmail list read failed: denied"
        );
    }

    #[test]
    fn english_gmail_list_http_status_keeps_the_status() {
        let hub = english_hub();
        assert_eq!(
            hub.settings_gmail_list_http_status("401", "nope"),
            "Could not load Gmail (HTTP 401)"
        );
    }

    #[test]
    fn german_gmail_list_http_status_keeps_the_status() {
        let store = SqliteHubStore::open_in_memory().expect("store");
        let mut hub = HubController::boot(HubConfig::default(), Box::new(store)).expect("boot");
        hub.resolve_interface_language("de");
        assert_eq!(
            hub.settings_gmail_list_http_status("401", "nope"),
            "Gmail laden fehlgeschlagen (HTTP 401)"
        );
    }

    #[test]
    fn english_gmail_list_json_error_names_the_failure() {
        let hub = english_hub();
        assert_eq!(
            hub.settings_gmail_list_json_invalid("denied"),
            "Gmail list JSON invalid: denied"
        );
    }

    #[test]
    fn english_gmail_meta_http_error_names_the_failure() {
        let hub = english_hub();
        assert_eq!(
            hub.settings_gmail_meta_http_failed("denied"),
            "Gmail meta HTTP failed: denied"
        );
    }

    #[test]
    fn english_gmail_meta_read_error_names_the_failure() {
        let hub = english_hub();
        assert_eq!(
            hub.settings_gmail_meta_read_failed("denied"),
            "Gmail meta read failed: denied"
        );
    }

    #[test]
    fn english_gmail_meta_http_status_keeps_the_body() {
        let hub = english_hub();
        assert_eq!(
            hub.settings_gmail_meta_http_status("401", "nope"),
            "Gmail meta HTTP 401: nope"
        );
    }

    #[test]
    fn english_gmail_meta_json_error_names_the_failure() {
        let hub = english_hub();
        assert_eq!(
            hub.settings_gmail_meta_json_invalid("denied"),
            "Gmail meta JSON invalid: denied"
        );
    }

    #[test]
    fn english_gmail_body_http_error_names_the_failure() {
        let hub = english_hub();
        assert_eq!(
            hub.settings_gmail_body_http_failed("denied"),
            "Gmail body HTTP failed: denied"
        );
    }

    #[test]
    fn english_gmail_body_read_error_names_the_failure() {
        let hub = english_hub();
        assert_eq!(
            hub.settings_gmail_body_read_failed("denied"),
            "Gmail body read failed: denied"
        );
    }

    #[test]
    fn english_gmail_body_json_error_names_the_failure() {
        let hub = english_hub();
        assert_eq!(
            hub.settings_gmail_body_json_invalid("denied"),
            "Gmail body JSON invalid: denied"
        );
    }

    #[test]
    fn english_contacts_url_error_names_the_failure() {
        let hub = english_hub();
        assert_eq!(
            hub.settings_contacts_url_invalid("denied"),
            "contacts URL invalid: denied"
        );
    }

    #[test]
    fn english_graph_contacts_http_error_names_the_failure() {
        let hub = english_hub();
        assert_eq!(
            hub.settings_graph_contacts_http_failed("denied"),
            "Graph contacts HTTP failed: denied"
        );
    }

    #[test]
    fn english_graph_contacts_read_error_names_the_failure() {
        let hub = english_hub();
        assert_eq!(
            hub.settings_graph_contacts_read_failed("denied"),
            "Graph contacts read failed: denied"
        );
    }

    #[test]
    fn english_graph_contacts_http_status_keeps_the_body() {
        let hub = english_hub();
        assert_eq!(
            hub.settings_graph_contacts_http_status("401", "nope"),
            "Graph contacts HTTP 401: nope"
        );
    }

    #[test]
    fn english_graph_contacts_json_error_names_the_failure() {
        let hub = english_hub();
        assert_eq!(
            hub.settings_graph_contacts_json_invalid("denied"),
            "Graph contacts JSON invalid: denied"
        );
    }

    #[test]
    fn english_messages_url_error_names_the_failure() {
        let hub = english_hub();
        assert_eq!(
            hub.settings_messages_url_invalid("denied"),
            "messages URL invalid: denied"
        );
    }

    #[test]
    fn english_graph_mail_http_error_names_the_failure() {
        let hub = english_hub();
        assert_eq!(
            hub.settings_graph_mail_http_failed("denied"),
            "Graph mail HTTP failed: denied"
        );
    }

    #[test]
    fn english_graph_mail_read_error_names_the_failure() {
        let hub = english_hub();
        assert_eq!(
            hub.settings_graph_mail_read_failed("denied"),
            "Graph mail read failed: denied"
        );
    }

    #[test]
    fn english_graph_mail_http_status_keeps_the_body() {
        let hub = english_hub();
        assert_eq!(
            hub.settings_graph_mail_http_status("401", "nope"),
            "Graph mail HTTP 401: nope"
        );
    }

    #[test]
    fn english_graph_mail_json_error_names_the_failure() {
        let hub = english_hub();
        assert_eq!(
            hub.settings_graph_mail_json_invalid("denied"),
            "Graph mail JSON invalid: denied"
        );
    }

    #[test]
    fn english_graph_body_http_error_names_the_failure() {
        let hub = english_hub();
        assert_eq!(
            hub.settings_graph_body_http_failed("denied"),
            "Graph body HTTP failed: denied"
        );
    }

    #[test]
    fn english_graph_body_read_error_names_the_failure() {
        let hub = english_hub();
        assert_eq!(
            hub.settings_graph_body_read_failed("denied"),
            "Graph body read failed: denied"
        );
    }

    #[test]
    fn english_graph_body_json_error_names_the_failure() {
        let hub = english_hub();
        assert_eq!(
            hub.settings_graph_body_json_invalid("denied"),
            "Graph body JSON invalid: denied"
        );
    }

    #[test]
    fn english_tls_setup_error_names_the_failure() {
        let hub = english_hub();
        assert_eq!(
            hub.settings_tls_setup_failed("denied"),
            "TLS setup failed: denied"
        );
    }

    #[test]
    fn english_imap_connect_error_names_the_failure() {
        let hub = english_hub();
        assert_eq!(
            hub.settings_imap_connect_failed("denied"),
            "IMAP connect failed: denied"
        );
    }

    #[test]
    fn english_imap_login_error_names_the_failure() {
        let hub = english_hub();
        assert_eq!(
            hub.settings_imap_login_failed("denied"),
            "IMAP login failed: denied"
        );
    }

    #[test]
    fn english_imap_select_error_names_the_failure() {
        let hub = english_hub();
        assert_eq!(
            hub.settings_imap_select_failed("denied"),
            "IMAP SELECT failed: denied"
        );
    }

    #[test]
    fn english_imap_search_error_names_the_failure() {
        let hub = english_hub();
        assert_eq!(
            hub.settings_imap_search_failed("denied"),
            "IMAP SEARCH failed: denied"
        );
    }

    #[test]
    fn english_imap_fetch_error_names_the_failure() {
        let hub = english_hub();
        assert_eq!(
            hub.settings_imap_fetch_failed("denied"),
            "IMAP FETCH failed: denied"
        );
    }

    #[test]
    fn english_imap_body_fetch_error_names_the_failure() {
        let hub = english_hub();
        assert_eq!(
            hub.settings_imap_body_fetch_failed("denied"),
            "IMAP body FETCH failed: denied"
        );
    }

    #[test]
    fn english_carddav_http_client_error_names_the_failure() {
        let hub = english_hub();
        assert_eq!(
            hub.settings_carddav_http_client_failed("denied"),
            "CardDAV HTTP client: denied"
        );
    }

    #[test]
    fn english_carddav_report_error_names_the_failure() {
        let hub = english_hub();
        assert_eq!(
            hub.settings_carddav_report_failed("denied"),
            "CardDAV REPORT failed: denied"
        );
    }

    #[test]
    fn english_carddav_report_status_keeps_the_code() {
        let hub = english_hub();
        assert_eq!(
            hub.settings_carddav_report_http_status("401"),
            "CardDAV REPORT HTTP 401"
        );
    }

    #[test]
    fn english_carddav_report_body_error_names_the_failure() {
        let hub = english_hub();
        assert_eq!(
            hub.settings_carddav_report_body_failed("denied"),
            "CardDAV REPORT body: denied"
        );
    }

    #[test]
    fn english_keyring_write_error_names_the_failure() {
        let hub = english_hub();
        assert_eq!(
            hub.settings_keyring_write_failed("denied"),
            "keyring write failed: denied"
        );
    }

    #[test]
    fn english_keyring_delete_error_names_the_failure() {
        let hub = english_hub();
        assert_eq!(
            hub.settings_keyring_delete_failed("denied"),
            "keyring delete failed: denied"
        );
    }

    #[test]
    fn english_mail_google_token_missing_names_the_failure() {
        let hub = english_hub();
        assert_eq!(
            hub.settings_mail_google_token_missing(),
            "missing Google access token"
        );
    }

    #[test]
    fn english_mail_graph_token_missing_names_the_failure() {
        let hub = english_hub();
        assert_eq!(
            hub.settings_mail_graph_token_missing(),
            "missing Graph access token"
        );
    }

    #[test]
    fn english_carddav_password_missing_names_the_account() {
        let hub = english_hub();
        assert_eq!(
            hub.settings_carddav_password_missing(),
            "missing CardDAV password in secret store"
        );
    }

    #[test]
    fn english_imap_password_missing_names_the_account() {
        let hub = english_hub();
        assert_eq!(
            hub.settings_imap_password_missing(),
            "missing IMAP password in secret store"
        );
    }

    #[test]
    fn english_config_dir_error_names_the_failure() {
        let hub = english_hub();
        assert_eq!(
            hub.settings_config_dir_failed("denied"),
            "create config dir failed: denied"
        );
    }

    #[test]
    fn english_config_serialize_error_names_the_failure() {
        let hub = english_hub();
        assert_eq!(
            hub.settings_config_serialize_failed("denied"),
            "serialize config failed: denied"
        );
    }

    #[test]
    fn english_config_write_error_names_the_path() {
        let hub = english_hub();
        assert_eq!(
            hub.settings_config_write_failed("/tmp/c.toml", "denied"),
            "write config /tmp/c.toml failed: denied"
        );
    }

    #[test]
    fn english_delete_conversations_error_names_the_failure() {
        let hub = english_hub();
        assert_eq!(
            hub.settings_delete_conversations_failed("denied"),
            "delete conversations failed: denied"
        );
    }

    #[test]
    fn english_delete_event_error_names_the_failure() {
        let hub = english_hub();
        assert_eq!(
            hub.settings_delete_event_failed("denied"),
            "delete event failed: denied"
        );
    }

    #[test]
    fn english_delete_event_search_error_names_the_failure() {
        let hub = english_hub();
        assert_eq!(
            hub.settings_delete_event_search_failed("denied"),
            "delete event search failed: denied"
        );
    }

    #[test]
    fn english_prepare_range_error_names_the_failure() {
        let hub = english_hub();
        assert_eq!(
            hub.settings_prepare_range_failed("denied"),
            "prepare range query failed: denied"
        );
    }

    #[test]
    fn english_query_range_error_names_the_failure() {
        let hub = english_hub();
        assert_eq!(
            hub.settings_query_range_failed("denied"),
            "query range failed: denied"
        );
    }

    #[test]
    fn english_row_decode_error_names_the_failure() {
        let hub = english_hub();
        assert_eq!(
            hub.settings_row_decode_failed("denied"),
            "row decode failed: denied"
        );
    }

    #[test]
    fn english_serialize_accounts_error_names_the_failure() {
        let hub = english_hub();
        assert_eq!(
            hub.settings_serialize_accounts_failed("denied"),
            "serialize accounts failed: denied"
        );
    }

    #[test]
    fn english_serialize_links_error_names_the_failure() {
        let hub = english_hub();
        assert_eq!(
            hub.settings_serialize_links_failed("denied"),
            "serialize links failed: denied"
        );
    }

    #[test]
    fn english_serialize_source_ids_error_names_the_failure() {
        let hub = english_hub();
        assert_eq!(
            hub.settings_serialize_source_ids_failed("denied"),
            "serialize source_ids failed: denied"
        );
    }

    #[test]
    fn english_serialize_rsvp_error_names_the_failure() {
        let hub = english_hub();
        assert_eq!(
            hub.settings_serialize_rsvp_failed("denied"),
            "serialize rsvp failed: denied"
        );
    }

    #[test]
    fn english_upsert_event_error_names_the_failure() {
        let hub = english_hub();
        assert_eq!(
            hub.settings_upsert_event_failed("denied"),
            "upsert event failed: denied"
        );
    }

    #[test]
    fn english_delete_stale_fts_error_names_the_failure() {
        let hub = english_hub();
        assert_eq!(
            hub.settings_delete_stale_fts_failed("denied"),
            "delete stale fts row failed: denied"
        );
    }

    #[test]
    fn english_insert_fts_error_names_the_failure() {
        let hub = english_hub();
        assert_eq!(
            hub.settings_insert_fts_failed("denied"),
            "insert fts row failed: denied"
        );
    }

    #[test]
    fn english_xdg_dirs_missing_names_the_failure() {
        let hub = english_hub();
        assert_eq!(
            hub.settings_xdg_dirs_missing(),
            "unable to resolve XDG project directories"
        );
    }

    #[test]
    fn english_parse_config_error_names_the_path() {
        let hub = english_hub();
        assert_eq!(
            hub.settings_parse_config_failed("/tmp/c.toml", "denied"),
            "parse config /tmp/c.toml failed: denied"
        );
    }

    #[test]
    fn english_read_config_error_names_the_path() {
        let hub = english_hub();
        assert_eq!(
            hub.settings_read_config_failed("/tmp/c.toml", "denied"),
            "read config /tmp/c.toml failed: denied"
        );
    }

    #[test]
    fn english_db_dir_error_names_the_failure() {
        let hub = english_hub();
        assert_eq!(
            hub.settings_db_dir_failed("denied"),
            "create db dir failed: denied"
        );
    }

    #[test]
    fn english_sqlite_open_error_names_the_failure() {
        let hub = english_hub();
        assert_eq!(
            hub.settings_sqlite_open_failed("denied"),
            "open sqlite failed: denied"
        );
    }

    #[test]
    fn english_sqlite_memory_open_error_names_the_failure() {
        let hub = english_hub();
        assert_eq!(
            hub.settings_sqlite_memory_open_failed("denied"),
            "open in-memory sqlite failed: denied"
        );
    }

    #[test]
    fn english_schema_init_error_names_the_failure() {
        let hub = english_hub();
        assert_eq!(
            hub.settings_schema_init_failed("denied"),
            "init schema failed: denied"
        );
    }

    #[test]
    fn english_pragma_table_info_error_names_the_failure() {
        let hub = english_hub();
        assert_eq!(
            hub.settings_pragma_table_info_failed("denied"),
            "pragma table_info failed: denied"
        );
    }

    #[test]
    fn english_query_table_info_error_names_the_failure() {
        let hub = english_hub();
        assert_eq!(
            hub.settings_query_table_info_failed("denied"),
            "query table_info failed: denied"
        );
    }

    #[test]
    fn english_collect_table_info_error_names_the_failure() {
        let hub = english_hub();
        assert_eq!(
            hub.settings_collect_table_info_failed("denied"),
            "collect table_info failed: denied"
        );
    }

    #[test]
    fn english_migrate_column_error_names_the_column() {
        let hub = english_hub();
        assert_eq!(
            hub.settings_migrate_column_failed("etag", "denied"),
            "migrate column etag failed: denied"
        );
    }

    #[test]
    fn english_migrate_conversations_error_names_the_failure() {
        let hub = english_hub();
        assert_eq!(
            hub.settings_migrate_conversations_failed("denied"),
            "migrate conversations failed: denied"
        );
    }

    #[test]
    fn english_channels_not_stored_names_the_limit() {
        let hub = english_hub();
        assert_eq!(
            hub.settings_channels_not_stored(),
            "channels and meeting chats are not stored"
        );
    }

    #[test]
    fn english_upsert_conversation_error_names_the_failure() {
        let hub = english_hub();
        assert_eq!(
            hub.settings_upsert_conversation_failed("denied"),
            "upsert conversation failed: denied"
        );
    }

    #[test]
    fn english_prepare_conversation_list_error_names_the_failure() {
        let hub = english_hub();
        assert_eq!(
            hub.settings_prepare_conversation_list_failed("denied"),
            "prepare conversation list failed: denied"
        );
    }

    #[test]
    fn english_query_conversations_error_names_the_failure() {
        let hub = english_hub();
        assert_eq!(
            hub.settings_query_conversations_failed("denied"),
            "query conversations failed: denied"
        );
    }

    #[test]
    fn english_prepare_fts_search_error_names_the_failure() {
        let hub = english_hub();
        assert_eq!(
            hub.settings_prepare_fts_search_failed("denied"),
            "prepare fts search failed: denied"
        );
    }

    #[test]
    fn english_fts_search_error_names_the_failure() {
        let hub = english_hub();
        assert_eq!(
            hub.settings_fts_search_failed("denied"),
            "fts search failed: denied"
        );
    }

    #[test]
    fn english_create_draft_error_names_the_failure() {
        let hub = english_hub();
        assert_eq!(
            hub.settings_create_draft_proposal_failed("denied"),
            "create DraftProposal failed: denied"
        );
    }

    #[test]
    fn german_create_draft_proposal_error_names_the_failure() {
        let store = SqliteHubStore::open_in_memory().expect("store");
        let mut hub = HubController::boot(HubConfig::default(), Box::new(store)).expect("boot");
        hub.resolve_interface_language("de");
        assert_eq!(
            hub.settings_create_draft_proposal_failed("denied"),
            "DraftProposal erstellen fehlgeschlagen: denied"
        );
    }

    #[test]
    fn english_prepare_draft_list_error_names_the_failure() {
        let hub = english_hub();
        assert_eq!(
            hub.settings_prepare_draft_proposal_list_failed("denied"),
            "prepare DraftProposal list failed: denied"
        );
    }

    #[test]
    fn german_prepare_draft_proposal_list_error_names_the_failure() {
        let store = SqliteHubStore::open_in_memory().expect("store");
        let mut hub = HubController::boot(HubConfig::default(), Box::new(store)).expect("boot");
        hub.resolve_interface_language("de");
        assert_eq!(
            hub.settings_prepare_draft_proposal_list_failed("denied"),
            "DraftProposal-Liste vorbereiten fehlgeschlagen: denied"
        );
    }

    #[test]
    fn english_query_drafts_error_names_the_failure() {
        let hub = english_hub();
        assert_eq!(
            hub.settings_query_draft_proposals_failed("denied"),
            "query DraftProposals failed: denied"
        );
    }

    #[test]
    fn german_query_draft_proposals_error_names_the_failure() {
        let store = SqliteHubStore::open_in_memory().expect("store");
        let mut hub = HubController::boot(HubConfig::default(), Box::new(store)).expect("boot");
        hub.resolve_interface_language("de");
        assert_eq!(
            hub.settings_query_draft_proposals_failed("denied"),
            "DraftProposals abfragen fehlgeschlagen: denied"
        );
    }

    #[test]
    fn english_discard_draft_error_names_the_failure() {
        let hub = english_hub();
        assert_eq!(
            hub.settings_discard_draft_proposal_failed("denied"),
            "discard DraftProposal failed: denied"
        );
    }

    #[test]
    fn german_discard_draft_proposal_error_names_the_failure() {
        let store = SqliteHubStore::open_in_memory().expect("store");
        let mut hub = HubController::boot(HubConfig::default(), Box::new(store)).expect("boot");
        hub.resolve_interface_language("de");
        assert_eq!(
            hub.settings_discard_draft_proposal_failed("denied"),
            "DraftProposal verwerfen fehlgeschlagen: denied"
        );
    }

    #[test]
    fn english_unknown_draft_kind_names_the_kind() {
        let hub = english_hub();
        assert_eq!(
            hub.settings_unknown_draft_proposal_kind("Nope"),
            "unknown DraftProposal kind Nope"
        );
    }

    #[test]
    fn german_unknown_draft_proposal_kind_names_the_kind() {
        let store = SqliteHubStore::open_in_memory().expect("store");
        let mut hub = HubController::boot(HubConfig::default(), Box::new(store)).expect("boot");
        hub.resolve_interface_language("de");
        assert_eq!(
            hub.settings_unknown_draft_proposal_kind("Nope"),
            "Unbekannte DraftProposal-Art Nope"
        );
    }

    #[test]
    fn english_unknown_context_names_the_value() {
        let hub = english_hub();
        assert_eq!(
            hub.settings_unknown_stored_context("Nope"),
            "unknown context Nope"
        );
    }

    #[test]
    fn english_unknown_conversation_kind_names_the_kind() {
        let hub = english_hub();
        assert_eq!(
            hub.settings_unknown_conversation_kind("Nope"),
            "unknown conversation kind Nope"
        );
    }

    #[test]
    fn english_matrix_session_offline_names_the_session() {
        let hub = english_hub();
        assert_eq!(
            hub.settings_matrix_session_offline(),
            "Matrix Session offline"
        );
    }

    #[test]
    fn english_matrix_mxid_error_names_the_failure() {
        let hub = english_hub();
        assert_eq!(
            hub.settings_matrix_mxid_failed("denied"),
            "matrix MXID: denied"
        );
    }

    #[test]
    fn english_matrix_client_lock_names_the_failure() {
        let hub = english_hub();
        assert_eq!(hub.settings_matrix_client_lock(), "matrix client lock");
    }

    #[test]
    fn english_matrix_client_error_names_the_failure() {
        let hub = english_hub();
        assert_eq!(
            hub.settings_matrix_client_failed("denied"),
            "matrix client: denied"
        );
    }

    #[test]
    fn english_matrix_homeserver_url_error_names_the_failure() {
        let hub = english_hub();
        assert_eq!(
            hub.settings_matrix_homeserver_url_failed("denied"),
            "matrix homeserver URL: denied"
        );
    }

    #[test]
    fn english_matrix_mark_read_error_names_the_failure() {
        let hub = english_hub();
        assert_eq!(
            hub.settings_matrix_mark_read_failed("denied"),
            "matrix mark_read: denied"
        );
    }

    #[test]
    fn english_matrix_messages_error_names_the_failure() {
        let hub = english_hub();
        assert_eq!(
            hub.settings_matrix_messages_failed("denied"),
            "matrix messages: denied"
        );
    }

    #[test]
    fn english_matrix_ping_error_names_the_failure() {
        let hub = english_hub();
        assert_eq!(hub.settings_matrix_ping_failed(), "matrix ping failed");
    }

    #[test]
    fn english_matrix_restore_error_names_the_failure() {
        let hub = english_hub();
        assert_eq!(
            hub.settings_matrix_restore_session_failed("denied"),
            "matrix restore_session: denied"
        );
    }

    #[test]
    fn english_matrix_room_id_error_names_the_failure() {
        let hub = english_hub();
        assert_eq!(
            hub.settings_matrix_room_id_failed("denied"),
            "matrix room id: denied"
        );
    }

    #[test]
    fn english_matrix_room_not_joined_names_the_room() {
        let hub = english_hub();
        assert_eq!(
            hub.settings_matrix_room_not_joined(),
            "matrix room not joined"
        );
    }

    #[test]
    fn english_matrix_send_error_names_the_failure() {
        let hub = english_hub();
        assert_eq!(
            hub.settings_matrix_send_failed("denied"),
            "matrix send: denied"
        );
    }

    #[test]
    fn english_matrix_whoami_error_names_the_failure() {
        let hub = english_hub();
        assert_eq!(
            hub.settings_matrix_whoami_failed("denied"),
            "matrix whoami: denied"
        );
    }

    #[test]
    fn english_slack_session_offline_names_the_session() {
        let hub = english_hub();
        assert_eq!(
            hub.settings_slack_session_offline(),
            "Slack Session offline"
        );
    }

    #[test]
    fn english_slack_oauth_http_status_keeps_the_body() {
        let hub = english_hub();
        assert_eq!(
            hub.settings_slack_oauth_http_status("401", "nope"),
            "slack oauth HTTP 401: nope"
        );
    }

    #[test]
    fn english_slack_oauth_body_error_names_the_failure() {
        let hub = english_hub();
        assert_eq!(
            hub.settings_slack_oauth_body_failed("denied"),
            "slack oauth body: denied"
        );
    }

    #[test]
    fn english_slack_oauth_client_error_names_the_failure() {
        let hub = english_hub();
        assert_eq!(
            hub.settings_slack_oauth_client_failed("denied"),
            "slack oauth client: denied"
        );
    }

    #[test]
    fn english_slack_oauth_exchange_error_names_the_failure() {
        let hub = english_hub();
        assert_eq!(
            hub.settings_slack_oauth_exchange_failed("denied"),
            "slack oauth exchange: denied"
        );
    }

    #[test]
    fn english_slack_oauth_json_error_names_the_failure() {
        let hub = english_hub();
        assert_eq!(
            hub.settings_slack_oauth_json_failed("denied"),
            "slack oauth json: denied"
        );
    }

    #[test]
    fn english_slack_oauth_token_missing_names_the_gap() {
        let hub = english_hub();
        assert_eq!(
            hub.settings_slack_oauth_token_missing(),
            "slack oauth missing access_token"
        );
    }

    #[test]
    fn english_slack_oauth_user_missing_names_the_gap() {
        let hub = english_hub();
        assert_eq!(
            hub.settings_slack_oauth_user_missing(),
            "slack oauth missing authed_user"
        );
    }

    #[test]
    fn english_slack_oauth_team_missing_names_the_gap() {
        let hub = english_hub();
        assert_eq!(
            hub.settings_slack_oauth_team_missing(),
            "slack oauth missing team"
        );
    }

    #[test]
    fn english_slack_oauth_access_failed_names_the_failure() {
        let hub = english_hub();
        assert_eq!(
            hub.settings_slack_oauth_access_failed(),
            "oauth.v2.access failed"
        );
    }

    #[test]
    fn english_slack_method_body_error_names_the_failure() {
        let hub = english_hub();
        assert_eq!(
            hub.settings_slack_method_body_failed("/room", "denied"),
            "slack /room body: denied"
        );
    }

    #[test]
    fn english_slack_method_json_error_names_the_failure() {
        let hub = english_hub();
        assert_eq!(
            hub.settings_slack_method_json_failed("/room", "denied"),
            "slack /room json: denied"
        );
    }

    #[test]
    fn english_slack_method_http_status_keeps_the_body() {
        let hub = english_hub();
        assert_eq!(
            hub.settings_slack_method_http_status("/room", "401", "nope"),
            "slack /room HTTP 401: nope"
        );
    }

    #[test]
    fn english_slack_method_error_names_the_failure() {
        let hub = english_hub();
        assert_eq!(
            hub.settings_slack_method_failed("/room", "denied"),
            "slack /room: denied"
        );
    }

    #[test]
    fn english_slack_list_failed_names_the_failure() {
        let hub = english_hub();
        assert_eq!(
            hub.settings_slack_list_failed(),
            "conversations.list failed"
        );
    }

    #[test]
    fn english_slack_history_failed_names_the_failure() {
        let hub = english_hub();
        assert_eq!(
            hub.settings_slack_history_failed(),
            "conversations.history failed"
        );
    }

    #[test]
    fn english_slack_post_failed_names_the_failure() {
        let hub = english_hub();
        assert_eq!(hub.settings_slack_post_failed(), "chat.postMessage failed");
    }

    #[test]
    fn english_slack_mark_failed_names_the_failure() {
        let hub = english_hub();
        assert_eq!(
            hub.settings_slack_mark_failed(),
            "conversations.mark failed"
        );
    }

    #[test]
    fn english_talk_session_offline_names_the_session() {
        let hub = english_hub();
        assert_eq!(hub.settings_talk_session_offline(), "Talk Session offline");
    }

    #[test]
    fn english_talk_get_body_error_names_the_failure() {
        let hub = english_hub();
        assert_eq!(
            hub.settings_talk_get_body_failed("/room", "denied"),
            "talk GET /room body: denied"
        );
    }

    #[test]
    fn english_talk_get_json_error_names_the_failure() {
        let hub = english_hub();
        assert_eq!(
            hub.settings_talk_get_json_failed("/room", "denied"),
            "talk GET /room json: denied"
        );
    }

    #[test]
    fn english_talk_get_http_status_keeps_the_body() {
        let hub = english_hub();
        assert_eq!(
            hub.settings_talk_get_http_status("/room", "401", "nope"),
            "talk GET /room HTTP 401: nope"
        );
    }

    #[test]
    fn english_talk_get_error_names_the_failure() {
        let hub = english_hub();
        assert_eq!(
            hub.settings_talk_get_failed("/room", "denied"),
            "talk GET /room: denied"
        );
    }

    #[test]
    fn english_talk_post_encode_error_names_the_failure() {
        let hub = english_hub();
        assert_eq!(
            hub.settings_talk_post_encode_failed("/room", "denied"),
            "talk POST /room encode: denied"
        );
    }

    #[test]
    fn english_talk_post_body_error_names_the_failure() {
        let hub = english_hub();
        assert_eq!(
            hub.settings_talk_post_body_failed("/room", "denied"),
            "talk POST /room body: denied"
        );
    }

    #[test]
    fn english_talk_post_json_error_names_the_failure() {
        let hub = english_hub();
        assert_eq!(
            hub.settings_talk_post_json_failed("/room", "denied"),
            "talk POST /room json: denied"
        );
    }

    #[test]
    fn english_talk_post_http_status_keeps_the_body() {
        let hub = english_hub();
        assert_eq!(
            hub.settings_talk_post_http_status("/room", "401", "nope"),
            "talk POST /room HTTP 401: nope"
        );
    }

    #[test]
    fn english_talk_post_error_names_the_failure() {
        let hub = english_hub();
        assert_eq!(
            hub.settings_talk_post_failed("/room", "denied"),
            "talk POST /room: denied"
        );
    }

    #[test]
    fn english_talk_history_status_keeps_the_code() {
        let hub = english_hub();
        assert_eq!(
            hub.settings_talk_history_status("401"),
            "talk chat history OCS status 401"
        );
    }

    #[test]
    fn english_talk_mark_status_keeps_the_code() {
        let hub = english_hub();
        assert_eq!(
            hub.settings_talk_mark_status("401"),
            "talk mark-read OCS status 401"
        );
    }

    #[test]
    fn english_talk_room_list_status_keeps_the_code() {
        let hub = english_hub();
        assert_eq!(
            hub.settings_talk_room_list_status("401"),
            "talk room list OCS status 401"
        );
    }

    #[test]
    fn english_talk_send_status_keeps_the_code() {
        let hub = english_hub();
        assert_eq!(
            hub.settings_talk_send_status("401"),
            "talk send OCS status 401"
        );
    }

    #[test]
    fn english_plugin_list_decode_error_names_the_failure() {
        let hub = english_hub();
        assert_eq!(
            hub.settings_plugin_list_decode_failed("denied"),
            "plugin list decode: denied"
        );
    }

    #[test]
    fn english_plugin_messages_decode_error_names_the_failure() {
        let hub = english_hub();
        assert_eq!(
            hub.settings_plugin_messages_decode_failed("denied"),
            "plugin messages decode: denied"
        );
    }

    #[test]
    fn english_plugin_rpc_decode_error_names_the_failure() {
        let hub = english_hub();
        assert_eq!(
            hub.settings_plugin_rpc_decode_failed("denied"),
            "plugin rpc decode: denied"
        );
    }

    #[test]
    fn english_plugin_rpc_eof_names_the_failure() {
        let hub = english_hub();
        assert_eq!(hub.settings_plugin_rpc_eof(), "plugin rpc eof");
    }

    #[test]
    fn english_plugin_rpc_flush_error_names_the_failure() {
        let hub = english_hub();
        assert_eq!(
            hub.settings_plugin_rpc_flush_failed("denied"),
            "plugin rpc flush: denied"
        );
    }

    #[test]
    fn english_plugin_rpc_id_mismatch_names_the_ids() {
        let hub = english_hub();
        assert_eq!(
            hub.settings_plugin_rpc_id_mismatch("7", "9"),
            "plugin rpc id mismatch: expected 7, got 9"
        );
    }

    #[test]
    fn english_plugin_rpc_missing_id_names_the_gap() {
        let hub = english_hub();
        assert_eq!(
            hub.settings_plugin_rpc_missing_id(),
            "plugin rpc missing id"
        );
    }

    #[test]
    fn english_plugin_rpc_missing_result_names_the_gap() {
        let hub = english_hub();
        assert_eq!(
            hub.settings_plugin_rpc_missing_result(),
            "plugin rpc missing result"
        );
    }

    #[test]
    fn english_plugin_rpc_error_names_the_failure() {
        let hub = english_hub();
        assert_eq!(hub.settings_plugin_rpc_error(), "plugin rpc error");
    }

    #[test]
    fn english_plugin_rpc_read_error_names_the_failure() {
        let hub = english_hub();
        assert_eq!(
            hub.settings_plugin_rpc_read_failed("denied"),
            "plugin rpc read: denied"
        );
    }

    #[test]
    fn english_plugin_rpc_write_error_names_the_failure() {
        let hub = english_hub();
        assert_eq!(
            hub.settings_plugin_rpc_write_failed("denied"),
            "plugin rpc write: denied"
        );
    }

    #[test]
    fn english_plugin_spawn_error_names_the_command() {
        let hub = english_hub();
        assert_eq!(
            hub.settings_plugin_spawn_failed("/tmp/stage", "denied"),
            "plugin spawn '/tmp/stage': denied"
        );
    }

    #[test]
    fn english_plugin_spawn_stdin_missing_names_the_gap() {
        let hub = english_hub();
        assert_eq!(
            hub.settings_plugin_spawn_stdin_missing(),
            "plugin spawn missing stdin"
        );
    }

    #[test]
    fn english_plugin_spawn_stdout_missing_names_the_gap() {
        let hub = english_hub();
        assert_eq!(
            hub.settings_plugin_spawn_stdout_missing(),
            "plugin spawn missing stdout"
        );
    }

    #[test]
    fn english_ollama_chat_body_error_names_the_failure() {
        let hub = english_hub();
        assert_eq!(
            hub.settings_ollama_chat_body_failed("denied"),
            "ollama chat body: denied"
        );
    }

    #[test]
    fn english_ollama_chat_json_error_names_the_failure() {
        let hub = english_hub();
        assert_eq!(
            hub.settings_ollama_chat_json_failed("denied"),
            "ollama chat json: denied"
        );
    }

    #[test]
    fn english_ollama_chat_http_status_keeps_the_body() {
        let hub = english_hub();
        assert_eq!(
            hub.settings_ollama_chat_http_status("401", "nope"),
            "ollama chat HTTP 401: nope"
        );
    }

    #[test]
    fn english_ollama_chat_error_names_the_failure() {
        let hub = english_hub();
        assert_eq!(
            hub.settings_ollama_chat_failed("denied"),
            "ollama chat: denied"
        );
    }

    #[test]
    fn english_cdp_json_list_error_names_the_failure() {
        let hub = english_hub();
        assert_eq!(
            hub.settings_cdp_json_list_failed("denied"),
            "CDP /json/list JSON is invalid: denied"
        );
    }

    #[test]
    fn english_cdp_error_object_names_the_failure() {
        let hub = english_hub();
        assert_eq!(hub.settings_cdp_error_object("denied"), "CDP error: denied");
    }

    #[test]
    fn english_cdp_http_read_error_names_the_failure() {
        let hub = english_hub();
        assert_eq!(
            hub.settings_cdp_http_read_failed("denied"),
            "Could not read the CDP HTTP response: denied"
        );
    }

    #[test]
    fn english_cdp_http_headers_incomplete_names_the_failure() {
        let hub = english_hub();
        assert_eq!(
            hub.settings_cdp_http_headers_incomplete(),
            "CDP HTTP response is incomplete (header end is missing)"
        );
    }

    #[test]
    fn english_cdp_http_body_error_names_the_failure() {
        let hub = english_hub();
        assert_eq!(
            hub.settings_cdp_http_body_failed("denied"),
            "Could not read the CDP HTTP body: denied"
        );
    }

    #[test]
    fn english_cdp_http_request_error_names_the_failure() {
        let hub = english_hub();
        assert_eq!(
            hub.settings_cdp_http_request_failed("denied"),
            "CDP HTTP request failed: denied"
        );
    }

    #[test]
    fn english_cdp_http_connect_error_names_the_failure() {
        let hub = english_hub();
        assert_eq!(
            hub.settings_cdp_http_connect_failed("denied"),
            "CDP HTTP connection failed: denied"
        );
    }

    #[test]
    fn english_cdp_json_error_names_the_failure() {
        let hub = english_hub();
        assert_eq!(
            hub.settings_cdp_json_failed("denied"),
            "CDP JSON response is invalid: denied"
        );
    }

    #[test]
    fn english_cdp_websocket_closed_names_the_failure() {
        let hub = english_hub();
        assert_eq!(
            hub.settings_cdp_websocket_closed(),
            "CDP WebSocket closed before a response"
        );
    }

    #[test]
    fn english_cdp_websocket_connect_error_names_the_failure() {
        let hub = english_hub();
        assert_eq!(
            hub.settings_cdp_websocket_connect_failed("denied"),
            "CDP WebSocket connection failed: denied"
        );
    }

    #[test]
    fn english_cdp_reply_read_error_names_the_failure() {
        let hub = english_hub();
        assert_eq!(
            hub.settings_cdp_reply_read_failed("denied"),
            "Could not read the CDP reply: denied"
        );
    }

    #[test]
    fn english_cdp_command_error_names_the_failure() {
        let hub = english_hub();
        assert_eq!(
            hub.settings_cdp_command_failed("denied"),
            "Could not send the CDP command: denied"
        );
    }

    #[test]
    fn english_cdp_port_read_error_names_the_failure() {
        let hub = english_hub();
        assert_eq!(
            hub.settings_cdp_port_read_failed("denied"),
            "Could not read the CDP port: denied"
        );
    }

    #[test]
    fn english_cdp_port_bind_error_names_the_failure() {
        let hub = english_hub();
        assert_eq!(
            hub.settings_cdp_port_bind_failed("denied"),
            "Could not bind a free CDP port: denied"
        );
    }

    #[test]
    fn english_process_start_error_names_the_program() {
        let hub = english_hub();
        assert_eq!(
            hub.settings_process_start_failed("/tmp/stage", "denied"),
            "Could not start process '/tmp/stage': denied"
        );
    }

    #[test]
    fn english_url_open_error_names_the_failure() {
        let hub = english_hub();
        assert_eq!(
            hub.settings_url_open_failed("denied"),
            "Could not open the URL: denied"
        );
    }

    #[test]
    fn english_stage_mute_without_a_stage_names_the_gap() {
        let hub = english_hub();
        assert_eq!(
            hub.settings_stage_mute_without_stage(),
            "No active MeetingStage to mute"
        );
    }

    #[test]
    fn english_stage_profile_dir_error_names_the_path() {
        let hub = english_hub();
        assert_eq!(
            hub.settings_stage_profile_dir_failed("/tmp/stage", "denied"),
            "Could not create stage profile directory '/tmp/stage': denied"
        );
    }

    #[test]
    fn english_stage_native_call_names_the_limit() {
        let hub = english_hub();
        assert_eq!(
            hub.settings_stage_native_call_unsupported(),
            "SIP/NativeCall is not opened in the embedded MeetingStage yet"
        );
    }

    #[test]
    fn english_stage_chromium_binary_missing_names_the_gap() {
        let hub = english_hub();
        assert_eq!(
            hub.settings_stage_chromium_binary_missing(),
            "No Chromium/Chrome binary found (/usr/bin/chromium, google-chrome)"
        );
    }

    #[test]
    fn english_stage_borrowed_session_names_the_limit() {
        let hub = english_hub();
        assert_eq!(
            hub.settings_stage_borrowed_session_unsupported(),
            "The running Session cannot be shown as a MeetingStage"
        );
    }

    #[test]
    fn english_sip_password_missing_names_the_gap() {
        let hub = english_hub();
        assert_eq!(
            hub.settings_sip_password_missing_runtime(),
            "SIP password is missing"
        );
    }

    #[test]
    fn english_sip_registrar_required_names_the_gap() {
        let hub = english_hub();
        assert_eq!(
            hub.settings_sip_registrar_required_runtime(),
            "SIP registrar and username are required"
        );
    }

    #[test]
    fn english_sip_target_missing_names_the_gap() {
        let hub = english_hub();
        assert_eq!(hub.settings_sip_target_missing(), "SIP target is missing");
    }

    #[test]
    fn english_matrix_encrypted_fallback_names_the_room() {
        let hub = english_hub();
        assert_eq!(
            hub.settings_matrix_encrypted_fallback(),
            "encrypted — open in Element"
        );
    }

    #[test]
    fn english_babelfish_disabled_names_the_gate() {
        let hub = english_hub();
        assert_eq!(hub.settings_babelfish_disabled(), "Babelfish is disabled");
    }

    #[test]
    fn english_babelfish_thread_missing_names_the_gap() {
        let hub = english_hub();
        assert_eq!(
            hub.settings_babelfish_thread_missing(),
            "No open Conversation"
        );
    }

    #[test]
    fn german_babelfish_thread_missing_names_the_conversation() {
        let store = SqliteHubStore::open_in_memory().expect("store");
        let mut hub = HubController::boot(HubConfig::default(), Box::new(store)).expect("boot");
        hub.resolve_interface_language("de");
        assert_eq!(
            hub.settings_babelfish_thread_missing(),
            "Keine offene Conversation"
        );
    }

    #[test]
    fn english_babelfish_event_missing_names_the_gap() {
        let hub = english_hub();
        assert_eq!(hub.settings_babelfish_event_missing(), "No event selected");
    }

    #[test]
    fn english_babelfish_event_account_missing_names_the_gap() {
        let hub = english_hub();
        assert_eq!(
            hub.settings_babelfish_event_account_missing(),
            "Event has no account"
        );
    }

    #[test]
    fn english_cdp_page_target_missing_names_the_gap() {
        let hub = english_hub();
        assert_eq!(
            hub.settings_cdp_page_target_missing(),
            "no CDP page target found"
        );
    }

    #[test]
    fn english_cdp_page_target_pending_names_the_wait() {
        let hub = english_hub();
        assert_eq!(
            hub.settings_cdp_page_target_pending(),
            "CDP has no page target yet"
        );
    }

    #[test]
    fn english_http_client_error_names_the_failure() {
        let hub = english_hub();
        assert_eq!(
            hub.settings_http_client_failed("denied"),
            "Could not initialize the HTTP client: denied"
        );
    }

    #[test]
    fn english_oauth_state_error_names_the_mismatch() {
        let hub = english_hub();
        assert_eq!(
            hub.settings_oauth_state_mismatch(),
            "OAuth state parameter does not match (CSRF protection)"
        );
    }

    #[test]
    fn english_oauth_cancelled_error_names_the_reason() {
        let hub = english_hub();
        assert_eq!(
            hub.settings_oauth_cancelled("access_denied"),
            "Google OAuth was cancelled or failed: access_denied"
        );
    }

    #[test]
    fn english_oauth_callback_url_error_names_the_failure() {
        let hub = english_hub();
        assert_eq!(
            hub.settings_oauth_callback_url_invalid("bad"),
            "OAuth callback URL is invalid: bad"
        );
    }

    #[test]
    fn english_oauth_callback_request_error_names_the_gap() {
        let hub = english_hub();
        assert_eq!(
            hub.settings_oauth_callback_request_invalid(),
            "Invalid OAuth callback HTTP request"
        );
    }

    #[test]
    fn english_oauth_callback_error_names_the_failure() {
        let hub = english_hub();
        assert_eq!(
            hub.settings_oauth_callback_accept_failed("denied"),
            "Could not accept the OAuth callback: denied"
        );
    }

    #[test]
    fn english_google_secret_error_names_the_failure() {
        let hub = english_hub();
        assert_eq!(
            hub.settings_google_secret_serialize_failed("bad"),
            "serialize google secret failed: bad"
        );
    }

    #[test]
    fn english_chromium_profile_error_names_the_partition() {
        let hub = english_hub();
        assert_eq!(
            hub.settings_chromium_profile_open("teams-org-1"),
            "Chromium profile 'teams-org-1' is already open"
        );
    }

    #[test]
    fn english_oauth_loopback_address_error_names_the_failure() {
        let hub = english_hub();
        assert_eq!(
            hub.settings_oauth_loopback_address_failed("denied"),
            "Could not read the loopback port: denied"
        );
    }

    #[test]
    fn english_oauth_loopback_socket_error_names_the_failure() {
        let hub = english_hub();
        assert_eq!(
            hub.settings_oauth_loopback_socket_failed("denied"),
            "Could not set the loopback socket to nonblocking: denied"
        );
    }

    #[test]
    fn english_oauth_loopback_port_error_names_the_failure() {
        let hub = english_hub();
        assert_eq!(
            hub.settings_oauth_loopback_port_failed("denied"),
            "Could not bind the loopback callback port: denied"
        );
    }

    #[test]
    fn english_teams_command_error_names_the_failure() {
        let hub = english_hub();
        assert_eq!(hub.settings_teams_command_failed(), "Teams command failed");
    }

    #[test]
    fn english_teams_call_status_error_names_the_gap() {
        let hub = english_hub();
        assert_eq!(
            hub.settings_teams_call_status_missing(),
            "Teams call status is missing"
        );
    }

    #[test]
    fn english_teams_call_error_names_the_failure() {
        let hub = english_hub();
        assert_eq!(hub.settings_teams_call_failed(), "Teams call failed");
    }

    #[test]
    fn english_teams_presence_error_names_the_gap() {
        let hub = english_hub();
        assert_eq!(
            hub.settings_teams_presence_missing(),
            "Teams presence is missing"
        );
    }

    #[test]
    fn english_teams_page_error_names_the_gap() {
        let hub = english_hub();
        assert_eq!(
            hub.settings_teams_page_not_ready(),
            "Teams page is not ready"
        );
    }

    #[test]
    fn english_teams_profile_directory_error_names_the_path() {
        let hub = english_hub();
        assert_eq!(
            hub.settings_teams_profile_dir_create_failed("/tmp/org", "denied"),
            "Could not create Teams profile directory '/tmp/org': denied"
        );
    }

    #[test]
    fn english_teams_binary_error_names_the_gap() {
        let hub = english_hub();
        assert_eq!(
            hub.settings_teams_binary_missing(),
            "No Chromium/Chrome binary found for the Teams session"
        );
    }

    #[test]
    fn english_teams_browser_target_error_names_the_gap() {
        let hub = english_hub();
        assert_eq!(
            hub.settings_teams_browser_target_missing(),
            "No active Teams browser target found"
        );
    }

    #[test]
    fn english_shown_message_turns_the_german_teams_target_sentence_into_the_catalog() {
        let hub = english_hub();
        assert_eq!(
            hub.settings_shown_message("Kein aktives Teams-Browser-Target gefunden"),
            "No active Teams browser target found"
        );
    }

    #[test]
    fn english_visible_failure_hides_the_german_missing_teams_session_sentence() {
        let hub = english_hub();
        assert_eq!(
            hub.visible_failure("Keine laufende Teams-Session für acc-1"),
            "Error: No running Teams Session for acc-1"
        );
    }

    #[test]
    fn english_event_readonly_error_names_the_block() {
        let hub = english_hub();
        assert_eq!(
            hub.settings_event_readonly(),
            "Event is read-only and cannot be modified"
        );
    }

    #[test]
    fn english_event_lookup_error_names_the_event() {
        let hub = english_hub();
        assert_eq!(hub.settings_event_missing("evt-1"), "event evt-1 not found");
    }

    #[test]
    fn english_teams_session_error_names_the_gap() {
        let hub = english_hub();
        assert_eq!(hub.settings_teams_session_missing(), "No Teams session");
    }

    #[test]
    fn english_teams_account_lookup_error_names_the_gap() {
        let hub = english_hub();
        assert_eq!(
            hub.settings_teams_account_missing(),
            "Teams account not found"
        );
    }

    #[test]
    fn english_dial_target_error_names_the_gap() {
        let hub = english_hub();
        assert_eq!(hub.settings_dial_target_missing(), "Dial target is missing");
    }

    #[test]
    fn english_call_provider_error_names_the_account() {
        let hub = english_hub();
        assert_eq!(
            hub.settings_call_provider_missing(),
            "No call provider for this account"
        );
    }

    #[test]
    fn english_sip_endpoint_lookup_error_names_the_gap() {
        let hub = english_hub();
        assert_eq!(
            hub.settings_sip_endpoint_missing(),
            "SIP endpoint not found"
        );
    }

    #[test]
    fn english_sip_call_error_names_the_blocked_endpoint() {
        let hub = english_hub();
        assert_eq!(
            hub.settings_sip_call_unavailable(),
            "SIP call is not possible (endpoint offline or media busy)"
        );
    }

    #[test]
    fn english_place_call_error_names_the_chat_kind() {
        let hub = english_hub();
        assert_eq!(
            hub.settings_call_only_teams_org_direct(),
            "Calling works only in a 1:1 or group chat of a Teams Org account"
        );
    }

    #[test]
    fn english_chat_provider_error_names_the_account() {
        let hub = english_hub();
        assert_eq!(
            hub.settings_chat_provider_missing(),
            "No chat provider for this account"
        );
    }

    #[test]
    fn english_hub_backup_aes_error_names_the_failure() {
        let hub = english_hub();
        assert_eq!(
            hub.settings_hub_backup_aes_failed("bad"),
            "AES-256-GCM failed: bad"
        );
    }

    #[test]
    fn english_tray_answer_error_names_the_missing_call() {
        let hub = english_hub();
        assert_eq!(hub.settings_no_call_to_answer(), "No call to answer");
        assert_eq!(
            hub.settings_conversation_missing(),
            "Conversation not found"
        );
        assert_eq!(
            hub.settings_session_not_on_teams_client(),
            "Session is not on the Teams client"
        );
    }

    #[test]
    fn english_hotkey_surface_error_names_the_missing_surface() {
        let hub = english_hub();
        assert_eq!(
            hub.settings_hotkey_surface_missing(),
            "No hotkey surface is bound"
        );
    }

    #[test]
    fn english_hub_backup_aes_key_error_names_the_failure() {
        let hub = english_hub();
        assert_eq!(
            hub.settings_hub_backup_aes_key_failed("bad"),
            "AES-256-GCM key failed: bad"
        );
    }

    #[test]
    fn english_hub_backup_argon_error_names_the_failure() {
        let hub = english_hub();
        assert_eq!(
            hub.settings_hub_backup_argon_failed("bad"),
            "Argon2id failed: bad"
        );
    }

    #[test]
    fn english_hub_backup_argon_params_error_names_the_failure() {
        let hub = english_hub();
        assert_eq!(
            hub.settings_hub_backup_argon_params_failed("bad"),
            "Argon2id parameters failed: bad"
        );
    }

    #[test]
    fn english_teams_profile_entry_error_names_the_failure() {
        let hub = english_hub();
        assert_eq!(
            hub.settings_hub_backup_profile_entry_failed("denied"),
            "Could not read the Teams profile: denied"
        );
    }

    #[test]
    fn english_teams_profile_read_error_names_the_profile() {
        let hub = english_hub();
        assert_eq!(
            hub.settings_hub_backup_profile_read_failed("org/Local State", "denied"),
            "Could not read Teams profile 'org/Local State': denied"
        );
    }

    #[test]
    fn english_teams_profile_write_error_names_the_profile() {
        let hub = english_hub();
        assert_eq!(
            hub.settings_hub_backup_profile_write_failed("org/Local State", "denied"),
            "Could not write Teams profile 'org/Local State': denied"
        );
    }

    #[test]
    fn english_teams_profile_create_error_names_the_profile() {
        let hub = english_hub();
        assert_eq!(
            hub.settings_hub_backup_profile_create_failed("org", "denied"),
            "Could not create Teams profile 'org': denied"
        );
    }

    #[test]
    fn english_teams_profile_replace_error_names_the_profile() {
        let hub = english_hub();
        assert_eq!(
            hub.settings_hub_backup_profile_replace_failed("org", "denied"),
            "Could not replace Teams profile 'org': denied"
        );
    }

    #[test]
    fn english_teams_profile_remove_error_names_the_profile() {
        let hub = english_hub();
        assert_eq!(
            hub.settings_hub_backup_profile_remove_failed("org", "denied"),
            "Could not remove Teams profile 'org': denied"
        );
    }

    #[test]
    fn english_hub_backup_read_error_names_the_backup() {
        let hub = english_hub();
        assert_eq!(
            hub.settings_hub_backup_read_failed("morning.xbabel", "denied"),
            "Could not read HubBackup 'morning.xbabel': denied"
        );
    }

    #[test]
    fn english_hub_backup_copy_error_names_the_backup() {
        let hub = english_hub();
        assert_eq!(
            hub.settings_hub_backup_copy_failed("morning.xbabel", "denied"),
            "Could not copy HubBackup 'morning.xbabel': denied"
        );
    }

    #[test]
    fn english_hub_backup_destination_error_names_the_create_failure() {
        let hub = english_hub();
        assert_eq!(
            hub.settings_hub_backup_destination_create_failed("denied"),
            "Could not create the destination directory: denied"
        );
    }

    #[test]
    fn english_hub_backup_delete_error_names_the_backup() {
        let hub = english_hub();
        assert_eq!(
            hub.settings_hub_backup_delete_failed("morning.xbabel", "denied"),
            "Could not delete HubBackup 'morning.xbabel': denied"
        );
    }

    #[test]
    fn english_hub_backup_payload_error_names_the_failure() {
        let hub = english_hub();
        assert_eq!(
            hub.settings_hub_backup_payload_failed("bad"),
            "Could not build the HubBackup payload: bad"
        );
    }

    #[test]
    fn english_hub_backup_serialize_error_names_the_failure() {
        let hub = english_hub();
        assert_eq!(
            hub.settings_hub_backup_serialize_failed("bad"),
            "Could not serialize the Hub configuration: bad"
        );
    }

    #[test]
    fn english_hub_backup_write_error_names_the_backup() {
        let hub = english_hub();
        assert_eq!(
            hub.settings_hub_backup_write_failed("morning", "denied"),
            "Could not write HubBackup 'morning': denied"
        );
    }

    #[test]
    fn english_hub_backup_directory_error_names_the_create_failure() {
        let hub = english_hub();
        assert_eq!(
            hub.settings_hub_backup_directory_create_failed("denied"),
            "Could not create the HubBackup directory: denied"
        );
    }

    #[test]
    fn english_hub_backup_missing_error_names_the_backup() {
        let hub = english_hub();
        assert_eq!(
            hub.settings_hub_backup_missing("morning"),
            "HubBackup 'morning' is missing"
        );
    }

    #[test]
    fn english_hub_backup_exists_error_names_the_backup() {
        let hub = english_hub();
        assert_eq!(
            hub.settings_hub_backup_exists("morning"),
            "HubBackup 'morning' already exists"
        );
    }

    #[test]
    fn english_unknown_source_error_names_the_source() {
        let hub = english_hub();
        assert_eq!(hub.settings_unknown_source("src-1"), "unknown source src-1");
    }

    #[test]
    fn english_source_removal_not_armed_error() {
        let hub = english_hub();
        assert_eq!(
            hub.settings_source_removal_not_armed(),
            "no source removal is armed"
        );
    }

    #[test]
    fn german_source_removal_not_armed_error() {
        let mut hub = english_hub();
        hub.resolve_interface_language("de");
        assert_eq!(
            hub.settings_source_removal_not_armed(),
            "Keine Quellen-Trennung vorbereitet"
        );
    }

    #[test]
    fn english_plugin_account_error_names_the_missing_account() {
        let hub = english_hub();
        assert_eq!(
            hub.settings_plugin_account_not_found("src-plugin-1"),
            "Plugin account 'src-plugin-1' not found"
        );
    }

    #[test]
    fn english_talk_account_error_names_the_missing_account() {
        let hub = english_hub();
        assert_eq!(
            hub.settings_talk_account_not_found("src-talk-1"),
            "Talk account 'src-talk-1' not found"
        );
    }

    #[test]
    fn english_slack_account_error_names_the_missing_account() {
        let hub = english_hub();
        assert_eq!(
            hub.settings_slack_account_not_found("src-slack-1"),
            "Slack account 'src-slack-1' not found"
        );
    }

    #[test]
    fn english_matrix_account_error_names_the_missing_account() {
        let hub = english_hub();
        assert_eq!(
            hub.settings_matrix_account_not_found("src-matrix-1"),
            "Matrix account 'src-matrix-1' not found"
        );
    }

    #[test]
    fn english_sip_password_error_names_the_secret_store() {
        let hub = english_hub();
        assert_eq!(
            hub.settings_sip_password_missing(),
            "SIP password is missing from the SecretStore"
        );
    }

    #[test]
    fn english_sip_endpoint_error_names_the_missing_endpoint() {
        let hub = english_hub();
        assert_eq!(
            hub.settings_sip_endpoint_not_found("sip-ep-1"),
            "SIP endpoint 'sip-ep-1' not found"
        );
    }

    #[test]
    fn english_teams_calendar_name_uses_calendar() {
        let hub = english_hub();
        assert_eq!(hub.settings_teams_calendar_name("Work"), "Work Calendar");
    }

    #[test]
    fn english_hub_backup_profile_error_rejects_an_invalid_path() {
        let hub = english_hub();
        assert_eq!(
            hub.settings_hub_backup_profile_path_invalid(),
            "Teams profile path is invalid"
        );
    }

    #[test]
    fn english_hub_backup_profile_error_names_a_damaged_profile() {
        let hub = english_hub();
        assert_eq!(
            hub.settings_hub_backup_profile_damaged(),
            "Teams profile in the HubBackup is damaged"
        );
    }

    #[test]
    fn english_hub_backup_file_error_rejects_a_foreign_file() {
        let hub = english_hub();
        assert_eq!(
            hub.settings_hub_backup_not_a_file(),
            "File is not a HubBackup"
        );
    }

    #[test]
    fn english_hub_backup_import_error_says_nothing_is_waiting() {
        let hub = english_hub();
        assert_eq!(
            hub.settings_hub_backup_import_not_waiting(),
            "No HubBackup import is waiting for confirmation"
        );
    }

    #[test]
    fn english_hub_backup_directory_error_names_the_missing_directory() {
        let hub = english_hub();
        assert_eq!(
            hub.settings_hub_backup_directory_missing(),
            "No hub directory for HubBackup"
        );
    }

    #[test]
    fn english_hub_backup_passphrase_error_rejects_the_wrong_passphrase() {
        let hub = english_hub();
        assert_eq!(
            hub.settings_hub_backup_passphrase_wrong(),
            "HubBackup passphrase does not match"
        );
    }

    #[test]
    fn english_hub_backup_passphrase_error_rejects_a_mismatch() {
        let hub = english_hub();
        assert_eq!(
            hub.settings_hub_backup_passphrase_mismatch(),
            "HubBackup passphrases do not match"
        );
    }

    #[test]
    fn english_hub_backup_passphrase_error_rejects_an_empty_passphrase() {
        let hub = english_hub();
        assert_eq!(
            hub.settings_hub_backup_passphrase_empty(),
            "HubBackup passphrase is empty"
        );
    }

    #[test]
    fn english_hub_backup_name_error_rejects_an_empty_name() {
        let hub = english_hub();
        assert_eq!(
            hub.settings_hub_backup_name_empty(),
            "HubBackup name is empty"
        );
    }

    #[test]
    fn english_google_client_id_error_names_the_missing_field() {
        let hub = english_hub();
        assert_eq!(
            hub.settings_google_client_id_missing(),
            "Google OAuth client id is missing (enter it in the field or set XBABEL_GOOGLE_CLIENT_ID)"
        );
    }

    #[test]
    fn english_sip_account_line_keeps_the_product_name() {
        let hub = english_hub();
        assert_eq!(hub.settings_sip_account_line("ada"), "SIP · ada");
    }

    #[test]
    fn english_plugin_account_line_keeps_the_product_name() {
        let hub = english_hub();
        assert_eq!(hub.settings_plugin_account_line("ada"), "Plugin · ada");
    }

    #[test]
    fn english_talk_account_line_keeps_the_product_name() {
        let hub = english_hub();
        assert_eq!(hub.settings_talk_account_line("ada"), "Talk · ada");
    }

    #[test]
    fn english_slack_account_line_keeps_the_product_name() {
        let hub = english_hub();
        assert_eq!(hub.settings_slack_account_line("ada"), "Slack · ada");
    }

    #[test]
    fn english_matrix_account_line_keeps_the_product_name() {
        let hub = english_hub();
        assert_eq!(hub.settings_matrix_account_line("ada"), "Matrix · ada");
    }

    #[test]
    fn english_carddav_account_line_keeps_the_product_name() {
        let hub = english_hub();
        assert_eq!(hub.settings_carddav_account_line("ada"), "CardDAV · ada");
    }

    #[test]
    fn english_imap_account_line_keeps_the_product_name() {
        let hub = english_hub();
        assert_eq!(hub.settings_imap_account_line("ada"), "IMAP · ada");
    }

    #[test]
    fn english_babelfish_translation_error_rejects_an_empty_target() {
        let hub = english_hub();
        assert_eq!(
            hub.settings_babelfish_translation_required(),
            "Babelfish translation target must not be empty"
        );
    }

    #[test]
    fn english_babelfish_model_error_rejects_an_empty_model() {
        let hub = english_hub();
        assert_eq!(
            hub.settings_babelfish_model_required(),
            "Babelfish model must not be empty"
        );
    }

    #[test]
    fn english_ollama_url_error_rejects_an_empty_url() {
        let hub = english_hub();
        assert_eq!(
            hub.settings_ollama_url_required(),
            "Ollama base URL must not be empty"
        );
    }

    #[test]
    fn english_jitsi_url_error_rejects_an_empty_url() {
        let hub = english_hub();
        assert_eq!(
            hub.settings_jitsi_url_required(),
            "Jitsi base URL must not be empty"
        );
    }

    #[test]
    fn english_missing_account_error_names_the_account() {
        let hub = english_hub();
        assert_eq!(
            hub.settings_account_not_found("acct-1"),
            "Account 'acct-1' not found"
        );
    }

    #[test]
    fn english_carddav_credentials_error_names_the_required_fields() {
        let hub = english_hub();
        assert_eq!(
            hub.settings_carddav_credentials_required(),
            "CardDAV URL, username, and password are required"
        );
    }

    #[test]
    fn english_plugin_command_error_says_it_is_required() {
        let hub = english_hub();
        assert_eq!(
            hub.settings_plugin_command_required(),
            "Plugin command is required"
        );
    }

    #[test]
    fn english_talk_credentials_error_names_the_required_fields() {
        let hub = english_hub();
        assert_eq!(
            hub.settings_talk_credentials_required(),
            "Talk base URL, username, and app password are required"
        );
    }

    #[test]
    fn english_slack_credentials_error_names_the_required_fields() {
        let hub = english_hub();
        assert_eq!(
            hub.settings_slack_credentials_required(),
            "Slack team_id, user_id, and token are required"
        );
    }

    #[test]
    fn english_imap_credentials_error_names_the_required_fields() {
        let hub = english_hub();
        assert_eq!(
            hub.settings_imap_credentials_required(),
            "IMAP host, username, and password are required"
        );
    }

    #[test]
    fn english_sip_credentials_error_names_the_required_fields() {
        let hub = english_hub();
        assert_eq!(
            hub.settings_sip_credentials_required(),
            "SIP registrar, username, and password are required"
        );
    }

    #[test]
    fn english_password_placeholder_names_an_app_specific_password() {
        let hub = english_hub();
        assert_eq!(hub.settings_password_placeholder(), "App-specific password");
    }

    #[test]
    fn english_username_placeholder_names_apple_id() {
        let hub = english_hub();
        assert_eq!(hub.settings_username_placeholder(), "Apple ID / username");
    }

    #[test]
    fn english_account_name_placeholder_uses_icloud_personal() {
        let hub = english_hub();
        assert_eq!(hub.settings_name_placeholder(), "e.g. iCloud Personal");
    }

    #[test]
    fn english_google_submit_says_start_google_oauth() {
        let store = SqliteHubStore::open_in_memory().expect("store");
        let mut hub = HubController::boot(HubConfig::default(), Box::new(store)).expect("boot");
        hub.resolve_interface_language("en");
        assert_eq!(hub.settings_start_google_oauth(), "Start Google OAuth");
    }

    #[test]
    fn english_ics_submit_says_add_ics_subscription() {
        let store = SqliteHubStore::open_in_memory().expect("store");
        let mut hub = HubController::boot(HubConfig::default(), Box::new(store)).expect("boot");
        hub.resolve_interface_language("en");
        assert_eq!(hub.settings_add_ics(), "Add ICS subscription");
    }

    #[test]
    fn english_caldav_discover_button_says_connect_and_discover() {
        let store = SqliteHubStore::open_in_memory().expect("store");
        let mut hub = HubController::boot(HubConfig::default(), Box::new(store)).expect("boot");
        hub.resolve_interface_language("en");
        assert_eq!(
            hub.settings_discover_calendars(),
            "Connect & discover calendars"
        );
    }

    #[test]
    fn english_chat_plugin_preset_says_chat_plugin() {
        let store = SqliteHubStore::open_in_memory().expect("store");
        let mut hub = HubController::boot(HubConfig::default(), Box::new(store)).expect("boot");
        hub.resolve_interface_language("en");
        assert_eq!(hub.settings_chat_plugin_preset(), "Chat plugin");
    }

    #[test]
    fn english_ics_preset_says_ics_subscription() {
        let store = SqliteHubStore::open_in_memory().expect("store");
        let mut hub = HubController::boot(HubConfig::default(), Box::new(store)).expect("boot");
        hub.resolve_interface_language("en");
        assert_eq!(hub.settings_ics_preset(), "ICS subscription");
    }

    #[test]
    fn english_teams_personal_preset_says_teams_personal() {
        let store = SqliteHubStore::open_in_memory().expect("store");
        let mut hub = HubController::boot(HubConfig::default(), Box::new(store)).expect("boot");
        hub.resolve_interface_language("en");
        assert_eq!(
            hub.teams_account_preset(TeamsAccountKind::Personal),
            "Teams Personal"
        );
    }

    #[test]
    fn english_settings_delete_failed_says_delete_failed() {
        let store = SqliteHubStore::open_in_memory().expect("store");
        let mut hub = HubController::boot(HubConfig::default(), Box::new(store)).expect("boot");
        hub.resolve_interface_language("en");
        assert_eq!(hub.settings_delete_failed("busy"), "Delete failed: busy");
    }

    #[test]
    fn english_settings_says_chat_account_deleted() {
        let store = SqliteHubStore::open_in_memory().expect("store");
        let mut hub = HubController::boot(HubConfig::default(), Box::new(store)).expect("boot");
        hub.resolve_interface_language("en");
        assert_eq!(hub.settings_chat_account_deleted(), "Chat account deleted.");
    }

    #[test]
    fn english_settings_says_account_deleted() {
        let store = SqliteHubStore::open_in_memory().expect("store");
        let mut hub = HubController::boot(HubConfig::default(), Box::new(store)).expect("boot");
        hub.resolve_interface_language("en");
        assert_eq!(hub.settings_account_deleted(), "Account deleted.");
    }

    #[test]
    fn english_onboarding_context_personal_says_context_personal() {
        let store = SqliteHubStore::open_in_memory().expect("store");
        let mut hub = HubController::boot(HubConfig::default(), Box::new(store)).expect("boot");
        hub.resolve_interface_language("en");
        assert_eq!(
            hub.context_choice_label(ContextKind::Personal),
            "Context: Personal"
        );
    }

    #[test]
    fn english_onboarding_context_work_says_context_work() {
        let store = SqliteHubStore::open_in_memory().expect("store");
        let mut hub = HubController::boot(HubConfig::default(), Box::new(store)).expect("boot");
        hub.resolve_interface_language("en");
        assert_eq!(hub.context_choice_label(ContextKind::Work), "Context: Work");
    }

    #[test]
    fn english_babelfish_card_says_local_opt_in() {
        let store = SqliteHubStore::open_in_memory().expect("store");
        let mut hub = HubController::boot(HubConfig::default(), Box::new(store)).expect("boot");
        hub.resolve_interface_language("en");
        assert_eq!(hub.settings_babelfish_card(), "Babelfish (local, opt-in)");
    }

    #[test]
    fn english_hub_settings_card_names_calendars_quiet_hours_and_jitsi() {
        let store = SqliteHubStore::open_in_memory().expect("store");
        let mut hub = HubController::boot(HubConfig::default(), Box::new(store)).expect("boot");
        hub.resolve_interface_language("en");
        assert_eq!(
            hub.settings_hub_card(),
            "Settings (default calendars, quiet hours & Jitsi)"
        );
    }

    #[test]
    fn english_read_only_source_says_read_only() {
        let store = SqliteHubStore::open_in_memory().expect("store");
        let mut hub = HubController::boot(HubConfig::default(), Box::new(store)).expect("boot");
        hub.resolve_interface_language("en");
        assert_eq!(hub.settings_access_label(false), "Read only");
    }

    #[test]
    fn english_writable_source_says_writable() {
        let store = SqliteHubStore::open_in_memory().expect("store");
        let mut hub = HubController::boot(HubConfig::default(), Box::new(store)).expect("boot");
        hub.resolve_interface_language("en");
        assert_eq!(hub.settings_access_label(true), "Writable");
    }

    #[test]
    fn english_settings_names_connected_chat_accounts() {
        let store = SqliteHubStore::open_in_memory().expect("store");
        let mut hub = HubController::boot(HubConfig::default(), Box::new(store)).expect("boot");
        hub.resolve_interface_language("en");
        assert_eq!(hub.settings_connected_chats(), "Connected chat accounts");
    }

    #[test]
    fn settings_studio_chrome_strings_are_bilingual() {
        let store = SqliteHubStore::open_in_memory().expect("store");
        let mut hub = HubController::boot(HubConfig::default(), Box::new(store)).expect("boot");
        hub.resolve_interface_language("en");
        assert_eq!(
            hub.settings_connect_account_or_service(),
            "+ Connect account or service"
        );
        assert_eq!(
            hub.settings_calendar_sources_heading(2),
            "CalendarSources (2)"
        );
        assert_eq!(hub.settings_mail_sources_heading(1), "MailSources (1)");
        assert_eq!(
            hub.settings_address_book_sources_heading(3),
            "AddressBookSources (3)"
        );
        hub.resolve_interface_language("de");
        assert_eq!(
            hub.settings_connect_account_or_service(),
            "+ Account oder Dienst verbinden"
        );
        assert_eq!(
            hub.settings_calendar_sources_heading(2),
            "Kalenderquellen (2)"
        );
        assert_eq!(hub.settings_mail_sources_heading(1), "Mailquellen (1)");
        assert_eq!(
            hub.settings_address_book_sources_heading(3),
            "Adressbuchquellen (3)"
        );
    }

    #[test]
    fn english_settings_delete_account_is_delete_account() {
        let store = SqliteHubStore::open_in_memory().expect("store");
        let mut hub = HubController::boot(HubConfig::default(), Box::new(store)).expect("boot");
        hub.resolve_interface_language("en");
        assert_eq!(hub.settings_delete_account(), "Delete account");
    }

    #[test]
    fn english_settings_empty_sources_says_none_are_configured() {
        let store = SqliteHubStore::open_in_memory().expect("store");
        let mut hub = HubController::boot(HubConfig::default(), Box::new(store)).expect("boot");
        hub.resolve_interface_language("en");
        assert_eq!(hub.settings_empty_sources(), "No sources configured yet.");
    }

    #[test]
    fn english_rail_counts_calendar_sources() {
        let store = SqliteHubStore::open_in_memory().expect("store");
        let mut hub = HubController::boot(HubConfig::default(), Box::new(store)).expect("boot");
        hub.resolve_interface_language("en");
        assert_eq!(hub.rail_source_count(2, 1), "Sources: 2 (1 active)");
    }

    #[test]
    fn english_palette_rail_label_names_search_and_commands() {
        let store = SqliteHubStore::open_in_memory().expect("store");
        let mut hub = HubController::boot(HubConfig::default(), Box::new(store)).expect("boot");
        hub.resolve_interface_language("en");
        assert_eq!(hub.palette_rail_label(), "Search / commands (Ctrl+K)");
    }

    #[test]
    fn english_context_heading_is_context() {
        let store = SqliteHubStore::open_in_memory().expect("store");
        let mut hub = HubController::boot(HubConfig::default(), Box::new(store)).expect("boot");
        hub.resolve_interface_language("en");
        assert_eq!(hub.context_heading(), "CONTEXT");
    }

    #[test]
    fn english_context_filter_all_is_all() {
        let store = SqliteHubStore::open_in_memory().expect("store");
        let mut hub = HubController::boot(HubConfig::default(), Box::new(store)).expect("boot");
        hub.resolve_interface_language("en");
        assert_eq!(hub.context_filter_label(ContextFilter::All), "All");
    }

    #[test]
    fn english_settings_switch_says_off_when_disabled() {
        let store = SqliteHubStore::open_in_memory().expect("store");
        let mut hub = HubController::boot(HubConfig::default(), Box::new(store)).expect("boot");
        hub.resolve_interface_language("en");
        assert_eq!(hub.settings_switch_label(false), "Off");
    }

    #[test]
    fn english_settings_switch_says_on_when_enabled() {
        let store = SqliteHubStore::open_in_memory().expect("store");
        let mut hub = HubController::boot(HubConfig::default(), Box::new(store)).expect("boot");
        hub.resolve_interface_language("en");
        assert_eq!(hub.settings_switch_label(true), "On");
    }

    #[test]
    fn english_settings_save_label_is_save() {
        let store = SqliteHubStore::open_in_memory().expect("store");
        let mut hub = HubController::boot(HubConfig::default(), Box::new(store)).expect("boot");
        hub.resolve_interface_language("en");
        assert_eq!(hub.settings_save_label(), "Save");
    }

    #[test]
    fn english_settings_failure_says_error() {
        let store = SqliteHubStore::open_in_memory().expect("store");
        let mut hub = HubController::boot(HubConfig::default(), Box::new(store)).expect("boot");
        hub.resolve_interface_language("en");
        assert_eq!(hub.visible_failure("empty name"), "Error: empty name");
    }

    #[test]
    fn english_stage_notice_says_notice() {
        let store = SqliteHubStore::open_in_memory().expect("store");
        let mut hub = HubController::boot(HubConfig::default(), Box::new(store)).expect("boot");
        hub.resolve_interface_language("en");
        assert_eq!(
            hub.visible_notice("Teams failed to start"),
            "Notice: Teams failed to start"
        );
    }

    #[test]
    fn english_drafts_section_heading_is_drafts() {
        let store = SqliteHubStore::open_in_memory().expect("store");
        let mut hub = HubController::boot(HubConfig::default(), Box::new(store)).expect("boot");
        hub.resolve_interface_language("en");
        hub.set_section(HubSection::Drafts);
        assert_eq!(hub.section_heading(), "Drafts");
    }

    #[test]
    fn system_code_de_resolves_to_german_when_nothing_is_saved() {
        let store = SqliteHubStore::open_in_memory().expect("store");
        let mut hub = HubController::boot(HubConfig::default(), Box::new(store)).expect("boot");
        hub.resolve_interface_language("de");
        assert_eq!(hub.interface_language(), InterfaceLanguage::German);
    }

    #[test]
    fn system_code_en_resolves_to_english_when_nothing_is_saved() {
        let store = SqliteHubStore::open_in_memory().expect("store");
        let mut hub = HubController::boot(HubConfig::default(), Box::new(store)).expect("boot");
        hub.resolve_interface_language("en");
        assert_eq!(hub.interface_language(), InterfaceLanguage::English);
    }

    #[test]
    fn system_code_de_ch_resolves_to_german_when_nothing_is_saved() {
        let store = SqliteHubStore::open_in_memory().expect("store");
        let mut hub = HubController::boot(HubConfig::default(), Box::new(store)).expect("boot");
        hub.resolve_interface_language("de-CH");
        assert_eq!(hub.interface_language(), InterfaceLanguage::German);
    }

    #[test]
    fn system_code_de_de_resolves_to_german_when_nothing_is_saved() {
        let store = SqliteHubStore::open_in_memory().expect("store");
        let mut hub = HubController::boot(HubConfig::default(), Box::new(store)).expect("boot");
        hub.resolve_interface_language("de-DE");
        assert_eq!(hub.interface_language(), InterfaceLanguage::German);
    }

    #[test]
    fn system_code_de_at_resolves_to_german_when_nothing_is_saved() {
        let store = SqliteHubStore::open_in_memory().expect("store");
        let mut hub = HubController::boot(HubConfig::default(), Box::new(store)).expect("boot");
        hub.resolve_interface_language("de-AT");
        assert_eq!(hub.interface_language(), InterfaceLanguage::German);
    }

    #[test]
    fn saved_interface_language_overrides_system_code_on_next_resolve() {
        let store = SqliteHubStore::open_in_memory().expect("store");
        let config = HubConfig {
            interface_language: Some(InterfaceLanguage::English),
            ..HubConfig::default()
        };
        let mut hub = HubController::boot(config, Box::new(store)).expect("boot");
        hub.resolve_interface_language("de");
        assert_eq!(hub.interface_language(), InterfaceLanguage::English);
    }

    #[test]
    fn hub_config_without_interface_language_still_loads() {
        let dir = tempfile::tempdir().expect("tempdir");
        let path = dir.path().join("config.toml");
        std::fs::write(
            &path,
            "default_jitsi_base_url = \"https://meet.jit.si\"\n\n[work_quiet_hours]\nenabled = true\nactive_start_hour = 8\nactive_end_hour = 18\n",
        )
        .expect("write old config");
        let config = xbabel_store::load_config(&path).expect("old hub config still loads");
        let store = SqliteHubStore::open_in_memory().expect("store");
        let mut hub = HubController::boot(config, Box::new(store)).expect("boot");
        hub.resolve_interface_language("en");
        assert_eq!(hub.interface_language(), InterfaceLanguage::English);
    }

    #[test]
    fn german_language_control_is_labelled_sprache() {
        let store = SqliteHubStore::open_in_memory().expect("store");
        let mut hub = HubController::boot(HubConfig::default(), Box::new(store)).expect("boot");
        hub.resolve_interface_language("de");
        assert_eq!(hub.interface_language_control().label, "Sprache");
    }

    #[test]
    fn english_language_control_is_labelled_language() {
        let store = SqliteHubStore::open_in_memory().expect("store");
        let mut hub = HubController::boot(HubConfig::default(), Box::new(store)).expect("boot");
        hub.resolve_interface_language("en");
        assert_eq!(hub.interface_language_control().label, "Language");
    }

    #[test]
    fn german_language_control_names_deutsch_and_englisch() {
        let store = SqliteHubStore::open_in_memory().expect("store");
        let mut hub = HubController::boot(HubConfig::default(), Box::new(store)).expect("boot");
        hub.resolve_interface_language("de");
        let control = hub.interface_language_control();
        assert_eq!(
            (control.german_option, control.english_option),
            ("Deutsch".to_string(), "Englisch".to_string())
        );
    }

    #[test]
    fn english_language_control_names_german_and_english() {
        let store = SqliteHubStore::open_in_memory().expect("store");
        let mut hub = HubController::boot(HubConfig::default(), Box::new(store)).expect("boot");
        hub.resolve_interface_language("en");
        let control = hub.interface_language_control();
        assert_eq!(
            (control.german_option, control.english_option),
            ("German".to_string(), "English".to_string())
        );
    }

    #[test]
    fn english_rail_names_today_today() {
        let store = SqliteHubStore::open_in_memory().expect("store");
        let mut hub = HubController::boot(HubConfig::default(), Box::new(store)).expect("boot");
        hub.resolve_interface_language("en");
        let today = hub
            .area_rail()
            .into_iter()
            .find(|entry| entry.section == HubSection::Today)
            .expect("today rail");
        assert_eq!(today.hover_name, "Today");
    }

    #[test]
    fn english_rail_names_calendar_calendar() {
        let store = SqliteHubStore::open_in_memory().expect("store");
        let mut hub = HubController::boot(HubConfig::default(), Box::new(store)).expect("boot");
        hub.resolve_interface_language("en");
        let calendar = hub
            .area_rail()
            .into_iter()
            .find(|entry| entry.section == HubSection::Calendar)
            .expect("calendar rail");
        assert_eq!(calendar.hover_name, "Calendar");
    }

    #[test]
    fn english_rail_keeps_the_chats_product_name() {
        let store = SqliteHubStore::open_in_memory().expect("store");
        let mut hub = HubController::boot(HubConfig::default(), Box::new(store)).expect("boot");
        hub.resolve_interface_language("en");
        let chats = hub
            .area_rail()
            .into_iter()
            .find(|entry| entry.section == HubSection::Chats)
            .expect("chats rail");
        assert_eq!(chats.hover_name, "Chats");
    }

    #[test]
    fn english_rail_keeps_the_calls_product_name() {
        let store = SqliteHubStore::open_in_memory().expect("store");
        let mut hub = HubController::boot(HubConfig::default(), Box::new(store)).expect("boot");
        hub.resolve_interface_language("en");
        let calls = hub
            .area_rail()
            .into_iter()
            .find(|entry| entry.section == HubSection::Calls)
            .expect("calls rail");
        assert_eq!(calls.hover_name, "Calls");
    }

    #[test]
    fn german_settings_rail_uses_swiss_spelling() {
        let store = SqliteHubStore::open_in_memory().expect("store");
        let mut hub = HubController::boot(HubConfig::default(), Box::new(store)).expect("boot");
        hub.resolve_interface_language("de");
        assert_eq!(hub.settings_rail_label(), "Accounts & Einstellungen");
    }

    #[test]
    fn english_settings_rail_keeps_the_accounts_name() {
        let store = SqliteHubStore::open_in_memory().expect("store");
        let mut hub = HubController::boot(HubConfig::default(), Box::new(store)).expect("boot");
        hub.resolve_interface_language("en");
        assert_eq!(hub.settings_rail_label(), "Accounts & Settings");
    }

    #[test]
    fn english_drafts_rail_is_drafts() {
        let store = SqliteHubStore::open_in_memory().expect("store");
        let config = HubConfig {
            babelfish: xbabel_store::BabelfishConfig {
                enabled: true,
                ..xbabel_store::BabelfishConfig::default()
            },
            ..HubConfig::default()
        };
        let mut hub = HubController::boot(config, Box::new(store)).expect("boot");
        hub.resolve_interface_language("en");
        let drafts = hub
            .area_rail()
            .into_iter()
            .find(|entry| entry.section == HubSection::Drafts)
            .expect("drafts rail");
        assert_eq!(drafts.hover_name, "Drafts");
    }

    #[test]
    fn changing_interface_language_updates_the_rail_immediately() {
        let store = SqliteHubStore::open_in_memory().expect("store");
        let mut hub = HubController::boot(HubConfig::default(), Box::new(store)).expect("boot");
        hub.resolve_interface_language("de");
        hub.set_interface_language(InterfaceLanguage::English)
            .expect("save language");
        let today = hub
            .area_rail()
            .into_iter()
            .find(|entry| entry.section == HubSection::Today)
            .expect("today rail");
        assert_eq!(today.hover_name, "Today");
    }

    #[test]
    fn set_interface_language_is_saved_for_the_next_resolve() {
        let dir = tempfile::tempdir().expect("tempdir");
        let path = dir.path().join("config.toml");
        let store = SqliteHubStore::open_in_memory().expect("store");
        let mut hub = HubController::boot_with_secrets(
            HubConfig::default(),
            Some(path.clone()),
            Box::new(store),
            Box::new(xbabel_store::InMemorySecretStore::default()),
        )
        .expect("boot");
        hub.resolve_interface_language("de");
        hub.set_interface_language(InterfaceLanguage::English)
            .expect("save language");
        let saved = xbabel_store::load_config(&path).expect("reload saved choice");
        let store = SqliteHubStore::open_in_memory().expect("store");
        let mut again = HubController::boot(saved, Box::new(store)).expect("boot again");
        again.resolve_interface_language("de");
        assert_eq!(again.interface_language(), InterfaceLanguage::English);
    }

    #[test]
    fn english_rail_heading_is_areas() {
        let store = SqliteHubStore::open_in_memory().expect("store");
        let mut hub = HubController::boot(HubConfig::default(), Box::new(store)).expect("boot");
        hub.resolve_interface_language("en");
        assert_eq!(hub.areas_heading(), "AREAS");
    }

    #[test]
    fn english_code_block_copy_label_reads_copy() {
        let hub = english_hub();
        assert_eq!(hub.code_block_copy_label(), "Copy");
    }
}
