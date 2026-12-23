use super::*;

impl HubController {
    fn connect_phrase(&self, german: &'static str, english: &'static str) -> &'static str {
        match self.interface_language {
            InterfaceLanguage::German => german,
            InterfaceLanguage::English => english,
        }
    }

    pub fn settings_apple_hint(&self) -> &'static str {
        self.connect_phrase(
            "Apple iCloud braucht ein App-spezifisches Passwort (account.apple.com) und die Apple-ID.",
            "Apple iCloud needs an app-specific password (account.apple.com) and the Apple ID.",
        )
    }

    pub fn settings_nextcloud_hint(&self) -> &'static str {
        self.connect_phrase(
            "Nextcloud-Basis-URL eingeben. `/remote.php/dav` wird ergänzt.",
            "Enter the Nextcloud base URL. `/remote.php/dav` is added.",
        )
    }

    pub fn settings_custom_caldav_hint(&self) -> &'static str {
        self.connect_phrase(
            "Basis-URL oder CalDAV-Endpunkt. `.well-known/caldav` wird aufgelöst.",
            "Base URL or CalDAV endpoint. `.well-known/caldav` is resolved.",
        )
    }

    pub fn settings_google_hint(&self) -> &'static str {
        self.connect_phrase(
            "Google Kalender über OAuth. Die OAuth-Client-ID und das optionale Geheimnis bleiben im OS-Schlüsselbund.",
            "Google Calendar via OAuth. The OAuth client ID and optional secret stay in the OS keyring.",
        )
    }

    pub fn settings_teams_org_hint(&self) -> &'static str {
        self.connect_phrase(
            "Microsoft Teams Org (teams.cloud.microsoft) mit eigenem Chromium-Profil. Geheimnisse bleiben im OS-Schlüsselbund.",
            "Microsoft Teams Org (teams.cloud.microsoft) with its own Chromium profile. Secrets stay in the OS keyring.",
        )
    }

    pub fn settings_teams_personal_hint(&self) -> &'static str {
        self.connect_phrase(
            "Microsoft Teams Privat (teams.live.com/v2/) mit eigenem Chromium-Profil. Geheimnisse bleiben im OS-Schlüsselbund.",
            "Microsoft Teams Personal (teams.live.com/v2/) with its own Chromium profile. Secrets stay in the OS keyring.",
        )
    }

    pub fn settings_ics_hint(&self) -> &'static str {
        self.connect_phrase(
            "Schreibgeschützter ICS-Kalender (HTTP- oder HTTPS-Adresse).",
            "Read-only ICS calendar (HTTP or HTTPS address).",
        )
    }

    pub fn settings_imap_hint(&self) -> &'static str {
        self.connect_phrase(
            "IMAP-Mail. Das Passwort bleibt im OS-Schlüsselbund.",
            "IMAP mail. The password stays in the OS keyring.",
        )
    }

    pub fn settings_carddav_hint(&self) -> &'static str {
        self.connect_phrase(
            "CardDAV-Adressbuch. Das Passwort bleibt im OS-Schlüsselbund.",
            "CardDAV address book. The password stays in the OS keyring.",
        )
    }

    pub fn settings_matrix_hint(&self) -> &'static str {
        self.connect_phrase(
            "Matrix. Homeserver, MXID und ein Zugriffstoken aus deinem Matrix-Client; die Anmeldung mit Passwort ist nicht umgesetzt. Das Token bleibt im OS-Schlüsselbund.",
            "Matrix. Homeserver, MXID, and an access token from your Matrix client; password login is not implemented. The token stays in the OS keyring.",
        )
    }

    pub fn settings_slack_hint(&self) -> &'static str {
        self.connect_phrase(
            "Das Slack-Benutzer-OAuth-Token kommt aus der Slack-App unter OAuth & Permissions, beginnt mit xoxp-, Token-Rotation bleibt aus, und xoxe. wird abgelehnt. Nötige Scopes: groups:read, groups:history, groups:write, im:read, im:history, im:write, mpim:read, mpim:history, mpim:write, chat:write, users:read, reactions:write. Das Geheimnis bleibt im OS-Schlüsselbund.",
            "The Slack user OAuth token comes from the Slack app under OAuth & Permissions, starts with xoxp-, token rotation stays off, and xoxe. is refused. Required scopes: groups:read, groups:history, groups:write, im:read, im:history, im:write, mpim:read, mpim:history, mpim:write, chat:write, users:read, reactions:write. The secret stays in the OS keyring.",
        )
    }

    pub fn settings_connect_account(&self) -> &'static str {
        self.connect_phrase("Verbinden", "Connect")
    }

    pub fn settings_talk_hint(&self) -> &'static str {
        self.connect_phrase(
            "Nextcloud Talk: Basis-URL, Benutzername und App-Passwort (nicht das Konto-Passwort) nur im OS-Schlüsselbund. App-Passwort unter Sicherheit → Geräte & Sitzungen erstellen.",
            "Nextcloud Talk: base URL, username, and app password (not the account password) stay in the OS keyring. Create the app password under Security → Devices & sessions.",
        )
    }

    pub fn settings_plugin_hint(&self) -> &'static str {
        self.connect_phrase(
            "Externes Chat-Plugin. Nur der Befehlspfad, kein Geheimnis in den Argumenten.",
            "External chat plugin. Command path only, with no secret in the arguments.",
        )
    }

    pub fn settings_sip_hint(&self) -> &'static str {
        self.connect_phrase(
            "SIP-Telefon. Das Passwort bleibt im OS-Schlüsselbund.",
            "SIP phone. The password stays in the OS keyring.",
        )
    }

    pub fn settings_onboarding_group_chat(&self) -> &'static str {
        self.connect_phrase("Chat", "Chat")
    }

    pub fn settings_onboarding_group_calendar(&self) -> &'static str {
        self.connect_phrase("Kalender", "Calendar")
    }

    pub fn settings_onboarding_group_mail(&self) -> &'static str {
        self.connect_phrase("Mail", "Mail")
    }

    pub fn settings_onboarding_group_contacts(&self) -> &'static str {
        self.connect_phrase("Kontakte", "Contacts")
    }

    pub fn settings_onboarding_group_calls(&self) -> &'static str {
        self.connect_phrase("Anrufe", "Calls")
    }

    pub fn settings_name_label(&self) -> &'static str {
        self.connect_phrase("Name", "Name")
    }

    pub fn settings_display_name_label(&self) -> &'static str {
        self.connect_phrase("Anzeigename (optional)", "Display name (optional)")
    }

    pub fn settings_matrix_device_label(&self) -> &'static str {
        self.connect_phrase(
            "Geräte-ID (leer lässt XBABEL)",
            "Device ID (empty keeps XBABEL)",
        )
    }

    pub fn settings_server_url_label(&self) -> &'static str {
        self.connect_phrase("Server- oder Feed-Adresse", "Server or feed address")
    }

    pub fn settings_imap_host_label(&self) -> &'static str {
        self.connect_phrase("IMAP-Host (optional :Port)", "IMAP host (optional :port)")
    }

    pub fn settings_carddav_url_label(&self) -> &'static str {
        self.connect_phrase("CardDAV-Adresse", "CardDAV address")
    }

    pub fn settings_matrix_url_label(&self) -> &'static str {
        self.connect_phrase("Matrix-Homeserver-Adresse", "Matrix homeserver address")
    }

    pub fn settings_talk_url_label(&self) -> &'static str {
        self.connect_phrase("Talk-Basis-Adresse", "Talk base address")
    }

    pub fn settings_plugin_command_label(&self) -> &'static str {
        self.connect_phrase("Plugin-Befehl (Pfad)", "Plugin command (path)")
    }

    pub fn settings_sip_registrar_label(&self) -> &'static str {
        self.connect_phrase("SIP-Registrar", "SIP registrar")
    }

    pub fn settings_caldav_url_label(&self) -> &'static str {
        self.connect_phrase("CalDAV-Adresse", "CalDAV address")
    }

    pub fn settings_nextcloud_url_label(&self) -> &'static str {
        self.connect_phrase("Nextcloud-Adresse", "Nextcloud address")
    }

    pub fn settings_ics_url_label(&self) -> &'static str {
        self.connect_phrase("ICS-Adresse", "ICS address")
    }

    pub fn settings_connect_color_label(&self) -> &'static str {
        self.connect_phrase("ICS-Farbe", "ICS color")
    }

    pub fn settings_apple_id_label(&self) -> &'static str {
        self.connect_phrase("Apple-ID", "Apple ID")
    }

    pub fn settings_plain_username_label(&self) -> &'static str {
        self.connect_phrase("Benutzername", "Username")
    }

    pub fn settings_apple_secret_label(&self) -> &'static str {
        self.connect_phrase("App-spezifisches Passwort", "App-specific password")
    }

    pub fn settings_app_password_label(&self) -> &'static str {
        self.connect_phrase("App-Passwort", "App password")
    }

    pub fn settings_password_label(&self) -> &'static str {
        self.connect_phrase("Passwort", "Password")
    }

    pub fn settings_google_client_label(&self) -> &'static str {
        self.connect_phrase("Google OAuth Client-ID", "Google OAuth client ID")
    }

    pub fn settings_imap_user_label(&self) -> &'static str {
        self.connect_phrase("IMAP-Benutzername", "IMAP username")
    }

    pub fn settings_carddav_user_label(&self) -> &'static str {
        self.connect_phrase("CardDAV-Benutzername", "CardDAV username")
    }

    pub fn settings_matrix_user_label(&self) -> &'static str {
        self.connect_phrase("MXID (@user:server)", "MXID (@user:server)")
    }

    pub fn settings_talk_user_label(&self) -> &'static str {
        self.connect_phrase("Nextcloud-Benutzername", "Nextcloud username")
    }

    pub fn settings_plugin_args_label(&self) -> &'static str {
        self.connect_phrase("Plugin-Argumente (optional)", "Plugin arguments (optional)")
    }

    pub fn settings_sip_user_label(&self) -> &'static str {
        self.connect_phrase("SIP-Benutzername", "SIP username")
    }

    pub fn settings_google_secret_label(&self) -> &'static str {
        self.connect_phrase(
            "Google-Client-Geheimnis (optional)",
            "Google client secret (optional)",
        )
    }

    pub fn settings_imap_secret_label(&self) -> &'static str {
        self.connect_phrase(
            "IMAP-Passwort oder App-Passwort",
            "IMAP password or app password",
        )
    }

    pub fn settings_carddav_secret_label(&self) -> &'static str {
        self.connect_phrase(
            "CardDAV-Passwort oder App-Passwort",
            "CardDAV password or app password",
        )
    }

    /// The Matrix secret is an access token; password login is not implemented.
    pub fn settings_matrix_token_label(&self) -> &'static str {
        self.connect_phrase("Matrix-Zugriffstoken", "Matrix access token")
    }

    pub fn settings_slack_secret_label(&self) -> &'static str {
        self.connect_phrase("Slack-Benutzer-OAuth-Token", "Slack user OAuth token")
    }

    pub fn settings_slack_reauthentication_label(&self) -> &'static str {
        self.connect_phrase("Slack User OAuth Token", "Slack User OAuth Token")
    }

    pub fn settings_reauthentication_failed(&self) -> &'static str {
        self.connect_phrase(
            "Erneut anmelden ist fehlgeschlagen. Das gespeicherte Geheimnis bleibt unverändert.",
            "Signing in again failed. The stored secret is unchanged.",
        )
    }

    pub fn settings_talk_secret_label(&self) -> &'static str {
        self.connect_phrase("Nextcloud-App-Passwort", "Nextcloud app password")
    }

    pub fn settings_sip_secret_label(&self) -> &'static str {
        self.connect_phrase("SIP-Passwort", "SIP password")
    }

    pub fn settings_teams_sessions_heading(&self) -> &'static str {
        self.connect_phrase("Teams-Sessions", "Teams Sessions")
    }

    pub fn settings_teams_active_with_window(&self) -> &'static str {
        self.connect_phrase("Aktiv (mit Fenster)", "Active (with a window)")
    }

    pub fn settings_teams_active_without_window(&self) -> &'static str {
        self.connect_phrase("Aktiv (ohne Fenster)", "Active (no window)")
    }

    /// A Teams **Session** start that the **Hub** has not taken yet.
    pub fn settings_teams_starting(&self) -> &'static str {
        self.connect_phrase("Teams startet…", "Teams is starting…")
    }

    pub fn settings_teams_inactive(&self) -> &'static str {
        self.connect_phrase("Inaktiv", "Inactive")
    }

    pub fn settings_teams_open_window(&self) -> &'static str {
        self.connect_phrase("Fenster öffnen", "Open window")
    }

    /// Notice after «Fenster öffnen» brought the Teams window up.
    pub fn settings_teams_window_shown(&self) -> &'static str {
        self.connect_phrase("Teams-Session sichtbar.", "Teams session visible.")
    }

    /// Notice after «Fenster öffnen» could not bring the Teams window up.
    pub fn settings_teams_window_failed(&self) -> &'static str {
        self.connect_phrase(
            "Teams-Fenster konnte nicht geöffnet werden.",
            "The Teams window could not be opened.",
        )
    }

    /// Notice after «Stoppen» ended the Teams **Session**.
    pub fn settings_teams_session_stopped(&self) -> &'static str {
        self.connect_phrase("Teams-Session gestoppt.", "Teams session stopped.")
    }

    pub fn settings_teams_without_window(&self) -> &'static str {
        self.connect_phrase("Ohne Fenster", "No window")
    }

    pub fn settings_teams_check_session(&self) -> &'static str {
        self.connect_phrase("Session prüfen", "Check Session")
    }

    pub fn settings_teams_profile_line(&self, partition: &str, url: &str) -> String {
        match self.interface_language {
            InterfaceLanguage::German => format!("Profil: {partition} | {url}"),
            InterfaceLanguage::English => format!("Profile: {partition} | {url}"),
        }
    }

    pub fn settings_teams_started(&self, name: &str, with_window: bool) -> String {
        let mode = if with_window {
            self.settings_teams_open_window()
        } else {
            self.settings_teams_without_window()
        };
        match self.interface_language {
            InterfaceLanguage::German => format!("Teams-Session «{name}» gestartet ({mode})."),
            InterfaceLanguage::English => format!("Teams Session «{name}» started ({mode})."),
        }
    }

    pub fn settings_teams_check_result(&self, connected: bool, needs_sign_in: bool) -> String {
        let health = if connected {
            self.connect_phrase("verbunden", "connected")
        } else if needs_sign_in {
            self.connect_phrase("Anmeldung nötig", "sign-in needed")
        } else {
            self.connect_phrase("offline", "offline")
        };
        match self.interface_language {
            InterfaceLanguage::German => format!("Teams-Session: {health}"),
            InterfaceLanguage::English => format!("Teams Session: {health}"),
        }
    }

    /// «… is missing» for one required field of a connect form.
    pub(super) fn settings_missing_connect_field(
        &self,
        kind: OnboardingProviderKind,
        id: OnboardingConnectFieldId,
    ) -> &'static str {
        use OnboardingConnectFieldId as Field;
        use OnboardingProviderKind as Kind;
        match (kind, id) {
            (Kind::GoogleWorkspace, _) => self.settings_google_client_id_missing(),
            (Kind::Ics, _) => {
                self.connect_phrase("Die ICS-Adresse fehlt.", "ICS address is missing.")
            }
            (Kind::Nextcloud, Field::Url) => self.connect_phrase(
                "Die Nextcloud-Adresse fehlt.",
                "Nextcloud address is missing.",
            ),
            (Kind::Nextcloud, Field::Username) => self.connect_phrase(
                "Der Nextcloud-Benutzername fehlt.",
                "Nextcloud username is missing.",
            ),
            (Kind::Nextcloud, _) => {
                self.connect_phrase("Das App-Passwort fehlt.", "App password is missing.")
            }
            (Kind::AppleIcloud, Field::Username) => {
                self.connect_phrase("Die Apple-ID fehlt.", "Apple ID is missing.")
            }
            (Kind::AppleIcloud, Field::Secret) => self.connect_phrase(
                "Das App-spezifische Passwort fehlt.",
                "App-specific password is missing.",
            ),
            (Kind::Imap, Field::Url) => {
                self.connect_phrase("Der IMAP-Host fehlt.", "IMAP host is missing.")
            }
            (Kind::Imap, Field::Username) => {
                self.connect_phrase("Der IMAP-Benutzername fehlt.", "IMAP username is missing.")
            }
            (Kind::Imap, _) => {
                self.connect_phrase("Das IMAP-Passwort fehlt.", "IMAP password is missing.")
            }
            (Kind::CardDav, Field::Url) => {
                self.connect_phrase("Die CardDAV-Adresse fehlt.", "CardDAV address is missing.")
            }
            (Kind::CardDav, Field::Username) => self.connect_phrase(
                "Der CardDAV-Benutzername fehlt.",
                "CardDAV username is missing.",
            ),
            (Kind::CardDav, _) => self.connect_phrase(
                "Das CardDAV-Passwort fehlt.",
                "CardDAV password is missing.",
            ),
            (Kind::SipVoip, Field::Url) => {
                self.connect_phrase("Der SIP-Registrar fehlt.", "SIP registrar is missing.")
            }
            (Kind::SipVoip, Field::Username) => {
                self.connect_phrase("Der SIP-Benutzername fehlt.", "SIP username is missing.")
            }
            (Kind::SipVoip, _) => {
                self.connect_phrase("Das SIP-Passwort fehlt.", "SIP password is missing.")
            }
            (_, Field::Url) => {
                self.connect_phrase("Die CalDAV-Adresse fehlt.", "CalDAV address is missing.")
            }
            (_, Field::Username) => self.connect_phrase(
                "Der CalDAV-Benutzername fehlt.",
                "CalDAV username is missing.",
            ),
            _ => self.connect_phrase("Das CalDAV-Passwort fehlt.", "CalDAV password is missing."),
        }
    }

    pub fn settings_ics_default_name(&self) -> &'static str {
        self.connect_phrase("ICS-Kalender", "ICS calendar")
    }

    pub fn settings_ics_added(&self, name: &str) -> String {
        match self.interface_language {
            InterfaceLanguage::German => format!("ICS-Abo «{name}» hinzugefügt."),
            InterfaceLanguage::English => format!("ICS subscription «{name}» added."),
        }
    }

    pub fn settings_imap_connected(&self, name: &str) -> String {
        match self.interface_language {
            InterfaceLanguage::German => {
                format!("IMAP-Konto «{name}» verbunden. Das Passwort bleibt im OS-Schlüsselbund.")
            }
            InterfaceLanguage::English => {
                format!("IMAP account «{name}» connected. The password stays in the OS keyring.")
            }
        }
    }

    pub fn settings_carddav_connected(&self, name: &str) -> String {
        match self.interface_language {
            InterfaceLanguage::German => format!(
                "CardDAV-Adressbuch «{name}» verbunden. Das Passwort bleibt im OS-Schlüsselbund."
            ),
            InterfaceLanguage::English => format!(
                "CardDAV address book «{name}» connected. The password stays in the OS keyring."
            ),
        }
    }

    pub fn settings_need_matrix_url(&self) -> &'static str {
        self.connect_phrase(
            "Bitte eine Matrix-Homeserver-Adresse eingeben.",
            "Enter a Matrix homeserver address.",
        )
    }

    pub fn settings_need_matrix_mxid(&self) -> &'static str {
        self.connect_phrase("Die MXID fehlt.", "MXID is missing.")
    }

    pub fn settings_need_matrix_token(&self) -> &'static str {
        self.connect_phrase(
            "Das Matrix-Zugriffstoken fehlt.",
            "Matrix access token is missing.",
        )
    }

    pub fn settings_matrix_connected(&self, name: &str, device: &str) -> String {
        match self.interface_language {
            InterfaceLanguage::German => format!(
                "Matrix-Account «{name}» verbunden. Das Geheimnis bleibt im OS-Schlüsselbund (Gerät {device})."
            ),
            InterfaceLanguage::English => format!(
                "Matrix Account «{name}» connected. The secret stays in the OS keyring (device {device})."
            ),
        }
    }

    pub fn settings_slack_need_client(&self) -> &'static str {
        self.connect_phrase(
            "Slack OAuth braucht eine Client-ID und ein Client-Geheimnis.",
            "Slack OAuth needs a client ID and a client secret.",
        )
    }

    pub fn settings_checking_slack_token(&self) -> &'static str {
        self.connect_phrase("Token wird geprüft…", "Checking the token…")
    }

    pub(crate) fn settings_reauthentication_secret_missing(&self) -> &'static str {
        self.connect_phrase(
            "Bitte zuerst das neue Geheimnis eingeben.",
            "Enter the new secret first.",
        )
    }

    pub(super) fn settings_sign_in_rejected(&self) -> &'static str {
        self.connect_phrase(
            "Der Server hat die Anmeldung abgelehnt. Bitte die Angaben im Formular prüfen und erneut versuchen.",
            "The server rejected the sign-in. Check the values in the form and try again.",
        )
    }

    pub(super) fn settings_address_incomplete(&self) -> &'static str {
        self.connect_phrase(
            "Die Adresse ist unvollständig. Bitte mit https:// davor eingeben.",
            "The address is not complete. Enter it with https:// in front.",
        )
    }

    pub(super) fn settings_https_required(&self) -> &'static str {
        self.connect_phrase(
            "Zugangsdaten gehen nur über https. Bitte eine https://-Adresse eingeben.",
            "Credentials go only over https. Enter an https:// address.",
        )
    }

    pub(super) fn settings_other_host_refused(&self) -> &'static str {
        self.connect_phrase(
            "Der Server verweist auf einen anderen Host. Bitte die Adresse prüfen.",
            "The server pointed to another host. Check the address.",
        )
    }

    pub(super) fn settings_mxid_invalid(&self) -> &'static str {
        self.connect_phrase(
            "Die MXID muss die Form @user:example.org haben.",
            "The MXID must look like @user:example.org.",
        )
    }

    pub(super) fn settings_browser_sign_in_not_finished(&self) -> &'static str {
        self.connect_phrase(
            "Die Anmeldung im Browser wurde nicht abgeschlossen. Bitte erneut starten.",
            "The browser sign-in was not completed. Start it again.",
        )
    }

    /// The fallback sentence of a failed connect: what to check for this **Provider**.
    pub(super) fn settings_connect_failed_for(&self, kind: OnboardingProviderKind) -> &'static str {
        use OnboardingProviderKind as Kind;
        let (german, english) = match kind {
            Kind::TeamsOrg | Kind::TeamsPersonal => (
                "Der Teams-Account wurde nicht gespeichert. Bitte erneut versuchen.",
                "The Teams Account was not saved. Try again.",
            ),
            Kind::GoogleWorkspace => (
                "Google-Anmeldung fehlgeschlagen. Bitte OAuth-Client-ID und Geheimnis prüfen und erneut starten.",
                "Google sign-in failed. Check the OAuth client id and secret, then start it again.",
            ),
            Kind::AppleIcloud | Kind::Nextcloud | Kind::CustomCaldav => (
                "Kalender nicht geladen. Bitte Adresse, Benutzername und Passwort prüfen und erneut versuchen.",
                "Calendars were not loaded. Check the address, username and password, then try again.",
            ),
            Kind::Ics => (
                "Der ICS-Feed wurde nicht hinzugefügt. Bitte die Adresse prüfen und erneut versuchen.",
                "The ICS feed was not added. Check the address, then try again.",
            ),
            Kind::Slack => (
                "Slack wurde nicht verbunden. Bitte Token und Netzwerk prüfen und erneut versuchen.",
                "Slack was not connected. Check the token and the network, then try again.",
            ),
            Kind::Matrix => (
                "Matrix wurde nicht verbunden. Bitte Homeserver, MXID und Zugriffstoken prüfen.",
                "Matrix was not connected. Check the homeserver, MXID and access token.",
            ),
            Kind::NextcloudTalk => (
                "Talk wurde nicht verbunden. Bitte Adresse, Benutzername und App-Passwort prüfen.",
                "Talk was not connected. Check the address, username and app password.",
            ),
            Kind::SipVoip => (
                "SIP wurde nicht verbunden. Bitte Registrar, Benutzername und Passwort prüfen.",
                "SIP was not connected. Check the registrar, username and password.",
            ),
            Kind::Imap => (
                "IMAP wurde nicht verbunden. Bitte Host, Benutzername und Passwort prüfen.",
                "IMAP was not connected. Check the host, username and password.",
            ),
            Kind::CardDav => (
                "CardDAV wurde nicht verbunden. Bitte Adresse, Benutzername und Passwort prüfen.",
                "CardDAV was not connected. Check the address, username and password.",
            ),
            Kind::IpcPlugin => (
                "Das Plugin wurde nicht gestartet. Bitte den Befehlspfad prüfen.",
                "The plugin was not started. Check the command path.",
            ),
        };
        self.connect_phrase(german, english)
    }

    pub fn settings_browser_slack(&self) -> &'static str {
        self.connect_phrase(
            "Browser geöffnet. Bitte Slack bestätigen.",
            "Browser opened. Confirm Slack there.",
        )
    }

    pub fn settings_start_slack_sign_in(&self) -> &'static str {
        self.connect_phrase("Slack-Anmeldung starten", "Start Slack sign-in")
    }

    pub fn settings_slack_connected(&self, name: &str) -> String {
        match self.interface_language {
            InterfaceLanguage::German => format!(
                "Slack-Account «{name}» verbunden. Das Geheimnis bleibt im OS-Schlüsselbund."
            ),
            InterfaceLanguage::English => {
                format!("Slack Account «{name}» connected. The secret stays in the OS keyring.")
            }
        }
    }

    pub fn settings_slack_need_secret(&self) -> &'static str {
        self.connect_phrase(
            "Das Slack-Benutzer-OAuth-Token fehlt.",
            "Slack user OAuth token is missing.",
        )
    }

    pub fn settings_need_talk_url(&self) -> &'static str {
        self.connect_phrase(
            "Bitte die Talk-Basis-Adresse eingeben.",
            "Enter the Talk base address.",
        )
    }

    pub fn settings_need_talk_username(&self) -> &'static str {
        self.connect_phrase(
            "Der Nextcloud-Benutzername fehlt.",
            "Nextcloud username is missing.",
        )
    }

    pub fn settings_need_talk_app_password(&self) -> &'static str {
        self.connect_phrase(
            "Das Nextcloud-App-Passwort fehlt.",
            "Nextcloud app password is missing.",
        )
    }

    pub fn settings_talk_connected(&self, name: &str) -> String {
        match self.interface_language {
            InterfaceLanguage::German => format!(
                "Talk-Account «{name}» verbunden. Das App-Passwort bleibt im OS-Schlüsselbund."
            ),
            InterfaceLanguage::English => format!(
                "Talk Account «{name}» connected. The app password stays in the OS keyring."
            ),
        }
    }

    pub fn settings_need_plugin_path(&self) -> &'static str {
        self.connect_phrase(
            "Bitte einen Plugin-Befehlspfad eingeben.",
            "Enter a plugin command path.",
        )
    }

    pub fn settings_plugin_started(&self, name: &str) -> String {
        match self.interface_language {
            InterfaceLanguage::German => format!("Chat-Plugin «{name}» gestartet."),
            InterfaceLanguage::English => format!("Chat plugin «{name}» started."),
        }
    }

    pub fn settings_sip_connected(&self, name: &str) -> String {
        match self.interface_language {
            InterfaceLanguage::German => {
                format!("SIP-Account «{name}» verbunden. Das Passwort bleibt im OS-Schlüsselbund.")
            }
            InterfaceLanguage::English => {
                format!("SIP Account «{name}» connected. The password stays in the OS keyring.")
            }
        }
    }

    pub fn settings_caldav_empty(&self) -> &'static str {
        self.connect_phrase(
            "Verbunden, aber keine Kalender gefunden.",
            "Connected, but no calendars were found.",
        )
    }

    pub fn settings_caldav_connected(&self, count: usize, name: &str) -> String {
        match self.interface_language {
            InterfaceLanguage::German => format!(
                "{count} Kalender für «{name}» verbunden. Das Passwort bleibt im OS-Schlüsselbund."
            ),
            InterfaceLanguage::English => format!(
                "{count} calendars for «{name}» connected. The password stays in the OS keyring."
            ),
        }
    }

    pub fn settings_caldav_searching(&self) -> &'static str {
        self.connect_phrase(
            "Verbinde und suche Kalender…",
            "Connecting and looking for calendars…",
        )
    }

    pub fn settings_browser_google(&self) -> &'static str {
        self.connect_phrase(
            "Browser geöffnet. Bitte Google bestätigen.",
            "Browser opened. Confirm Google there.",
        )
    }

    pub fn settings_google_connected(&self, count: usize, name: &str) -> String {
        match self.interface_language {
            InterfaceLanguage::German => format!(
                "{count} Google-Kalender für «{name}» verbunden. Das Geheimnis bleibt im OS-Schlüsselbund."
            ),
            InterfaceLanguage::English => format!(
                "{count} Google calendars for «{name}» connected. The secret stays in the OS keyring."
            ),
        }
    }

    pub fn settings_google_no_refresh(&self) -> &'static str {
        self.connect_phrase(
            "Google hat kein Auffrisch-Geheimnis zurückgegeben.",
            "Google did not return a refresh secret.",
        )
    }

    pub fn settings_toggle_failed(&self, error: &str) -> String {
        match self.interface_language {
            InterfaceLanguage::German => format!("Umschalten fehlgeschlagen: {error}"),
            InterfaceLanguage::English => format!("Could not switch: {error}"),
        }
    }

    pub fn settings_mail_sync_notice(&self, message: &str, source: &str) -> String {
        let message = self.settings_shown_message(message);
        match self.interface_language {
            InterfaceLanguage::German => format!("Mail-Sync: {message} ({source})"),
            InterfaceLanguage::English => format!("Mail sync: {message} ({source})"),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use xbabel_store::SqliteHubStore;

    fn hub_in(language: &str) -> HubController {
        let store = SqliteHubStore::open_in_memory().expect("store");
        let mut hub = HubController::boot(HubConfig::default(), Box::new(store)).expect("boot");
        hub.resolve_interface_language(language);
        hub
    }

    #[test]
    fn english_teams_org_hint_has_no_disk_token_jargon() {
        let hint = hub_in("en").settings_teams_org_hint();
        assert_eq!(
            hint,
            "Microsoft Teams Org (teams.cloud.microsoft) with its own Chromium profile. Secrets stay in the OS keyring."
        );
        assert!(!hint.to_lowercase().contains("zero tokens"));
        assert!(!hint.contains("Disk"));
    }

    #[test]
    fn english_teams_without_a_window_is_not_headless_jargon() {
        assert_eq!(
            hub_in("en").settings_teams_active_without_window(),
            "Active (no window)"
        );
    }

    #[test]
    fn english_ics_default_name_is_not_left_in_german() {
        assert_eq!(hub_in("en").settings_ics_default_name(), "ICS calendar");
    }

    #[test]
    fn teams_window_shown_notice_follows_the_interface_language() {
        assert_eq!(
            hub_in("de").settings_teams_window_shown(),
            "Teams-Session sichtbar."
        );
        assert_eq!(
            hub_in("en").settings_teams_window_shown(),
            "Teams session visible."
        );
    }

    #[test]
    fn teams_window_failed_notice_follows_the_interface_language() {
        assert_eq!(
            hub_in("de").settings_teams_window_failed(),
            "Teams-Fenster konnte nicht geöffnet werden."
        );
        assert_eq!(
            hub_in("en").settings_teams_window_failed(),
            "The Teams window could not be opened."
        );
    }

    #[test]
    fn teams_session_stopped_notice_follows_the_interface_language() {
        assert_eq!(
            hub_in("de").settings_teams_session_stopped(),
            "Teams-Session gestoppt."
        );
        assert_eq!(
            hub_in("en").settings_teams_session_stopped(),
            "Teams session stopped."
        );
    }

    #[test]
    fn german_talk_hint_avoids_the_login_word() {
        let hint = hub_in("de").settings_talk_hint();
        assert!(hint.contains("App-Passwort"));
        assert!(hint.contains("Geräte & Sitzungen"));
        assert!(!hint.to_lowercase().contains("login"));
    }
}
