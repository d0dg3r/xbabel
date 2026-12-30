use super::*;

#[cfg_attr(not(test), allow(dead_code))]
impl HubController {
    fn hub_backup_dir(&self) -> Option<PathBuf> {
        self.config_path
            .as_ref()
            .and_then(|path| path.parent().map(|parent| parent.join("hub-backups")))
    }

    fn backup_file(&self, name: &str) -> Result<PathBuf, StoreError> {
        let dir = self
            .hub_backup_dir()
            .ok_or_else(|| StoreError::new(self.settings_hub_backup_directory_missing()))?;
        let path = dir.join(name);
        if path.parent() != Some(dir.as_path()) {
            return Err(StoreError::new(self.settings_hub_backup_name_empty()));
        }
        Ok(path)
    }

    /// Creates a named **HubBackup** when the passphrase is entered twice.
    pub fn create_hub_backup(
        &mut self,
        name: &str,
        passphrase: &str,
        passphrase_again: &str,
    ) -> Result<(), StoreError> {
        if name.is_empty() {
            return Err(StoreError::new(self.settings_hub_backup_name_empty()));
        }
        if passphrase.is_empty() {
            return Err(StoreError::new(self.settings_hub_backup_passphrase_empty()));
        }
        if passphrase.chars().count() < HUB_BACKUP_PASSPHRASE_MIN {
            return Err(StoreError::new(self.settings_hub_backup_passphrase_short()));
        }
        if passphrase != passphrase_again {
            return Err(StoreError::new(
                self.settings_hub_backup_passphrase_mismatch(),
            ));
        }
        if self.hub_backups().iter().any(|existing| existing == name) {
            return Err(StoreError::new(self.settings_hub_backup_exists(name)));
        }
        let paused = self.pause_running_teams_sessions();
        let written = self.write_sealed_hub_backup(name, passphrase);
        self.resume_teams_sessions_without_a_window(&paused);
        written
    }

    /// Stops every running **Session** and every start not taken yet, so no Chromium writes a
    /// profile while the **HubBackup** reads it. Returns the **Account**s to begin again.
    fn pause_running_teams_sessions(&mut self) -> Vec<AccountId> {
        let running: Vec<AccountId> = self
            .teams_session_specs()
            .into_iter()
            .filter(|spec| {
                self.teams_runtime.as_ref().is_some_and(|teams| {
                    teams.launch_mode(&spec.account_id).is_some()
                        || teams.session_start_pending(&spec.account_id)
                })
            })
            .map(|spec| spec.account_id)
            .collect();
        for account_id in &running {
            self.stop_teams_session(account_id);
        }
        running
    }

    /// Begins each paused **Account**'s windowless start again and returns at once; the tick
    /// takes them like any start. One that cannot begin is stopped.
    fn resume_teams_sessions_without_a_window(&mut self, account_ids: &[AccountId]) {
        for account_id in account_ids {
            if self
                .begin_teams_restart(
                    account_id,
                    xbabel_teams::session::TeamsLaunchMode::Headless,
                    None,
                )
                .is_err()
            {
                self.stop_teams_account(account_id);
            }
        }
    }

    fn write_sealed_hub_backup(&self, name: &str, passphrase: &str) -> Result<(), StoreError> {
        let payload = self.hub_backup_payload()?;
        let sealed = seal_payload(
            passphrase,
            &payload,
            &|error| self.settings_hub_backup_argon_params_failed(error),
            &|error| self.settings_hub_backup_argon_failed(error),
            &|error| self.settings_hub_backup_aes_key_failed(error),
            &|error| self.settings_hub_backup_aes_failed(error),
        )?;
        let path = self.backup_file(name)?;
        if let Some(parent) = path.parent() {
            xbabel_store::private_files::private_dir_all(parent).map_err(|err| {
                StoreError::new(self.settings_hub_backup_directory_create_failed(&err.to_string()))
            })?;
        }
        let label = path.display().to_string();
        xbabel_store::private_files::write_private(&path, &sealed).map_err(|err| {
            StoreError::new(self.settings_hub_backup_write_failed(&label, &err.to_string()))
        })?;
        Ok(())
    }

