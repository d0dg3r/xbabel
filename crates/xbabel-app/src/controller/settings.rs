use super::*;
use xbabel_core::{MailSourceConfig, MailSourceKind};
use xbabel_mail::imap_secret_key;

impl HubController {
    pub fn add_imap_mail_source(
        &mut self,
        name: &str,
        host: &str,
        username: &str,
        password: &str,
        context: ContextKind,
        imap_port: Option<u16>,
    ) -> Result<String, StoreError> {
        let host = host.trim();
        let username = username.trim();
        if host.is_empty() || username.is_empty() || password.is_empty() {
            return Err(StoreError::new("IMAP host, username und Passwort sind Pflicht"));
        }
        let idx = self.config.mail_sources.len() + 1;
        let account_id = AccountId(format!("imap-{idx}"));
        let source_id = format!("src-imap-{idx}");
        self.secrets
            .set_secret(&imap_secret_key(&account_id, &source_id), password)?;
        self.config.accounts.push(AccountConfig {
            id: account_id.clone(),
            display_name: if name.trim().is_empty() {
                format!("IMAP · {username}")
            } else {
                name.trim().to_string()
            },
            provider: ProviderKind::ExternalPlugin("imap".into()),
            context,
        });
        self.config.mail_sources.push(MailSourceConfig {
            id: source_id.clone(),
            account_id,
            kind: MailSourceKind::Imap,
            context,
            name: if name.trim().is_empty() {
                format!("IMAP · {username}")
            } else {
                name.trim().to_string()
            },
            enabled: true,
            url: host.to_string(),
            username: Some(username.to_string()),
            imap_port,
        });
        self.persist_config()?;
        Ok(source_id)
    }

