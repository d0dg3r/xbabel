use super::*;

impl XbabelHubView {
    pub(super) fn apply_interface_language(
        &mut self,
        language: InterfaceLanguage,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        self.hub.set_interface_language(language).ok();
        let placeholder = self.hub.settings_search_placeholder();
        self.settings_search_input.update(cx, |input, cx| {
            input.set_placeholder(placeholder, window, cx);
        });
        let palette_placeholder = self.hub.palette_placeholder().to_string();
        self.palette_input.update(cx, |input, cx| {
            input.set_placeholder(palette_placeholder, window, cx);
        });
        let title_placeholder = self.hub.calendar_title_placeholder().to_string();
        self.ed_title_input.update(cx, |input, cx| {
            input.set_placeholder(title_placeholder, window, cx);
        });
        let draft_placeholder = self.hub.chats_draft_placeholder().to_string();
        self.chat_draft.update(cx, |input, cx| {
            input.set_placeholder(draft_placeholder, window, cx);
        });
        let chat_filter_placeholder = self.hub.list_filter_placeholder().to_string();
        self.chat_filter_input.update(cx, |input, cx| {
            input.set_placeholder(chat_filter_placeholder, window, cx);
        });
        let location_placeholder = self.hub.calendar_location_placeholder().to_string();
        self.ed_location_input.update(cx, |input, cx| {
            input.set_placeholder(location_placeholder, window, cx);
        });
        self.refresh_connect_placeholders(window, cx);
    }

    pub(crate) fn start_slack_browser_sign_in(
        &mut self,
        _window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        if self.hub.connect_pending() {
            return;
        }
        let name = self.hub.settings_onboarding_submitted_field_value(
            OnboardingConnectFieldId::Name,
            &self.onboarding_inputs.name.read(cx).value(),
        );
        let mut listener = match OAuthLoopbackListener::bind() {
            Ok(listener) => listener,
            Err(err) => return self.show_slack_failure(&err, &[]),
        };
        listener.set_connected_page(self.hub.settings_slack_oauth_connected_page());
        listener.set_failed_page(self.hub.settings_slack_oauth_failed_page());
        let redirect_uri = listener.redirect_uri();
        let pkce = match self.hub.begin_slack_browser_sign_in(&redirect_uri) {
            Ok(pkce) => pkce,
            Err(err) => return self.show_slack_failure(&err.to_string(), &[]),
        };
        let client_id = self.hub.slack_oauth_client_id().to_string();
        let client_secret = self.hub.slack_oauth_client_secret().to_string();
        let Some(attempt) = self.hub.begin_connect_attempt() else {
            return;
        };
        let auth_url = pkce.authorize_url();
        let _ = XdgUrlOpener.open_url(&auth_url);
        let display = name;
        let context = self.onboarding_context;
        self.onboarding_status = Some(onboarding_notice(self.hub.settings_browser_slack(), false));
        cx.spawn(async move |this, cx| {
            let result = cx
                .background_executor()
                .spawn(async move {
                    let code = listener.wait_for_code(&pkce.state, StdDuration::from_secs(120))?;
                    exchange_slack_oauth_code(
                        "https://slack.com/api/oauth.v2.access",
                        &client_id,
                        &client_secret,
                        &code,
                        &redirect_uri,
                        &pkce.verifier,
                    )
                    .map_err(|err| err.message)
                })
                .await;
            this.update(cx, |this, cx| {
                let (added, open) = this.hub.settle_connect(attempt, |hub| {
                    let tokens = result?;
                    let label = if display.is_empty() {
                        tokens.team_name.clone()
                    } else {
                        display
                    };
                    hub.add_slack_account(
                        &label,
                        &tokens.team_id,
                        &tokens.team_name,
                        &tokens.user_id,
                        &tokens.access_token,
                        context,
                    )
                    .map(|slack_id| (slack_id, label))
                    .map_err(|err| err.to_string())
                });
                match added {
                    Ok((slack_id, label)) => {
                        if open {
                            this.show_connected_slack_account(&slack_id, &label);
                        }
                        this.trigger_sync(cx);
                    }
                    Err(raw) if open => this.show_slack_failure(&raw, &[]),
                    Err(raw) => {
                        let _ = this.hub.settings_connect_failure(
                            OnboardingProviderKind::Slack,
                            &raw,
                            &[],
                        );
                    }
                }
                cx.notify();
            })
            .ok();
        })
        .detach();
    }