    fn account_secret_keys(&self) -> Vec<String> {
        let mut keys = Vec::new();
        for account in &self.config.accounts {
            keys.push(xbabel_core::outlook_graph_secret_key(&account.id));
            keys.push(xbabel_calendar::google::google_secret_key(&account.id));
            keys.push(xbabel_calendar::sync::caldav_secret_key(&account.id));
        }
        for source in &self.config.mail_sources {
            keys.push(xbabel_mail::imap_secret_key(&source.account_id, &source.id));
        }
        for source in &self.config.address_book_sources {
            keys.push(xbabel_mail::carddav_secret_key(
                &source.account_id,
                &source.id,
            ));
        }
        for endpoint in &self.config.sip_endpoints {
            keys.push(xbabel_sip::sip_secret_key(
                &endpoint.account_id,
                &endpoint.id,
            ));
        }
        for account in &self.config.matrix_accounts {
            keys.push(xbabel_matrix::matrix_secret_key(
                &account.account_id,
                &account.id,
            ));
        }
        for account in &self.config.slack_accounts {
            keys.push(xbabel_slack::slack_secret_key(
                &account.account_id,
                &account.id,
            ));
        }
        for account in &self.config.talk_accounts {
            keys.push(xbabel_talk::talk_secret_key(
                &account.account_id,
                &account.id,
            ));
        }
        keys.sort();
        keys.dedup();
        keys
    }

    pub(super) fn hub_backup_payload(&self) -> Result<Vec<u8>, StoreError> {
        let mut secrets = Vec::new();
        for key in self.account_secret_keys() {
            if let Some(value) = self.secrets.get_secret(&key)? {
                secrets.push(serde_json::json!({ "key": key, "value": value }));
            }
        }
        let config = serde_json::to_value(&self.config).map_err(|err| {
            StoreError::new(self.settings_hub_backup_serialize_failed(&err.to_string()))
        })?;
        let profiles = self.teams_profile_payload()?;
        let body = serde_json::json!({
            "config": config,
            "secrets": secrets,
            "profiles": profiles,
        });
        serde_json::to_vec(&body).map_err(|err| {
            StoreError::new(self.settings_hub_backup_payload_failed(&err.to_string()))
        })
    }

    fn teams_profile_payload(&self) -> Result<Vec<serde_json::Value>, StoreError> {
        let Some(teams) = self.teams_runtime.as_ref() else {
            return Ok(Vec::new());
        };
        let mut profiles = Vec::new();
        for spec in self.teams_session_specs() {
            let files = profile_files(
                &teams.profile_dir(&spec),
                &|path, error| self.settings_hub_backup_profile_read_failed(path, error),
                &|error| self.settings_hub_backup_profile_entry_failed(error),
            )?;
            profiles.push(serde_json::json!({
                "account_id": spec.account_id.0,
                "files": files,
            }));
        }
        Ok(profiles)
    }

    /// Removes one named **HubBackup** and leaves the others.
    pub fn delete_hub_backup(&mut self, name: &str) -> Result<(), StoreError> {
        if !self.hub_backups().iter().any(|existing| existing == name) {
            return Err(StoreError::new(self.settings_hub_backup_missing(name)));
        }
        let path = self.backup_file(name)?;
        let label = path.display().to_string();
        std::fs::remove_file(&path).map_err(|err| {
            StoreError::new(self.settings_hub_backup_delete_failed(&label, &err.to_string()))
        })?;
        Ok(())
    }

