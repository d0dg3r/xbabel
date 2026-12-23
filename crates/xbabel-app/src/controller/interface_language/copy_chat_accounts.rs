use super::*;

impl HubController {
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

    /// Browser page after Slack OAuth failed.
    pub fn settings_slack_oauth_failed_page(&self) -> &'static str {
        match self.interface_language {
            InterfaceLanguage::German => "Slack OAuth fehlgeschlagen.",
            InterfaceLanguage::English => "Slack OAuth failed.",
        }
    }

    /// Browser page after Slack OAuth connected.
    pub fn settings_slack_oauth_connected_page(&self) -> &'static str {
        match self.interface_language {
            InterfaceLanguage::German => "Slack verbunden. Dieses Fenster kann geschlossen werden.",
            InterfaceLanguage::English => "Slack is connected. This window can be closed.",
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

    /// Slack **Account** whose team id and user id already exist.
    pub fn settings_slack_duplicate_account(&self) -> String {
        match self.interface_language {
            InterfaceLanguage::German => {
                "Dieser Slack-Account ist schon verbunden. Melde ihn unter «Erneut anmelden» neu an."
                    .to_string()
            }
            InterfaceLanguage::English => {
                "This Slack Account is already connected. Sign it in again with «Sign in again»."
                    .to_string()
            }
        }
    }

    /// Slack conversation list the Hub could not load.
    pub fn settings_slack_list_unavailable(&self) -> String {
        match self.interface_language {
            InterfaceLanguage::German => {
                "Die Slack-Chats lassen sich gerade nicht laden.".to_string()
            }
            InterfaceLanguage::English => "Slack chats cannot load right now.".to_string(),
        }
    }

    /// Slack **Session** whose user scopes are missing.
    pub fn settings_slack_missing_scope(&self) -> String {
        match self.interface_language {
            InterfaceLanguage::German => {
                "Slack fehlen Berechtigungen. Ergänze die Benutzerrechte und melde dich neu an."
                    .to_string()
            }
            InterfaceLanguage::English => {
                "Slack is missing permissions. Add the user scopes and sign in again.".to_string()
            }
        }
    }

    /// Slack token that is not a classic user **Session**.
    pub fn settings_slack_token_type_refused(&self) -> String {
        match self.interface_language {
            InterfaceLanguage::German => {
                "Slack braucht ein klassisches Benutzer-Token.".to_string()
            }
            InterfaceLanguage::English => "Slack needs a classic user token.".to_string(),
        }
    }

    /// Slack **Account** whose stored secret is not a usable user **Session**.
    pub fn settings_slack_reconnect(&self) -> String {
        match self.interface_language {
            InterfaceLanguage::German => {
                "Slack-Session ist offline. Melde dich in den Einstellungen neu an.".to_string()
            }
            InterfaceLanguage::English => {
                "Slack Session is offline. Sign in again in Settings.".to_string()
            }
        }
    }

    /// Slack refused an edit because its time limit for edits is over.
    pub fn settings_slack_edit_window_closed(&self) -> String {
        match self.interface_language {
            InterfaceLanguage::German => {
                "Slack erlaubt das Bearbeiten dieser Nachricht nicht mehr.".to_string()
            }
            InterfaceLanguage::English => {
                "Slack no longer allows editing this message.".to_string()
            }
        }
    }

    /// Slack does not let the user delete this message.
    pub fn settings_slack_cant_delete_message(&self) -> String {
        match self.interface_language {
            InterfaceLanguage::German => {
                "Slack lässt dich diese Nachricht nicht löschen.".to_string()
            }
            InterfaceLanguage::English => "Slack does not let you delete this message.".to_string(),
        }
    }

    /// Slack catalog sentences for known **Provider** texts.
    pub(crate) fn slack_catalog_shown_message(&self, message: &str) -> Option<String> {
        if message == "Slack Session needs reconnect" {
            return Some(self.settings_slack_reconnect());
        }
        if message == "Slack Account already connected; reauth" {
            return Some(self.settings_slack_duplicate_account());
        }
        if message == "Slack Session needs a classic user token"
            || message == "not_allowed_token_type"
            || message == "Slack braucht ein klassisches Benutzer-Token."
            || message == "Slack needs a classic user token."
        {
            return Some(self.settings_slack_token_type_refused());
        }
        if message == "edit_window_closed" {
            return Some(self.settings_slack_edit_window_closed());
        }
        if message == "cant_delete_message" {
            return Some(self.settings_slack_cant_delete_message());
        }
        if message == "missing_scope" {
            return Some(self.settings_slack_missing_scope());
        }
        if message == "conversations.list failed"
            || message == "users.conversations failed"
            || message == "slack list down"
        {
            return Some(self.settings_slack_list_unavailable());
        }
        None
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

    /// Missing SIP registrar, username, or password.
    pub fn settings_sip_credentials_required(&self) -> &'static str {
        match self.interface_language {
            InterfaceLanguage::German => "SIP registrar, username und Passwort sind Pflicht",
            InterfaceLanguage::English => "SIP registrar, username, and password are required",
        }
    }
}