    /// Puts the card of the connected Slack **Account** on the right, with its sentence.
    pub(crate) fn show_connected_slack_account(&mut self, slack_id: &str, label: &str) {
        if let Some(account_id) = self
            .hub
            .config()
            .slack_accounts
            .iter()
            .find(|account| account.id == slack_id)
            .map(|account| account.account_id.clone())
        {
            self.hub.select_settings_account(account_id);
        }
        self.onboarding_status = Some(onboarding_notice(
            self.hub.settings_slack_connected(label),
            false,
        ));
    }

    /// The one sentence of a failed Slack connect.
    pub(crate) fn show_slack_failure(&mut self, raw: &str, secrets: &[&str]) {
        let sentence =
            self.hub
                .settings_connect_failure(OnboardingProviderKind::Slack, raw, secrets);
        self.onboarding_status = Some(onboarding_notice(sentence, true));
    }

    /// Shows what the **Hub** made of a connect whose form is still on the right.
    fn show_connect_result(&mut self, connected: Result<String, String>, cx: &mut Context<Self>) {
        match connected {
            Ok(shown) => {
                self.onboarding_status = Some(onboarding_notice(shown, false));
                self.trigger_sync(cx);
            }
            Err(sentence) => {
                self.onboarding_status = Some(onboarding_notice(sentence, false));
            }
        }
    }

    /// Takes a finished background calendar connect. A form the user has left gets no
    /// sentence and the pane stays.
    fn finish_calendar_connect(
        &mut self,
        attempt: crate::controller::ConnectAttempt,
        apply: impl FnOnce(&mut HubController) -> Result<String, String>,
        cx: &mut Context<Self>,
    ) {
        let (connected, open) = self.hub.settle_connect(attempt, apply);
        if open {
            self.show_connect_result(connected, cx);
        } else if connected.is_ok() {
            self.trigger_sync(cx);
        }
        cx.notify();
    }