    /// Create action in the active **InterfaceLanguage**.
    #[cfg_attr(not(test), allow(dead_code))]
    pub fn hub_backup_create_label(&self) -> &'static str {
        match self.interface_language {
            InterfaceLanguage::German => "Sicherung erstellen",
            InterfaceLanguage::English => "Create backup",
        }
    }

    /// Delete action in the active **InterfaceLanguage**.
    #[cfg_attr(not(test), allow(dead_code))]
    pub fn hub_backup_delete_label(&self) -> &'static str {
        match self.interface_language {
            InterfaceLanguage::German => "Löschen",
            InterfaceLanguage::English => "Delete",
        }
    }

    /// Save-aside action in the active **InterfaceLanguage**.
    #[cfg_attr(not(test), allow(dead_code))]
    pub fn hub_backup_save_aside_label(&self) -> &'static str {
        match self.interface_language {
            InterfaceLanguage::German => "Kopie speichern",
            InterfaceLanguage::English => "Save a copy",
        }
    }

    /// Import action in the active **InterfaceLanguage**.
    #[cfg_attr(not(test), allow(dead_code))]
    pub fn hub_backup_import_label(&self) -> &'static str {
        match self.interface_language {
            InterfaceLanguage::German => "Importieren",
            InterfaceLanguage::English => "Import",
        }
    }

    /// Named **HubBackup**s, in list order.
    pub fn hub_backups(&self) -> Vec<String> {
        let Some(dir) = self.hub_backup_dir() else {
            return Vec::new();
        };
        let Ok(entries) = std::fs::read_dir(&dir) else {
            return Vec::new();
        };
        let mut names = Vec::new();
        for entry in entries.flatten() {
            if entry.file_type().is_ok_and(|kind| kind.is_file())
                && let Ok(name) = entry.file_name().into_string()
            {
                names.push(name);
            }
        }
        names.sort();
        names
    }

    /// Writes the stored **HubBackup** bytes to `path` and leaves the list entry.
    pub fn save_hub_backup_aside(
        &self,
        name: &str,
        path: &std::path::Path,
    ) -> Result<(), StoreError> {
        if !self.hub_backups().iter().any(|existing| existing == name) {
            return Err(StoreError::new(self.settings_hub_backup_missing(name)));
        }
        let source = self.backup_file(name)?;
        if let Some(parent) = path.parent()
            && !parent.as_os_str().is_empty()
        {
            std::fs::create_dir_all(parent).map_err(|err| {
                StoreError::new(
                    self.settings_hub_backup_destination_create_failed(&err.to_string()),
                )
            })?;
        }
        let label = path.display().to_string();
        std::fs::copy(&source, path).map_err(|err| {
            StoreError::new(self.settings_hub_backup_copy_failed(&label, &err.to_string()))
        })?;
        Ok(())
    }

    /// Unseals one listed **HubBackup** with a single passphrase and names the
    /// **Account**s a later confirmation would drop. The running Hub stays put.
    pub fn begin_hub_backup_import_from_list(
        &mut self,
        name: &str,
        passphrase: &str,
    ) -> Result<Vec<String>, StoreError> {
        let path = self.backup_file(name)?;
        self.begin_hub_backup_import_from_file(&path, passphrase)
    }

    /// Unseals a caller-chosen **HubBackup** file with a single passphrase.
    /// The running Hub stays put until confirmation.
    pub fn begin_hub_backup_import_from_file(
        &mut self,
        path: &std::path::Path,
        passphrase: &str,
    ) -> Result<Vec<String>, StoreError> {
        let sealed = read_sealed_hub_backup(path, &|label, error| {
            self.settings_hub_backup_read_failed(label, error)
        })?;
        self.keep_unsealed_payload_for_confirm(&sealed, passphrase)
    }

    /// Unseals `sealed`, keeps that payload until confirm or cancel, and names
    /// the **Account**s confirmation would drop.
    fn keep_unsealed_payload_for_confirm(
        &mut self,
        sealed: &[u8],
        passphrase: &str,
    ) -> Result<Vec<String>, StoreError> {
        let payload = unseal_payload(
            passphrase,
            sealed,
            self.settings_hub_backup_passphrase_wrong(),
            self.settings_hub_backup_not_a_file(),
            &|error| self.settings_hub_backup_argon_params_failed(error),
            &|error| self.settings_hub_backup_argon_failed(error),
            &|error| self.settings_hub_backup_aes_key_failed(error),
        )?;
        let imported = parse_hub_backup_payload(
            &payload,
            self.settings_hub_backup_not_a_file(),
            self.settings_hub_backup_profile_damaged(),
        )?;
        self.pending_hub_backup_import = Some(payload);
        Ok(self.accounts_that_will_disappear(&imported.config))
    }

    /// Sentence naming the **Account**s a confirmation would drop.
    pub fn hub_backup_replace_warning(&self, names: &[String]) -> String {
        let listed = if names.is_empty() {
            match self.interface_language {
                InterfaceLanguage::German => "keine",
                InterfaceLanguage::English => "none",
            }
            .to_string()
        } else {
            names.join(", ")
        };
        match self.interface_language {
            InterfaceLanguage::German => format!("Diese Accounts verschwinden: {listed}"),
            InterfaceLanguage::English => format!("These Accounts will disappear: {listed}"),
        }
    }

    /// **Account**s a waiting confirmation would drop. The shell renders this.
    pub fn hub_backup_accounts_that_will_disappear(&self) -> Option<Vec<String>> {
        let payload = self.pending_hub_backup_import.as_ref()?;
        let imported = parse_hub_backup_payload(
            payload,
            self.settings_hub_backup_not_a_file(),
            self.settings_hub_backup_profile_damaged(),
        )
        .ok()?;
        Some(self.accounts_that_will_disappear(&imported.config))
    }

    /// Drops a waiting import. The running Hub stays as it was.
    pub fn cancel_hub_backup_import(&mut self) {
        self.pending_hub_backup_import = None;
    }

    /// Replaces the Hub with the waiting **HubBackup**. A cancelled import writes nothing.
    /// Every Teams **Session** and pending start stops before a profile is replaced; while a
    /// stopped start may still spawn Chromium on its profile, the import keeps waiting and the
    /// paused **Account**s begin again. Never waits for Chromium.
    pub fn confirm_hub_backup_import(&mut self) -> Result<(), StoreError> {
        let waiting = self.settings_hub_backup_import_not_waiting();
        let payload = self
            .pending_hub_backup_import
            .take()
            .ok_or_else(|| StoreError::new(waiting))?;
        let parsed = parse_hub_backup_payload(
            &payload,
            self.settings_hub_backup_not_a_file(),
            self.settings_hub_backup_profile_damaged(),
        )?;
        let paused = self.pause_running_teams_sessions();
        if self
            .teams_runtime
            .as_ref()
            .is_some_and(|teams| teams.stopped_start_still_settling())
        {
            self.resume_teams_sessions_without_a_window(&paused);
            self.pending_hub_backup_import = Some(payload);
            return Err(StoreError::new(
                self.settings_hub_backup_import_teams_still_stopping(),
            ));
        }
        let old_keys = self.account_secret_keys();
        let old_profiles = self.teams_profile_dirs();
        let mut imported_config = parsed.config;
        self.switch_off_plugins_not_running_here(&mut imported_config);
        self.config = imported_config;
        self.hub_text_size = self.config.hub_text_size;
        if let Some(language) = self.config.interface_language {
            self.interface_language = language;
        }
        self.persist_config()?;
        for key in old_keys {
            self.secrets.delete_secret(&key)?;
        }
        // Only the imported Accounts' own keys reach the keyring (audit B5).
        let allowed: HashSet<String> = self.account_secret_keys().into_iter().collect();
        for (key, value) in parsed.secrets {
            if allowed.contains(&key) {
                self.secrets.set_secret(&key, &value)?;
            }
        }
        self.forget_google_grants();
        self.restore_teams_profiles(&old_profiles, &parsed.profiles)?;
        self.start_imported_sessions_like_a_fresh_open();
        Ok(())
    }

    /// An imported plugin **Account** stays on only when the same command and arguments
    /// already run on this **Hub**; any other arrives switched off (audit B5).
    fn switch_off_plugins_not_running_here(&self, imported: &mut HubConfig) {
        for account in &mut imported.plugin_accounts {
            let running_here = self.config.plugin_accounts.iter().any(|local| {
                local.enabled && local.command == account.command && local.args == account.args
            });
            account.enabled &= running_here;
        }
    }

    fn start_imported_sessions_like_a_fresh_open(&mut self) {
        let running: Vec<AccountId> = self.call.session_use.keys().cloned().collect();
        for account_id in &running {
            self.stop_teams_session(account_id);
        }
        self.call.session_use.clear();
        self.live_ports.clear();
        self.teams_window.clear();
        self.library_chat_accounts.clear();
        self.library_presence_accounts.clear();
        self.library_call_accounts.clear();
        self.waiting_call_engines.clear();
        self.teams_probe_status.clear();
        self.teams_start_errors.clear();
        self.teams_msal_persisted.clear();
        self.teams_spa_reauth.clear();
        self.teams_browser_hold.clear();
        self.open_hub(HubOpenMode::Interactive);
    }

    fn teams_profile_dirs(&self) -> Vec<PathBuf> {
        let Some(teams) = self.teams_runtime.as_ref() else {
            return Vec::new();
        };
        self.teams_session_specs()
            .iter()
            .map(|spec| teams.profile_dir(spec))
            .collect()
    }

    fn restore_teams_profiles(
        &self,
        old_dirs: &[PathBuf],
        profiles: &[ParsedTeamsProfile],
    ) -> Result<(), StoreError> {
        let Some(teams) = self.teams_runtime.as_ref() else {
            return Ok(());
        };
        let new_dirs: HashSet<PathBuf> = self
            .teams_session_specs()
            .iter()
            .map(|spec| teams.profile_dir(spec))
            .collect();
        for dir in old_dirs {
            if !new_dirs.contains(dir) && dir.exists() {
                let label = dir.display().to_string();
                std::fs::remove_dir_all(dir).map_err(|err| {
                    StoreError::new(
                        self.settings_hub_backup_profile_remove_failed(&label, &err.to_string()),
                    )
                })?;
            }
        }
        for spec in self.teams_session_specs() {
            let dir = teams.profile_dir(&spec);
            if dir.exists() {
                let label = dir.display().to_string();
                std::fs::remove_dir_all(&dir).map_err(|err| {
                    StoreError::new(
                        self.settings_hub_backup_profile_replace_failed(&label, &err.to_string()),
                    )
                })?;
            }
            let label = dir.display().to_string();
            // A restored profile holds the Teams cookies: owner-only (audit B3).
            xbabel_store::private_files::private_dir_all(&dir).map_err(|err| {
                StoreError::new(
                    self.settings_hub_backup_profile_create_failed(&label, &err.to_string()),
                )
            })?;
            let Some(profile) = profiles
                .iter()
                .find(|profile| profile.account_id == spec.account_id.0)
            else {
                continue;
            };
            for (relative, bytes) in &profile.files {
                let path = profile_file_path(
                    &dir,
                    relative,
                    self.settings_hub_backup_profile_path_invalid(),
                )?;
                if let Some(parent) = path.parent() {
                    let label = parent.display().to_string();
                    std::fs::create_dir_all(parent).map_err(|err| {
                        StoreError::new(
                            self.settings_hub_backup_profile_create_failed(
                                &label,
                                &err.to_string(),
                            ),
                        )
                    })?;
                }
                let label = path.display().to_string();
                xbabel_store::private_files::write_private(&path, bytes).map_err(|err| {
                    StoreError::new(
                        self.settings_hub_backup_profile_write_failed(&label, &err.to_string()),
                    )
                })?;
            }
        }
        Ok(())
    }

    fn accounts_that_will_disappear(&self, imported: &HubConfig) -> Vec<String> {
        let kept: HashSet<&AccountId> = imported
            .accounts
            .iter()
            .map(|account| &account.id)
            .collect();
        let mut names: Vec<String> = self
            .config
            .accounts
            .iter()
            .filter(|account| !kept.contains(&account.id))
            .map(|account| account.display_name.clone())
            .collect();
        names.sort();
        names
    }
}

