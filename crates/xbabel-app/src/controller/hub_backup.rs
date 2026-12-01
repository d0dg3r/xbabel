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
            .ok_or_else(|| StoreError::new("Kein Hub-Verzeichnis für HubBackup"))?;
        let path = dir.join(name);
        if path.parent() != Some(dir.as_path()) {
            return Err(StoreError::new("HubBackup-Name ist leer"));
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
            return Err(StoreError::new("HubBackup-Name ist leer"));
        }
        if passphrase.is_empty() {
            return Err(StoreError::new("HubBackup-Passphrase ist leer"));
        }
        if passphrase != passphrase_again {
            return Err(StoreError::new(
                "HubBackup-Passphrasen stimmen nicht überein",
            ));
        }
        if self.hub_backups().iter().any(|existing| existing == name) {
            return Err(StoreError::new(format!("HubBackup '{name}' gibt es schon")));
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
            if let Ok(port) =
                teams.start_session(spec, xbabel_teams::session::TeamsLaunchMode::Headless)
            {
                self.note_live_session(account_id.clone(), port);
            }
        }
    }

    fn write_sealed_hub_backup(&self, name: &str, passphrase: &str) -> Result<(), StoreError> {
        let payload = self.hub_backup_payload()?;
        let sealed = seal_payload(passphrase, &payload)?;
        let path = self.backup_file(name)?;
        if let Some(parent) = path.parent() {
            std::fs::create_dir_all(parent).map_err(|err| {
                StoreError::new(format!(
                    "HubBackup-Verzeichnis anlegen fehlgeschlagen: {err}"
                ))
            })?;
        }
        std::fs::write(&path, sealed).map_err(|err| {
            StoreError::new(format!(
                "HubBackup '{}' schreiben fehlgeschlagen: {err}",
                path.display()
            ))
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

    fn hub_backup_payload(&self) -> Result<Vec<u8>, StoreError> {
        let mut secrets = Vec::new();
        for key in self.account_secret_keys() {
            if let Some(value) = self.secrets.get_secret(&key)? {
                secrets.push(serde_json::json!({ "key": key, "value": value }));
            }
        }
        let config = serde_json::to_value(&self.config).map_err(|err| {
            StoreError::new(format!(
                "Hub-Konfiguration serialisieren fehlgeschlagen: {err}"
            ))
        })?;
        let profiles = self.teams_profile_payload()?;
        let body = serde_json::json!({
            "config": config,
            "secrets": secrets,
            "profiles": profiles,
        });
        serde_json::to_vec(&body).map_err(|err| {
            StoreError::new(format!("HubBackup-Payload bauen fehlgeschlagen: {err}"))
        })
    }

    fn teams_profile_payload(&self) -> Result<Vec<serde_json::Value>, StoreError> {
        let Some(teams) = self.teams_runtime.as_ref() else {
            return Ok(Vec::new());
        };
        let mut profiles = Vec::new();
        for spec in self.teams_session_specs() {
            let files = profile_files(&teams.profile_dir(&spec))?;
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
            return Err(StoreError::new(format!("HubBackup '{name}' fehlt")));
        }
        let path = self.backup_file(name)?;
        std::fs::remove_file(&path).map_err(|err| {
            StoreError::new(format!(
                "HubBackup '{}' löschen fehlgeschlagen: {err}",
                path.display()
            ))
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
            return Err(StoreError::new(format!("HubBackup '{name}' fehlt")));
        }
        let source = self.backup_file(name)?;
        if let Some(parent) = path.parent()
            && !parent.as_os_str().is_empty()
        {
            std::fs::create_dir_all(parent).map_err(|err| {
                StoreError::new(format!("Zielverzeichnis anlegen fehlgeschlagen: {err}"))
            })?;
        }
        std::fs::copy(&source, path).map_err(|err| {
            StoreError::new(format!(
                "HubBackup '{}' kopieren fehlgeschlagen: {err}",
                path.display()
            ))
        })?;
        Ok(())
    }
}

#[cfg_attr(not(test), allow(dead_code))]
fn seal_payload(passphrase: &str, payload: &[u8]) -> Result<Vec<u8>, StoreError> {
    use aes_gcm::aead::Aead;
    use aes_gcm::{Aes256Gcm, KeyInit};
    use argon2::{Algorithm, Argon2, Params, Version};
    use rand::Rng;

    let params = Params::new(19 * 1024, 2, 1, Some(32))
        .map_err(|err| StoreError::new(format!("Argon2id-Parameter fehlgeschlagen: {err}")))?;
    let argon = Argon2::new(Algorithm::Argon2id, Version::V0x13, params);
    let mut salt = [0u8; 16];
    let mut nonce_bytes = [0u8; 12];
    let mut rng = rand::rng();
    rng.fill(&mut salt);
    rng.fill(&mut nonce_bytes);
    let mut key = [0u8; 32];
    argon
        .hash_password_into(passphrase.as_bytes(), &salt, &mut key)
        .map_err(|err| StoreError::new(format!("Argon2id fehlgeschlagen: {err}")))?;
    let cipher = Aes256Gcm::new_from_slice(&key)
        .map_err(|err| StoreError::new(format!("AES-256-GCM-Schlüssel fehlgeschlagen: {err}")))?;
    let nonce = aes_gcm::Nonce::from_slice(&nonce_bytes);
    let ciphertext = cipher
        .encrypt(nonce, payload)
        .map_err(|err| StoreError::new(format!("AES-256-GCM fehlgeschlagen: {err}")))?;
    let mut sealed = Vec::with_capacity(5 + salt.len() + nonce_bytes.len() + ciphertext.len());
    sealed.extend_from_slice(b"XBHB1");
    sealed.extend_from_slice(&salt);
    sealed.extend_from_slice(&nonce_bytes);
    sealed.extend_from_slice(&ciphertext);
    Ok(sealed)
}

#[cfg_attr(not(test), allow(dead_code))]
fn profile_files(root: &std::path::Path) -> Result<Vec<serde_json::Value>, StoreError> {
    let mut files = Vec::new();
    if !root.exists() {
        return Ok(files);
    }
    let mut dirs = vec![root.to_path_buf()];
    while let Some(dir) = dirs.pop() {
        let entries = std::fs::read_dir(&dir).map_err(|err| {
            StoreError::new(format!(
                "Teams-Profil '{}' lesen fehlgeschlagen: {err}",
                dir.display()
            ))
        })?;
        for entry in entries {
            let entry = entry.map_err(|err| {
                StoreError::new(format!("Teams-Profil lesen fehlgeschlagen: {err}"))
            })?;
            let path = entry.path();
            if path.is_dir() {
                dirs.push(path);
                continue;
            }
            if !path.is_file() {
                continue;
            }
            let bytes = std::fs::read(&path).map_err(|err| {
                StoreError::new(format!(
                    "Teams-Profil '{}' lesen fehlgeschlagen: {err}",
                    path.display()
                ))
            })?;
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
    fn create_restarts_a_running_teams_session_without_a_window_and_does_not_stop_it() {
        let dir = tempfile::tempdir().expect("tempdir");
        let profiles = tempfile::tempdir().expect("profiles");
        let (mut hub, spawn, account_id) = running_teams_hub(dir.path(), profiles.path());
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
        assert_eq!(
            hub.session_use(&account_id),
            SessionUse::TeamsClient,
            "pause is not Stop"
        );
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
                presence: None,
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
}