    pub fn add_ics_source(
        &mut self,
        name: &str,
        url: &str,
        context: ContextKind,
        color_hex: &str,
    ) -> Result<String, StoreError> {
        let idx = self.config.calendar_sources.len() + 1;
        let account_id = AccountId(format!("ics-{idx}"));
        let source_id = format!("src-ics-{idx}");

        self.config.accounts.push(AccountConfig {
            id: account_id.clone(),
            display_name: name.to_string(),
            provider: ProviderKind::ExternalPlugin("ics".into()),
            context,
        });
        self.config.calendar_sources.push(CalendarSourceConfig {
            id: source_id.clone(),
            account_id,
            kind: CalendarSourceKind::IcsFeed,
            context,
            name: name.to_string(),
            color_hex: color_hex.to_string(),
            enabled: true,
            writable: false,
            url: url.trim().to_string(),
            username: None,
        });
        self.persist_config()?;
        Ok(source_id)
    }
    pub fn add_caldav_sources(
        &mut self,
        display_name: &str,
        username: &str,
        password: &str,
        context: ContextKind,
        calendars: Vec<DiscoveredCalendar>,
    ) -> Result<Vec<String>, StoreError> {
        let idx = self.config.accounts.len() + 1;
        let account_id = AccountId(format!("caldav-{idx}"));
        let secret_key = caldav_secret_key(&account_id);
        self.secrets.set_secret(&secret_key, password)?;

        self.config.accounts.push(AccountConfig {
            id: account_id.clone(),
            display_name: display_name.to_string(),
            provider: ProviderKind::ExternalPlugin("caldav".into()),
            context,
        });

        let mut added_ids = Vec::new();
        for cal in calendars {
            let src_idx = self.config.calendar_sources.len() + 1;
            let source_id = format!("src-caldav-{src_idx}");
            self.config.calendar_sources.push(CalendarSourceConfig {
                id: source_id.clone(),
                account_id: account_id.clone(),
                kind: CalendarSourceKind::CalDav,
                context,
                name: cal.name,
                color_hex: cal.color_hex,
                enabled: true,
                writable: cal.writable,
                url: cal.url,
                username: Some(username.to_string()),
            });
            added_ids.push(source_id);
        }
        self.persist_config()?;
        Ok(added_ids)
    }
    pub fn add_google_calendar_sources(
        &mut self,
        display_name: String,
        email: Option<String>,
        context: ContextKind,
        secret: &GoogleOAuthSecret,
        api_base: &str,
        discovered: Vec<GoogleCalendarInfo>,
    ) -> Result<Vec<CalendarSourceConfig>, StoreError> {
        let idx = self.config.accounts.len() + 1;
        let account_id = AccountId(format!("google-{idx}"));
        let secret_key = google_secret_key(&account_id);
        let serialized_secret = serde_json::to_string(secret)
            .map_err(|err| StoreError::new(format!("serialize google secret failed: {err}")))?;
        self.secrets.set_secret(&secret_key, &serialized_secret)?;

        self.config.accounts.push(AccountConfig {
            id: account_id.clone(),
            display_name,
            provider: ProviderKind::ExternalPlugin("google-calendar".into()),
            context,
        });

        let mut added = Vec::new();
        for cal in discovered {
            let src_idx = self.config.calendar_sources.len() + 1;
            let cfg = CalendarSourceConfig {
                id: format!("src-google-{src_idx}"),
                account_id: account_id.clone(),
                kind: CalendarSourceKind::GoogleCalendar,
                context,
                name: cal.summary,
                color_hex: cal
                    .background_color
                    .unwrap_or_else(|| String::from("#4285F4")),
                enabled: true,
                writable: cal.writable,
                url: google_calendar_source_url(api_base, &cal.id),
                username: email.clone(),
            };
            self.config.calendar_sources.push(cfg.clone());
            added.push(cfg);
        }
        self.persist_config()?;
        Ok(added)
    }
    pub fn add_teams_account(
        &mut self,
        display_name: &str,
        kind: TeamsAccountKind,
        context: ContextKind,
    ) -> Result<TeamsSessionSpec, StoreError> {
        let idx = self.config.accounts.len() + 1;
        let slug = match kind {
            TeamsAccountKind::Org => "org",
            TeamsAccountKind::Personal => "personal",
        };
        let account_id = AccountId(format!("teams:{slug}:{idx}"));
        let partition_name = stage_partition_name(&account_id, context);
        let spec = TeamsSessionSpec {
            account_id: account_id.clone(),
            context,
            kind,
            partition_name,
        };

        self.config.accounts.push(AccountConfig {
            id: account_id.clone(),
            display_name: display_name.to_string(),
            provider: spec.provider_kind(),
            context,
        });

        let src_idx = self.config.calendar_sources.len() + 1;
        self.config.calendar_sources.push(CalendarSourceConfig {
            id: format!("src-teams-{src_idx}"),
            account_id,
            kind: CalendarSourceKind::OutlookTeams,
            context,
            name: format!("{display_name} Kalender"),
            color_hex: String::from("#60A5FA"),
            enabled: true,
            writable: true,
            url: outlook_calendar_source_url(OUTLOOK_GRAPH_API_BASE, "primary"),
            username: None,
        });
        self.persist_config()?;
        Ok(spec)
    }
    pub fn remove_account(&mut self, account_id: &AccountId) -> Result<(), StoreError> {
        if !self
            .config
            .accounts
            .iter()
            .any(|account| &account.id == account_id)
        {
            return Err(StoreError::new(format!(
                "Konto '{}' nicht gefunden",
                account_id.0
            )));
        }
        let removed_sources: Vec<String> = self
            .config
            .calendar_sources
            .iter()
            .filter(|source| &source.account_id == account_id)
            .map(|source| source.id.clone())
            .collect();
        self.config
            .accounts
            .retain(|account| &account.id != account_id);
        self.config
            .calendar_sources
            .retain(|source| &source.account_id != account_id);
        if self
            .config
            .work_default_calendar_id
            .as_ref()
            .is_some_and(|id| removed_sources.iter().any(|removed| removed == id))
        {
            self.config.work_default_calendar_id = None;
        }
        if self
            .config
            .personal_default_calendar_id
            .as_ref()
            .is_some_and(|id| removed_sources.iter().any(|removed| removed == id))
        {
            self.config.personal_default_calendar_id = None;
        }
        for key in [
            caldav_secret_key(account_id),
            google_secret_key(account_id),
            xbabel_core::outlook_graph_secret_key(account_id),
        ] {
            self.secrets.delete_secret(&key)?;
        }
        self.store.forget_account(account_id, &removed_sources)?;
        self.cached_conversations
            .retain(|chat| &chat.account_id != account_id);
        self.chat_providers
            .retain(|provider| provider.account_id() != account_id);
        self.call_providers
            .retain(|provider| provider.account_id() != account_id);
        self.presence_providers
            .retain(|provider| provider.account_id() != account_id);
        self.live_ports.remove(account_id);
        self.session_use.remove(account_id);
        self.observed_health.remove(account_id);
        self.presence_by_account.remove(account_id);
        if self
            .call_banner
            .as_ref()
            .is_some_and(|banner| &banner.account_id == account_id)
        {
            self.call_banner = None;
        }
        if self
            .call_video_account
            .as_ref()
            .is_some_and(|id| id == account_id)
        {
            self.call_video_account = None;
        }
        if self.open_thread.as_ref().is_some_and(|thread| {
            self.cached_conversations
                .iter()
                .all(|chat| chat.id != thread.conversation_id)
        }) {
            self.open_thread = None;
        }
        self.refresh_from_store()?;
        self.cached_conversations = self.store.list_conversations()?;
        self.persist_config()
    }
    pub fn toggle_calendar_source(
        &mut self,
        source_id: &str,
        enabled: bool,
    ) -> Result<(), StoreError> {
        let src = self
            .config
            .calendar_sources
            .iter_mut()
            .find(|s| s.id == source_id)
            .ok_or_else(|| StoreError::new(format!("unknown source {source_id}")))?;
        src.enabled = enabled;
        self.persist_config()
    }
    pub fn set_source_color(&mut self, source_id: &str, color_hex: &str) -> Result<(), StoreError> {
        let src = self
            .config
            .calendar_sources
            .iter_mut()
            .find(|s| s.id == source_id)
            .ok_or_else(|| StoreError::new(format!("unknown source {source_id}")))?;
        src.color_hex = color_hex.to_string();
        self.persist_config()
    }
    pub fn set_default_jitsi_base_url(&mut self, base_url: &str) -> Result<(), StoreError> {
        let trimmed = base_url.trim().trim_end_matches('/');
        if trimmed.is_empty() {
            return Err(StoreError::new("Jitsi Basis-URL darf nicht leer sein"));
        }
        self.config.default_jitsi_base_url = trimmed.to_string();
        self.persist_config()
    }
    pub fn set_context_default_calendar(
        &mut self,
        context: ContextKind,
        source_id: Option<String>,
    ) -> Result<(), StoreError> {
        match context {
            ContextKind::Work => self.config.work_default_calendar_id = source_id,
            ContextKind::Personal => self.config.personal_default_calendar_id = source_id,
        }
        self.persist_config()
    }
    pub fn set_quiet_hours(
        &mut self,
        context: ContextKind,
        enabled: bool,
    ) -> Result<(), StoreError> {
        match context {
            ContextKind::Work => self.config.work_quiet_hours.enabled = enabled,
            ContextKind::Personal => self.config.personal_quiet_hours.enabled = enabled,
        }
        self.persist_config()
    }
    #[cfg_attr(not(test), allow(dead_code))]
    pub fn sync_now(&mut self, now_epoch_secs: i64) -> Result<SyncReport, StoreError> {
        let mut cache = HubStoreEventCache {
            inner: &mut *self.store,
        };
        let report = sync_calendar_sources(
            &self.config.calendar_sources,
            &*self.secrets,
            &mut cache,
            now_epoch_secs,
        )?;
        self.last_sync_epoch_secs = Some(now_epoch_secs);
        self.last_sync_errors = report.errors.clone();
        self.refresh_from_store()?;
        Ok(report)
    }
    pub fn apply_fetched_sync(
        &mut self,
        events: Vec<UnifiedEvent>,
        synced_sources: usize,
        errors: Vec<SourceSyncError>,
        now_epoch_secs: i64,
    ) -> Result<SyncReport, StoreError> {
        let mut upserted_events = 0usize;
        for ev in &events {
            self.store.upsert_unified_event(ev)?;
            upserted_events += 1;
        }
        self.last_sync_epoch_secs = Some(now_epoch_secs);
        self.last_sync_errors = errors.clone();
        self.refresh_from_store()?;
        Ok(SyncReport {
            synced_sources,
            upserted_events,
            errors,
        })
    }
    pub fn last_sync_errors(&self) -> &[SourceSyncError] {
        &self.last_sync_errors
    }
    #[allow(dead_code)]
    pub fn is_sync_due(&self, now_epoch_secs: i64) -> bool {
        match self.last_sync_epoch_secs {
            Some(last) => now_epoch_secs.saturating_sub(last) >= SYNC_INTERVAL_SECS as i64,
            None => true,
        }
    }
}
