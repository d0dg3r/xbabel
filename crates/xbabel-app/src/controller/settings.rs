use super::*;
use xbabel_core::{
    AddressBookSourceConfig, AddressBookSourceKind, MailSourceConfig, MailSourceKind,
    MatrixAccountConfig, PluginAccountConfig, SessionHealth, SipEndpointConfig, SipTransport,
    SlackAccountConfig, TalkAccountConfig,
};
use xbabel_mail::{carddav_secret_key, imap_secret_key};
use xbabel_matrix::{
    MatrixLiveChatProvider, MatrixRestoreSession, matrix_secret_key, prepare_restore_session,
};
use xbabel_plugin::{IpcChatProvider, spawn_stdio_transport};
use xbabel_sip::{FakeSipCallProvider, sip_secret_key};
use xbabel_slack::{SlackHttpChatProvider, slack_secret_key};
use xbabel_talk::{TalkHttpChatProvider, talk_secret_key};
impl HubController {
    pub fn add_sip_account(
        &mut self,
        name: &str,
        registrar: &str,
        username: &str,
        password: &str,
        context: ContextKind,
        transport: SipTransport,
    ) -> Result<String, StoreError> {
        let registrar = registrar.trim();
        let username = username.trim();
        if registrar.is_empty() || username.is_empty() || password.is_empty() {
            return Err(StoreError::new(self.settings_sip_credentials_required()));
        }
        let start = self.config.sip_endpoints.len() + 1;
        let idx = xbabel_store::unused_id_number(&self.config, start, "sip-");
        let account_id = AccountId(format!("sip-{idx}"));
        let endpoint_id = format!("sip-ep-{idx}");
        self.secrets
            .set_secret(&sip_secret_key(&account_id, &endpoint_id), password)?;
        let display = if name.trim().is_empty() {
            self.settings_sip_account_line(username)
        } else {
            name.trim().to_string()
        };
        self.config.accounts.push(AccountConfig {
            id: account_id.clone(),
            display_name: display.clone(),
            provider: ProviderKind::Sip,
            context,
        });
        self.config.sip_endpoints.push(SipEndpointConfig {
            id: endpoint_id.clone(),
            account_id: account_id.clone(),
            context,
            name: display,
            enabled: true,
            registrar: registrar.to_string(),
            username: username.to_string(),
            transport,
            stun_url: None,
        });
        self.persist_config()?;
        self.attach_call_provider(Box::new(FakeSipCallProvider::new(account_id.clone())));
        self.call
            .session_use
            .insert(account_id, SessionUse::TeamsClient);
        let _ = self.register_sip_endpoint(&endpoint_id)?;
        Ok(endpoint_id)
    }

    pub fn register_sip_endpoint(
        &mut self,
        endpoint_id: &str,
    ) -> Result<SessionHealth, StoreError> {
        let endpoint = self
            .config
            .sip_endpoints
            .iter()
            .find(|ep| ep.id == endpoint_id)
            .cloned()
            .ok_or_else(|| StoreError::new(self.settings_sip_endpoint_not_found(endpoint_id)))?;
        if !endpoint.enabled {
            self.sip_registrar.unregister(&endpoint.id)?;
            return Ok(SessionHealth::Offline);
        }
        let password = self
            .secrets
            .get_secret(&sip_secret_key(&endpoint.account_id, &endpoint.id))?
            .ok_or_else(|| StoreError::new(self.settings_sip_password_missing()))?;
        self.sip_registrar.register(&endpoint, &password)?;
        Ok(self
            .sip_registrar
            .health(&endpoint.id)
            .unwrap_or(SessionHealth::Connected))
    }

    #[cfg_attr(not(test), allow(dead_code))]
    pub fn sip_registration_health(&self, endpoint_id: &str) -> Option<SessionHealth> {
        self.sip_registrar.health(endpoint_id)
    }

