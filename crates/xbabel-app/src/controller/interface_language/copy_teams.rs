use super::*;

impl HubController {
    /// Default Teams account name in the active **InterfaceLanguage**.
    pub fn teams_account_preset(&self, kind: TeamsAccountKind) -> &'static str {
        match (self.interface_language, kind) {
            (InterfaceLanguage::English, TeamsAccountKind::Personal) => "Teams Personal",
            (InterfaceLanguage::German, TeamsAccountKind::Personal) => "Teams Privat",
            (_, TeamsAccountKind::Org) => "Teams Org",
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

    /// MeetingStage mute without a running stage.
    pub fn settings_stage_mute_without_stage(&self) -> String {
        match self.interface_language {
            InterfaceLanguage::German => {
                "Kein offenes Meeting-Fenster zum Stummschalten".to_string()
            }
            InterfaceLanguage::English => "No open meeting window to mute".to_string(),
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
                "SIP-Anrufe öffnen sich noch nicht im Meeting-Fenster".to_string()
            }
            InterfaceLanguage::English => {
                "SIP calls do not open in the meeting window yet".to_string()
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
                "Die laufende Session kann nicht im Meeting-Fenster gezeigt werden".to_string()
            }
            InterfaceLanguage::English => {
                "The running session cannot be shown in the meeting window".to_string()
            }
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

    /// A Teams **Session** start stopped before it was taken.
    pub fn settings_teams_start_cancelled(&self) -> &'static str {
        match self.interface_language {
            InterfaceLanguage::German => xbabel_teams::session::TEAMS_START_CANCELLED,
            InterfaceLanguage::English => "Teams start was cancelled",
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

    /// Teams calendar source name. Existing stored names stay as written.
    pub fn settings_teams_calendar_name(&self, display_name: &str) -> String {
        match self.interface_language {
            InterfaceLanguage::German => format!("{display_name} Kalender"),
            InterfaceLanguage::English => format!("{display_name} Calendar"),
        }
    }
}