#[cfg_attr(not(test), allow(dead_code))]
fn read_sealed_hub_backup(
    path: &std::path::Path,
    read_failed: &dyn Fn(&str, &str) -> String,
) -> Result<Vec<u8>, StoreError> {
    let label = path.display().to_string();
    std::fs::read(path).map_err(|err| StoreError::new(read_failed(&label, &err.to_string())))
}

/// Fewest characters a new **HubBackup** passphrase may have (audit B5).
const HUB_BACKUP_PASSPHRASE_MIN: usize = 12;

/// File magic of a **HubBackup** sealed with Argon2id 19 MiB / t=2 (before audit B5).
const MAGIC_V1: &[u8] = b"XBHB1";
/// File magic of a **HubBackup** sealed with Argon2id 64 MiB / t=3.
const MAGIC_V2: &[u8] = b"XBHB2";

fn hub_backup_argon2(
    magic: &[u8],
    argon_params_failed: &dyn Fn(&str) -> String,
) -> Result<argon2::Argon2<'static>, StoreError> {
    use argon2::{Algorithm, Argon2, Params, Version};

    let (memory_kib, passes) = if magic == MAGIC_V1 {
        (19 * 1024, 2)
    } else {
        (64 * 1024, 3)
    };
    let params = Params::new(memory_kib, passes, 1, Some(32))
        .map_err(|err| StoreError::new(argon_params_failed(&err.to_string())))?;
    Ok(Argon2::new(Algorithm::Argon2id, Version::V0x13, params))
}

