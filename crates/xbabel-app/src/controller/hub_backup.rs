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

    fn pause_running_teams_sessions(&mut self) -> Vec<AccountId> {
        let running: Vec<AccountId> = self
            .teams_session_specs()
            .into_iter()
            .filter(|spec| {
                self.teams_runtime
                    .as_ref()
                    .and_then(|teams| teams.launch_mode(&spec.account_id))
                    .is_some()
            })
            .map(|spec| spec.account_id)
            .collect();
        if let Some(teams) = self.teams_runtime.as_mut() {
            for account_id in &running {
                teams.stop_session(account_id);
            }
        }
        running
    }

    fn resume_teams_sessions_without_a_window(&mut self, account_ids: &[AccountId]) {
        let specs = self.teams_session_specs();
        for account_id in account_ids {
            let Some(spec) = specs.iter().find(|spec| &spec.account_id == account_id) else {
                continue;
            };
            let Some(teams) = self.teams_runtime.as_mut() else {
                return;
            };
            match teams.start_session(spec, xbabel_teams::session::TeamsLaunchMode::Headless) {
                Ok(port) => self.note_live_session(account_id.clone(), port),
                Err(_) => self.stop_teams_account(account_id),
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
            std::fs::create_dir_all(parent).map_err(|err| {
                StoreError::new(self.settings_hub_backup_directory_create_failed(&err.to_string()))
            })?;
        }
        let label = path.display().to_string();
        std::fs::write(&path, sealed).map_err(|err| {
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
        let old_keys = self.account_secret_keys();
        let old_profiles = self.teams_profile_dirs();
        self.config = parsed.config;
        self.hub_text_size = self.config.hub_text_size;
        if let Some(language) = self.config.interface_language {
            self.interface_language = language;
        }
        self.persist_config()?;
        for key in old_keys {
            self.secrets.delete_secret(&key)?;
        }
        for (key, value) in parsed.secrets {
            self.secrets.set_secret(&key, &value)?;
        }
        self.restore_teams_profiles(&old_profiles, &parsed.profiles)?;
        self.start_imported_sessions_like_a_fresh_open();
        Ok(())
    }

    fn start_imported_sessions_like_a_fresh_open(&mut self) {
        let running: Vec<AccountId> = self.call.session_use.keys().cloned().collect();
        if let Some(teams) = self.teams_runtime.as_mut() {
            for account_id in &running {
                teams.stop_session(account_id);
            }
        }
        self.call.session_use.clear();
        self.live_ports.clear();
        self.teams_window.clear();
        self.library_chat_accounts.clear();
        self.library_presence_accounts.clear();
        self.library_call_accounts.clear();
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
            std::fs::create_dir_all(&dir).map_err(|err| {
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
                std::fs::write(&path, bytes).map_err(|err| {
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

fn hub_backup_argon2(
    argon_params_failed: &dyn Fn(&str) -> String,
) -> Result<argon2::Argon2<'static>, StoreError> {
    use argon2::{Algorithm, Argon2, Params, Version};

    let params = Params::new(19 * 1024, 2, 1, Some(32))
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

    let argon = hub_backup_argon2(argon_params_failed)?;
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
    sealed.extend_from_slice(b"XBHB1");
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

    const MAGIC: &[u8] = b"XBHB1";
    const SALT_LEN: usize = 16;
    const NONCE_LEN: usize = 12;
    let header = MAGIC.len() + SALT_LEN + NONCE_LEN;
    if sealed.len() < header || &sealed[..MAGIC.len()] != MAGIC {
        return Err(StoreError::new(not_a_backup));
    }
    let salt = &sealed[MAGIC.len()..MAGIC.len() + SALT_LEN];
    let nonce_bytes = &sealed[MAGIC.len() + SALT_LEN..header];
    let ciphertext = &sealed[header..];
    let argon = hub_backup_argon2(argon_params_failed)?;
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
mod tests {
    use super::*;
    use xbabel_store::{DraftStore, SqliteHubStore};

    fn boot_hub(dir: &std::path::Path) -> HubController {
        let store = SqliteHubStore::open_in_memory().expect("store");
        HubController::boot_with_secrets(
            HubConfig::default(),
            Some(dir.join("config.toml")),
            Box::new(store),
            Box::new(xbabel_store::InMemorySecretStore::default()),
        )
        .expect("boot")
    }

    #[test]
    fn create_with_matching_passphrase_adds_one_named_hub_backup() {
        let dir = tempfile::tempdir().expect("tempdir");
        let mut hub = boot_hub(dir.path());
        hub.create_hub_backup("Reise", "correct horse", "correct horse")
            .expect("create");
        assert_eq!(hub.hub_backups(), vec!["Reise".to_string()]);
    }

    #[test]
    fn empty_name_is_refused_and_the_list_stays_empty() {
        let dir = tempfile::tempdir().expect("tempdir");
        let mut hub = boot_hub(dir.path());
        let result = hub.create_hub_backup("", "correct horse", "correct horse");
        assert!(result.is_err());
        assert!(hub.hub_backups().is_empty());
    }

    #[test]
    fn empty_passphrase_is_refused_and_the_list_stays_empty() {
        let dir = tempfile::tempdir().expect("tempdir");
        let mut hub = boot_hub(dir.path());
        let result = hub.create_hub_backup("Reise", "", "");
        assert!(result.is_err());
        assert!(hub.hub_backups().is_empty());
    }

    #[test]
    fn mismatched_passphrase_is_refused_and_the_list_stays_empty() {
        let dir = tempfile::tempdir().expect("tempdir");
        let mut hub = boot_hub(dir.path());
        let result = hub.create_hub_backup("Reise", "correct horse", "wrong horse");
        assert!(result.is_err());
        assert!(hub.hub_backups().is_empty());
    }

    #[test]
    fn duplicate_name_is_refused_and_the_existing_entry_stays() {
        let dir = tempfile::tempdir().expect("tempdir");
        let mut hub = boot_hub(dir.path());
        hub.create_hub_backup("Reise", "correct horse", "correct horse")
            .expect("first create");
        let result = hub.create_hub_backup("Reise", "other horse", "other horse");
        assert!(result.is_err());
        assert_eq!(hub.hub_backups(), vec!["Reise".to_string()]);
    }

    #[test]
    fn a_created_hub_backup_is_still_listed_after_the_hub_opens_again() {
        let dir = tempfile::tempdir().expect("tempdir");
        let mut hub = boot_hub(dir.path());
        hub.create_hub_backup("Reise", "correct horse", "correct horse")
            .expect("create");
        let again = boot_hub(dir.path());
        assert_eq!(again.hub_backups(), vec!["Reise".to_string()]);
    }

    #[test]
    fn save_aside_writes_the_same_bytes_and_keeps_the_list_entry() {
        let dir = tempfile::tempdir().expect("tempdir");
        let mut hub = boot_hub(dir.path());
        hub.create_hub_backup("Reise", "correct horse", "correct horse")
            .expect("create");
        let aside = dir.path().join("reise-copy.bin");
        hub.save_hub_backup_aside("Reise", &aside)
            .expect("save aside");
        let stored = std::fs::read(dir.path().join("hub-backups").join("Reise")).expect("stored");
        let copied = std::fs::read(&aside).expect("aside");
        assert_eq!(stored, copied);
        assert_eq!(hub.hub_backups(), vec!["Reise".to_string()]);
    }

    fn sealed_len_for_graph_secret(secret: &str) -> usize {
        let dir = tempfile::tempdir().expect("tempdir");
        let mut hub = boot_hub(dir.path());
        let spec = hub
            .add_teams_account("Arbeit", TeamsAccountKind::Org, ContextKind::Work)
            .expect("teams account");
        hub.secrets_mut()
            .set_secret(
                &xbabel_core::outlook_graph_secret_key(&spec.account_id),
                secret,
            )
            .expect("secret");
        hub.create_hub_backup("Reise", "correct horse", "correct horse")
            .expect("create");
        let aside = dir.path().join("copy.bin");
        hub.save_hub_backup_aside("Reise", &aside)
            .expect("save aside");
        std::fs::read(&aside).expect("bytes").len()
    }

    #[test]
    fn a_longer_keyring_secret_makes_a_larger_hub_backup() {
        let short = sealed_len_for_graph_secret("short-token");
        let long = sealed_len_for_graph_secret(&"S".repeat(4_000));
        assert!(
            long > short + 2_000,
            "sealed backup grew from {short} to {long}"
        );
    }

    fn sealed_len_for_jitsi_url(url: &str) -> usize {
        let dir = tempfile::tempdir().expect("tempdir");
        let config = HubConfig {
            default_jitsi_base_url: url.to_string(),
            ..HubConfig::default()
        };
        let store = SqliteHubStore::open_in_memory().expect("store");
        let mut hub = HubController::boot_with_secrets(
            config,
            Some(dir.path().join("config.toml")),
            Box::new(store),
            Box::new(xbabel_store::InMemorySecretStore::default()),
        )
        .expect("boot");
        hub.create_hub_backup("Reise", "correct horse", "correct horse")
            .expect("create");
        let aside = dir.path().join("copy.bin");
        hub.save_hub_backup_aside("Reise", &aside)
            .expect("save aside");
        std::fs::read(&aside).expect("bytes").len()
    }

    #[test]
    fn a_longer_jitsi_url_makes_a_larger_hub_backup() {
        let short = sealed_len_for_jitsi_url("https://meet.jit.si");
        let long = sealed_len_for_jitsi_url(&format!(
            "https://meet.example.test/{}",
            "room".repeat(1_000)
        ));
        assert!(
            long > short + 2_000,
            "sealed backup grew from {short} to {long}"
        );
    }

    fn sealed_len_for_profile_file(bytes: usize) -> usize {
        let dir = tempfile::tempdir().expect("tempdir");
        let profiles = tempfile::tempdir().expect("profiles");
        let mut hub = boot_hub(dir.path());
        let spec = hub
            .add_teams_account("Arbeit", TeamsAccountKind::Org, ContextKind::Work)
            .expect("teams account");
        let manager = xbabel_teams::session::TeamsSessionManager::with_runtime(
            profiles.path().to_path_buf(),
            std::sync::Arc::new(std::sync::Mutex::new(
                xbabel_core::ChromiumProfileLock::default(),
            )),
            Box::new(xbabel_core::RecordingProcessSpawner::with_binary(
                "chromium-test",
            )),
            std::time::Duration::ZERO,
        );
        hub.attach_teams_runtime(manager);
        let profile = xbabel_teams::session::teams_session_profile_dir(profiles.path(), &spec);
        std::fs::create_dir_all(&profile).expect("profile dir");
        std::fs::write(profile.join("Cookies"), vec![b'P'; bytes]).expect("cookie file");
        hub.create_hub_backup("Reise", "correct horse", "correct horse")
            .expect("create");
        let aside = dir.path().join("copy.bin");
        hub.save_hub_backup_aside("Reise", &aside)
            .expect("save aside");
        std::fs::read(&aside).expect("bytes").len()
    }

    #[test]
    fn a_larger_teams_profile_makes_a_larger_hub_backup() {
        let short = sealed_len_for_profile_file(32);
        let long = sealed_len_for_profile_file(8_000);
        assert!(
            long > short + 4_000,
            "sealed backup grew from {short} to {long}"
        );
    }

    #[test]
    fn the_stored_bytes_do_not_contain_the_keyring_secret_in_the_clear() {
        let dir = tempfile::tempdir().expect("tempdir");
        let mut hub = boot_hub(dir.path());
        let spec = hub
            .add_teams_account("Arbeit", TeamsAccountKind::Org, ContextKind::Work)
            .expect("teams account");
        let secret = "graph-token-not-for-disk-9f3a";
        hub.secrets_mut()
            .set_secret(
                &xbabel_core::outlook_graph_secret_key(&spec.account_id),
                secret,
            )
            .expect("secret");
        hub.create_hub_backup("Reise", "correct horse", "correct horse")
            .expect("create");
        let aside = dir.path().join("copy.bin");
        hub.save_hub_backup_aside("Reise", &aside)
            .expect("save aside");
        let bytes = std::fs::read(&aside).expect("bytes");
        assert!(
            !bytes
                .windows(secret.len())
                .any(|window| window == secret.as_bytes()),
            "secret is visible in the stored bytes"
        );
    }

    #[test]
    fn the_stored_bytes_are_not_a_readable_hub_config() {
        let dir = tempfile::tempdir().expect("tempdir");
        let config = HubConfig {
            default_jitsi_base_url: "https://meet.example.test/xbabel-marker-room".into(),
            ..HubConfig::default()
        };
        let store = SqliteHubStore::open_in_memory().expect("store");
        let mut hub = HubController::boot_with_secrets(
            config,
            Some(dir.path().join("config.toml")),
            Box::new(store),
            Box::new(xbabel_store::InMemorySecretStore::default()),
        )
        .expect("boot");
        hub.create_hub_backup("Reise", "correct horse", "correct horse")
            .expect("create");
        let aside = dir.path().join("copy.bin");
        hub.save_hub_backup_aside("Reise", &aside)
            .expect("save aside");
        let bytes = std::fs::read(&aside).expect("bytes");
        assert!(
            xbabel_store::load_config(&aside).is_err(),
            "stored bytes load as Hub configuration"
        );
        assert!(
            !bytes
                .windows("xbabel-marker-room".len())
                .any(|window| window == b"xbabel-marker-room"),
            "configuration text is visible in the stored bytes"
        );
    }

    #[test]
    fn create_leaves_the_keyring_secret_readable() {
        let dir = tempfile::tempdir().expect("tempdir");
        let mut hub = boot_hub(dir.path());
        let spec = hub
            .add_teams_account("Arbeit", TeamsAccountKind::Org, ContextKind::Work)
            .expect("teams account");
        let key = xbabel_core::outlook_graph_secret_key(&spec.account_id);
        let secret = "graph-token-stays-in-the-keyring";
        hub.secrets_mut().set_secret(&key, secret).expect("secret");
        hub.create_hub_backup("Reise", "correct horse", "correct horse")
            .expect("create");
        assert_eq!(
            hub.secrets().get_secret(&key).expect("read").as_deref(),
            Some(secret)
        );
    }

    struct RestartFails {
        inner: xbabel_core::RecordingProcessSpawner,
        starts: std::sync::atomic::AtomicUsize,
    }

    impl RestartFails {
        fn new() -> Self {
            Self {
                inner: xbabel_core::RecordingProcessSpawner::with_binary("chromium-test"),
                starts: std::sync::atomic::AtomicUsize::new(0),
            }
        }
    }

    impl xbabel_core::ProcessSpawner for RestartFails {
        fn chromium_binary(&self) -> Option<String> {
            self.inner.chromium_binary()
        }

        fn spawn(
            &self,
            command: &xbabel_core::ProcessCommand,
        ) -> Result<Box<dyn xbabel_core::ManagedProcess>, xbabel_core::ProviderError> {
            let seen = self
                .starts
                .fetch_add(1, std::sync::atomic::Ordering::SeqCst);
            if seen == 0 {
                self.inner.spawn(command)
            } else {
                Err(xbabel_core::ProviderError::new("restart failed"))
            }
        }
    }

    fn running_teams_hub(
        dir: &std::path::Path,
        profiles: &std::path::Path,
    ) -> (
        HubController,
        xbabel_core::RecordingProcessSpawner,
        xbabel_core::AccountId,
    ) {
        let mut hub = boot_hub(dir);
        let spec = hub
            .add_teams_account("Arbeit", TeamsAccountKind::Org, ContextKind::Work)
            .expect("teams account");
        let spawn = xbabel_core::RecordingProcessSpawner::with_binary("chromium-test");
        let manager = xbabel_teams::session::TeamsSessionManager::with_runtime(
            profiles.to_path_buf(),
            std::sync::Arc::new(std::sync::Mutex::new(
                xbabel_core::ChromiumProfileLock::default(),
            )),
            Box::new(spawn.clone()),
            std::time::Duration::ZERO,
        );
        hub.attach_teams_runtime(manager);
        hub.open_hub(HubOpenMode::Interactive);
        (hub, spawn, spec.account_id)
    }

    #[test]
    fn create_restarts_a_running_teams_session_without_a_window() {
        let dir = tempfile::tempdir().expect("tempdir");
        let profiles = tempfile::tempdir().expect("profiles");
        let (mut hub, spawn, _account_id) = running_teams_hub(dir.path(), profiles.path());
        assert_eq!(spawn.commands().len(), 1);
        hub.create_hub_backup("Reise", "correct horse", "correct horse")
            .expect("create");
        let commands = spawn.commands();
        assert_eq!(commands.len(), 2, "create starts the Session again");
        let latest = commands.last().expect("restart");
        assert!(
            latest.args.iter().any(|arg| arg == "--headless=new"),
            "the restarted Session has no window"
        );
        assert!(
            latest.args.iter().all(|arg| !arg.starts_with("--app=")),
            "the restarted Session has no window"
        );
    }

    #[test]
    fn create_restarts_a_running_teams_session_without_a_window_and_does_not_stop_it() {
        let dir = tempfile::tempdir().expect("tempdir");
        let profiles = tempfile::tempdir().expect("profiles");
        let (mut hub, _spawn, account_id) = running_teams_hub(dir.path(), profiles.path());
        hub.create_hub_backup("Reise", "correct horse", "correct horse")
            .expect("create");
        assert_eq!(
            hub.session_use(&account_id),
            SessionUse::TeamsClient,
            "pause is not Stop"
        );
    }

    #[test]
    fn a_failed_restart_does_not_leave_the_session_down_while_it_is_the_teams_client() {
        let dir = tempfile::tempdir().expect("tempdir");
        let profiles = tempfile::tempdir().expect("profiles");
        let mut hub = boot_hub(dir.path());
        let spec = hub
            .add_teams_account("Arbeit", TeamsAccountKind::Org, ContextKind::Work)
            .expect("teams account");
        let spawn = RestartFails::new();
        let manager = xbabel_teams::session::TeamsSessionManager::with_runtime(
            profiles.path().to_path_buf(),
            std::sync::Arc::new(std::sync::Mutex::new(
                xbabel_core::ChromiumProfileLock::default(),
            )),
            Box::new(spawn),
            std::time::Duration::ZERO,
        );
        hub.attach_teams_runtime(manager);
        hub.open_hub(HubOpenMode::Interactive);
        hub.create_hub_backup("Reise", "correct horse", "correct horse")
            .expect("create");
        assert_eq!(hub.hub_backups(), vec!["Reise".to_string()]);
        assert!(hub.teams_runtime().launch_mode(&spec.account_id).is_none());
        assert_ne!(hub.session_use(&spec.account_id), SessionUse::TeamsClient);
    }

    #[test]
    fn a_failed_create_adds_nothing_and_resumes_the_paused_teams_session() {
        let dir = tempfile::tempdir().expect("tempdir");
        let profiles = tempfile::tempdir().expect("profiles");
        let (mut hub, spawn, account_id) = running_teams_hub(dir.path(), profiles.path());
        std::fs::write(dir.path().join("hub-backups"), b"not-a-directory").expect("block list");
        let result = hub.create_hub_backup("Reise", "correct horse", "correct horse");
        assert!(result.is_err());
        assert!(hub.hub_backups().is_empty());
        let commands = spawn.commands();
        assert_eq!(commands.len(), 2, "the paused Session starts again");
        let latest = commands.last().expect("resume");
        assert!(latest.args.iter().any(|arg| arg == "--headless=new"));
        assert_eq!(hub.session_use(&account_id), SessionUse::TeamsClient);
    }

    #[test]
    fn create_with_no_teams_account_does_not_start_a_session() {
        let dir = tempfile::tempdir().expect("tempdir");
        let profiles = tempfile::tempdir().expect("profiles");
        let mut hub = boot_hub(dir.path());
        let spawn = xbabel_core::RecordingProcessSpawner::with_binary("chromium-test");
        let manager = xbabel_teams::session::TeamsSessionManager::with_runtime(
            profiles.path().to_path_buf(),
            std::sync::Arc::new(std::sync::Mutex::new(
                xbabel_core::ChromiumProfileLock::default(),
            )),
            Box::new(spawn.clone()),
            std::time::Duration::ZERO,
        );
        hub.attach_teams_runtime(manager);
        hub.create_hub_backup("Reise", "correct horse", "correct horse")
            .expect("create");
        assert!(spawn.commands().is_empty());
        assert_eq!(hub.hub_backups(), vec!["Reise".to_string()]);
    }

    #[test]
    fn delete_removes_only_the_named_hub_backup() {
        let dir = tempfile::tempdir().expect("tempdir");
        let mut hub = boot_hub(dir.path());
        hub.create_hub_backup("Reise", "correct horse", "correct horse")
            .expect("reise");
        hub.create_hub_backup("Laptop", "correct horse", "correct horse")
            .expect("laptop");
        hub.delete_hub_backup("Reise").expect("delete");
        assert_eq!(hub.hub_backups(), vec!["Laptop".to_string()]);
    }

    fn sealed_len_for_plugin_binary(bytes: usize) -> usize {
        let dir = tempfile::tempdir().expect("tempdir");
        let command = dir.path().join("chat-plugin");
        std::fs::write(&command, vec![b'X'; bytes]).expect("plugin binary");
        let mut config = HubConfig::default();
        config
            .plugin_accounts
            .push(xbabel_core::PluginAccountConfig {
                id: "src-plugin-1".into(),
                account_id: AccountId("plugin-1".into()),
                context: ContextKind::Work,
                name: "Chat".into(),
                enabled: false,
                command: command.display().to_string(),
                args: Vec::new(),
            });
        let store = SqliteHubStore::open_in_memory().expect("store");
        let mut hub = HubController::boot_with_secrets(
            config,
            Some(dir.path().join("config.toml")),
            Box::new(store),
            Box::new(xbabel_store::InMemorySecretStore::default()),
        )
        .expect("boot");
        hub.create_hub_backup("Reise", "correct horse", "correct horse")
            .expect("create");
        let aside = dir.path().join("copy.bin");
        hub.save_hub_backup_aside("Reise", &aside)
            .expect("save aside");
        std::fs::read(&aside).expect("bytes").len()
    }

    #[test]
    fn a_plugin_account_binary_does_not_enlarge_the_hub_backup() {
        let small = sealed_len_for_plugin_binary(32);
        let large = sealed_len_for_plugin_binary(8_000);
        let grew = (large as i64 - small as i64).unsigned_abs();
        assert!(
            grew < 1_000,
            "plugin binary changed the backup by {grew} bytes ({small} to {large})"
        );
    }

    #[test]
    fn a_longer_plugin_command_path_makes_a_larger_hub_backup() {
        let short = sealed_len_for_plugin_command("/usr/local/bin/chat-plugin");
        let long = sealed_len_for_plugin_command(&format!(
            "/opt/xbabel/plugins/{}",
            "chat-plugin".repeat(200)
        ));
        assert!(
            long > short + 1_000,
            "command path changed the backup from {short} to {long}"
        );
    }

    fn sealed_len_for_plugin_command(command: &str) -> usize {
        let dir = tempfile::tempdir().expect("tempdir");
        let mut config = HubConfig::default();
        config
            .plugin_accounts
            .push(xbabel_core::PluginAccountConfig {
                id: "src-plugin-1".into(),
                account_id: AccountId("plugin-1".into()),
                context: ContextKind::Work,
                name: "Chat".into(),
                enabled: false,
                command: command.to_string(),
                args: Vec::new(),
            });
        let store = SqliteHubStore::open_in_memory().expect("store");
        let mut hub = HubController::boot_with_secrets(
            config,
            Some(dir.path().join("config.toml")),
            Box::new(store),
            Box::new(xbabel_store::InMemorySecretStore::default()),
        )
        .expect("boot");
        hub.create_hub_backup("Reise", "correct horse", "correct horse")
            .expect("create");
        let aside = dir.path().join("copy.bin");
        hub.save_hub_backup_aside("Reise", &aside)
            .expect("save aside");
        std::fs::read(&aside).expect("bytes").len()
    }

    fn sealed_len_with_calendar_description(len: usize) -> usize {
        let dir = tempfile::tempdir().expect("tempdir");
        let mut store = SqliteHubStore::open_in_memory().expect("store");
        store
            .upsert_unified_event(&UnifiedEvent {
                id: "ev-1".into(),
                title: "Planung".into(),
                description: Some("D".repeat(len)),
                start_epoch_secs: 1_700_000_000,
                end_epoch_secs: 1_700_003_600,
                ..UnifiedEvent::default()
            })
            .expect("event");
        let mut hub = HubController::boot_with_secrets(
            HubConfig::default(),
            Some(dir.path().join("config.toml")),
            Box::new(store),
            Box::new(xbabel_store::InMemorySecretStore::default()),
        )
        .expect("boot");
        hub.create_hub_backup("Reise", "correct horse", "correct horse")
            .expect("create");
        let aside = dir.path().join("copy.bin");
        hub.save_hub_backup_aside("Reise", &aside)
            .expect("save aside");
        std::fs::read(&aside).expect("bytes").len()
    }

    #[test]
    fn calendar_entries_do_not_enlarge_the_hub_backup() {
        let small = sealed_len_with_calendar_description(8);
        let large = sealed_len_with_calendar_description(8_000);
        let grew = (large as i64 - small as i64).unsigned_abs();
        assert!(
            grew < 1_000,
            "calendar text changed the backup by {grew} bytes ({small} to {large})"
        );
    }

    fn sealed_len_with_chat(len: usize) -> usize {
        let dir = tempfile::tempdir().expect("tempdir");
        let mut store = SqliteHubStore::open_in_memory().expect("store");
        store
            .upsert_conversation(&ConversationSummary {
                id: "chat-1".into(),
                account_id: AccountId("teams:org:1".into()),
                context: ContextKind::Work,
                kind: ConversationKind::Direct,
                title: "C".repeat(len),
                unread_count: 0,
                latest_line: String::new(),
                latest_from_self: false,
                presence: None,
                direct_participant_email: None,
                direct_participant_id: None,
            })
            .expect("chat");
        let mut hub = HubController::boot_with_secrets(
            HubConfig::default(),
            Some(dir.path().join("config.toml")),
            Box::new(store),
            Box::new(xbabel_store::InMemorySecretStore::default()),
        )
        .expect("boot");
        hub.create_hub_backup("Reise", "correct horse", "correct horse")
            .expect("create");
        let aside = dir.path().join("copy.bin");
        hub.save_hub_backup_aside("Reise", &aside)
            .expect("save aside");
        std::fs::read(&aside).expect("bytes").len()
    }

    #[test]
    fn chats_do_not_enlarge_the_hub_backup() {
        let small = sealed_len_with_chat(8);
        let large = sealed_len_with_chat(8_000);
        let grew = (large as i64 - small as i64).unsigned_abs();
        assert!(
            grew < 1_000,
            "chat text changed the backup by {grew} bytes ({small} to {large})"
        );
    }

    fn sealed_len_with_draft(len: usize) -> usize {
        let dir = tempfile::tempdir().expect("tempdir");
        let mut store = SqliteHubStore::open_in_memory().expect("store");
        store
            .create_draft(&xbabel_core::DraftProposal {
                id: "draft-1".into(),
                kind: xbabel_core::DraftProposalKind::ChatReply,
                context_id: ContextKind::Work,
                account_id: AccountId("teams:org:1".into()),
                conversation_id: None,
                body: "B".repeat(len),
                event_id: None,
                title: None,
                start_epoch_secs: None,
                end_epoch_secs: None,
                description: None,
                location: None,
            })
            .expect("draft");
        let mut hub = HubController::boot_with_secrets(
            HubConfig::default(),
            Some(dir.path().join("config.toml")),
            Box::new(store),
            Box::new(xbabel_store::InMemorySecretStore::default()),
        )
        .expect("boot");
        hub.create_hub_backup("Reise", "correct horse", "correct horse")
            .expect("create");
        let aside = dir.path().join("copy.bin");
        hub.save_hub_backup_aside("Reise", &aside)
            .expect("save aside");
        std::fs::read(&aside).expect("bytes").len()
    }

    #[test]
    fn draft_proposals_do_not_enlarge_the_hub_backup() {
        let small = sealed_len_with_draft(8);
        let large = sealed_len_with_draft(8_000);
        let grew = (large as i64 - small as i64).unsigned_abs();
        assert!(
            grew < 1_000,
            "draft text changed the backup by {grew} bytes ({small} to {large})"
        );
    }

    fn sealed_len_with_mail(len: usize) -> usize {
        let dir = tempfile::tempdir().expect("tempdir");
        let mut hub = boot_hub(dir.path());
        hub.person_mail_index_mut()
            .ingest_mail(vec![xbabel_core::MailMessage {
                id: "mail-1".into(),
                source_id: "src-mail-1".into(),
                context: ContextKind::Work,
                subject: "Hallo".into(),
                snippet: String::new(),
                sent_at_epoch_secs: 1_700_000_000,
                from: vec!["ada@example.test".into()],
                to: vec!["joe@example.test".into()],
                cc: Vec::new(),
                bcc: Vec::new(),
                body: Some("M".repeat(len)),
                attachments: Vec::new(),
            }]);
        hub.create_hub_backup("Reise", "correct horse", "correct horse")
            .expect("create");
        let aside = dir.path().join("copy.bin");
        hub.save_hub_backup_aside("Reise", &aside)
            .expect("save aside");
        std::fs::read(&aside).expect("bytes").len()
    }

    #[test]
    fn mail_does_not_enlarge_the_hub_backup() {
        let small = sealed_len_with_mail(8);
        let large = sealed_len_with_mail(8_000);
        let grew = (large as i64 - small as i64).unsigned_abs();
        assert!(
            grew < 1_000,
            "mail text changed the backup by {grew} bytes ({small} to {large})"
        );
    }

    #[test]
    fn german_hub_backup_create_label_is_sicherung_erstellen() {
        let dir = tempfile::tempdir().expect("tempdir");
        let mut hub = boot_hub(dir.path());
        hub.resolve_interface_language("de");
        assert_eq!(hub.hub_backup_create_label(), "Sicherung erstellen");
    }

    #[test]
    fn english_hub_backup_create_label_is_create_backup() {
        let dir = tempfile::tempdir().expect("tempdir");
        let mut hub = boot_hub(dir.path());
        hub.resolve_interface_language("en");
        assert_eq!(hub.hub_backup_create_label(), "Create backup");
    }

    #[test]
    fn german_hub_backup_delete_label_is_loeschen() {
        let dir = tempfile::tempdir().expect("tempdir");
        let mut hub = boot_hub(dir.path());
        hub.resolve_interface_language("de");
        assert_eq!(hub.hub_backup_delete_label(), "Löschen");
    }

    #[test]
    fn english_hub_backup_delete_label_is_delete() {
        let dir = tempfile::tempdir().expect("tempdir");
        let mut hub = boot_hub(dir.path());
        hub.resolve_interface_language("en");
        assert_eq!(hub.hub_backup_delete_label(), "Delete");
    }

    #[test]
    fn german_hub_backup_save_label_is_kopie_speichern() {
        let dir = tempfile::tempdir().expect("tempdir");
        let mut hub = boot_hub(dir.path());
        hub.resolve_interface_language("de");
        assert_eq!(hub.hub_backup_save_aside_label(), "Kopie speichern");
    }

    #[test]
    fn english_hub_backup_save_label_is_save_a_copy() {
        let dir = tempfile::tempdir().expect("tempdir");
        let mut hub = boot_hub(dir.path());
        hub.resolve_interface_language("en");
        assert_eq!(hub.hub_backup_save_aside_label(), "Save a copy");
    }

    #[test]
    fn german_hub_backup_import_label_is_importieren() {
        let dir = tempfile::tempdir().expect("tempdir");
        let mut hub = boot_hub(dir.path());
        hub.resolve_interface_language("de");
        assert_eq!(hub.hub_backup_import_label(), "Importieren");
    }

    #[test]
    fn english_hub_backup_import_label_is_import() {
        let dir = tempfile::tempdir().expect("tempdir");
        let mut hub = boot_hub(dir.path());
        hub.resolve_interface_language("en");
        assert_eq!(hub.hub_backup_import_label(), "Import");
    }

    #[test]
    fn import_from_the_list_asks_for_the_passphrase_once() {
        let dir = tempfile::tempdir().expect("tempdir");
        let mut hub = boot_hub(dir.path());
        hub.add_teams_account("Reise", TeamsAccountKind::Org, ContextKind::Work)
            .expect("teams");
        hub.create_hub_backup("Koffer", "correct horse", "correct horse")
            .expect("create");
        hub.add_teams_account("Lokal", TeamsAccountKind::Org, ContextKind::Work)
            .expect("local");

        let dropped = hub
            .begin_hub_backup_import_from_list("Koffer", "correct horse")
            .expect("import");

        assert_eq!(dropped, vec!["Lokal".to_string()]);
        let names: Vec<_> = hub
            .config()
            .accounts
            .iter()
            .map(|account| account.display_name.clone())
            .collect();
        assert_eq!(
            names,
            vec!["Reise".to_string(), "Lokal".to_string()],
            "unseal waits for confirmation"
        );
    }

    #[test]
    fn a_list_import_keeps_the_accounts_that_will_disappear_for_the_shell() {
        let dir = tempfile::tempdir().expect("tempdir");
        let mut hub = boot_hub(dir.path());
        hub.add_teams_account("Reise", TeamsAccountKind::Org, ContextKind::Work)
            .expect("teams");
        hub.create_hub_backup("Koffer", "correct horse", "correct horse")
            .expect("create");
        hub.add_teams_account("Lokal", TeamsAccountKind::Org, ContextKind::Work)
            .expect("local");
        hub.begin_hub_backup_import_from_list("Koffer", "correct horse")
            .expect("import");
        assert_eq!(
            hub.hub_backup_accounts_that_will_disappear(),
            Some(vec!["Lokal".to_string()])
        );
    }

    #[test]
    fn english_replace_warning_names_the_accounts_that_will_disappear() {
        let dir = tempfile::tempdir().expect("tempdir");
        let mut hub = boot_hub(dir.path());
        hub.resolve_interface_language("en");
        assert_eq!(
            hub.hub_backup_replace_warning(&["Lokal".to_string()]),
            "These Accounts will disappear: Lokal"
        );
    }

    #[test]
    fn import_from_a_chosen_file_asks_for_the_passphrase_once() {
        let dir = tempfile::tempdir().expect("tempdir");
        let mut hub = boot_hub(dir.path());
        hub.add_teams_account("Reise", TeamsAccountKind::Org, ContextKind::Work)
            .expect("teams");
        hub.create_hub_backup("Koffer", "correct horse", "correct horse")
            .expect("create");
        let aside = dir.path().join("koffer.bin");
        hub.save_hub_backup_aside("Koffer", &aside).expect("aside");
        hub.add_teams_account("Lokal", TeamsAccountKind::Org, ContextKind::Work)
            .expect("local");

        let dropped = hub
            .begin_hub_backup_import_from_file(&aside, "correct horse")
            .expect("import");

        assert_eq!(dropped, vec!["Lokal".to_string()]);
        let names: Vec<_> = hub
            .config()
            .accounts
            .iter()
            .map(|account| account.display_name.clone())
            .collect();
        assert_eq!(
            names,
            vec!["Reise".to_string(), "Lokal".to_string()],
            "unseal waits for confirmation"
        );
    }

    #[test]
    fn a_wrong_passphrase_leaves_the_hub_unchanged() {
        let dir = tempfile::tempdir().expect("tempdir");
        let profiles = tempfile::tempdir().expect("profiles");
        let (mut hub, spawn, account_id) = running_teams_hub(dir.path(), profiles.path());
        let key = xbabel_core::outlook_graph_secret_key(&account_id);
        hub.secrets_mut()
            .set_secret(&key, "sealed-secret")
            .expect("secret");
        let spec = hub.teams_session_specs().into_iter().next().expect("spec");
        let profile = xbabel_teams::session::teams_session_profile_dir(profiles.path(), &spec);
        std::fs::create_dir_all(&profile).expect("profile");
        std::fs::write(profile.join("Cookies"), b"sealed-cookie").expect("cookie");
        hub.create_hub_backup("Koffer", "correct horse", "correct horse")
            .expect("create");
        hub.secrets_mut()
            .set_secret(&key, "live-secret")
            .expect("live secret");
        std::fs::write(profile.join("Cookies"), b"live-cookie").expect("live cookie");
        let commands_before = spawn.commands().len();

        let result = hub.begin_hub_backup_import_from_list("Koffer", "wrong horse");

        assert!(result.is_err());
        assert_eq!(
            hub.secrets().get_secret(&key).expect("read").as_deref(),
            Some("live-secret")
        );
        assert_eq!(
            std::fs::read(profile.join("Cookies")).expect("cookie"),
            b"live-cookie"
        );
        assert_eq!(hub.session_use(&account_id), SessionUse::TeamsClient);
        assert_eq!(spawn.commands().len(), commands_before);
        assert_eq!(hub.config().accounts[0].display_name, "Arbeit");
    }

    #[test]
    fn a_file_that_is_not_a_hub_backup_leaves_the_hub_unchanged() {
        let dir = tempfile::tempdir().expect("tempdir");
        let profiles = tempfile::tempdir().expect("profiles");
        let (mut hub, spawn, account_id) = running_teams_hub(dir.path(), profiles.path());
        let key = xbabel_core::outlook_graph_secret_key(&account_id);
        hub.secrets_mut()
            .set_secret(&key, "live-secret")
            .expect("secret");
        let spec = hub.teams_session_specs().into_iter().next().expect("spec");
        let profile = xbabel_teams::session::teams_session_profile_dir(profiles.path(), &spec);
        std::fs::create_dir_all(&profile).expect("profile");
        std::fs::write(profile.join("Cookies"), b"live-cookie").expect("cookie");
        let junk = dir.path().join("notes.txt");
        std::fs::write(&junk, b"this is not a hub backup").expect("junk");
        let commands_before = spawn.commands().len();

        let result = hub.begin_hub_backup_import_from_file(&junk, "correct horse");

        assert!(result.is_err());
        assert_eq!(
            hub.secrets().get_secret(&key).expect("read").as_deref(),
            Some("live-secret")
        );
        assert_eq!(
            std::fs::read(profile.join("Cookies")).expect("cookie"),
            b"live-cookie"
        );
        assert_eq!(hub.session_use(&account_id), SessionUse::TeamsClient);
        assert_eq!(spawn.commands().len(), commands_before);
        assert_eq!(hub.config().accounts[0].display_name, "Arbeit");
    }

    #[test]
    fn cancelling_confirmation_writes_nothing() {
        let dir = tempfile::tempdir().expect("tempdir");
        let profiles = tempfile::tempdir().expect("profiles");
        let (mut hub, spawn, account_id) = running_teams_hub(dir.path(), profiles.path());
        let key = xbabel_core::outlook_graph_secret_key(&account_id);
        hub.secrets_mut()
            .set_secret(&key, "sealed-secret")
            .expect("secret");
        let spec = hub.teams_session_specs().into_iter().next().expect("spec");
        let profile = xbabel_teams::session::teams_session_profile_dir(profiles.path(), &spec);
        std::fs::create_dir_all(&profile).expect("profile");
        std::fs::write(profile.join("Cookies"), b"sealed-cookie").expect("cookie");
        hub.create_hub_backup("Koffer", "correct horse", "correct horse")
            .expect("create");
        hub.secrets_mut()
            .set_secret(&key, "live-secret")
            .expect("live secret");
        std::fs::write(profile.join("Cookies"), b"live-cookie").expect("live cookie");
        let commands_before = spawn.commands().len();
        hub.begin_hub_backup_import_from_list("Koffer", "correct horse")
            .expect("unseal");

        hub.cancel_hub_backup_import();
        let confirmed = hub.confirm_hub_backup_import();

        assert!(confirmed.is_err());
        assert_eq!(
            hub.secrets().get_secret(&key).expect("read").as_deref(),
            Some("live-secret")
        );
        assert_eq!(
            std::fs::read(profile.join("Cookies")).expect("cookie"),
            b"live-cookie"
        );
        assert_eq!(hub.session_use(&account_id), SessionUse::TeamsClient);
        assert_eq!(spawn.commands().len(), commands_before);
        assert_eq!(hub.config().accounts[0].display_name, "Arbeit");
    }

    struct ConfirmedBackupImport {
        hub: HubController,
        reise_key: String,
        lokal_key: String,
        reise_profile: std::path::PathBuf,
        lokal_profile: std::path::PathBuf,
        _dir: tempfile::TempDir,
        _profiles: tempfile::TempDir,
    }

    fn confirm_a_backup_that_drops_lokal() -> ConfirmedBackupImport {
        let dir = tempfile::tempdir().expect("tempdir");
        let profiles = tempfile::tempdir().expect("profiles");
        let mut hub = boot_hub(dir.path());
        hub.set_default_jitsi_base_url("https://meet.example.test/sealed")
            .expect("jitsi");
        let reise = hub
            .add_teams_account("Reise", TeamsAccountKind::Org, ContextKind::Work)
            .expect("reise");
        let spawn = xbabel_core::RecordingProcessSpawner::with_binary("chromium-test");
        let manager = xbabel_teams::session::TeamsSessionManager::with_runtime(
            profiles.path().to_path_buf(),
            std::sync::Arc::new(std::sync::Mutex::new(
                xbabel_core::ChromiumProfileLock::default(),
            )),
            Box::new(spawn),
            std::time::Duration::ZERO,
        );
        hub.attach_teams_runtime(manager);
        let reise_key = xbabel_core::outlook_graph_secret_key(&reise.account_id);
        hub.secrets_mut()
            .set_secret(&reise_key, "sealed-secret")
            .expect("secret");
        let reise_profile =
            xbabel_teams::session::teams_session_profile_dir(profiles.path(), &reise);
        std::fs::create_dir_all(&reise_profile).expect("profile");
        std::fs::write(reise_profile.join("Cookies"), b"sealed-cookie").expect("cookie");
        hub.create_hub_backup("Koffer", "correct horse", "correct horse")
            .expect("create");
        hub.set_default_jitsi_base_url("https://meet.example.test/live")
            .expect("live jitsi");
        hub.secrets_mut()
            .set_secret(&reise_key, "live-secret")
            .expect("live secret");
        std::fs::write(reise_profile.join("Cookies"), b"live-cookie").expect("live cookie");
        std::fs::write(reise_profile.join("Local State"), b"live-only").expect("extra");
        let lokal = hub
            .add_teams_account("Lokal", TeamsAccountKind::Org, ContextKind::Work)
            .expect("lokal");
        let lokal_key = xbabel_core::outlook_graph_secret_key(&lokal.account_id);
        hub.secrets_mut()
            .set_secret(&lokal_key, "local-secret")
            .expect("local secret");
        let lokal_profile =
            xbabel_teams::session::teams_session_profile_dir(profiles.path(), &lokal);
        std::fs::create_dir_all(&lokal_profile).expect("lokal profile");
        std::fs::write(lokal_profile.join("Cookies"), b"local-cookie").expect("lokal cookie");
        hub.begin_hub_backup_import_from_list("Koffer", "correct horse")
            .expect("unseal");
        hub.confirm_hub_backup_import().expect("confirm");
        ConfirmedBackupImport {
            hub,
            reise_key,
            lokal_key,
            reise_profile,
            lokal_profile,
            _dir: dir,
            _profiles: profiles,
        }
    }

    #[test]
    fn a_confirmed_import_leaves_only_the_backups_accounts() {
        let imported = confirm_a_backup_that_drops_lokal();
        let names: Vec<_> = imported
            .hub
            .config()
            .accounts
            .iter()
            .map(|account| account.display_name.clone())
            .collect();
        assert_eq!(names, vec!["Reise".to_string()]);
    }

    #[test]
    fn a_confirmed_import_restores_the_sealed_hub_configuration() {
        let imported = confirm_a_backup_that_drops_lokal();
        assert_eq!(
            imported.hub.config().default_jitsi_base_url,
            "https://meet.example.test/sealed"
        );
    }

    #[test]
    fn a_confirmed_import_restores_larger_hub_text_size_and_keeps_the_backup_language() {
        let dir = tempfile::tempdir().expect("tempdir");
        let mut hub = boot_hub(dir.path());
        hub.set_interface_language(InterfaceLanguage::English)
            .expect("backup language");
        hub.set_hub_text_size(HubTextSize::Larger)
            .expect("backup larger");
        hub.create_hub_backup("Koffer", "correct horse", "correct horse")
            .expect("create");
        hub.set_hub_text_size(HubTextSize::Standard)
            .expect("live standard");
        hub.set_interface_language(InterfaceLanguage::German)
            .expect("live german");
        hub.begin_hub_backup_import_from_list("Koffer", "correct horse")
            .expect("unseal");
        hub.confirm_hub_backup_import().expect("confirm");
        assert_eq!(hub.hub_text_size(), HubTextSize::Larger);
        let scale = hub.hub_text_scale();
        assert_eq!((scale.title_px, scale.body_px, scale.meta_px), (22, 16, 14));
        assert_eq!(hub.interface_language(), InterfaceLanguage::English);
    }

    #[test]
    fn a_confirmed_import_restores_saved_microphone_speaker_and_camera_and_keeps_the_backup_language()
     {
        use xbabel_core::DeviceChoice;

        let dir = tempfile::tempdir().expect("tempdir");
        let mut hub = boot_hub(dir.path());
        hub.set_interface_language(InterfaceLanguage::English)
            .expect("backup language");
        hub.set_hub_call_microphone(DeviceChoice::Device("mic-usb".into()))
            .expect("backup microphone");
        hub.set_hub_call_speaker(DeviceChoice::Device("spk-usb".into()))
            .expect("backup speaker");
        hub.set_hub_call_camera(DeviceChoice::Device("cam-usb".into()))
            .expect("backup camera");
        hub.create_hub_backup("Koffer", "correct horse", "correct horse")
            .expect("create");
        hub.set_hub_call_microphone(DeviceChoice::SystemDefault)
            .expect("live microphone");
        hub.set_hub_call_speaker(DeviceChoice::SystemDefault)
            .expect("live speaker");
        hub.set_hub_call_camera(DeviceChoice::SystemDefault)
            .expect("live camera");
        hub.set_interface_language(InterfaceLanguage::German)
            .expect("live german");
        hub.begin_hub_backup_import_from_list("Koffer", "correct horse")
            .expect("unseal");
        hub.confirm_hub_backup_import().expect("confirm");
        let devices = hub.hub_call_devices();
        assert_eq!(devices.microphone, DeviceChoice::Device("mic-usb".into()));
        assert_eq!(devices.speaker, DeviceChoice::Device("spk-usb".into()));
        assert_eq!(devices.camera, DeviceChoice::Device("cam-usb".into()));
        assert_eq!(hub.interface_language(), InterfaceLanguage::English);
    }

    #[test]
    fn a_confirmed_import_restores_noise_music_and_mirror_and_keeps_the_account_studio() {
        use xbabel_core::NoiseSuppression;

        let dir = tempfile::tempdir().expect("tempdir");
        let account_id = AccountId("studio-keep".into());
        let store = SqliteHubStore::open_in_memory().expect("store");
        let mut hub = HubController::boot_with_secrets(
            HubConfig {
                accounts: vec![AccountConfig {
                    id: account_id.clone(),
                    display_name: "Studio".into(),
                    provider: ProviderKind::TeamsOrg,
                    context: ContextKind::Work,
                }],
                ..HubConfig::default()
            },
            Some(dir.path().join("config.toml")),
            Box::new(store),
            Box::new(xbabel_store::InMemorySecretStore::default()),
        )
        .expect("boot");
        hub.select_settings_account(account_id.clone());
        hub.set_hub_noise_suppression(NoiseSuppression::Low)
            .expect("backup noise");
        hub.set_hub_music_mode(true).expect("backup music");
        hub.set_hub_mirror_self_view(false).expect("backup mirror");
        hub.create_hub_backup("Koffer", "correct horse", "correct horse")
            .expect("create");
        hub.set_hub_noise_suppression(NoiseSuppression::Off)
            .expect("live noise");
        hub.set_hub_music_mode(false).expect("live music");
        hub.set_hub_mirror_self_view(true).expect("live mirror");
        hub.begin_hub_backup_import_from_list("Koffer", "correct horse")
            .expect("unseal");
        hub.confirm_hub_backup_import().expect("confirm");
        assert_eq!(hub.hub_noise_suppression(), NoiseSuppression::Low);
        assert!(hub.hub_music_mode());
        assert!(!hub.hub_mirror_self_view());
        let detail = hub.settings_account_detail().expect("account studio");
        assert_eq!(detail.account_id, account_id);
        assert_eq!(detail.title, "Studio");
    }

    #[test]
    fn a_backup_without_the_notification_sound_restores_on() {
        let dir = tempfile::tempdir().expect("tempdir");
        let mut hub = boot_hub(dir.path());
        hub.set_hub_notification_sound(false)
            .expect("live sound off");
        let mut config = serde_json::to_value(HubConfig::default()).expect("config value");
        config
            .as_object_mut()
            .expect("config object")
            .remove("notification_sound");
        let payload = serde_json::to_vec(&serde_json::json!({
            "config": config,
            "secrets": [],
            "profiles": [],
        }))
        .expect("payload");
        let sealed = seal_payload(
            "correct horse",
            &payload,
            &|error| error.to_string(),
            &|error| error.to_string(),
            &|error| error.to_string(),
            &|error| error.to_string(),
        )
        .expect("seal");
        let aside = dir.path().join("old.bin");
        std::fs::write(&aside, sealed).expect("write sealed backup");
        hub.begin_hub_backup_import_from_file(&aside, "correct horse")
            .expect("unseal");
        hub.confirm_hub_backup_import().expect("confirm");
        assert!(hub.hub_notification_sound());
    }

    #[test]
    fn a_backup_without_startup_choices_restores_off_and_today() {
        let dir = tempfile::tempdir().expect("tempdir");
        let mut hub = boot_hub(dir.path());
        hub.set_hub_start_at_login(true)
            .expect("live start-at-login on");
        hub.set_hub_launch_section(HubSection::Calls)
            .expect("live Calls");
        let mut config = serde_json::to_value(HubConfig::default()).expect("config value");
        let object = config.as_object_mut().expect("config object");
        object.remove("start_at_login");
        object.remove("launch_section");
        let payload = serde_json::to_vec(&serde_json::json!({
            "config": config,
            "secrets": [],
            "profiles": [],
        }))
        .expect("payload");
        let sealed = seal_payload(
            "correct horse",
            &payload,
            &|error| error.to_string(),
            &|error| error.to_string(),
            &|error| error.to_string(),
            &|error| error.to_string(),
        )
        .expect("seal");
        let aside = dir.path().join("old.bin");
        std::fs::write(&aside, sealed).expect("write sealed backup");
        hub.begin_hub_backup_import_from_file(&aside, "correct horse")
            .expect("unseal");
        hub.confirm_hub_backup_import().expect("confirm");
        assert!(!hub.hub_start_at_login());
        assert_eq!(hub.hub_launch_section(), HubSection::Today);
    }

    #[test]
    fn a_backup_without_sync_choices_restores_15_minutes_and_the_system_zone() {
        let dir = tempfile::tempdir().expect("tempdir");
        let mut hub = boot_hub(dir.path());
        hub.set_hub_sync_interval_minutes(60)
            .expect("live 60 minutes");
        hub.set_hub_time_zone("Pacific/Auckland")
            .expect("live time zone");
        let mut config = serde_json::to_value(HubConfig::default()).expect("config value");
        let object = config.as_object_mut().expect("config object");
        object.remove("sync_interval_minutes");
        object.remove("time_zone");
        let payload = serde_json::to_vec(&serde_json::json!({
            "config": config,
            "secrets": [],
            "profiles": [],
        }))
        .expect("payload");
        let sealed = seal_payload(
            "correct horse",
            &payload,
            &|error| error.to_string(),
            &|error| error.to_string(),
            &|error| error.to_string(),
            &|error| error.to_string(),
        )
        .expect("seal");
        let aside = dir.path().join("old.bin");
        std::fs::write(&aside, sealed).expect("write sealed backup");
        hub.begin_hub_backup_import_from_file(&aside, "correct horse")
            .expect("unseal");
        hub.confirm_hub_backup_import().expect("confirm");
        assert_eq!(hub.hub_sync_interval_minutes(), 15);
        let target = std::fs::read_link("/etc/localtime").expect("operating system zone");
        let system_zone = target
            .to_string_lossy()
            .rsplit("zoneinfo/")
            .next()
            .expect("IANA name")
            .to_string();
        assert_eq!(hub.hub_time_zone(), system_zone);
    }

    #[test]
    fn a_confirmed_import_without_hub_call_devices_resolves_each_role_to_the_system_default() {
        use xbabel_core::DeviceChoice;

        let dir = tempfile::tempdir().expect("tempdir");
        let mut hub = boot_hub(dir.path());
        hub.set_hub_call_microphone(DeviceChoice::Device("mic-usb".into()))
            .expect("live microphone");
        hub.set_hub_call_speaker(DeviceChoice::Device("spk-usb".into()))
            .expect("live speaker");
        hub.set_hub_call_camera(DeviceChoice::Device("cam-usb".into()))
            .expect("live camera");
        let mut config = serde_json::to_value(HubConfig::default()).expect("config value");
        config
            .as_object_mut()
            .expect("config object")
            .remove("hub_call_devices");
        let payload = serde_json::to_vec(&serde_json::json!({
            "config": config,
            "secrets": [],
            "profiles": [],
        }))
        .expect("payload");
        let sealed = seal_payload(
            "correct horse",
            &payload,
            &|error| error.to_string(),
            &|error| error.to_string(),
            &|error| error.to_string(),
            &|error| error.to_string(),
        )
        .expect("seal");
        let aside = dir.path().join("old.bin");
        std::fs::write(&aside, sealed).expect("write sealed backup");
        hub.begin_hub_backup_import_from_file(&aside, "correct horse")
            .expect("unseal");
        hub.confirm_hub_backup_import().expect("confirm");
        let devices = hub.hub_call_devices();
        assert_eq!(devices.microphone, DeviceChoice::SystemDefault);
        assert_eq!(devices.speaker, DeviceChoice::SystemDefault);
        assert_eq!(devices.camera, DeviceChoice::SystemDefault);
    }

    #[test]
    fn a_backup_without_the_devices_page_restores_defaults_and_keeps_its_account() {
        use xbabel_core::NoiseSuppression;

        let dir = tempfile::tempdir().expect("tempdir");
        let mut hub = boot_hub(dir.path());
        hub.set_hub_noise_suppression(NoiseSuppression::Low)
            .expect("live noise");
        hub.set_hub_music_mode(true).expect("live music");
        hub.set_hub_mirror_self_view(false).expect("live mirror");
        let account_id = AccountId("studio-keep".into());
        let mut config = serde_json::to_value(HubConfig {
            accounts: vec![AccountConfig {
                id: account_id.clone(),
                display_name: "Studio".into(),
                provider: ProviderKind::TeamsOrg,
                context: ContextKind::Work,
            }],
            ..HubConfig::default()
        })
        .expect("config value");
        let object = config.as_object_mut().expect("config object");
        object.remove("noise_suppression");
        object.remove("music_mode");
        object.remove("mirror_self_view");
        let payload = serde_json::to_vec(&serde_json::json!({
            "config": config,
            "secrets": [],
            "profiles": [],
        }))
        .expect("payload");
        let sealed = seal_payload(
            "correct horse",
            &payload,
            &|error| error.to_string(),
            &|error| error.to_string(),
            &|error| error.to_string(),
            &|error| error.to_string(),
        )
        .expect("seal");
        let aside = dir.path().join("old.bin");
        std::fs::write(&aside, sealed).expect("write sealed backup");
        hub.begin_hub_backup_import_from_file(&aside, "correct horse")
            .expect("unseal");
        hub.confirm_hub_backup_import().expect("confirm");
        assert_eq!(hub.hub_noise_suppression(), NoiseSuppression::Auto);
        assert!(!hub.hub_music_mode());
        assert!(hub.hub_mirror_self_view());
        hub.select_settings_account(account_id.clone());
        let detail = hub.settings_account_detail().expect("account studio");
        assert_eq!(detail.account_id, account_id);
    }

    #[test]
    fn a_confirmed_import_without_hub_text_size_resolves_to_standard() {
        let dir = tempfile::tempdir().expect("tempdir");
        let mut hub = boot_hub(dir.path());
        hub.set_hub_text_size(HubTextSize::Larger)
            .expect("live larger");
        let mut config = serde_json::to_value(HubConfig::default()).expect("config value");
        config
            .as_object_mut()
            .expect("config object")
            .remove("hub_text_size");
        let payload = serde_json::to_vec(&serde_json::json!({
            "config": config,
            "secrets": [],
            "profiles": [],
        }))
        .expect("payload");
        let sealed = seal_payload(
            "correct horse",
            &payload,
            &|error| error.to_string(),
            &|error| error.to_string(),
            &|error| error.to_string(),
            &|error| error.to_string(),
        )
        .expect("seal");
        let aside = dir.path().join("old.bin");
        std::fs::write(&aside, sealed).expect("write sealed backup");
        hub.begin_hub_backup_import_from_file(&aside, "correct horse")
            .expect("unseal");
        hub.confirm_hub_backup_import().expect("confirm");
        assert_eq!(hub.hub_text_size(), HubTextSize::Standard);
        let scale = hub.hub_text_scale();
        assert_eq!((scale.title_px, scale.body_px, scale.meta_px), (20, 14, 12));
    }

    #[test]
    fn a_confirmed_import_leaves_only_the_backups_secrets() {
        let imported = confirm_a_backup_that_drops_lokal();
        assert_eq!(
            imported
                .hub
                .secrets()
                .get_secret(&imported.reise_key)
                .expect("read")
                .as_deref(),
            Some("sealed-secret")
        );
        assert_eq!(
            imported
                .hub
                .secrets()
                .get_secret(&imported.lokal_key)
                .expect("read")
                .as_deref(),
            None
        );
    }

    #[test]
    fn a_confirmed_import_leaves_only_the_backups_profiles() {
        let imported = confirm_a_backup_that_drops_lokal();
        assert_eq!(
            std::fs::read(imported.reise_profile.join("Cookies")).expect("cookie"),
            b"sealed-cookie"
        );
        assert!(!imported.reise_profile.join("Local State").exists());
        assert!(!imported.lokal_profile.exists());
    }

    #[test]
    fn a_confirmed_import_starts_sessions_like_a_fresh_hub_open() {
        let dir = tempfile::tempdir().expect("tempdir");
        let profiles = tempfile::tempdir().expect("profiles");
        let mut hub = boot_hub(dir.path());
        let reise = hub
            .add_teams_account("Reise", TeamsAccountKind::Org, ContextKind::Work)
            .expect("reise");
        let spawn = xbabel_core::RecordingProcessSpawner::with_binary("chromium-test");
        let manager = xbabel_teams::session::TeamsSessionManager::with_runtime(
            profiles.path().to_path_buf(),
            std::sync::Arc::new(std::sync::Mutex::new(
                xbabel_core::ChromiumProfileLock::default(),
            )),
            Box::new(spawn.clone()),
            std::time::Duration::ZERO,
        );
        hub.attach_teams_runtime(manager);
        let reise_profile =
            xbabel_teams::session::teams_session_profile_dir(profiles.path(), &reise);
        std::fs::create_dir_all(&reise_profile).expect("profile");
        std::fs::write(reise_profile.join("Cookies"), b"signed-in-cookie").expect("cookie");
        hub.create_hub_backup("Koffer", "correct horse", "correct horse")
            .expect("create");
        let lokal = hub
            .add_teams_account("Lokal", TeamsAccountKind::Personal, ContextKind::Personal)
            .expect("lokal");
        hub.open_hub(HubOpenMode::Interactive);
        assert_eq!(spawn.commands().len(), 2);
        hub.begin_hub_backup_import_from_list("Koffer", "correct horse")
            .expect("unseal");

        hub.confirm_hub_backup_import().expect("confirm");

        let commands = spawn.commands();
        assert_eq!(commands.len(), 3, "the imported Account starts once");
        let latest = commands.last().expect("start");
        assert!(
            latest.args.iter().any(|arg| arg == "--headless=new"),
            "a signed-in Teams profile comes back without a window"
        );
        assert!(
            latest.args.iter().all(|arg| !arg.starts_with("--app=")),
            "a signed-in Teams profile comes back without a window"
        );
        assert_eq!(hub.session_use(&reise.account_id), SessionUse::TeamsClient);
        assert_eq!(hub.session_use(&lokal.account_id), SessionUse::Down);
        assert_eq!(
            std::fs::read(reise_profile.join("Cookies")).expect("cookie"),
            b"signed-in-cookie"
        );
    }

    #[test]
    fn a_backup_that_lacks_speed_dials_restores_none() {
        use xbabel_core::SipTransport;

        let dir = tempfile::tempdir().expect("tempdir");
        let mut source = boot_hub(dir.path());
        source
            .add_sip_account(
                "SIP Arbeit",
                "sip:pbx.example.test",
                "1001",
                "pw",
                ContextKind::Work,
                SipTransport::Udp,
            )
            .expect("sip");
        source
            .save_speed_dial("+41791234567", &AccountId("sip-1".into()))
            .expect("save");
        source
            .create_hub_backup("Alt", "correct horse", "correct horse")
            .expect("backup");
        let aside = dir.path().join("alt.bin");
        source.save_hub_backup_aside("Alt", &aside).expect("aside");
        let wrong = source.settings_hub_backup_passphrase_wrong();
        let not_a_file = source.settings_hub_backup_not_a_file();
        let argon_params = |error: &str| source.settings_hub_backup_argon_params_failed(error);
        let argon = |error: &str| source.settings_hub_backup_argon_failed(error);
        let aes_key = |error: &str| source.settings_hub_backup_aes_key_failed(error);
        let aes = |error: &str| source.settings_hub_backup_aes_failed(error);
        let sealed = std::fs::read(&aside).expect("read");
        let payload = unseal_payload(
            "correct horse",
            &sealed,
            wrong,
            not_a_file,
            &argon_params,
            &argon,
            &aes_key,
        )
        .expect("unseal");
        let mut value: serde_json::Value = serde_json::from_slice(&payload).expect("json");
        value
            .get_mut("config")
            .and_then(serde_json::Value::as_object_mut)
            .expect("config")
            .remove("speed_dials");
        let stripped = serde_json::to_vec(&value).expect("strip");
        let resealed = seal_payload(
            "correct horse",
            &stripped,
            &argon_params,
            &argon,
            &aes_key,
            &aes,
        )
        .expect("reseal");
        let stripped_path = dir.path().join("stripped.bin");
        std::fs::write(&stripped_path, resealed).expect("write");

        let live_dir = tempfile::tempdir().expect("live dir");
        let mut live = boot_hub(live_dir.path());
        live.add_sip_account(
            "SIP Privat",
            "sip:home.example.test",
            "2002",
            "pw",
            ContextKind::Personal,
            SipTransport::Udp,
        )
        .expect("live sip");
        live.save_speed_dial("Privat", &AccountId("sip-1".into()))
            .expect("live save");
        live.begin_hub_backup_import_from_file(&stripped_path, "correct horse")
            .expect("import");
        live.confirm_hub_backup_import().expect("confirm");
        assert!(live.config().speed_dials.is_empty());
    }
}
