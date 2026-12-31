use super::*;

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
    pub(super) fn settings_presence_choice_rejected(&self, named: &str) -> String {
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
    /// The stream's divider above the first message of `day`, seen on `today`.
    pub(crate) fn chats_day_divider_label(
        &self,
        day: chrono::NaiveDate,
        today: chrono::NaiveDate,
    ) -> String {
        let (today_word, yesterday_word) = match self.interface_language {
            InterfaceLanguage::German => ("Heute", "Gestern"),
            InterfaceLanguage::English => ("Today", "Yesterday"),
        };
        if day == today {
            today_word.to_string()
        } else if today.pred_opt() == Some(day) {
            yesterday_word.to_string()
        } else {
            use chrono::Datelike;
            let month = self.calendar_month_name(day.month());
            let date = match self.interface_language {
                InterfaceLanguage::German => format!("{}. {month}", day.day()),
                InterfaceLanguage::English => format!("{} {month}", day.day()),
            };
            if day.year() == today.year() {
                date
            } else {
                format!("{date} {}", day.year())
            }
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
            InterfaceLanguage::German => "Konten & Einstellungen",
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
            (InterfaceLanguage::German, false) => "Nur lesen",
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
            InterfaceLanguage::German => "Google-Anmeldung starten",
            InterfaceLanguage::English => "Start Google sign-in",
        }
    }
    /// ICS submit button in the active **InterfaceLanguage**.
    pub fn settings_add_ics(&self) -> &'static str {
        match self.interface_language {
            InterfaceLanguage::German => "ICS hinzufügen",
            InterfaceLanguage::English => "Add ICS",
        }
    }
    /// CalDAV «load calendars» button in the active **InterfaceLanguage**.
    pub fn settings_discover_calendars(&self) -> &'static str {
        match self.interface_language {
            InterfaceLanguage::German => "Kalender laden",
            InterfaceLanguage::English => "Load calendars",
        }
    }
    /// Chat plugin preset in the active **InterfaceLanguage**.
    pub fn settings_chat_plugin_preset(&self) -> &'static str {
        match self.interface_language {
            InterfaceLanguage::German => "Chat-Plugin",
            InterfaceLanguage::English => "Chat plugin",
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
    /// Ollama URL that is plain http to another machine (audit B8).
    pub fn settings_ollama_url_not_local(&self) -> &'static str {
        match self.interface_language {
            InterfaceLanguage::German => {
                "Das lokale LLM nimmt reines http nur auf diesem Computer; für einen anderen Host https verwenden"
            }
            InterfaceLanguage::English => {
                "The local LLM takes plain http only on this computer; use https for another host"
            }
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
    /// Contacts URL the mail sync could not parse.
    pub fn settings_contacts_url_invalid(&self, error: &str) -> String {
        match self.interface_language {
            InterfaceLanguage::German => format!("Kontakte-URL ungültig: {error}"),
            InterfaceLanguage::English => format!("contacts URL invalid: {error}"),
        }
    }
    /// Messages URL the mail sync could not parse.
    pub fn settings_messages_url_invalid(&self, error: &str) -> String {
        match self.interface_language {
            InterfaceLanguage::German => format!("Nachrichten-URL ungültig: {error}"),
            InterfaceLanguage::English => format!("messages URL invalid: {error}"),
        }
    }
    /// TLS setup the mail sync could not finish.
    pub fn settings_tls_setup_failed(&self, error: &str) -> String {
        match self.interface_language {
            InterfaceLanguage::German => format!("TLS-Einrichtung fehlgeschlagen: {error}"),
            InterfaceLanguage::English => format!("TLS setup failed: {error}"),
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
                format!("Entwurf erstellen fehlgeschlagen: {error}")
            }
            InterfaceLanguage::English => format!("create draft failed: {error}"),
        }
    }
    /// DraftProposal list the store could not prepare.
    pub fn settings_prepare_draft_proposal_list_failed(&self, error: &str) -> String {
        match self.interface_language {
            InterfaceLanguage::German => {
                format!("Entwurfsliste vorbereiten fehlgeschlagen: {error}")
            }
            InterfaceLanguage::English => format!("prepare draft list failed: {error}"),
        }
    }
    /// DraftProposals the store could not query.
    pub fn settings_query_draft_proposals_failed(&self, error: &str) -> String {
        match self.interface_language {
            InterfaceLanguage::German => {
                format!("Entwürfe abfragen fehlgeschlagen: {error}")
            }
            InterfaceLanguage::English => format!("query drafts failed: {error}"),
        }
    }
    /// DraftProposal the store could not discard.
    pub fn settings_discard_draft_proposal_failed(&self, error: &str) -> String {
        match self.interface_language {
            InterfaceLanguage::German => {
                format!("Entwurf verwerfen fehlgeschlagen: {error}")
            }
            InterfaceLanguage::English => format!("discard draft failed: {error}"),
        }
    }
    /// DraftProposal kind the store does not know.
    pub fn settings_unknown_draft_proposal_kind(&self, kind: &str) -> String {
        match self.interface_language {
            InterfaceLanguage::German => format!("Unbekannte Entwurfsart {kind}"),
            InterfaceLanguage::English => format!("unknown draft kind {kind}"),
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
    /// Babelfish action while Babelfish is off.
    pub fn settings_babelfish_disabled(&self) -> String {
        match self.interface_language {
            InterfaceLanguage::German => "Babelfish ist deaktiviert".to_string(),
            InterfaceLanguage::English => "Babelfish is disabled".to_string(),
        }
    }
    /// Tooltip of the Babelfish controls while a request runs.
    pub fn babelfish_working(&self) -> &'static str {
        self.phrase("Babelfish arbeitet …", "Babelfish is working …")
    }
    /// The local model took longer than the time limit.
    pub fn babelfish_timed_out(&self) -> &'static str {
        self.phrase(
            "Babelfish hat nicht rechtzeitig geantwortet.",
            "Babelfish did not answer in time.",
        )
    }
    /// The request ended without an answer.
    pub fn babelfish_no_answer(&self) -> &'static str {
        self.phrase(
            "Babelfish hat keine Antwort geliefert.",
            "Babelfish gave no answer.",
        )
    }
    /// A new draft belongs to the **Context** the filter leaves out.
    pub fn babelfish_draft_elsewhere(&self) -> String {
        let work = self.context_filter == ContextFilter::Personal;
        let context = if work {
            self.calendar_context_work()
        } else {
            self.calendar_context_personal()
        };
        match self.interface_language {
            InterfaceLanguage::German => {
                format!("Der Entwurf von Babelfish liegt im Kontext «{context}».")
            }
            InterfaceLanguage::English => {
                format!("The draft of Babelfish is in the context \"{context}\".")
            }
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
    /// HTTP client the Google calls could not start.
    pub fn settings_http_client_failed(&self, error: &str) -> String {
        match self.interface_language {
            InterfaceLanguage::German => {
                format!("HTTP-Client initialisieren fehlgeschlagen: {error}")
            }
            InterfaceLanguage::English => format!("Could not initialize the HTTP client: {error}"),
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
    /// Catalog sentence for a transport Call failure code (`xbabel_core::call_messages`).
    pub(super) fn call_failure_sentence(&self, code: &str) -> Option<&'static str> {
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
            codes::DENIED_FROM_LOBBY if german => "Du wurdest nicht ins Meeting gelassen",
            codes::DENIED_FROM_LOBBY => "You were not let into the meeting",
            codes::LOBBY_TIMED_OUT if german => "Niemand hat dich rechtzeitig aus der Lobby geholt",
            codes::LOBBY_TIMED_OUT => "Nobody let you in from the lobby in time",
            codes::MEETING_FULL if german => "Das Meeting ist voll",
            codes::MEETING_FULL => "The meeting is full",
            codes::LOBBY_FULL if german => "Die Lobby ist voll",
            codes::LOBBY_FULL => "The lobby is full",
            _ => return None,
        })
    }
}