fn seal_payload(
    passphrase: &str,
    payload: &[u8],
    argon_params_failed: &dyn Fn(&str) -> String,
    argon_failed: &dyn Fn(&str) -> String,
    aes_key_failed: &dyn Fn(&str) -> String,
    aes_failed: &dyn Fn(&str) -> String,
) -> Result<Vec<u8>, StoreError> {
    use aes_gcm::aead::Aead;
    use aes_gcm::{Aes256Gcm, KeyInit};
    use rand::Rng;

    let argon = hub_backup_argon2(MAGIC_V2, argon_params_failed)?;
    let mut salt = [0u8; 16];
    let mut nonce_bytes = [0u8; 12];
    let mut rng = rand::rng();
    rng.fill(&mut salt);
    rng.fill(&mut nonce_bytes);
    let mut key = [0u8; 32];
    argon
        .hash_password_into(passphrase.as_bytes(), &salt, &mut key)
        .map_err(|err| StoreError::new(argon_failed(&err.to_string())))?;
    let cipher = Aes256Gcm::new_from_slice(&key)
        .map_err(|err| StoreError::new(aes_key_failed(&err.to_string())))?;
    let nonce = aes_gcm::Nonce::from_slice(&nonce_bytes);
    let ciphertext = cipher
        .encrypt(nonce, payload)
        .map_err(|err| StoreError::new(aes_failed(&err.to_string())))?;
    let mut sealed = Vec::with_capacity(5 + salt.len() + nonce_bytes.len() + ciphertext.len());
    sealed.extend_from_slice(MAGIC_V2);
    sealed.extend_from_slice(&salt);
    sealed.extend_from_slice(&nonce_bytes);
    sealed.extend_from_slice(&ciphertext);
    Ok(sealed)
}

