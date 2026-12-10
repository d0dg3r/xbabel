use super::*;
use xbabel_mail::google::GoogleApiDisabled;

impl HubController {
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

    /// Browser page after Google OAuth failed.
    pub fn settings_google_oauth_failed_page(&self) -> &'static str {
        match self.interface_language {
            InterfaceLanguage::German => "Google OAuth fehlgeschlagen.",
            InterfaceLanguage::English => "Google OAuth failed.",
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

    /// Google refused the grant of this **Account** identity. «Erneut anmelden» fixes it.
    pub fn settings_google_session_expired(&self, identity: &str) -> String {
        let sign_in_again = self.settings_account_action_label(SettingsAccountAction::SignInAgain);
        match self.interface_language {
            InterfaceLanguage::German => format!(
                "Die Google-Anmeldung von {identity} ist abgelaufen. In den Einstellungen meldet «{sign_in_again}» das Konto wieder an."
            ),
            InterfaceLanguage::English => format!(
                "The Google sign-in of {identity} has expired. «{sign_in_again}» in Settings signs the Account back in."
            ),
        }
    }

    /// Google refused a grant of this **Account** identity that was 7 days old or more. Names
    /// the publishing status «Testing» of the OAuth client and the step that stops it.
    pub fn settings_google_session_expired_in_testing(&self, identity: &str) -> String {
        let sign_in_again = self.settings_account_action_label(SettingsAccountAction::SignInAgain);
        match self.interface_language {
            InterfaceLanguage::German => format!(
                "Die Google-Anmeldung von {identity} ist abgelaufen. Google beendet Anmeldungen eines OAuth-Clients im Veröffentlichungsstatus «Testing» nach 7 Tagen. Wer die App in der Google Cloud Console veröffentlicht (Google Auth Platform → Audience → Publish app), stoppt das. Danach meldet «{sign_in_again}» in den Einstellungen das Konto einmal wieder an."
            ),
            InterfaceLanguage::English => format!(
                "The Google sign-in of {identity} has expired. Google ends the sign-ins of an OAuth client in the publishing status «Testing» after 7 days. Publishing the app in the Google Cloud Console (Google Auth Platform → Audience → Publish app) stops this. Then «{sign_in_again}» in Settings signs the Account back in once."
            ),
        }
    }

    /// Google refused a grant of this **Account** identity that was younger than 7 days.
    pub fn settings_google_access_revoked(&self, identity: &str) -> String {
        let sign_in_again = self.settings_account_action_label(SettingsAccountAction::SignInAgain);
        match self.interface_language {
            InterfaceLanguage::German => format!(
                "Google hat den Zugriff von {identity} widerrufen. In den Einstellungen meldet «{sign_in_again}» das Konto wieder an."
            ),
            InterfaceLanguage::English => format!(
                "Google revoked the access of {identity}. «{sign_in_again}» in Settings signs the Account back in."
            ),
        }
    }

    /// A Google browser sign-in again stored the new grant of this **Account** identity.
    pub fn settings_google_signed_in_again(&self, identity: &str) -> String {
        match self.interface_language {
            InterfaceLanguage::German => format!("{identity} ist wieder bei Google angemeldet."),
            InterfaceLanguage::English => format!("{identity} is signed in to Google again."),
        }
    }

    /// The control on a Google **Account** card that connects its Google contacts.
    pub fn settings_connect_address_book_label(&self) -> &'static str {
        match self.interface_language {
            InterfaceLanguage::German => "Adressbuch verbinden",
            InterfaceLanguage::English => "Connect address book",
        }
    }

    /// Name of the Google People **AddressBookSource** «Adressbuch verbinden» creates.
    pub fn settings_google_contacts_source_name(&self) -> &'static str {
        match self.interface_language {
            InterfaceLanguage::German => "Google Kontakte",
            InterfaceLanguage::English => "Google contacts",
        }
    }

    /// Name of the Gmail **MailSource** «Mail verbinden» creates on a Google **Account**.
    pub fn settings_gmail_source_name(&self) -> &'static str {
        match self.interface_language {
            InterfaceLanguage::German => "Gmail",
            InterfaceLanguage::English => "Gmail",
        }
    }

    /// Connecting a source of `kind` on an **Account** card failed with `error`.
    pub fn settings_source_connect_failed(&self, kind: SourceConnectKind, error: &str) -> String {
        match (kind, self.interface_language) {
            (SourceConnectKind::GoogleContacts, InterfaceLanguage::German) => {
                format!("Adressbuch nicht verbunden: {error}")
            }
            (SourceConnectKind::GoogleContacts, InterfaceLanguage::English) => {
                format!("Address book not connected: {error}")
            }
            (
                SourceConnectKind::OutlookMail | SourceConnectKind::Gmail,
                InterfaceLanguage::German,
            ) => {
                format!("Mail nicht verbunden: {error}")
            }
            (
                SourceConnectKind::OutlookMail | SourceConnectKind::Gmail,
                InterfaceLanguage::English,
            ) => {
                format!("Mail not connected: {error}")
            }
        }
    }

    /// Google's consent came back without the permission the source needs.
    pub fn settings_google_permission_not_granted(&self) -> &'static str {
        match self.interface_language {
            InterfaceLanguage::German => "Google hat die Berechtigung nicht erteilt",
            InterfaceLanguage::English => "Google did not grant the permission",
        }
    }

    /// The control under a source whose Google API is switched off; it opens the page
    /// that switches it on.
    pub fn settings_source_activation_label(&self) -> &'static str {
        match self.interface_language {
            InterfaceLanguage::German => "API einschalten",
            InterfaceLanguage::English => "Switch the API on",
        }
    }

    /// A Google consent finished, but the **Account**'s grant is no longer there.
    pub fn settings_google_grant_missing(&self) -> &'static str {
        match self.interface_language {
            InterfaceLanguage::German => {
                "Die Google-Anmeldung dieses Kontos fehlt. Melde es erneut an."
            }
            InterfaceLanguage::English => {
                "This account's Google sign-in is missing. Sign it in again."
            }
        }
    }

    /// A Google People or Gmail source whose API is switched off in the user's own Google
    /// Cloud project: names the API and the page that switches it on.
    pub fn settings_google_api_disabled(&self, disabled: &GoogleApiDisabled) -> String {
        let api = disabled.api.name();
        let url = &disabled.activation_url;
        match self.interface_language {
            InterfaceLanguage::German => format!(
                "Die {api} ist in deinem Google-Cloud-Projekt ausgeschaltet. Hier einschalten: {url}"
            ),
            InterfaceLanguage::English => format!(
                "The {api} is switched off in your Google Cloud project. Switch it on here: {url}"
            ),
        }
    }
}
