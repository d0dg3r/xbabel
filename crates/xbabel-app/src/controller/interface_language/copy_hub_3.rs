use super::*;

impl HubController {
    /// A **Context**'s **QuietHours** window, «Arbeit (08-18h)» / «Work (08-18h)».
    pub fn settings_quiet_hours_window(&self, context: ContextKind) -> String {
        let (name, hours) = match context {
            ContextKind::Work => (self.calendar_context_work(), &self.config.work_quiet_hours),
            ContextKind::Personal => (
                self.calendar_context_personal(),
                &self.config.personal_quiet_hours,
            ),
        };
        format!(
            "{name} ({:02}-{:02}h)",
            hours.active_start_hour, hours.active_end_hour
        )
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
        chat_provider_missing(self.interface_language)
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
                format!("Sicherung '{path}' lesen fehlgeschlagen: {error}")
            }
            InterfaceLanguage::English => format!("Could not read backup '{path}': {error}"),
        }
    }
    /// Copying a HubBackup file failed.
    pub fn settings_hub_backup_copy_failed(&self, path: &str, error: &str) -> String {
        match self.interface_language {
            InterfaceLanguage::German => {
                format!("Sicherung '{path}' kopieren fehlgeschlagen: {error}")
            }
            InterfaceLanguage::English => format!("Could not copy backup '{path}': {error}"),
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
                format!("Sicherung '{path}' löschen fehlgeschlagen: {error}")
            }
            InterfaceLanguage::English => format!("Could not delete backup '{path}': {error}"),
        }
    }
    /// Building the HubBackup payload failed.
    pub fn settings_hub_backup_payload_failed(&self, error: &str) -> String {
        match self.interface_language {
            InterfaceLanguage::German => {
                format!("Inhalt der Sicherung bauen fehlgeschlagen: {error}")
            }
            InterfaceLanguage::English => format!("Could not build the backup payload: {error}"),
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
                format!("Sicherung '{name}' schreiben fehlgeschlagen: {error}")
            }
            InterfaceLanguage::English => format!("Could not write backup '{name}': {error}"),
        }
    }
    /// Creating the HubBackup directory failed.
    pub fn settings_hub_backup_directory_create_failed(&self, error: &str) -> String {
        match self.interface_language {
            InterfaceLanguage::German => {
                format!("Ordner für Sicherungen anlegen fehlgeschlagen: {error}")
            }
            InterfaceLanguage::English => {
                format!("Could not create the backup directory: {error}")
            }
        }
    }
    /// HubBackup name that is not on disk.
    pub fn settings_hub_backup_missing(&self, name: &str) -> String {
        match self.interface_language {
            InterfaceLanguage::German => format!("Sicherung '{name}' fehlt"),
            InterfaceLanguage::English => format!("Backup '{name}' is missing"),
        }
    }
    /// HubBackup name that is already used.
    pub fn settings_hub_backup_exists(&self, name: &str) -> String {
        match self.interface_language {
            InterfaceLanguage::German => format!("Sicherung '{name}' gibt es schon"),
            InterfaceLanguage::English => format!("Backup '{name}' already exists"),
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
            InterfaceLanguage::German => "Teams-Profil in der Sicherung ist beschädigt",
            InterfaceLanguage::English => "Teams profile in the backup is damaged",
        }
    }
    /// File that is not a HubBackup.
    pub fn settings_hub_backup_not_a_file(&self) -> &'static str {
        match self.interface_language {
            InterfaceLanguage::German => "Datei ist keine Sicherung",
            InterfaceLanguage::English => "File is not a backup",
        }
    }
    /// Confirm was pressed with no waiting HubBackup import.
    pub fn settings_hub_backup_import_not_waiting(&self) -> &'static str {
        match self.interface_language {
            InterfaceLanguage::German => "Kein Import einer Sicherung wartet auf Bestätigung",
            InterfaceLanguage::English => "No backup import is waiting for confirmation",
        }
    }
    /// Confirm was pressed while a stopped Teams start may still spawn Chromium on its profile.
    pub fn settings_hub_backup_import_teams_still_stopping(&self) -> &'static str {
        match self.interface_language {
            InterfaceLanguage::German => {
                "Teams beendet noch einen Start; Backup-Import gleich noch einmal bestätigen"
            }
            InterfaceLanguage::English => {
                "Teams is still stopping a start; confirm the backup import again in a moment"
            }
        }
    }
    /// Missing directory for a HubBackup.
    pub fn settings_hub_backup_directory_missing(&self) -> &'static str {
        match self.interface_language {
            InterfaceLanguage::German => "Kein Hub-Verzeichnis für Sicherungen",
            InterfaceLanguage::English => "No Hub directory for backups",
        }
    }
    /// HubBackup passphrase that does not open the file.
    pub fn settings_hub_backup_passphrase_wrong(&self) -> &'static str {
        match self.interface_language {
            InterfaceLanguage::German => "Passphrase der Sicherung stimmt nicht",
            InterfaceLanguage::English => "Backup passphrase does not match",
        }
    }
    /// HubBackup passphrases that do not match.
    pub fn settings_hub_backup_passphrase_mismatch(&self) -> &'static str {
        match self.interface_language {
            InterfaceLanguage::German => "Passphrasen der Sicherung stimmen nicht überein",
            InterfaceLanguage::English => "Backup passphrases do not match",
        }
    }
    /// Empty HubBackup passphrase.
    pub fn settings_hub_backup_passphrase_empty(&self) -> &'static str {
        match self.interface_language {
            InterfaceLanguage::German => "Passphrase der Sicherung ist leer",
            InterfaceLanguage::English => "Backup passphrase is empty",
        }
    }
    /// HubBackup passphrase shorter than `HUB_BACKUP_PASSPHRASE_MIN` characters (audit B5).
    pub fn settings_hub_backup_passphrase_short(&self) -> &'static str {
        match self.interface_language {
            InterfaceLanguage::German => "Die Passphrase braucht mindestens 12 Zeichen",
            InterfaceLanguage::English => "The passphrase needs at least 12 characters",
        }
    }
    /// Empty HubBackup name.
    pub fn settings_hub_backup_name_empty(&self) -> &'static str {
        match self.interface_language {
            InterfaceLanguage::German => "Name der Sicherung ist leer",
            InterfaceLanguage::English => "Backup name is empty",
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
    /// **Settings** status of an **Account** whose **Session** needs a new sign-in
    /// (Teams, SIP, an expired Google **Session**).
    pub fn settings_account_status_needs_sign_in(&self) -> &'static str {
        match self.interface_language {
            InterfaceLanguage::German => "Anmeldung nötig",
            InterfaceLanguage::English => "Needs sign-in",
        }
    }
    /// **Settings** status of an **Account** whose last sync reported an error.
    pub fn settings_account_status_sync_error(&self) -> &'static str {
        match self.interface_language {
            InterfaceLanguage::German => "Sync-Fehler",
            InterfaceLanguage::English => "Sync error",
        }
    }
    /// Connected chat accounts heading in the active **InterfaceLanguage**.
    pub fn settings_connected_chats(&self) -> &'static str {
        match self.interface_language {
            InterfaceLanguage::German => "Verbundene Chat-Konten",
            InterfaceLanguage::English => "Connected chat accounts",
        }
    }
    /// `+ Connect account or service` in the active **InterfaceLanguage**.
    pub fn settings_connect_account_or_service(&self) -> &'static str {
        match self.interface_language {
            InterfaceLanguage::German => "+ Konto oder Dienst verbinden",
            InterfaceLanguage::English => "+ Connect account or service",
        }
    }
    /// **MailSource** list heading in the active **InterfaceLanguage**.
    pub fn settings_mail_sources_heading(&self, count: usize) -> String {
        match self.interface_language {
            InterfaceLanguage::German => format!("Mailquellen ({count})"),
            InterfaceLanguage::English => format!("Mail sources ({count})"),
        }
    }
    /// **AddressBookSource** list heading in the active **InterfaceLanguage**.
    pub fn settings_address_book_sources_heading(&self, count: usize) -> String {
        match self.interface_language {
            InterfaceLanguage::German => format!("Adressbuchquellen ({count})"),
            InterfaceLanguage::English => format!("Address books ({count})"),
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
    /// **Settings** accounts page heading and navigation entry.
    pub fn settings_accounts_area_name(&self) -> &'static str {
        match self.interface_language {
            InterfaceLanguage::German => "Konten",
            InterfaceLanguage::English => "Accounts",
        }
    }
    /// Stop action on the **Account** card and in the Teams-Sessions row.
    pub fn settings_stop_action(&self) -> &'static str {
        match self.interface_language {
            InterfaceLanguage::German => "Stoppen",
            InterfaceLanguage::English => "Stop",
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
    pub(super) fn known_hub_backup_failure(&self, message: &str) -> String {
        if self.interface_language != InterfaceLanguage::English {
            return message.to_string();
        }
        if let Some(name) = hub_backup_quoted_name(message, "' gibt es schon") {
            return format!("Backup '{name}' already exists");
        }
        if let Some(name) = hub_backup_quoted_name(message, "' fehlt") {
            return format!("Backup '{name}' is missing");
        }
        match message {
            "Name der Sicherung ist leer" => "Backup name is empty",
            "Passphrase der Sicherung ist leer" => "Backup passphrase is empty",
            "Passphrasen der Sicherung stimmen nicht überein" => "Backup passphrases do not match",
            "Passphrase der Sicherung stimmt nicht" => "Backup passphrase is wrong",
            "Datei ist keine Sicherung" => "File is not a backup",
            "Kein Import einer Sicherung wartet auf Bestätigung" => {
                "No backup import is waiting for confirmation"
            }
            "Kein Hub-Verzeichnis für Sicherungen" => "No Hub directory for backups",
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

    /// Palette row the chat list would no longer show for this Context.
    pub fn palette_entry_not_visible(&self) -> &'static str {
        match self.interface_language {
            InterfaceLanguage::German => "Der Eintrag ist in diesem Kontext nicht mehr sichtbar.",
            InterfaceLanguage::English => "That entry is no longer visible in this context.",
        }
    }

    /// Badge for a Conversation row in the command palette.
    pub fn palette_conversation_badge(&self, kind: ConversationKind) -> &'static str {
        match kind {
            ConversationKind::Direct => "Chat",
            ConversationKind::Bot => "Bot",
            ConversationKind::MeetingChat => match self.interface_language {
                InterfaceLanguage::German => "Meeting-Chat",
                InterfaceLanguage::English => "Meeting chat",
            },
            ConversationKind::Group => match self.interface_language {
                InterfaceLanguage::German => "Gruppe",
                InterfaceLanguage::English => "Group",
            },
            _ => "",
        }
    }

    /// Badge for a Teams Org Channel row in the command palette.
    pub fn palette_channel_badge(&self) -> &'static str {
        match self.interface_language {
            InterfaceLanguage::German => "Kanal",
            InterfaceLanguage::English => "Channel",
        }
    }

    /// Badge for a cached Person row in the command palette.
    pub fn palette_person_badge(&self) -> &'static str {
        match self.interface_language {
            InterfaceLanguage::German | InterfaceLanguage::English => "Person",
        }
    }

    /// One-line notice after a refused native Jitsi **Call** opened in the **MeetingStage**.
    pub(crate) fn meeting_fallback_notice(&self, refusal: &xbabel_core::MeetingRefusal) -> String {
        use xbabel_core::MeetingRefusal;
        let german = self.interface_language == InterfaceLanguage::German;
        let pick = |de: &str, en: &str| if german { de } else { en }.to_string();
        let reason = match refusal {
            MeetingRefusal::Lobby => pick("Lobby", "Lobby"),
            MeetingRefusal::E2ee => pick("Ende-zu-Ende-verschlüsselt", "End-to-end encrypted"),
            MeetingRefusal::ClientRefused(features) => format!(
                "{} ({})",
                pick(
                    "Server lehnt diesen Client ab",
                    "Server refuses this client"
                ),
                features.join(", ")
            ),
            MeetingRefusal::SignInRequired => pick("Anmeldung nötig", "Sign-in required"),
            MeetingRefusal::Unsupported => pick("Besucher-Weiterleitung", "Visitor redirect"),
            MeetingRefusal::Unavailable => {
                pick("Nativer Beitritt nicht möglich", "Native join unavailable")
            }
            MeetingRefusal::PasswordRequired => pick("Passwort nötig", "Password required"),
            MeetingRefusal::WaitingForHost => {
                pick("Wartet auf den Gastgeber", "Waiting for the host")
            }
        };
        match self.interface_language {
            InterfaceLanguage::German => format!("{reason}: im Meeting-Fenster geöffnet."),
            InterfaceLanguage::English => format!("{reason}: opened in the meeting window."),
        }
    }

    /// Title of the cockpit's password field for a locked Jitsi room.
    pub fn jitsi_password_title(&self) -> &'static str {
        match self.interface_language {
            InterfaceLanguage::German => "Dieses Meeting braucht ein Passwort",
            InterfaceLanguage::English => "This meeting needs a password",
        }
    }

    /// Placeholder of the Jitsi room password field.
    pub fn jitsi_password_placeholder(&self) -> &'static str {
        match self.interface_language {
            InterfaceLanguage::German => "Meeting-Passwort",
            InterfaceLanguage::English => "Meeting password",
        }
    }

    pub fn jitsi_password_wrong_hint(&self) -> &'static str {
        match self.interface_language {
            InterfaceLanguage::German => "Falsches Passwort. Bitte erneut versuchen.",
            InterfaceLanguage::English => "Wrong password. Try again.",
        }
    }

    pub fn jitsi_password_submit_label(&self) -> &'static str {
        match self.interface_language {
            InterfaceLanguage::German => "Beitreten",
            InterfaceLanguage::English => "Join",
        }
    }

    pub fn jitsi_waiting_for_host_title(&self) -> &'static str {
        match self.interface_language {
            InterfaceLanguage::German => "Warten auf Gastgeber",
            InterfaceLanguage::English => "Waiting for the host",
        }
    }

    pub fn jitsi_waiting_for_host_hint(&self) -> &'static str {
        match self.interface_language {
            InterfaceLanguage::German => {
                "Der Beitritt startet von selbst, sobald der Gastgeber da ist."
            }
            InterfaceLanguage::English => "The join starts by itself once the host is there.",
        }
    }

    pub fn jitsi_join_cancel_label(&self) -> &'static str {
        match self.interface_language {
            InterfaceLanguage::German => "Abbrechen",
            InterfaceLanguage::English => "Cancel",
        }
    }

    /// Refusal of pasted text in the Calls meeting-link field that is not an `http(s)` URL.
    pub fn meeting_link_not_http_message(&self) -> &'static str {
        match self.interface_language {
            InterfaceLanguage::German => "Kein Meeting-Link: bitte eine http(s)-Adresse einfügen.",
            InterfaceLanguage::English => "Not a meeting link: paste an http(s) address.",
        }
    }

    /// Placeholder of the meeting-link field in Calls.
    pub fn meeting_link_placeholder(&self) -> &'static str {
        match self.interface_language {
            InterfaceLanguage::German => "Meeting-Link einfügen",
            InterfaceLanguage::English => "Paste a meeting link",
        }
    }

    /// Join action beside the meeting-link field in Calls.
    pub fn meeting_link_join_label(&self) -> &'static str {
        match self.interface_language {
            InterfaceLanguage::German => "Beitreten",
            InterfaceLanguage::English => "Join",
        }
    }

    /// Reason beside a **Person** in the new-chat card who has no chat route.
    pub(crate) fn neuer_chat_no_chat_account_reason(&self) -> &'static str {
        match self.interface_language {
            InterfaceLanguage::German => "kein Chat-Konto",
            InterfaceLanguage::English => "no chat account",
        }
    }

    /// Shown once when the **Provider** did not hear the hangup: the **Call** is over here.
    pub(crate) fn hangup_failed_notice(&self, err: &ProviderError) -> String {
        match self.interface_language {
            InterfaceLanguage::German => format!("Auflegen hat den Call nur hier beendet: {err}"),
            InterfaceLanguage::English => format!("Hang-up ended the call only here: {err}"),
        }
    }

    /// Shown once when the **Provider** did not hear the reject: the ring is gone here.
    pub(crate) fn reject_failed_notice(&self, err: &ProviderError) -> String {
        match self.interface_language {
            InterfaceLanguage::German => format!("Ablehnen hat den Anruf nur hier beendet: {err}"),
            InterfaceLanguage::English => format!("Decline ended the call only here: {err}"),
        }
    }
}

/// Account with no chat provider, for callers that hold a borrow of the **Provider** list.
pub(crate) fn chat_provider_missing(language: InterfaceLanguage) -> &'static str {
    match language {
        InterfaceLanguage::German => "Kein Chat-Provider für dieses Konto",
        InterfaceLanguage::English => "No chat provider for this account",
    }
}