    pub(crate) fn submit_onboarding(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        // The **Hub** form on the right decides what is submitted; the inputs follow it.
        self.sync_settings_form(window, cx);
        let SettingsStudioPaneMode::AddProviderCatalog(kind) = self.hub.settings_studio_pane_mode()
        else {
            return;
        };
        if self.hub.connect_pending() {
            return;
        }
        let name = self.hub.settings_onboarding_submitted_field_value(
            OnboardingConnectFieldId::Name,
            &self.onboarding_inputs.name.read(cx).value(),
        );
        let raw_url = self.hub.settings_onboarding_submitted_field_value(
            OnboardingConnectFieldId::Url,
            &self.onboarding_inputs.url.read(cx).value(),
        );
        let username = self.hub.settings_onboarding_submitted_field_value(
            OnboardingConnectFieldId::Username,
            &self.onboarding_inputs.username.read(cx).value(),
        );
        let password = self.hub.settings_onboarding_submitted_field_value(
            OnboardingConnectFieldId::Secret,
            &self.onboarding_inputs.password.read(cx).value(),
        );
        let device_id = self.hub.settings_onboarding_submitted_field_value(
            OnboardingConnectFieldId::DeviceId,
            &self.onboarding_inputs.device_id.read(cx).value(),
        );
        self.hub
            .set_onboarding_connect_field(OnboardingConnectFieldId::Name, name.clone());
        self.hub
            .set_onboarding_connect_field(OnboardingConnectFieldId::Url, raw_url.clone());
        self.hub
            .set_onboarding_connect_field(OnboardingConnectFieldId::Username, username.clone());
        self.hub
            .set_onboarding_connect_field(OnboardingConnectFieldId::Secret, password.clone());
        self.hub
            .set_onboarding_connect_field(OnboardingConnectFieldId::DeviceId, device_id);

        if matches!(
            kind,
            OnboardingProviderKind::TeamsOrg | OnboardingProviderKind::TeamsPersonal
        ) {
            let teams_kind = if kind == OnboardingProviderKind::TeamsOrg {
                TeamsAccountKind::Org
            } else {
                TeamsAccountKind::Personal
            };
            let display = if name.is_empty() {
                self.hub.teams_account_preset(teams_kind).to_string()
            } else {
                name
            };
            match self
                .hub
                .add_teams_account(&display, teams_kind, self.onboarding_context)
            {
                Ok(spec) => {
                    self.hub.select_settings_account(spec.account_id.clone());
                    self.launch_teams_session(&spec, TeamsLaunchMode::Visible);
                }
                Err(err) => {
                    let sentence = self
                        .hub
                        .settings_connect_failure(kind, &err.to_string(), &[]);
                    self.onboarding_status = Some(onboarding_notice(sentence, false));
                }
            }
            return;
        }

        if let Some(sentence) = self.hub.settings_onboarding_submit_block() {
            self.onboarding_status = Some(onboarding_notice(sentence, false));
            return;
        }

        if kind == OnboardingProviderKind::GoogleWorkspace {
            let (client_id, client_secret) =
                match resolve_google_client_credentials(Some(&username), Some(&password)) {
                    Ok(creds) => creds,
                    Err(_err) => {
                        self.onboarding_status = Some(onboarding_notice(
                            self.hub.settings_google_client_id_missing(),
                            false,
                        ));
                        return;
                    }
                };
            let sign_in =
                match self.start_google_browser_sign_in(client_id.clone(), client_secret.clone()) {
                    Ok(sign_in) => sign_in,
                    Err(raw) => {
                        let sentence = self.hub.settings_connect_failure(kind, &raw, &[]);
                        self.onboarding_status = Some(onboarding_notice(sentence, false));
                        return;
                    }
                };

            let display = if name.is_empty() {
                String::from("Google Calendar")
            } else {
                name
            };
            let context = self.onboarding_context;
            let Some(attempt) = self.hub.begin_connect_attempt() else {
                return;
            };
            self.onboarding_status =
                Some(onboarding_notice(self.hub.settings_browser_google(), false));

            cx.spawn(async move |this, cx| {
                let result = cx
                    .background_executor()
                    .spawn(async move {
                        let tokens = sign_in.finish()?;
                        let calendars = discover_google_calendars(
                            GOOGLE_CALENDAR_API_BASE,
                            &tokens.access_token,
                        )?;
                        let oauth_secret = GoogleOAuthSecret {
                            client_id,
                            client_secret,
                            refresh_token: tokens.refresh_token,
                            token_endpoint: None,
                            granted_at_epoch_secs: Some(tokens.granted_at_epoch_secs),
                            scopes: tokens.granted_scopes,
                        };
                        Ok::<_, String>((oauth_secret, calendars))
                    })
                    .await;

                let _ = this.update(cx, |view, cx| {
                    let apply = |hub: &mut HubController| {
                        hub.finish_google_connect(result, &display, context)
                    };
                    view.finish_calendar_connect(attempt, apply, cx);
                });
            })
            .detach();
            return;
        }

        let context = self.onboarding_context;
        let connected = match kind {
            OnboardingProviderKind::Ics => Some(
                self.hub
                    .connect_ics_from_onboarding(self.onboarding_context, self.onboarding_color),
            ),
            OnboardingProviderKind::Imap => Some(self.hub.connect_imap_from_onboarding(context)),
            OnboardingProviderKind::CardDav => {
                Some(self.hub.connect_carddav_from_onboarding(context))
            }
            OnboardingProviderKind::SipVoip => Some(self.hub.connect_sip_from_onboarding(context)),
            _ => None,
        };
        if let Some(connected) = connected {
            self.show_connect_result(connected, cx);
            return;
        }

        if kind == OnboardingProviderKind::Matrix {
            let connected =
                self.hub
                    .connect_matrix_from_onboarding(self.onboarding_context)
                    .map(|matrix_id| {
                        let accounts = &self.hub.config().matrix_accounts;
                        let connected = accounts
                            .iter()
                            .find(|account| account.id == matrix_id)
                            .map(|account| {
                                (
                                    account.account_id.clone(),
                                    account.user_id.clone(),
                                    account.device_id.clone(),
                                )
                            });
                        let Some((account_id, user_id, device_id)) = connected else {
                            return matrix_id;
                        };
                        self.hub.select_settings_account(account_id);
                        self.hub.settings_matrix_connected(&user_id, &device_id)
                    });
            self.show_connect_result(connected, cx);
            return;
        }

        if kind == OnboardingProviderKind::Slack {
            if password.is_empty() {
                self.onboarding_status = Some(onboarding_notice(
                    self.hub.settings_slack_need_secret(),
                    false,
                ));
                return;
            }
            if self.hub.slack_user_token_refused(&password) {
                self.onboarding_status = Some(onboarding_notice(
                    self.hub.settings_slack_token_type_refused(),
                    true,
                ));
                return;
            }
            match self
                .hub
                .begin_slack_user_token_paste(&name, &password, self.onboarding_context)
            {
                Ok(()) => {
                    if let Some(attempt) = self.hub.begin_connect_attempt() {
                        self.hub.hold_slack_paste_attempt(attempt);
                    }
                    self.onboarding_status = Some(onboarding_notice(
                        self.hub.settings_checking_slack_token(),
                        false,
                    ));
                }
                Err(err) => self.show_slack_failure(&err.to_string(), &[&password]),
            }
            return;
        }

        if kind == OnboardingProviderKind::NextcloudTalk {
            let connected = self
                .hub
                .connect_talk_from_onboarding(self.onboarding_context)
                .map(|talk_id| {
                    let accounts = &self.hub.config().talk_accounts;
                    let connected = accounts
                        .iter()
                        .find(|account| account.id == talk_id)
                        .map(|account| (account.account_id.clone(), account.name.clone()));
                    let Some((account_id, name)) = connected else {
                        return talk_id;
                    };
                    self.hub.select_settings_account(account_id);
                    self.hub.settings_talk_connected(&name)
                });
            self.show_connect_result(connected, cx);
            return;
        }

        if kind == OnboardingProviderKind::IpcPlugin {
            let connected = self
                .hub
                .connect_plugin_from_onboarding(self.onboarding_context)
                .map(|plugin_id| {
                    let accounts = &self.hub.config().plugin_accounts;
                    let connected = accounts
                        .iter()
                        .find(|account| account.id == plugin_id)
                        .map(|account| (account.account_id.clone(), account.name.clone()));
                    let Some((account_id, name)) = connected else {
                        return plugin_id;
                    };
                    self.hub.select_settings_account(account_id);
                    self.hub.settings_plugin_started(&name)
                });
            self.show_connect_result(connected, cx);
            return;
        }

        let preset = match kind {
            OnboardingProviderKind::AppleIcloud => CalDavPreset::AppleIcloud,
            OnboardingProviderKind::Nextcloud => CalDavPreset::Nextcloud,
            OnboardingProviderKind::CustomCaldav => CalDavPreset::Custom,
            _ => return,
        };
        let normalized_url = preset.normalize_url(&raw_url);
        let display = if name.is_empty() {
            username.clone()
        } else {
            name
        };
        let context = self.onboarding_context;
        let Some(attempt) = self.hub.begin_connect_attempt() else {
            return;
        };
        self.onboarding_status = Some(onboarding_notice(
            self.hub.settings_caldav_searching(),
            false,
        ));

        cx.spawn(async move |this, cx| {
            let user_for_task = username.clone();
            let pass_for_task = password.clone();
            let result = cx
                .background_executor()
                .spawn(async move {
                    discover_caldav_sources(&normalized_url, &user_for_task, &pass_for_task)
                })
                .await;

            let _ = this.update(cx, |view, cx| {
                let apply = |hub: &mut HubController| {
                    hub.finish_caldav_connect(result, &display, &username, &password, context)
                };
                view.finish_calendar_connect(attempt, apply, cx);
            });
        })
        .detach();
    }
}