#[cfg_attr(not(test), allow(dead_code))]
fn unseal_payload(
    passphrase: &str,
    sealed: &[u8],
    wrong_passphrase: &str,
    not_a_backup: &str,
    argon_params_failed: &dyn Fn(&str) -> String,
    argon_failed: &dyn Fn(&str) -> String,
    aes_key_failed: &dyn Fn(&str) -> String,
) -> Result<Vec<u8>, StoreError> {
    use aes_gcm::aead::Aead;
    use aes_gcm::{Aes256Gcm, KeyInit};

    const SALT_LEN: usize = 16;
    const NONCE_LEN: usize = 12;
    let magic_len = MAGIC_V2.len();
    let header = magic_len + SALT_LEN + NONCE_LEN;
    if sealed.len() < header {
        return Err(StoreError::new(not_a_backup));
    }
    let magic = &sealed[..magic_len];
    if magic != MAGIC_V1 && magic != MAGIC_V2 {
        return Err(StoreError::new(not_a_backup));
    }
    let salt = &sealed[magic_len..magic_len + SALT_LEN];
    let nonce_bytes = &sealed[magic_len + SALT_LEN..header];
    let ciphertext = &sealed[header..];
    let argon = hub_backup_argon2(magic, argon_params_failed)?;
    let mut key = [0u8; 32];
    argon
        .hash_password_into(passphrase.as_bytes(), salt, &mut key)
        .map_err(|err| StoreError::new(argon_failed(&err.to_string())))?;
    let cipher = Aes256Gcm::new_from_slice(&key)
        .map_err(|err| StoreError::new(aes_key_failed(&err.to_string())))?;
    let nonce = aes_gcm::Nonce::from_slice(nonce_bytes);
    cipher
        .decrypt(nonce, ciphertext)
        .map_err(|_| StoreError::new(wrong_passphrase))
}

#[cfg_attr(not(test), allow(dead_code))]
struct ParsedHubBackup {
    config: HubConfig,
    secrets: Vec<(String, String)>,
    profiles: Vec<ParsedTeamsProfile>,
}