    #[cfg_attr(not(test), allow(dead_code))]
    pub fn set_sip_endpoint_enabled(
        &mut self,
        endpoint_id: &str,
        enabled: bool,
    ) -> Result<(), StoreError> {
        let missing = self.settings_sip_endpoint_not_found(endpoint_id);
        let endpoint = self
            .config
            .sip_endpoints
            .iter_mut()
            .find(|ep| ep.id == endpoint_id)
            .ok_or_else(|| StoreError::new(missing))?;
        endpoint.enabled = enabled;
        self.persist_config()?;
        let _ = self.register_sip_endpoint(endpoint_id)?;
        Ok(())
    }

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
            return Err(StoreError::new(self.settings_imap_credentials_required()));
        }
        let start = self.config.mail_sources.len() + 1;
        let idx = xbabel_store::unused_id_number(&self.config, start, "imap-");
        let account_id = AccountId(format!("imap-{idx}"));
        let source_id = format!("src-imap-{idx}");
        self.secrets
            .set_secret(&imap_secret_key(&account_id, &source_id), password)?;
        self.config.accounts.push(AccountConfig {
            id: account_id.clone(),
            display_name: if name.trim().is_empty() {
                self.settings_imap_account_line(username)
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
                self.settings_imap_account_line(username)
            } else {
                name.trim().to_string()
            },
            enabled: true,
            url: host.to_string(),
            username: Some(username.to_string()),
            imap_port,
            invitation_calendar_id: None,
            invitation_scan: None,
            smtp_host: None,
        });
        self.persist_config()?;
        Ok(source_id)
    }

    pub fn add_matrix_account(
        &mut self,
        name: &str,
        homeserver_url: &str,
        user_id: &str,
        device_id: &str,
        access_token: &str,
        context: ContextKind,
    ) -> Result<String, StoreError> {
        let session = prepare_restore_session(homeserver_url, user_id, device_id, access_token)
            .map_err(StoreError::new)?;
        let start = self.config.matrix_accounts.len() + 1;
        let idx = xbabel_store::unused_id_number(&self.config, start, "matrix-");
        let account_id = AccountId(format!("matrix-{idx}"));
        let matrix_id = format!("src-matrix-{idx}");
        self.secrets.set_secret(
            &matrix_secret_key(&account_id, &matrix_id),
            &session.access_token,
        )?;
        let display = if name.trim().is_empty() {
            self.settings_matrix_account_line(&session.user_id)
        } else {
            name.trim().to_string()
        };
        self.config.accounts.push(AccountConfig {
            id: account_id.clone(),
            display_name: display.clone(),
            provider: ProviderKind::Matrix,
            context,
        });
        self.config.matrix_accounts.push(MatrixAccountConfig {
            id: matrix_id.clone(),
            account_id: account_id.clone(),
            context,
            name: display,
            enabled: true,
            homeserver_url: session.homeserver_url.clone(),
            user_id: session.user_id.clone(),
            device_id: session.device_id.clone(),
        });
        self.persist_config()?;
        // Live matrix-sdk provider (ADR-0009); Hub tests may replace via `attach_chat_provider(Fake…)`.
        self.attach_chat_provider(Box::new(MatrixLiveChatProvider::from_restore(
            account_id.clone(),
            context,
            MatrixRestoreSession {
                homeserver_url: session.homeserver_url,
                user_id: session.user_id,
                device_id: session.device_id,
                access_token: session.access_token,
            },
        )));
        self.call
            .session_use
            .insert(account_id, SessionUse::TeamsClient);
        Ok(matrix_id)
    }

    pub fn add_slack_account(
        &mut self,
        name: &str,
        team_id: &str,
        team_name: &str,
        user_id: &str,
        token: &str,
        context: ContextKind,
    ) -> Result<String, StoreError> {
        let team_id = team_id.trim();
        let team_name = team_name.trim();
        let user_id = user_id.trim();
        let token = token.trim();
        if team_id.is_empty() || user_id.is_empty() || token.is_empty() {
            return Err(StoreError::new(self.settings_slack_credentials_required()));
        }
        let start = self.config.slack_accounts.len() + 1;
        let idx = xbabel_store::unused_id_number(&self.config, start, "slack-");
        let account_id = AccountId(format!("slack-{idx}"));
        let slack_id = format!("src-slack-{idx}");
        self.secrets
            .set_secret(&slack_secret_key(&account_id, &slack_id), token)?;
        let display = if name.trim().is_empty() {
            let label = if team_name.is_empty() {
                team_id
            } else {
                team_name
            };
            self.settings_slack_account_line(label)
        } else {
            name.trim().to_string()
        };
        self.config.accounts.push(AccountConfig {
            id: account_id.clone(),
            display_name: display.clone(),
            provider: ProviderKind::Slack,
            context,
        });
        self.config.slack_accounts.push(SlackAccountConfig {
            id: slack_id.clone(),
            account_id: account_id.clone(),
            context,
            name: display,
            enabled: true,
            team_id: team_id.to_string(),
            team_name: team_name.to_string(),
            user_id: user_id.to_string(),
        });
        self.persist_config()?;
        // Live Web API provider (ADR-0011); Hub tests may replace via `attach_chat_provider(Fake…)`.
        // SessionUse mirrors Matrix until a neutral chat use exists.
        self.attach_chat_provider(Box::new(SlackHttpChatProvider::with_context(
            account_id.clone(),
            token.to_string(),
            self.slack_api_base.clone(),
            context,
        )));
        self.call
            .session_use
            .insert(account_id, SessionUse::TeamsClient);
        Ok(slack_id)
    }

    pub fn add_talk_account(
        &mut self,
        name: &str,
        base_url: &str,
        username: &str,
        app_password: &str,
        context: ContextKind,
    ) -> Result<String, StoreError> {
        let base_url = base_url.trim().trim_end_matches('/');
        let username = username.trim();
        let app_password = app_password.trim();
        if base_url.is_empty() || username.is_empty() || app_password.is_empty() {
            return Err(StoreError::new(self.settings_talk_credentials_required()));
        }
        let start = self.config.talk_accounts.len() + 1;
        let idx = xbabel_store::unused_id_number(&self.config, start, "talk-");
        let account_id = AccountId(format!("talk-{idx}"));
        let talk_id = format!("src-talk-{idx}");
        self.secrets
            .set_secret(&talk_secret_key(&account_id, &talk_id), app_password)?;
        let display = if name.trim().is_empty() {
            self.settings_talk_account_line(username)
        } else {
            name.trim().to_string()
        };
        self.config.accounts.push(AccountConfig {
            id: account_id.clone(),
            display_name: display.clone(),
            provider: ProviderKind::NextcloudTalk,
            context,
        });
        self.config.talk_accounts.push(TalkAccountConfig {
            id: talk_id.clone(),
            account_id: account_id.clone(),
            context,
            name: display,
            enabled: true,
            base_url: base_url.to_string(),
            username: username.to_string(),
        });
        self.persist_config()?;
        // Live Spreed OCS provider (ADR-0012); Hub tests may replace via `attach_chat_provider(Fake…)`.
        self.attach_chat_provider(Box::new(TalkHttpChatProvider::with_context(
            account_id.clone(),
            base_url,
            username.to_string(),
            app_password.to_string(),
            context,
        )));
        self.call
            .session_use
            .insert(account_id, SessionUse::TeamsClient);
        Ok(talk_id)
    }

    /// Re-attaches live chat providers from config + keyring after Hub boot (US4 / ADR-0012).
    pub(crate) fn restore_persisted_chat_providers(&mut self) -> Result<(), StoreError> {
        for account in self.config.matrix_accounts.clone() {
            if !account.enabled {
                continue;
            }
            let Some(token) = self
                .secrets
                .get_secret(&matrix_secret_key(&account.account_id, &account.id))
                .map_err(|err| StoreError::new(err.message))?
            else {
                continue;
            };
            self.attach_chat_provider(Box::new(MatrixLiveChatProvider::from_restore(
                account.account_id.clone(),
                account.context,
                MatrixRestoreSession {
                    homeserver_url: account.homeserver_url.clone(),
                    user_id: account.user_id.clone(),
                    device_id: account.device_id.clone(),
                    access_token: token,
                },
            )));
            self.call
                .session_use
                .insert(account.account_id.clone(), SessionUse::TeamsClient);
        }

        for account in self.config.slack_accounts.clone() {
            if !account.enabled {
                continue;
            }
            let Some(token) = self
                .secrets
                .get_secret(&slack_secret_key(&account.account_id, &account.id))
                .map_err(|err| StoreError::new(err.message))?
            else {
                continue;
            };
            self.attach_chat_provider(Box::new(SlackHttpChatProvider::with_context(
                account.account_id.clone(),
                token,
                self.slack_api_base.clone(),
                account.context,
            )));
            self.call
                .session_use
                .insert(account.account_id.clone(), SessionUse::TeamsClient);
        }

        for account in self.config.talk_accounts.clone() {
            if !account.enabled {
                continue;
            }
            let Some(app_password) = self
                .secrets
                .get_secret(&talk_secret_key(&account.account_id, &account.id))
                .map_err(|err| StoreError::new(err.message))?
            else {
                continue;
            };
            self.attach_chat_provider(Box::new(TalkHttpChatProvider::with_context(
                account.account_id.clone(),
                &account.base_url,
                account.username.clone(),
                app_password,
                account.context,
            )));
            self.call
                .session_use
                .insert(account.account_id.clone(), SessionUse::TeamsClient);
        }

        for account in self.config.plugin_accounts.clone() {
            if !account.enabled {
                continue;
            }
            let transport = spawn_stdio_transport(&account.command, &account.args)
                .map_err(|err| StoreError::new(err.message))?;
            self.attach_chat_provider(Box::new(IpcChatProvider::new(
                account.account_id.clone(),
                account.context,
                Box::new(transport),
            )));
            self.call
                .session_use
                .insert(account.account_id.clone(), SessionUse::TeamsClient);
        }

        Ok(())
    }

    #[cfg_attr(not(test), allow(dead_code))]
    pub fn set_matrix_account_enabled(
        &mut self,
        matrix_id: &str,
        enabled: bool,
    ) -> Result<(), StoreError> {
        let missing = self.settings_matrix_account_not_found(matrix_id);
        let account = self
            .config
            .matrix_accounts
            .iter_mut()
            .find(|a| a.id == matrix_id)
            .ok_or_else(|| StoreError::new(missing))?;
        account.enabled = enabled;
        self.persist_config()?;
        Ok(())
    }

    #[cfg_attr(not(test), allow(dead_code))]
    pub fn set_slack_account_enabled(
        &mut self,
        slack_id: &str,
        enabled: bool,
    ) -> Result<(), StoreError> {
        let missing = self.settings_slack_account_not_found(slack_id);
        let account = self
            .config
            .slack_accounts
            .iter_mut()
            .find(|a| a.id == slack_id)
            .ok_or_else(|| StoreError::new(missing))?;
        account.enabled = enabled;
        self.persist_config()?;
        Ok(())
    }

    pub fn set_talk_account_enabled(
        &mut self,
        talk_id: &str,
        enabled: bool,
    ) -> Result<(), StoreError> {
        let missing = self.settings_talk_account_not_found(talk_id);
        let account = self
            .config
            .talk_accounts
            .iter_mut()
            .find(|a| a.id == talk_id)
            .ok_or_else(|| StoreError::new(missing))?;
        account.enabled = enabled;
        self.persist_config()?;
        Ok(())
    }

    #[cfg_attr(not(test), allow(dead_code))]
    pub fn add_plugin_account(
        &mut self,
        name: &str,
        command: &str,
        args: &[String],
        context: ContextKind,
        transport: Option<Box<dyn xbabel_plugin::PluginTransport>>,
    ) -> Result<String, StoreError> {
        let command = command.trim();
        if command.is_empty() {
            return Err(StoreError::new(self.settings_plugin_command_required()));
        }
        let start = self.config.plugin_accounts.len() + 1;
        let idx = xbabel_store::unused_id_number(&self.config, start, "plugin-");
        let account_id = AccountId(format!("plugin-{idx}"));
        let plugin_id = format!("src-plugin-{idx}");
        let plugin_name = command.rsplit('/').next().unwrap_or(command).to_string();
        let display = if name.trim().is_empty() {
            self.settings_plugin_account_line(&plugin_name)
        } else {
            name.trim().to_string()
        };
        let plugin_kind = plugin_name.clone();
        let transport = match transport {
            Some(transport) => transport,
            None => Box::new(
                spawn_stdio_transport(command, args).map_err(|err| StoreError::new(err.message))?,
            ),
        };
        self.config.accounts.push(AccountConfig {
            id: account_id.clone(),
            display_name: display.clone(),
            provider: ProviderKind::ExternalPlugin(plugin_kind),
            context,
        });
        self.config.plugin_accounts.push(PluginAccountConfig {
            id: plugin_id.clone(),
            account_id: account_id.clone(),
            context,
            name: display,
            enabled: true,
            command: command.to_string(),
            args: args.to_vec(),
        });
        self.persist_config()?;
        self.attach_chat_provider(Box::new(IpcChatProvider::new(
            account_id.clone(),
            context,
            transport,
        )));
        self.call
            .session_use
            .insert(account_id, SessionUse::TeamsClient);
        Ok(plugin_id)
    }

    #[cfg_attr(not(test), allow(dead_code))]
    pub fn set_plugin_account_enabled(
        &mut self,
        plugin_id: &str,
        enabled: bool,
    ) -> Result<(), StoreError> {
        let missing = self.settings_plugin_account_not_found(plugin_id);
        let account = self
            .config
            .plugin_accounts
            .iter_mut()
            .find(|a| a.id == plugin_id)
            .ok_or_else(|| StoreError::new(missing))?;
        account.enabled = enabled;
        self.persist_config()?;
        Ok(())
    }

    pub fn add_carddav_address_book(
        &mut self,
        name: &str,
        url: &str,
        username: &str,
        password: &str,
        context: ContextKind,
    ) -> Result<String, StoreError> {
        let url = url.trim();
        let username = username.trim();
        if url.is_empty() || username.is_empty() || password.is_empty() {
            return Err(StoreError::new(
                self.settings_carddav_credentials_required(),
            ));
        }
        let start = self.config.address_book_sources.len() + 1;
        let idx = xbabel_store::unused_id_number(&self.config, start, "carddav-");
        let account_id = AccountId(format!("carddav-{idx}"));
        let source_id = format!("src-carddav-{idx}");
        self.secrets
            .set_secret(&carddav_secret_key(&account_id, &source_id), password)?;
        self.config.accounts.push(AccountConfig {
            id: account_id.clone(),
            display_name: if name.trim().is_empty() {
                self.settings_carddav_account_line(username)
            } else {
                name.trim().to_string()
            },
            provider: ProviderKind::ExternalPlugin("carddav".into()),
            context,
        });
        self.config
            .address_book_sources
            .push(AddressBookSourceConfig {
                id: source_id.clone(),
                account_id,
                kind: AddressBookSourceKind::CardDav,
                context,
                name: if name.trim().is_empty() {
                    self.settings_carddav_account_line(username)
                } else {
                    name.trim().to_string()
                },
                enabled: true,
                url: url.to_string(),
                username: Some(username.to_string()),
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
        let start = self.config.calendar_sources.len() + 1;
        let idx = xbabel_store::unused_id_number(&self.config, start, "ics-");
        let account_id = AccountId(format!("ics-{idx}"));
        let source_id =
            xbabel_store::unused_calendar_source_id(&self.config.calendar_sources, "src-ics");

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
        let idx =
            xbabel_store::unused_id_number(&self.config, self.config.accounts.len() + 1, "caldav-");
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
            let source_id = xbabel_store::unused_calendar_source_id(
                &self.config.calendar_sources,
                "src-caldav",
            );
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
        let idx =
            xbabel_store::unused_id_number(&self.config, self.config.accounts.len() + 1, "google-");
        let account_id = AccountId(format!("google-{idx}"));
        self.store_google_grant(&account_id, secret.clone())?;

        self.config.accounts.push(AccountConfig {
            id: account_id.clone(),
            display_name,
            provider: ProviderKind::ExternalPlugin("google-calendar".into()),
            context,
        });

        let mut added = Vec::new();
        for cal in discovered {
            let cfg = CalendarSourceConfig {
                id: xbabel_store::unused_calendar_source_id(
                    &self.config.calendar_sources,
                    "src-google",
                ),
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
        let prefix = match kind {
            TeamsAccountKind::Org => "teams:org:",
            TeamsAccountKind::Personal => "teams:personal:",
        };
        let idx =
            xbabel_store::unused_id_number(&self.config, self.config.accounts.len() + 1, prefix);
        let account_id = AccountId(format!("{prefix}{idx}"));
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

        // The Personal Teams page never holds a calendar-scoped Graph token, so a
        // **CalendarSource** for it could only report the token error on every sync.
        if kind == TeamsAccountKind::Org {
            self.config.calendar_sources.push(CalendarSourceConfig {
                id: xbabel_store::unused_calendar_source_id(
                    &self.config.calendar_sources,
                    "src-teams",
                ),
                account_id,
                kind: CalendarSourceKind::OutlookTeams,
                context,
                name: self.settings_teams_calendar_name(display_name),
                color_hex: String::from("#60A5FA"),
                enabled: true,
                writable: true,
                url: outlook_calendar_source_url(OUTLOOK_GRAPH_API_BASE, "primary"),
                username: None,
            });
        }
        self.persist_config()?;
        Ok(spec)
    }
    pub fn remove_account(&mut self, account_id: &AccountId) -> Result<(), StoreError> {
        let present = self
            .config
            .accounts
            .iter()
            .any(|account| &account.id == account_id)
            || self
                .config
                .calendar_sources
                .iter()
                .any(|source| &source.account_id == account_id)
            || self
                .config
                .mail_sources
                .iter()
                .any(|source| &source.account_id == account_id)
            || self
                .config
                .address_book_sources
                .iter()
                .any(|source| &source.account_id == account_id)
            || self
                .config
                .sip_endpoints
                .iter()
                .any(|endpoint| &endpoint.account_id == account_id)
            || self
                .config
                .matrix_accounts
                .iter()
                .any(|account| &account.account_id == account_id)
            || self
                .config
                .slack_accounts
                .iter()
                .any(|account| &account.account_id == account_id)
            || self
                .config
                .talk_accounts
                .iter()
                .any(|account| &account.account_id == account_id)
            || self
                .config
                .plugin_accounts
                .iter()
                .any(|account| &account.account_id == account_id);
        if !present {
            return Err(StoreError::new(
                self.settings_account_not_found(&account_id.0),
            ));
        }
        let removed_sources: Vec<String> = self
            .config
            .calendar_sources
            .iter()
            .filter(|source| &source.account_id == account_id)
            .map(|source| source.id.clone())
            .collect();
        let removed_sip: Vec<String> = self
            .config
            .sip_endpoints
            .iter()
            .filter(|ep| &ep.account_id == account_id)
            .map(|ep| ep.id.clone())
            .collect();
        for endpoint_id in &removed_sip {
            let _ = self.sip_registrar.unregister(endpoint_id);
        }
        let mut secret_keys = self.replaceable_secret_keys(account_id);
        secret_keys.push(xbabel_core::outlook_graph_secret_key(account_id));
        for key in secret_keys {
            self.secrets.delete_secret(&key)?;
        }
        self.config
            .accounts
            .retain(|account| &account.id != account_id);
        self.config
            .calendar_sources
            .retain(|source| &source.account_id != account_id);
        self.config
            .mail_sources
            .retain(|source| &source.account_id != account_id);
        self.config
            .address_book_sources
            .retain(|source| &source.account_id != account_id);
        self.config
            .sip_endpoints
            .retain(|ep| &ep.account_id != account_id);
        self.config
            .speed_dials
            .retain(|saved| &saved.account_id != account_id);
        self.config
            .matrix_accounts
            .retain(|account| &account.account_id != account_id);
        self.config
            .slack_accounts
            .retain(|account| &account.account_id != account_id);
        self.config
            .talk_accounts
            .retain(|account| &account.account_id != account_id);
        self.config
            .plugin_accounts
            .retain(|account| &account.account_id != account_id);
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
        self.store.forget_account(account_id, &removed_sources)?;
        self.cached_conversations
            .retain(|chat| &chat.account_id != account_id);
        self.cached_channels
            .retain(|channel| &channel.account_id != account_id);
        self.chat_providers
            .retain(|provider| provider.account_id() != account_id);
        self.call_providers
            .retain(|provider| provider.account_id() != account_id);
        self.presence_providers
            .retain(|provider| provider.account_id() != account_id);
        self.live_ports.remove(account_id);
        self.call.session_use.remove(account_id);
        self.observed_health.remove(account_id);
        self.presence_by_account.remove(account_id);
        if self
            .call
            .call_banner
            .as_ref()
            .is_some_and(|banner| &banner.account_id == account_id)
        {
            self.set_call_banner(None);
        }
        if self
            .call
            .call_video_account
            .as_ref()
            .is_some_and(|id| id == account_id)
        {
            self.call.call_video_account = None;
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
        self.cached_channels = self.store.list_channels()?;
        self.persist_config()
    }
    pub fn toggle_calendar_source(
        &mut self,
        source_id: &str,
        enabled: bool,
    ) -> Result<(), StoreError> {
        let missing = self.settings_unknown_source(source_id);
        let src = self
            .config
            .calendar_sources
            .iter_mut()
            .find(|s| s.id == source_id)
            .ok_or_else(|| StoreError::new(missing))?;
        src.enabled = enabled;
        if !enabled {
            if self.config.work_default_calendar_id.as_deref() == Some(source_id) {
                self.config.work_default_calendar_id = None;
            }
            if self.config.personal_default_calendar_id.as_deref() == Some(source_id) {
                self.config.personal_default_calendar_id = None;
            }
        }
        self.persist_config()
    }

    pub fn toggle_mail_source(&mut self, source_id: &str, enabled: bool) -> Result<(), StoreError> {
        let missing = self.settings_unknown_source(source_id);
        let src = self
            .config
            .mail_sources
            .iter_mut()
            .find(|s| s.id == source_id)
            .ok_or_else(|| StoreError::new(missing))?;
        src.enabled = enabled;
        self.persist_config()
    }

    pub fn toggle_address_book_source(
        &mut self,
        source_id: &str,
        enabled: bool,
    ) -> Result<(), StoreError> {
        let missing = self.settings_unknown_source(source_id);
        let src = self
            .config
            .address_book_sources
            .iter_mut()
            .find(|s| s.id == source_id)
            .ok_or_else(|| StoreError::new(missing))?;
        src.enabled = enabled;
        self.persist_config()
    }
    pub fn set_source_color(&mut self, source_id: &str, color_hex: &str) -> Result<(), StoreError> {
        let missing = self.settings_unknown_source(source_id);
        let src = self
            .config
            .calendar_sources
            .iter_mut()
            .find(|s| s.id == source_id)
            .ok_or_else(|| StoreError::new(missing))?;
        src.color_hex = color_hex.to_string();
        self.persist_config()
    }
    pub fn set_default_jitsi_base_url(&mut self, base_url: &str) -> Result<(), StoreError> {
        let trimmed = base_url.trim().trim_end_matches('/');
        if trimmed.is_empty() {
            return Err(StoreError::new(self.settings_jitsi_url_required()));
        }
        self.config.default_jitsi_base_url = trimmed.to_string();
        self.persist_config()
    }
    pub fn set_context_default_calendar(
        &mut self,
        context: ContextKind,
        source_id: Option<String>,
    ) -> Result<(), StoreError> {
        if let Some(ref id) = source_id {
            let source = self
                .config
                .calendar_sources
                .iter()
                .find(|source| source.id == *id)
                .ok_or_else(|| StoreError::new(self.settings_unknown_source(id)))?;
            if !source.enabled || !source.writable || source.context != context {
                return Err(StoreError::new(
                    self.settings_default_calendar_not_eligible(),
                ));
            }
        }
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

    pub fn babelfish_enabled(&self) -> bool {
        self.config.babelfish.enabled
    }

    pub fn set_babelfish_enabled(&mut self, enabled: bool) -> Result<(), StoreError> {
        self.config.babelfish.enabled = enabled;
        self.persist_config()
    }

    pub fn set_babelfish_ollama_base_url(&mut self, base_url: &str) -> Result<(), StoreError> {
        let trimmed = base_url.trim().trim_end_matches('/');
        if trimmed.is_empty() {
            return Err(StoreError::new(self.settings_ollama_url_required()));
        }
        // Whole Conversations go to the LLM: plain http only on this computer (audit B8).
        if !xbabel_core::web_credentials::may_carry_credentials(trimmed) {
            return Err(StoreError::new(self.settings_ollama_url_not_local()));
        }
        self.config.babelfish.ollama_base_url = trimmed.to_string();
        self.persist_config()
    }

    pub fn set_babelfish_model(&mut self, model: &str) -> Result<(), StoreError> {
        let trimmed = model.trim();
        if trimmed.is_empty() {
            return Err(StoreError::new(self.settings_babelfish_model_required()));
        }
        self.config.babelfish.model = trimmed.to_string();
        self.persist_config()
    }

    pub fn set_babelfish_translate_default(&mut self, lang: &str) -> Result<(), StoreError> {
        let trimmed = lang.trim();
        if trimmed.is_empty() {
            return Err(StoreError::new(
                self.settings_babelfish_translation_required(),
            ));
        }
        self.config.babelfish.translate_default = trimmed.to_string();
        self.persist_config()
    }
    #[cfg_attr(not(test), allow(dead_code))]
    pub fn sync_now(&mut self, now_epoch_secs: i64) -> Result<SyncReport, StoreError> {
        let mut cache = HubStoreEventCache {
            inner: &mut *self.store,
        };
        let report = sync_calendar_sources(
            &self.config.calendar_sources,
            &self.secrets,
            &mut cache,
            now_epoch_secs,
        )?;
        self.last_sync_epoch_secs = Some(now_epoch_secs);
        self.last_sync_errors = report.errors.clone();
        self.record_google_session_refusals(now_epoch_secs);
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
        self.store.upsert_unified_events(&events)?;
        let upserted_events = events.len();
        self.last_sync_epoch_secs = Some(now_epoch_secs);
        self.last_sync_errors = errors.clone();
        self.record_google_session_refusals(now_epoch_secs);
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
            Some(last) => {
                now_epoch_secs.saturating_sub(last)
                    >= i64::from(self.hub_sync_interval_minutes()) * 60
            }
            None => true,
        }
    }
}
