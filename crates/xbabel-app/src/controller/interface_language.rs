use super::*;

pub use xbabel_core::InterfaceLanguage;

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

    pub fn areas_heading(&self) -> &'static str {
        match self.interface_language {
            InterfaceLanguage::German => "BEREICHE",
            InterfaceLanguage::English => "AREAS",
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
    pub fn settings_babelfish_card(&self) -> &'static str {
        match self.interface_language {
            InterfaceLanguage::German => "Babelfish (lokal, opt-in)",
            InterfaceLanguage::English => "Babelfish (local, opt-in)",
        }
    }

    /// Hub preferences card heading in the active **InterfaceLanguage**.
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

    /// Custom CalDAV help in the active **InterfaceLanguage**.
    pub fn settings_custom_caldav_hint(&self) -> &'static str {
        match self.interface_language {
            InterfaceLanguage::German => {
                "Basis-URL oder CalDAV-Endpunkt; `.well-known/caldav` wird automatisch aufgelöst."
            }
            InterfaceLanguage::English => {
                "Base URL or CalDAV endpoint; `.well-known/caldav` is resolved automatically."
            }
        }
    }

    /// Nextcloud help in the active **InterfaceLanguage**.
    pub fn settings_nextcloud_hint(&self) -> &'static str {
        match self.interface_language {
            InterfaceLanguage::German => {
                "Gib deine Nextcloud-Basis-URL ein; `/remote.php/dav` wird automatisch ergänzt."
            }
            InterfaceLanguage::English => {
                "Enter your Nextcloud base URL; `/remote.php/dav` is added automatically."
            }
        }
    }

    /// Headless Teams login button. The mode name is shared.
    pub fn settings_headless_button(&self) -> &'static str {
        match self.interface_language {
            InterfaceLanguage::German | InterfaceLanguage::English => "Headless",
        }
    }

    /// Visible Teams login button. The mode name is shared.
    pub fn settings_visible_login(&self) -> &'static str {
        match self.interface_language {
            InterfaceLanguage::German | InterfaceLanguage::English => "Visible Login",
        }
    }

    /// Slack user id field label. The API name is shared.
    pub fn settings_slack_user_id_label(&self) -> &'static str {
        match self.interface_language {
            InterfaceLanguage::German | InterfaceLanguage::English => "Slack user_id (U…)",
        }
    }

    /// Matrix user id field label. The API name is shared.
    pub fn settings_mxid_label(&self) -> &'static str {
        match self.interface_language {
            InterfaceLanguage::German | InterfaceLanguage::English => "MXID (@user:server)",
        }
    }

    /// Slack team id field label. The API name is shared.
    pub fn settings_slack_team_id_label(&self) -> &'static str {
        match self.interface_language {
            InterfaceLanguage::German | InterfaceLanguage::English => "Slack team_id (T…)",
        }
    }

    /// SIP help in the active **InterfaceLanguage**.
    pub fn settings_sip_hint(&self) -> &'static str {
        match self.interface_language {
            InterfaceLanguage::German => {
                "SIP-Softphone (UDP REGISTER, ADR-0008). Mehrere Nebenstellen möglich; Passwort nur im OS-Keyring."
            }
            InterfaceLanguage::English => {
                "SIP softphone (UDP REGISTER, ADR-0008). Several extensions are possible; password only in the OS keyring."
            }
        }
    }

    /// External chat plugin help in the active **InterfaceLanguage**.
    pub fn settings_plugin_hint(&self) -> &'static str {
        match self.interface_language {
            InterfaceLanguage::German => {
                "Externes Chat-Plugin (ADR-0010 JSON-RPC). Command-Pfad; optionale Args im Benutzername-Feld; kein Secret auf argv."
            }
            InterfaceLanguage::English => {
                "External chat plugin (ADR-0010 JSON-RPC). Command path; optional args in the username field; no secret on argv."
            }
        }
    }

    /// Nextcloud Talk help in the active **InterfaceLanguage**.
    pub fn settings_talk_hint(&self) -> &'static str {
        match self.interface_language {
            InterfaceLanguage::German => crate::settings_onboarding::TALK_ONBOARDING_HINT,
            InterfaceLanguage::English => {
                "Nextcloud Talk (ADR-0012): base URL + username + app password (not the login password) only in the keyring. Create the app password under Security → Devices & sessions in the Nextcloud web UI."
            }
        }
    }

    /// Slack help in the active **InterfaceLanguage**.
    pub fn settings_slack_hint(&self) -> &'static str {
        match self.interface_language {
            InterfaceLanguage::German => {
                "Slack (ADR-0011): Paste team_id + user_id + Token — oder URL «oauth» + Client-ID/Secret (Env XBABEL_SLACK_CLIENT_*) für Loopback-PKCE."
            }
            InterfaceLanguage::English => {
                "Slack (ADR-0011): paste team_id + user_id + token — or URL «oauth» plus client id/secret (env XBABEL_SLACK_CLIENT_*) for loopback PKCE."
            }
        }
    }

    /// Matrix help in the active **InterfaceLanguage**.
    pub fn settings_matrix_hint(&self) -> &'static str {
        match self.interface_language {
            InterfaceLanguage::German => {
                "Matrix-ChatProvider (ADR-0009). Homeserver + MXID + Device-ID (Name-Feld) + Access-Token nur im Keyring."
            }
            InterfaceLanguage::English => {
                "Matrix chat provider (ADR-0009). Homeserver + MXID + device id (name field) + access token only in the keyring."
            }
        }
    }

    /// CardDAV help in the active **InterfaceLanguage**.
    pub fn settings_carddav_hint(&self) -> &'static str {
        match self.interface_language {
            InterfaceLanguage::German => {
                "CardDAV-AddressBookSource (iCloud/Nextcloud). Passwort nur im OS-Keyring — Kontakte mergen in Person (ADR-0007)."
            }
            InterfaceLanguage::English => {
                "CardDAV address book source (iCloud/Nextcloud). Password only in the OS keyring — contacts merge into Person (ADR-0007)."
            }
        }
    }

    /// IMAP help in the active **InterfaceLanguage**.
    pub fn settings_imap_hint(&self) -> &'static str {
        match self.interface_language {
            InterfaceLanguage::German => {
                "IMAP-MailSource (TLS, Default-Port 993). Passwort nur im OS-Keyring — Person-Mail-History, kein Inbox-Client (ADR-0007)."
            }
            InterfaceLanguage::English => {
                "IMAP mail source (TLS, default port 993). Password only in the OS keyring — person mail history, not an inbox client (ADR-0007)."
            }
        }
    }

    /// Teams Personal help in the active **InterfaceLanguage**.
    pub fn settings_teams_personal_hint(&self) -> &'static str {
        match self.interface_language {
            InterfaceLanguage::German => {
                "Microsoft Teams Privat (teams.live.com/v2/) mit separatem Chromium-Profil & zero tokens auf Disk."
            }
            InterfaceLanguage::English => {
                "Microsoft Teams Personal (teams.live.com/v2/) with a separate Chromium profile and zero tokens on disk."
            }
        }
    }

    /// Teams Org help in the active **InterfaceLanguage**.
    pub fn settings_teams_org_hint(&self) -> &'static str {
        match self.interface_language {
            InterfaceLanguage::German => {
                "Microsoft Teams Org (teams.cloud.microsoft) mit isoliertem Chromium-Profil & zero tokens auf Disk (ADR-0004)."
            }
            InterfaceLanguage::English => {
                "Microsoft Teams Org (teams.cloud.microsoft) with an isolated Chromium profile and zero tokens on disk (ADR-0004)."
            }
        }
    }

    /// Google Calendar help in the active **InterfaceLanguage**.
    pub fn settings_google_hint(&self) -> &'static str {
        match self.interface_language {
            InterfaceLanguage::German => {
                "OAuth 2.0 Desktop PKCE (Client-ID/Secret hier oder via XBABEL_GOOGLE_CLIENT_ID / XBABEL_GOOGLE_CLIENT_SECRET)."
            }
            InterfaceLanguage::English => {
                "OAuth 2.0 desktop PKCE (client id/secret here or via XBABEL_GOOGLE_CLIENT_ID / XBABEL_GOOGLE_CLIENT_SECRET)."
            }
        }
    }

    /// Apple iCloud help in the active **InterfaceLanguage**.
    pub fn settings_icloud_hint(&self) -> &'static str {
        match self.interface_language {
            InterfaceLanguage::German => {
                "Apple iCloud benötigt ein App-spezifisches Passwort (account.apple.com) + deine Apple-ID."
            }
            InterfaceLanguage::English => {
                "Apple iCloud needs an app-specific password (account.apple.com) and your Apple ID."
            }
        }
    }

    /// Teams profile line in the active **InterfaceLanguage**.
    pub fn settings_teams_profile_line(&self, partition: &str, entry_url: &str) -> String {
        match self.interface_language {
            InterfaceLanguage::German => format!("Profil: {partition} | {entry_url}"),
            InterfaceLanguage::English => format!("Profile: {partition} | {entry_url}"),
        }
    }

    /// Stopped Teams session state in the active **InterfaceLanguage**.
    pub fn settings_teams_inactive_state(&self) -> &'static str {
        match self.interface_language {
            InterfaceLanguage::German => "Inaktiv",
            InterfaceLanguage::English => "Inactive",
        }
    }

    /// Headless Teams session state in the active **InterfaceLanguage**.
    pub fn settings_teams_headless_state(&self) -> &'static str {
        match self.interface_language {
            InterfaceLanguage::German => "Aktiv (Headless)",
            InterfaceLanguage::English => "Active (Headless)",
        }
    }

    /// Visible Teams session state in the active **InterfaceLanguage**.
    pub fn settings_teams_visible_state(&self) -> &'static str {
        match self.interface_language {
            InterfaceLanguage::German => "Aktiv (Visible)",
            InterfaceLanguage::English => "Active (Visible)",
        }
    }

    /// Mail sync problem in the active **InterfaceLanguage**.
    ///
    /// The provider message and source name stay as returned.
    pub fn settings_mail_sync_notice(&self, message: &str, source: &str) -> String {
        match self.interface_language {
            InterfaceLanguage::German => format!("Mail-Sync: {message} ({source})"),
            InterfaceLanguage::English => format!("Mail sync: {message} ({source})"),
        }
    }

    /// Default ICS display name in the active **InterfaceLanguage**.
    pub fn settings_ics_default_name(&self) -> &'static str {
        match self.interface_language {
            InterfaceLanguage::German => "ICS-Kalender",
            InterfaceLanguage::English => "ICS calendar",
        }
    }

    /// Session check button in the active **InterfaceLanguage**.
    pub fn settings_check_session(&self) -> &'static str {
        match self.interface_language {
            InterfaceLanguage::German => "Session prüfen",
            InterfaceLanguage::English => "Check session",
        }
    }

    /// Teams session list heading in the active **InterfaceLanguage**.
    pub fn settings_teams_sessions_heading(&self) -> &'static str {
        match self.interface_language {
            InterfaceLanguage::German => "Teams Sessions (Zero-Token)",
            InterfaceLanguage::English => "Teams sessions (Zero-Token)",
        }
    }

    /// ICS feed help in the active **InterfaceLanguage**.
    pub fn settings_ics_hint(&self) -> &'static str {
        match self.interface_language {
            InterfaceLanguage::German => {
                "Schreibgeschützter ICS-Kalender-Feed (.ics HTTP/HTTPS URL)."
            }
            InterfaceLanguage::English => "Read-only ICS calendar feed (.ics HTTP/HTTPS URL).",
        }
    }

    /// SIP password label in the active **InterfaceLanguage**.
    pub fn settings_sip_password_label(&self) -> &'static str {
        match self.interface_language {
            InterfaceLanguage::German => "SIP-Passwort",
            InterfaceLanguage::English => "SIP password",
        }
    }

    /// SIP username label in the active **InterfaceLanguage**.
    pub fn settings_sip_username_label(&self) -> &'static str {
        match self.interface_language {
            InterfaceLanguage::German => "SIP-Benutzername / Extension",
            InterfaceLanguage::English => "SIP username / extension",
        }
    }

    /// Plugin arguments label in the active **InterfaceLanguage**.
    pub fn settings_plugin_args_label(&self) -> &'static str {
        match self.interface_language {
            InterfaceLanguage::German => "Plugin-Args (optional, leerzeichengetrennt)",
            InterfaceLanguage::English => "Plugin args (optional, space-separated)",
        }
    }

    /// Nextcloud app-password label in the active **InterfaceLanguage**.
    pub fn settings_nextcloud_password_label(&self) -> &'static str {
        match self.interface_language {
            InterfaceLanguage::German => "Nextcloud App-Passwort",
            InterfaceLanguage::English => "Nextcloud app password",
        }
    }

    /// Nextcloud username label in the active **InterfaceLanguage**.
    pub fn settings_nextcloud_username_label(&self) -> &'static str {
        match self.interface_language {
            InterfaceLanguage::German => "Nextcloud-Benutzername",
            InterfaceLanguage::English => "Nextcloud username",
        }
    }

    /// CardDAV password label in the active **InterfaceLanguage**.
    pub fn settings_carddav_password_label(&self) -> &'static str {
        match self.interface_language {
            InterfaceLanguage::German => "CardDAV-Passwort / App-Passwort",
            InterfaceLanguage::English => "CardDAV password / app password",
        }
    }

    /// CardDAV username label in the active **InterfaceLanguage**.
    pub fn settings_carddav_username_label(&self) -> &'static str {
        match self.interface_language {
            InterfaceLanguage::German => "CardDAV-Benutzername",
            InterfaceLanguage::English => "CardDAV username",
        }
    }

    /// IMAP password label in the active **InterfaceLanguage**.
    pub fn settings_imap_password_label(&self) -> &'static str {
        match self.interface_language {
            InterfaceLanguage::German => "IMAP-Passwort / App-Passwort",
            InterfaceLanguage::English => "IMAP password / app password",
        }
    }

    /// IMAP username label in the active **InterfaceLanguage**.
    pub fn settings_imap_username_label(&self) -> &'static str {
        match self.interface_language {
            InterfaceLanguage::German => "IMAP-Benutzername",
            InterfaceLanguage::English => "IMAP username",
        }
    }

    /// Google client secret label in the active **InterfaceLanguage**.
    pub fn settings_google_secret_label(&self) -> &'static str {
        match self.interface_language {
            InterfaceLanguage::German => "Google Client-Secret (optional)",
            InterfaceLanguage::English => "Google client secret (optional)",
        }
    }

    /// Google client id label in the active **InterfaceLanguage**.
    pub fn settings_google_client_id_label(&self) -> &'static str {
        match self.interface_language {
            InterfaceLanguage::German => "Google OAuth Client-ID",
            InterfaceLanguage::English => "Google OAuth client ID",
        }
    }

    /// Generic password label in the active **InterfaceLanguage**.
    pub fn settings_app_password_label(&self) -> &'static str {
        match self.interface_language {
            InterfaceLanguage::German => "Passwort / App-Passwort",
            InterfaceLanguage::English => "Password / app password",
        }
    }

    /// Apple ID username label in the active **InterfaceLanguage**.
    pub fn settings_apple_id_label(&self) -> &'static str {
        match self.interface_language {
            InterfaceLanguage::German => "Benutzername / Apple-ID",
            InterfaceLanguage::English => "Username / Apple ID",
        }
    }

    /// Generic server URL label in the active **InterfaceLanguage**.
    pub fn settings_server_url_label(&self) -> &'static str {
        match self.interface_language {
            InterfaceLanguage::German => "Server- / Feed-URL",
            InterfaceLanguage::English => "Server / feed URL",
        }
    }

    /// SIP registrar label in the active **InterfaceLanguage**.
    pub fn settings_sip_registrar_label(&self) -> &'static str {
        match self.interface_language {
            InterfaceLanguage::German => "SIP-Registrar",
            InterfaceLanguage::English => "SIP registrar",
        }
    }

    /// Plugin command label in the active **InterfaceLanguage**.
    pub fn settings_plugin_command_label(&self) -> &'static str {
        match self.interface_language {
            InterfaceLanguage::German => "Plugin-Command (Pfad)",
            InterfaceLanguage::English => "Plugin command (path)",
        }
    }

    /// Talk base URL label in the active **InterfaceLanguage**.
    pub fn settings_talk_url_label(&self) -> &'static str {
        match self.interface_language {
            InterfaceLanguage::German => "Talk Basis-URL (https://…)",
            InterfaceLanguage::English => "Talk base URL (https://…)",
        }
    }

    /// Matrix homeserver label in the active **InterfaceLanguage**.
    pub fn settings_matrix_url_label(&self) -> &'static str {
        match self.interface_language {
            InterfaceLanguage::German => "Matrix-Homeserver-URL",
            InterfaceLanguage::English => "Matrix homeserver URL",
        }
    }

    /// CardDAV URL label in the active **InterfaceLanguage**.
    pub fn settings_carddav_url_label(&self) -> &'static str {
        match self.interface_language {
            InterfaceLanguage::German => "CardDAV-AddressBook-URL",
            InterfaceLanguage::English => "CardDAV address book URL",
        }
    }

    /// IMAP host label in the active **InterfaceLanguage**.
    pub fn settings_imap_host_label(&self) -> &'static str {
        match self.interface_language {
            InterfaceLanguage::German => "IMAP-Host (optional :Port)",
            InterfaceLanguage::English => "IMAP host (optional :port)",
        }
    }

    /// Optional display-name label in the active **InterfaceLanguage**.
    pub fn settings_display_name_label(&self) -> &'static str {
        match self.interface_language {
            InterfaceLanguage::German => "Anzeigename (optional)",
            InterfaceLanguage::English => "Display name (optional)",
        }
    }

    /// Slack account-name label in the active **InterfaceLanguage**.
    pub fn settings_slack_name_label(&self) -> &'static str {
        match self.interface_language {
            InterfaceLanguage::German => "Team-Name (optional)",
            InterfaceLanguage::English => "Team name (optional)",
        }
    }

    /// Default account-name label in the active **InterfaceLanguage**.
    pub fn settings_account_name_label(&self) -> &'static str {
        match self.interface_language {
            InterfaceLanguage::German | InterfaceLanguage::English => "Name",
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

    /// Saved translation target in the active **InterfaceLanguage**.
    pub fn settings_translation_target_saved(&self) -> &'static str {
        match self.interface_language {
            InterfaceLanguage::German => "Übersetzungsziel gespeichert.",
            InterfaceLanguage::English => "Translation target saved.",
        }
    }

    /// Saved Babelfish model in the active **InterfaceLanguage**.
    pub fn settings_babelfish_model_saved(&self) -> &'static str {
        match self.interface_language {
            InterfaceLanguage::German => "Babelfish-Modell gespeichert.",
            InterfaceLanguage::English => "Babelfish model saved.",
        }
    }

    /// Saved Ollama URL in the active **InterfaceLanguage**.
    pub fn settings_ollama_saved(&self) -> &'static str {
        match self.interface_language {
            InterfaceLanguage::German => "Ollama Basis-URL gespeichert.",
            InterfaceLanguage::English => "Ollama base URL saved.",
        }
    }

    /// Saved Jitsi URL in the active **InterfaceLanguage**.
    pub fn settings_jitsi_saved(&self) -> &'static str {
        match self.interface_language {
            InterfaceLanguage::German => "Jitsi Basis-URL gespeichert.",
            InterfaceLanguage::English => "Jitsi base URL saved.",
        }
    }

    /// Babelfish switch notice in the active **InterfaceLanguage**.
    pub fn settings_babelfish_toggled(&self, enabled: bool) -> &'static str {
        match (self.interface_language, enabled) {
            (InterfaceLanguage::English, true) => "Babelfish turned on.",
            (InterfaceLanguage::English, false) => "Babelfish turned off.",
            (InterfaceLanguage::German, true) => "Babelfish eingeschaltet.",
            (InterfaceLanguage::German, false) => "Babelfish ausgeschaltet.",
        }
    }

    /// Quiet-hours switch in the active **InterfaceLanguage**.
    pub fn settings_quiet_hours_line(
        &self,
        context: ContextKind,
        start: u8,
        end: u8,
        enabled: bool,
    ) -> String {
        let name = match context {
            ContextKind::Work => self.calendar_context_work(),
            ContextKind::Personal => self.calendar_context_personal(),
        };
        let state = self.settings_switch_label(enabled);
        format!("{name} ({start:02}-{end:02}h): {state}")
    }

    /// Chat plugin start notice in the active **InterfaceLanguage**.
    pub fn settings_plugin_started(&self, label: &str) -> String {
        match self.interface_language {
            InterfaceLanguage::German => {
                format!("Chat-Plugin '{label}' gestartet (stdio JSON-RPC).")
            }
            InterfaceLanguage::English => {
                format!("Chat plugin '{label}' started (stdio JSON-RPC).")
            }
        }
    }

    /// Account toggle failure in the active **InterfaceLanguage**.
    ///
    /// The provider error stays as returned.
    pub fn settings_toggle_failed(&self, error: &str) -> String {
        match self.interface_language {
            InterfaceLanguage::German => format!("Toggle fehlgeschlagen: {error}"),
            InterfaceLanguage::English => format!("Toggle failed: {error}"),
        }
    }

    /// CalDAV connection failure in the active **InterfaceLanguage**.
    ///
    /// The provider error stays as returned.
    pub fn settings_caldav_connect_failed(&self, error: &str) -> String {
        match self.interface_language {
            InterfaceLanguage::German => format!("CalDAV-Verbindung fehlgeschlagen: {error}"),
            InterfaceLanguage::English => format!("CalDAV connection failed: {error}"),
        }
    }

    /// Google OAuth failure in the active **InterfaceLanguage**.
    ///
    /// The provider error stays as returned.
    pub fn settings_google_oauth_failed(&self, error: &str) -> String {
        match self.interface_language {
            InterfaceLanguage::German => format!("Google OAuth fehlgeschlagen: {error}"),
            InterfaceLanguage::English => format!("Google OAuth failed: {error}"),
        }
    }

    /// Google calendar save failure in the active **InterfaceLanguage**.
    ///
    /// The provider error stays as returned.
    pub fn settings_google_save_failed(&self, error: &str) -> String {
        match self.interface_language {
            InterfaceLanguage::German => format!("Google-Speichern fehlgeschlagen: {error}"),
            InterfaceLanguage::English => format!("Google save failed: {error}"),
        }
    }

    /// Teams account save failure in the active **InterfaceLanguage**.
    ///
    /// The provider error stays as returned.
    pub fn settings_teams_save_failed(&self, error: &str) -> String {
        match self.interface_language {
            InterfaceLanguage::German => format!("Teams-Konto speichern fehlgeschlagen: {error}"),
            InterfaceLanguage::English => format!("Saving the Teams account failed: {error}"),
        }
    }

    /// ICS feed added in the active **InterfaceLanguage**.
    pub fn settings_ics_added(&self, display: &str) -> String {
        match self.interface_language {
            InterfaceLanguage::German => format!("ICS-Abo '{display}' hinzugefügt."),
            InterfaceLanguage::English => format!("ICS subscription '{display}' added."),
        }
    }

    /// Empty CalDAV discovery in the active **InterfaceLanguage**.
    pub fn settings_no_calendars_found(&self) -> &'static str {
        match self.interface_language {
            InterfaceLanguage::German => "Verbunden, aber keine Kalender gefunden.",
            InterfaceLanguage::English => "Connected, but no calendars were found.",
        }
    }

    /// CalDAV discovery progress in the active **InterfaceLanguage**.
    pub fn settings_discovering_calendars(&self) -> &'static str {
        match self.interface_language {
            InterfaceLanguage::German => "Verbinde und suche Kalender…",
            InterfaceLanguage::English => "Connecting and looking for calendars…",
        }
    }

    /// Slack OAuth wait in the active **InterfaceLanguage**.
    pub fn settings_slack_oauth_waiting(&self) -> &'static str {
        match self.interface_language {
            InterfaceLanguage::German => {
                "Browser geöffnet — bitte Slack OAuth bestätigen (Timeout 120s)…"
            }
            InterfaceLanguage::English => "Browser opened — confirm Slack OAuth (timeout 120s)…",
        }
    }

    /// Google OAuth wait in the active **InterfaceLanguage**.
    pub fn settings_google_oauth_waiting(&self) -> &'static str {
        match self.interface_language {
            InterfaceLanguage::German => {
                "Browser geöffnet — bitte Google OAuth im Browser bestätigen (Timeout 120s)…"
            }
            InterfaceLanguage::English => {
                "Browser opened — confirm Google OAuth in the browser (timeout 120s)…"
            }
        }
    }

    /// Missing Slack OAuth client in the active **InterfaceLanguage**.
    pub fn settings_slack_oauth_client_missing(&self) -> &'static str {
        match self.interface_language {
            InterfaceLanguage::German => {
                "Slack OAuth: Client-ID (Benutzer) + Client-Secret (Passwort) oder Env XBABEL_SLACK_CLIENT_*."
            }
            InterfaceLanguage::English => {
                "Slack OAuth: client id (username) and client secret (password), or the XBABEL_SLACK_CLIENT_* environment variables."
            }
        }
    }

    /// Missing Slack paste fields in the active **InterfaceLanguage**.
    pub fn settings_need_slack_paste(&self) -> &'static str {
        match self.interface_language {
            InterfaceLanguage::German => "Für Slack-Paste bitte user_id und User-Token eingeben.",
            InterfaceLanguage::English => "For Slack paste, enter the user id and user token.",
        }
    }

    /// Missing Slack team id in the active **InterfaceLanguage**.
    pub fn settings_enter_slack_team(&self) -> &'static str {
        match self.interface_language {
            InterfaceLanguage::German => "Slack team_id eingeben — oder «oauth» für Loopback-PKCE.",
            InterfaceLanguage::English => "Enter a Slack team_id, or «oauth» for loopback PKCE.",
        }
    }

    /// Missing Matrix sign-in fields in the active **InterfaceLanguage**.
    pub fn settings_need_matrix_credentials(&self) -> &'static str {
        match self.interface_language {
            InterfaceLanguage::German => "Für Matrix bitte MXID und Access-Token eingeben.",
            InterfaceLanguage::English => "For Matrix, enter the MXID and access token.",
        }
    }

    /// Missing CalDAV credentials in the active **InterfaceLanguage**.
    pub fn settings_need_caldav_credentials(&self) -> &'static str {
        match self.interface_language {
            InterfaceLanguage::German => "Für CalDAV bitte Benutzername und Passwort eingeben.",
            InterfaceLanguage::English => "For CalDAV, enter a username and password.",
        }
    }

    /// Missing SIP credentials in the active **InterfaceLanguage**.
    pub fn settings_need_sip_credentials(&self) -> &'static str {
        match self.interface_language {
            InterfaceLanguage::German => "Für SIP bitte Benutzername und Passwort eingeben.",
            InterfaceLanguage::English => "For SIP, enter a username and password.",
        }
    }

    /// Missing Talk credentials in the active **InterfaceLanguage**.
    pub fn settings_need_talk_credentials(&self) -> &'static str {
        match self.interface_language {
            InterfaceLanguage::German => "Für Talk bitte Benutzername und App-Passwort eingeben.",
            InterfaceLanguage::English => "For Talk, enter a username and an app password.",
        }
    }

    /// Missing CardDAV credentials in the active **InterfaceLanguage**.
    pub fn settings_need_carddav_credentials(&self) -> &'static str {
        match self.interface_language {
            InterfaceLanguage::German => "Für CardDAV bitte Benutzername und Passwort eingeben.",
            InterfaceLanguage::English => "For CardDAV, enter a username and password.",
        }
    }

    /// Missing IMAP credentials in the active **InterfaceLanguage**.
    pub fn settings_need_imap_credentials(&self) -> &'static str {
        match self.interface_language {
            InterfaceLanguage::German => "Für IMAP bitte Benutzername und Passwort eingeben.",
            InterfaceLanguage::English => "For IMAP, enter a username and password.",
        }
    }

    /// Missing SIP registrar in the active **InterfaceLanguage**.
    pub fn settings_enter_sip_registrar(&self) -> &'static str {
        match self.interface_language {
            InterfaceLanguage::German => "Bitte einen SIP-Registrar eingeben.",
            InterfaceLanguage::English => "Enter a SIP registrar.",
        }
    }

    /// Missing plugin command path in the active **InterfaceLanguage**.
    pub fn settings_enter_plugin_path(&self) -> &'static str {
        match self.interface_language {
            InterfaceLanguage::German => "Bitte einen Plugin-Command-Pfad eingeben.",
            InterfaceLanguage::English => "Enter a plugin command path.",
        }
    }

    /// Missing Talk base URL in the active **InterfaceLanguage**.
    pub fn settings_enter_talk_url(&self) -> &'static str {
        match self.interface_language {
            InterfaceLanguage::German => "Bitte die Talk Basis-URL eingeben.",
            InterfaceLanguage::English => "Enter the Talk base URL.",
        }
    }

    /// Missing Matrix homeserver URL in the active **InterfaceLanguage**.
    pub fn settings_enter_matrix_url(&self) -> &'static str {
        match self.interface_language {
            InterfaceLanguage::German => "Bitte eine Matrix-Homeserver-URL eingeben.",
            InterfaceLanguage::English => "Enter a Matrix homeserver URL.",
        }
    }

    /// Missing CardDAV URL in the active **InterfaceLanguage**.
    pub fn settings_enter_carddav_url(&self) -> &'static str {
        match self.interface_language {
            InterfaceLanguage::German => "Bitte eine CardDAV-URL eingeben.",
            InterfaceLanguage::English => "Enter a CardDAV URL.",
        }
    }

    /// Missing IMAP host in the active **InterfaceLanguage**.
    pub fn settings_enter_imap_host(&self) -> &'static str {
        match self.interface_language {
            InterfaceLanguage::German => "Bitte einen IMAP-Host eingeben.",
            InterfaceLanguage::English => "Enter an IMAP host.",
        }
    }

    /// Missing URL in the active **InterfaceLanguage**.
    pub fn settings_enter_url(&self) -> &'static str {
        match self.interface_language {
            InterfaceLanguage::German => "Bitte eine URL eingeben.",
            InterfaceLanguage::English => "Enter a URL.",
        }
    }

    /// Teams visible-login button in the active **InterfaceLanguage**.
    pub fn settings_open_teams_login(&self) -> &'static str {
        match self.interface_language {
            InterfaceLanguage::German => "Teams-Login öffnen (Visible)",
            InterfaceLanguage::English => "Open Teams login (Visible)",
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

    /// SIP preset. The product name is shared.
    pub fn settings_sip_preset(&self) -> &'static str {
        match self.interface_language {
            InterfaceLanguage::German | InterfaceLanguage::English => "SIP",
        }
    }

    /// Nextcloud Talk preset. The product name is shared.
    pub fn settings_talk_preset(&self) -> &'static str {
        match self.interface_language {
            InterfaceLanguage::German | InterfaceLanguage::English => "Talk",
        }
    }

    /// Slack preset. The product name is shared.
    pub fn settings_slack_preset(&self) -> &'static str {
        match self.interface_language {
            InterfaceLanguage::German | InterfaceLanguage::English => "Slack",
        }
    }

    /// Matrix preset. The product name is shared.
    pub fn settings_matrix_preset(&self) -> &'static str {
        match self.interface_language {
            InterfaceLanguage::German | InterfaceLanguage::English => "Matrix",
        }
    }

    /// CardDAV preset. The product name is shared.
    pub fn settings_carddav_preset(&self) -> &'static str {
        match self.interface_language {
            InterfaceLanguage::German | InterfaceLanguage::English => "CardDAV",
        }
    }

    /// IMAP Mail preset. The product name is shared.
    pub fn settings_imap_mail_preset(&self) -> &'static str {
        match self.interface_language {
            InterfaceLanguage::German | InterfaceLanguage::English => "IMAP Mail",
        }
    }

    /// Teams Org preset. The product name is shared.
    pub fn settings_teams_org_preset(&self) -> &'static str {
        self.teams_account_preset(TeamsAccountKind::Org)
    }

    /// Google Calendar preset and default account name. The product name is shared.
    pub fn settings_google_calendar_preset(&self) -> &'static str {
        match self.interface_language {
            InterfaceLanguage::German | InterfaceLanguage::English => "Google Calendar",
        }
    }

    /// Custom CalDAV preset. The product name is shared.
    pub fn settings_custom_caldav_preset(&self) -> &'static str {
        match self.interface_language {
            InterfaceLanguage::German | InterfaceLanguage::English => "Custom CalDAV",
        }
    }

    /// Nextcloud preset. The product name is shared.
    pub fn settings_nextcloud_preset(&self) -> &'static str {
        match self.interface_language {
            InterfaceLanguage::German | InterfaceLanguage::English => "Nextcloud",
        }
    }

    /// Apple iCloud preset. The product name is shared.
    pub fn settings_icloud_preset(&self) -> &'static str {
        match self.interface_language {
            InterfaceLanguage::German | InterfaceLanguage::English => "Apple iCloud",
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

    /// Teams session started. Profile name and CDP port stay verbatim.
    pub fn settings_teams_session_started(
        &self,
        profile: &str,
        mode_label: &str,
        port: u16,
    ) -> String {
        match self.interface_language {
            InterfaceLanguage::German => format!(
                "Teams Session '{profile}' ({mode_label}, CDP :{port}) gestartet — zero tokens auf Disk."
            ),
            InterfaceLanguage::English => format!(
                "Teams session '{profile}' ({mode_label}, CDP :{port}) started — zero tokens on disk."
            ),
        }
    }

    /// Visible Teams login mode inside the session-start line. The mode name is shared.
    pub fn settings_visible_login_mode(&self) -> &'static str {
        match self.interface_language {
            InterfaceLanguage::German | InterfaceLanguage::English => "Visible-Login",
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

    /// Remove-account button in the active **InterfaceLanguage**.
    pub fn settings_delete_account(&self) -> &'static str {
        match self.interface_language {
            InterfaceLanguage::German => "Konto löschen",
            InterfaceLanguage::English => "Delete account",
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
    pub fn settings_save_label(&self) -> &'static str {
        match self.interface_language {
            InterfaceLanguage::German => "Speichern",
            InterfaceLanguage::English => "Save",
        }
    }

    /// Settings failure the user can see, in the active **InterfaceLanguage**.
    pub fn visible_failure(&self, message: &str) -> String {
        match self.interface_language {
            InterfaceLanguage::German => format!("Fehler: {message}"),
            InterfaceLanguage::English => format!("Error: {message}"),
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
            HubSection::Calls => self.calls_heading().into(),
            HubSection::Drafts => self.drafts_heading().into(),
            HubSection::Settings => self.settings_rail_label(),
        }
    }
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
        assert_eq!(
            hub.settings_unknown_source("src-1"),
            "unknown source src-1"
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
        assert_eq!(hub.settings_hub_backup_name_empty(), "HubBackup name is empty");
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
    fn english_custom_caldav_help_names_well_known() {
        let hub = english_hub();
        assert_eq!(
            hub.settings_custom_caldav_hint(),
            "Base URL or CalDAV endpoint; `.well-known/caldav` is resolved automatically."
        );
    }

    #[test]
    fn english_nextcloud_help_names_the_dav_path() {
        let hub = english_hub();
        assert_eq!(
            hub.settings_nextcloud_hint(),
            "Enter your Nextcloud base URL; `/remote.php/dav` is added automatically."
        );
    }

    #[test]
    fn english_teams_session_started_names_the_profile_and_port() {
        let hub = english_hub();
        assert_eq!(
            hub.settings_teams_session_started("work", "Visible-Login", 9222),
            "Teams session 'work' (Visible-Login, CDP :9222) started — zero tokens on disk."
        );
    }

    #[test]
    fn english_visible_login_mode_keeps_the_hyphenated_name() {
        let hub = english_hub();
        assert_eq!(hub.settings_visible_login_mode(), "Visible-Login");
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
    fn english_sip_preset_says_sip() {
        let hub = english_hub();
        assert_eq!(hub.settings_sip_preset(), "SIP");
    }

    #[test]
    fn english_talk_preset_says_talk() {
        let hub = english_hub();
        assert_eq!(hub.settings_talk_preset(), "Talk");
    }

    #[test]
    fn english_slack_preset_says_slack() {
        let hub = english_hub();
        assert_eq!(hub.settings_slack_preset(), "Slack");
    }

    #[test]
    fn english_matrix_preset_says_matrix() {
        let hub = english_hub();
        assert_eq!(hub.settings_matrix_preset(), "Matrix");
    }

    #[test]
    fn english_carddav_preset_says_carddav() {
        let hub = english_hub();
        assert_eq!(hub.settings_carddav_preset(), "CardDAV");
    }

    #[test]
    fn english_imap_mail_preset_says_imap_mail() {
        let hub = english_hub();
        assert_eq!(hub.settings_imap_mail_preset(), "IMAP Mail");
    }

    #[test]
    fn english_teams_org_preset_says_teams_org() {
        let hub = english_hub();
        assert_eq!(hub.settings_teams_org_preset(), "Teams Org");
    }

    #[test]
    fn english_google_calendar_preset_says_google_calendar() {
        let hub = english_hub();
        assert_eq!(hub.settings_google_calendar_preset(), "Google Calendar");
    }

    #[test]
    fn english_custom_caldav_preset_says_custom_caldav() {
        let hub = english_hub();
        assert_eq!(hub.settings_custom_caldav_preset(), "Custom CalDAV");
    }

    #[test]
    fn english_nextcloud_preset_says_nextcloud() {
        let hub = english_hub();
        assert_eq!(hub.settings_nextcloud_preset(), "Nextcloud");
    }

    #[test]
    fn english_icloud_preset_says_apple_icloud() {
        let hub = english_hub();
        assert_eq!(hub.settings_icloud_preset(), "Apple iCloud");
    }

    #[test]
    fn english_headless_button_keeps_the_mode_name() {
        let hub = english_hub();
        assert_eq!(hub.settings_headless_button(), "Headless");
    }

    #[test]
    fn english_visible_login_button_keeps_the_mode_name() {
        let hub = english_hub();
        assert_eq!(hub.settings_visible_login(), "Visible Login");
    }

    #[test]
    fn english_slack_user_id_label_keeps_the_api_name() {
        let hub = english_hub();
        assert_eq!(hub.settings_slack_user_id_label(), "Slack user_id (U…)");
    }

    #[test]
    fn english_mxid_label_keeps_the_api_name() {
        let hub = english_hub();
        assert_eq!(hub.settings_mxid_label(), "MXID (@user:server)");
    }

    #[test]
    fn english_slack_team_id_label_keeps_the_api_name() {
        let hub = english_hub();
        assert_eq!(hub.settings_slack_team_id_label(), "Slack team_id (T…)");
    }

    #[test]
    fn english_sip_help_names_the_softphone() {
        let hub = english_hub();
        assert_eq!(
            hub.settings_sip_hint(),
            "SIP softphone (UDP REGISTER, ADR-0008). Several extensions are possible; password only in the OS keyring."
        );
    }

    #[test]
    fn english_plugin_help_names_the_command_path() {
        let hub = english_hub();
        assert_eq!(
            hub.settings_plugin_hint(),
            "External chat plugin (ADR-0010 JSON-RPC). Command path; optional args in the username field; no secret on argv."
        );
    }

    #[test]
    fn english_talk_help_names_the_app_password() {
        let hub = english_hub();
        assert_eq!(
            hub.settings_talk_hint(),
            "Nextcloud Talk (ADR-0012): base URL + username + app password (not the login password) only in the keyring. Create the app password under Security → Devices & sessions in the Nextcloud web UI."
        );
    }

    #[test]
    fn english_slack_help_names_paste_or_oauth() {
        let hub = english_hub();
        assert_eq!(
            hub.settings_slack_hint(),
            "Slack (ADR-0011): paste team_id + user_id + token — or URL «oauth» plus client id/secret (env XBABEL_SLACK_CLIENT_*) for loopback PKCE."
        );
    }

    #[test]
    fn english_matrix_help_names_the_homeserver_and_mxid() {
        let hub = english_hub();
        assert_eq!(
            hub.settings_matrix_hint(),
            "Matrix chat provider (ADR-0009). Homeserver + MXID + device id (name field) + access token only in the keyring."
        );
    }

    #[test]
    fn english_carddav_help_merges_contacts_into_person() {
        let hub = english_hub();
        assert_eq!(
            hub.settings_carddav_hint(),
            "CardDAV address book source (iCloud/Nextcloud). Password only in the OS keyring — contacts merge into Person (ADR-0007)."
        );
    }

    #[test]
    fn english_imap_help_names_the_mail_history() {
        let hub = english_hub();
        assert_eq!(
            hub.settings_imap_hint(),
            "IMAP mail source (TLS, default port 993). Password only in the OS keyring — person mail history, not an inbox client (ADR-0007)."
        );
    }

    #[test]
    fn english_teams_personal_help_names_the_separate_profile() {
        let hub = english_hub();
        assert_eq!(
            hub.settings_teams_personal_hint(),
            "Microsoft Teams Personal (teams.live.com/v2/) with a separate Chromium profile and zero tokens on disk."
        );
    }

    #[test]
    fn english_teams_org_help_names_the_isolated_profile() {
        let hub = english_hub();
        assert_eq!(
            hub.settings_teams_org_hint(),
            "Microsoft Teams Org (teams.cloud.microsoft) with an isolated Chromium profile and zero tokens on disk (ADR-0004)."
        );
    }

    #[test]
    fn english_google_help_names_desktop_pkce() {
        let hub = english_hub();
        assert_eq!(
            hub.settings_google_hint(),
            "OAuth 2.0 desktop PKCE (client id/secret here or via XBABEL_GOOGLE_CLIENT_ID / XBABEL_GOOGLE_CLIENT_SECRET)."
        );
    }

    #[test]
    fn english_icloud_help_asks_for_an_app_specific_password() {
        let hub = english_hub();
        assert_eq!(
            hub.settings_icloud_hint(),
            "Apple iCloud needs an app-specific password (account.apple.com) and your Apple ID."
        );
    }

    #[test]
    fn english_teams_profile_line_names_the_profile() {
        let hub = english_hub();
        assert_eq!(
            hub.settings_teams_profile_line("work", "https://teams.example"),
            "Profile: work | https://teams.example"
        );
    }

    #[test]
    fn english_teams_session_says_inactive() {
        let hub = english_hub();
        assert_eq!(hub.settings_teams_inactive_state(), "Inactive");
    }

    #[test]
    fn english_teams_session_says_active_when_headless() {
        let hub = english_hub();
        assert_eq!(hub.settings_teams_headless_state(), "Active (Headless)");
    }

    #[test]
    fn english_teams_session_says_active_when_visible() {
        let hub = english_hub();
        assert_eq!(hub.settings_teams_visible_state(), "Active (Visible)");
    }

    #[test]
    fn english_mail_sync_notice_names_the_source() {
        let hub = english_hub();
        assert_eq!(
            hub.settings_mail_sync_notice("timeout", "Inbox"),
            "Mail sync: timeout (Inbox)"
        );
    }

    #[test]
    fn english_ics_default_name_says_ics_calendar() {
        let hub = english_hub();
        assert_eq!(hub.settings_ics_default_name(), "ICS calendar");
    }

    #[test]
    fn english_settings_check_session_says_check_session() {
        let hub = english_hub();
        assert_eq!(hub.settings_check_session(), "Check session");
    }

    #[test]
    fn english_teams_sessions_heading_keeps_zero_token() {
        let hub = english_hub();
        assert_eq!(
            hub.settings_teams_sessions_heading(),
            "Teams sessions (Zero-Token)"
        );
    }

    #[test]
    fn english_ics_help_says_the_feed_is_read_only() {
        let hub = english_hub();
        assert_eq!(
            hub.settings_ics_hint(),
            "Read-only ICS calendar feed (.ics HTTP/HTTPS URL)."
        );
    }

    #[test]
    fn english_sip_password_field_names_the_password() {
        let hub = english_hub();
        assert_eq!(hub.settings_sip_password_label(), "SIP password");
    }

    #[test]
    fn english_sip_username_field_names_the_extension() {
        let hub = english_hub();
        assert_eq!(
            hub.settings_sip_username_label(),
            "SIP username / extension"
        );
    }

    #[test]
    fn english_plugin_args_field_names_optional_arguments() {
        let hub = english_hub();
        assert_eq!(
            hub.settings_plugin_args_label(),
            "Plugin args (optional, space-separated)"
        );
    }

    #[test]
    fn english_nextcloud_password_field_names_an_app_password() {
        let hub = english_hub();
        assert_eq!(
            hub.settings_nextcloud_password_label(),
            "Nextcloud app password"
        );
    }

    #[test]
    fn english_nextcloud_username_field_names_nextcloud() {
        let hub = english_hub();
        assert_eq!(
            hub.settings_nextcloud_username_label(),
            "Nextcloud username"
        );
    }

    #[test]
    fn english_carddav_password_field_names_an_app_password() {
        let hub = english_hub();
        assert_eq!(
            hub.settings_carddav_password_label(),
            "CardDAV password / app password"
        );
    }

    #[test]
    fn english_carddav_username_field_names_carddav() {
        let hub = english_hub();
        assert_eq!(hub.settings_carddav_username_label(), "CardDAV username");
    }

    #[test]
    fn english_imap_password_field_names_an_app_password() {
        let hub = english_hub();
        assert_eq!(
            hub.settings_imap_password_label(),
            "IMAP password / app password"
        );
    }

    #[test]
    fn english_imap_username_field_names_imap() {
        let hub = english_hub();
        assert_eq!(hub.settings_imap_username_label(), "IMAP username");
    }

    #[test]
    fn english_google_secret_field_says_optional() {
        let hub = english_hub();
        assert_eq!(
            hub.settings_google_secret_label(),
            "Google client secret (optional)"
        );
    }

    #[test]
    fn english_google_client_id_field_names_oauth() {
        let hub = english_hub();
        assert_eq!(
            hub.settings_google_client_id_label(),
            "Google OAuth client ID"
        );
    }

    #[test]
    fn english_password_field_names_an_app_password() {
        let hub = english_hub();
        assert_eq!(hub.settings_app_password_label(), "Password / app password");
    }

    #[test]
    fn english_username_field_names_apple_id() {
        let hub = english_hub();
        assert_eq!(hub.settings_apple_id_label(), "Username / Apple ID");
    }

    #[test]
    fn english_server_url_field_names_the_feed() {
        let hub = english_hub();
        assert_eq!(hub.settings_server_url_label(), "Server / feed URL");
    }

    #[test]
    fn english_sip_registrar_field_names_the_registrar() {
        let hub = english_hub();
        assert_eq!(hub.settings_sip_registrar_label(), "SIP registrar");
    }

    #[test]
    fn english_plugin_command_field_names_the_path() {
        let hub = english_hub();
        assert_eq!(hub.settings_plugin_command_label(), "Plugin command (path)");
    }

    #[test]
    fn english_talk_url_field_names_the_base_url() {
        let hub = english_hub();
        assert_eq!(hub.settings_talk_url_label(), "Talk base URL (https://…)");
    }

    #[test]
    fn english_matrix_url_field_names_the_homeserver() {
        let hub = english_hub();
        assert_eq!(hub.settings_matrix_url_label(), "Matrix homeserver URL");
    }

    #[test]
    fn english_carddav_url_field_names_the_address_book() {
        let hub = english_hub();
        assert_eq!(hub.settings_carddav_url_label(), "CardDAV address book URL");
    }

    #[test]
    fn english_imap_host_field_names_the_host() {
        let hub = english_hub();
        assert_eq!(hub.settings_imap_host_label(), "IMAP host (optional :port)");
    }

    #[test]
    fn english_display_name_field_says_display_name() {
        let hub = english_hub();
        assert_eq!(hub.settings_display_name_label(), "Display name (optional)");
    }

    #[test]
    fn english_slack_name_field_says_team_name() {
        let hub = english_hub();
        assert_eq!(hub.settings_slack_name_label(), "Team name (optional)");
    }

    #[test]
    fn english_account_name_field_says_name() {
        let hub = english_hub();
        assert_eq!(hub.settings_account_name_label(), "Name");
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
    fn english_settings_says_the_translation_target_was_saved() {
        let hub = english_hub();
        assert_eq!(
            hub.settings_translation_target_saved(),
            "Translation target saved."
        );
    }

    #[test]
    fn english_settings_says_the_babelfish_model_was_saved() {
        let hub = english_hub();
        assert_eq!(
            hub.settings_babelfish_model_saved(),
            "Babelfish model saved."
        );
    }

    #[test]
    fn english_settings_says_the_ollama_url_was_saved() {
        let hub = english_hub();
        assert_eq!(hub.settings_ollama_saved(), "Ollama base URL saved.");
    }

    #[test]
    fn english_settings_says_the_jitsi_url_was_saved() {
        let hub = english_hub();
        assert_eq!(hub.settings_jitsi_saved(), "Jitsi base URL saved.");
    }

    #[test]
    fn english_settings_says_babelfish_is_off() {
        let hub = english_hub();
        assert_eq!(
            hub.settings_babelfish_toggled(false),
            "Babelfish turned off."
        );
    }

    #[test]
    fn english_settings_says_babelfish_is_on() {
        let hub = english_hub();
        assert_eq!(hub.settings_babelfish_toggled(true), "Babelfish turned on.");
    }

    #[test]
    fn english_personal_quiet_hours_names_personal_and_the_switch() {
        let hub = english_hub();
        assert_eq!(
            hub.settings_quiet_hours_line(ContextKind::Personal, 8, 18, false),
            "Personal (08-18h): Off"
        );
    }

    #[test]
    fn english_work_quiet_hours_names_work_and_the_switch() {
        let hub = english_hub();
        assert_eq!(
            hub.settings_quiet_hours_line(ContextKind::Work, 8, 18, true),
            "Work (08-18h): On"
        );
    }

    #[test]
    fn english_settings_says_the_chat_plugin_started() {
        let hub = english_hub();
        assert_eq!(
            hub.settings_plugin_started("bridge"),
            "Chat plugin 'bridge' started (stdio JSON-RPC)."
        );
    }

    #[test]
    fn english_settings_says_the_toggle_failed() {
        let hub = english_hub();
        assert_eq!(hub.settings_toggle_failed("busy"), "Toggle failed: busy");
    }

    #[test]
    fn english_settings_says_the_caldav_connection_failed() {
        let hub = english_hub();
        assert_eq!(
            hub.settings_caldav_connect_failed("401"),
            "CalDAV connection failed: 401"
        );
    }

    #[test]
    fn english_settings_says_google_oauth_failed() {
        let hub = english_hub();
        assert_eq!(
            hub.settings_google_oauth_failed("timeout"),
            "Google OAuth failed: timeout"
        );
    }

    #[test]
    fn english_settings_says_the_google_save_failed() {
        let hub = english_hub();
        assert_eq!(
            hub.settings_google_save_failed("full"),
            "Google save failed: full"
        );
    }

    #[test]
    fn english_settings_says_saving_the_teams_account_failed() {
        let hub = english_hub();
        assert_eq!(
            hub.settings_teams_save_failed("full"),
            "Saving the Teams account failed: full"
        );
    }

    #[test]
    fn english_settings_says_an_ics_subscription_was_added() {
        let hub = english_hub();
        assert_eq!(
            hub.settings_ics_added("Feeds"),
            "ICS subscription 'Feeds' added."
        );
    }

    #[test]
    fn english_settings_says_no_calendars_were_found() {
        let hub = english_hub();
        assert_eq!(
            hub.settings_no_calendars_found(),
            "Connected, but no calendars were found."
        );
    }

    #[test]
    fn english_settings_says_it_is_looking_for_calendars() {
        let hub = english_hub();
        assert_eq!(
            hub.settings_discovering_calendars(),
            "Connecting and looking for calendars…"
        );
    }

    #[test]
    fn english_settings_says_the_slack_browser_is_open() {
        let hub = english_hub();
        assert_eq!(
            hub.settings_slack_oauth_waiting(),
            "Browser opened — confirm Slack OAuth (timeout 120s)…"
        );
    }

    #[test]
    fn english_settings_says_the_google_browser_is_open() {
        let hub = english_hub();
        assert_eq!(
            hub.settings_google_oauth_waiting(),
            "Browser opened — confirm Google OAuth in the browser (timeout 120s)…"
        );
    }

    #[test]
    fn english_settings_names_missing_slack_oauth_client() {
        let hub = english_hub();
        assert_eq!(
            hub.settings_slack_oauth_client_missing(),
            "Slack OAuth: client id (username) and client secret (password), or the XBABEL_SLACK_CLIENT_* environment variables."
        );
    }

    #[test]
    fn english_settings_asks_for_slack_paste_credentials() {
        let hub = english_hub();
        assert_eq!(
            hub.settings_need_slack_paste(),
            "For Slack paste, enter the user id and user token."
        );
    }

    #[test]
    fn english_settings_asks_for_a_slack_team_or_oauth() {
        let hub = english_hub();
        assert_eq!(
            hub.settings_enter_slack_team(),
            "Enter a Slack team_id, or «oauth» for loopback PKCE."
        );
    }

    #[test]
    fn english_settings_asks_for_matrix_credentials() {
        let hub = english_hub();
        assert_eq!(
            hub.settings_need_matrix_credentials(),
            "For Matrix, enter the MXID and access token."
        );
    }

    #[test]
    fn english_settings_asks_for_caldav_credentials() {
        let hub = english_hub();
        assert_eq!(
            hub.settings_need_caldav_credentials(),
            "For CalDAV, enter a username and password."
        );
    }

    #[test]
    fn english_settings_asks_for_sip_credentials() {
        let hub = english_hub();
        assert_eq!(
            hub.settings_need_sip_credentials(),
            "For SIP, enter a username and password."
        );
    }

    #[test]
    fn english_settings_asks_for_talk_credentials() {
        let hub = english_hub();
        assert_eq!(
            hub.settings_need_talk_credentials(),
            "For Talk, enter a username and an app password."
        );
    }

    #[test]
    fn english_settings_asks_for_carddav_credentials() {
        let hub = english_hub();
        assert_eq!(
            hub.settings_need_carddav_credentials(),
            "For CardDAV, enter a username and password."
        );
    }

    #[test]
    fn english_settings_asks_for_imap_credentials() {
        let hub = english_hub();
        assert_eq!(
            hub.settings_need_imap_credentials(),
            "For IMAP, enter a username and password."
        );
    }

    #[test]
    fn english_settings_asks_for_a_sip_registrar() {
        let hub = english_hub();
        assert_eq!(hub.settings_enter_sip_registrar(), "Enter a SIP registrar.");
    }

    #[test]
    fn english_settings_asks_for_a_plugin_command_path() {
        let hub = english_hub();
        assert_eq!(
            hub.settings_enter_plugin_path(),
            "Enter a plugin command path."
        );
    }

    #[test]
    fn english_settings_asks_for_the_talk_base_url() {
        let hub = english_hub();
        assert_eq!(hub.settings_enter_talk_url(), "Enter the Talk base URL.");
    }

    #[test]
    fn english_settings_asks_for_a_matrix_homeserver_url() {
        let hub = english_hub();
        assert_eq!(
            hub.settings_enter_matrix_url(),
            "Enter a Matrix homeserver URL."
        );
    }

    #[test]
    fn english_settings_asks_for_a_carddav_url() {
        let hub = english_hub();
        assert_eq!(hub.settings_enter_carddav_url(), "Enter a CardDAV URL.");
    }

    #[test]
    fn english_settings_asks_for_an_imap_host() {
        let hub = english_hub();
        assert_eq!(hub.settings_enter_imap_host(), "Enter an IMAP host.");
    }

    #[test]
    fn english_settings_asks_for_a_url() {
        let hub = english_hub();
        assert_eq!(hub.settings_enter_url(), "Enter a URL.");
    }

    #[test]
    fn english_teams_submit_says_open_teams_login() {
        let store = SqliteHubStore::open_in_memory().expect("store");
        let mut hub = HubController::boot(HubConfig::default(), Box::new(store)).expect("boot");
        hub.resolve_interface_language("en");
        assert_eq!(
            hub.settings_open_teams_login(),
            "Open Teams login (Visible)"
        );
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
        assert_eq!(today.label, "Today");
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
        assert_eq!(calendar.label, "Calendar");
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
        assert_eq!(chats.label, "Chats (soon)");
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
        assert_eq!(calls.label, "Calls (soon)");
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
        assert_eq!(drafts.label, "Drafts (0)");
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
        assert_eq!(today.label, "Today");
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
}