struct ParsedTeamsProfile {
    account_id: String,
    files: Vec<(String, Vec<u8>)>,
}

fn parse_hub_backup_payload(
    payload: &[u8],
    not_a_backup: &str,
    profile_damaged: &str,
) -> Result<ParsedHubBackup, StoreError> {
    let value: serde_json::Value =
        serde_json::from_slice(payload).map_err(|_| StoreError::new(not_a_backup))?;
    let config = value
        .get("config")
        .ok_or_else(|| StoreError::new(not_a_backup))?;
    let config =
        serde_json::from_value(config.clone()).map_err(|_| StoreError::new(not_a_backup))?;
    let mut secrets = Vec::new();
    if let Some(items) = value.get("secrets").and_then(serde_json::Value::as_array) {
        for item in items {
            let Some(key) = item.get("key").and_then(serde_json::Value::as_str) else {
                continue;
            };
            let Some(secret) = item.get("value").and_then(serde_json::Value::as_str) else {
                continue;
            };
            secrets.push((key.to_string(), secret.to_string()));
        }
    }
    let mut profiles = Vec::new();
    if let Some(items) = value.get("profiles").and_then(serde_json::Value::as_array) {
        for item in items {
            let Some(account_id) = item.get("account_id").and_then(serde_json::Value::as_str)
            else {
                continue;
            };
            let mut files = Vec::new();
            if let Some(raw_files) = item.get("files").and_then(serde_json::Value::as_array) {
                for file in raw_files {
                    let Some(path) = file.get("path").and_then(serde_json::Value::as_str) else {
                        continue;
                    };
                    let Some(encoded) = file.get("bytes_b64").and_then(serde_json::Value::as_str)
                    else {
                        continue;
                    };
                    let bytes =
                        base64::Engine::decode(&base64::engine::general_purpose::STANDARD, encoded)
                            .map_err(|_| StoreError::new(profile_damaged))?;
                    files.push((path.to_string(), bytes));
                }
            }
            profiles.push(ParsedTeamsProfile {
                account_id: account_id.to_string(),
                files,
            });
        }
    }
    Ok(ParsedHubBackup {
        config,
        secrets,
        profiles,
    })
}

fn profile_file_path(
    root: &std::path::Path,
    relative: &str,
    invalid_path: &str,
) -> Result<PathBuf, StoreError> {
    let relative = relative.replace('\\', "/");
    if relative.is_empty()
        || relative.starts_with('/')
        || relative
            .split('/')
            .any(|part| part.is_empty() || part == "..")
    {
        return Err(StoreError::new(invalid_path));
    }
    Ok(root.join(relative))
}

#[cfg_attr(not(test), allow(dead_code))]
fn profile_files(
    root: &std::path::Path,
    read_failed: &dyn Fn(&str, &str) -> String,
    entry_failed: &dyn Fn(&str) -> String,
) -> Result<Vec<serde_json::Value>, StoreError> {
    let mut files = Vec::new();
    if !root.exists() {
        return Ok(files);
    }
    let mut dirs = vec![root.to_path_buf()];
    while let Some(dir) = dirs.pop() {
        let label = dir.display().to_string();
        let entries = std::fs::read_dir(&dir)
            .map_err(|err| StoreError::new(read_failed(&label, &err.to_string())))?;
        for entry in entries {
            let entry = entry.map_err(|err| StoreError::new(entry_failed(&err.to_string())))?;
            let path = entry.path();
            if path.is_dir() {
                dirs.push(path);
                continue;
            }
            if !path.is_file() {
                continue;
            }
            let label = path.display().to_string();
            let bytes = std::fs::read(&path)
                .map_err(|err| StoreError::new(read_failed(&label, &err.to_string())))?;
            let relative = path
                .strip_prefix(root)
                .unwrap_or(&path)
                .to_string_lossy()
                .replace('\\', "/");
            files.push(serde_json::json!({
                "path": relative,
                "bytes_b64": base64::Engine::encode(
                    &base64::engine::general_purpose::STANDARD,
                    &bytes,
                ),
            }));
        }
    }
    files.sort_by(|left, right| left["path"].as_str().cmp(&right["path"].as_str()));
    Ok(files)
}

#[cfg(test)]
#[path = "hub_backup_tests/mod.rs"]
mod tests;
