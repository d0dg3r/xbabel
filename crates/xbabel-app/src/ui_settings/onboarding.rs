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
    }

    pub(crate) fn select_onboarding_mode(
        &mut self,
        mode: OnboardingMode,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        self.onboarding_mode = mode;
        self.hub
            .select_onboarding_provider(onboarding_kind_from_mode(mode));
        self.onboarding_status = None;
        let name = self
            .hub
            .settings_onboarding_connect_field_value(OnboardingConnectFieldId::Name)
            .to_string();
        let url = self
            .hub
            .settings_onboarding_connect_field_value(OnboardingConnectFieldId::Url)
            .to_string();
        let username = self
            .hub
            .settings_onboarding_connect_field_value(OnboardingConnectFieldId::Username)
            .to_string();
        let secret = self
            .hub
            .settings_onboarding_connect_field_value(OnboardingConnectFieldId::Secret)
            .to_string();
        self.onboarding_inputs
            .name
            .update(cx, |input, cx| input.set_value(name, window, cx));
        self.onboarding_inputs
            .url
            .update(cx, |input, cx| input.set_value(url, window, cx));
        self.onboarding_inputs
            .username
            .update(cx, |input, cx| input.set_value(username, window, cx));
        self.onboarding_inputs
            .password
            .update(cx, |input, cx| input.set_value(secret, window, cx));
        let device_id = self
            .hub
            .settings_onboarding_connect_field_value(OnboardingConnectFieldId::DeviceId)
            .to_string();
        self.onboarding_inputs
            .device_id
            .update(cx, |input, cx| input.set_value(device_id, window, cx));
        for field in self.hub.settings_onboarding_form().fields {
            let placeholder = field.placeholder.unwrap_or_default();
            match field.id {
                OnboardingConnectFieldId::Name => {
                    self.onboarding_inputs.name.update(cx, |input, cx| {
                        input.set_placeholder(placeholder.clone(), window, cx)
                    });
                }
                OnboardingConnectFieldId::Url => {
                    self.onboarding_inputs.url.update(cx, |input, cx| {
                        input.set_placeholder(placeholder.clone(), window, cx)
                    });
                }
                OnboardingConnectFieldId::Username => {
                    self.onboarding_inputs.username.update(cx, |input, cx| {
                        input.set_placeholder(placeholder.clone(), window, cx)
                    });
                }
                OnboardingConnectFieldId::Secret => {
                    self.onboarding_inputs.password.update(cx, |input, cx| {
                        input.set_placeholder(placeholder.clone(), window, cx)
                    });
                }
                OnboardingConnectFieldId::DeviceId => {
                    self.onboarding_inputs.device_id.update(cx, |input, cx| {
                        input.set_placeholder(placeholder.clone(), window, cx)
                    });
                }
            }
        }
        if mode == OnboardingMode::GoogleCalendar {
            let env_id = std::env::var("XBABEL_GOOGLE_CLIENT_ID").unwrap_or_default();
            let env_secret = std::env::var("XBABEL_GOOGLE_CLIENT_SECRET").unwrap_or_default();
            self.onboarding_inputs
                .username
                .update(cx, |input, cx| input.set_value(env_id, window, cx));
            self.onboarding_inputs
                .password
                .update(cx, |input, cx| input.set_value(env_secret, window, cx));
        } else if mode == OnboardingMode::TeamsOrg {
            self.onboarding_context = ContextKind::Work;
        } else if mode == OnboardingMode::TeamsPersonal {
            self.onboarding_context = ContextKind::Personal;
        }
    }

    pub(crate) fn start_slack_browser_sign_in(
        &mut self,
        _window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let name = self.hub.settings_onboarding_submitted_field_value(
            OnboardingConnectFieldId::Name,
            &self.onboarding_inputs.name.read(cx).value(),
        );
        let mut listener = match OAuthLoopbackListener::bind() {
            Ok(listener) => listener,
            Err(err) => {
                self.onboarding_status = Some(onboarding_notice(
                    self.hub.settings_shown_message(&err),
                    false,
                ));
                return;
            }
        };
        listener.set_connected_page(self.hub.settings_slack_oauth_connected_page());
        listener.set_failed_page(self.hub.settings_slack_oauth_failed_page());
        let redirect_uri = listener.redirect_uri();
        let pkce = match self.hub.begin_slack_browser_sign_in(&redirect_uri) {
            Ok(pkce) => pkce,
            Err(err) => {
                self.onboarding_status = Some(onboarding_notice(
                    self.hub.settings_shown_message(&err.to_string()),
                    false,
                ));
                return;
            }
        };
        let client_id = self.hub.slack_oauth_client_id().to_string();
        let client_secret = self.hub.slack_oauth_client_secret().to_string();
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
                    let tokens = exchange_slack_oauth_code(
                        "https://slack.com/api/oauth.v2.access",
                        &client_id,
                        &client_secret,
                        &code,
                        &redirect_uri,
                        &pkce.verifier,
                    )
                    .map_err(|err| err.message)?;
                    Ok::<_, String>((display, tokens, context))
                })
                .await;
            this.update(cx, |this, cx| match result {
                Ok((display, tokens, context)) => {
                    let label = if display.is_empty() {
                        tokens.team_name.clone()
                    } else {
                        display
                    };
                    match this.hub.add_slack_account(
                        &label,
                        &tokens.team_id,
                        &tokens.team_name,
                        &tokens.user_id,
                        &tokens.access_token,
                        context,
                    ) {
                        Ok(slack_id) => {
                            if let Some(account_id) = this
                                .hub
                                .config()
                                .slack_accounts
                                .iter()
                                .find(|account| account.id == slack_id)
                                .map(|account| account.account_id.clone())
                            {
                                this.hub.select_settings_account(account_id);
                            }
                            this.onboarding_status = Some(onboarding_notice(
                                this.hub.settings_slack_connected(&label),
                                false,
                            ));
                            this.trigger_sync(cx);
                        }
                        Err(err) => {
                            this.onboarding_status = Some(onboarding_notice(
                                this.hub.visible_failure(&err.to_string()),
                                true,
                            ))
                        }
                    }
                }
                Err(err) => {
                    this.onboarding_status = Some(onboarding_notice(
                        this.hub.visible_failure(&err.to_string()),
                        true,
                    ))
                }
            })
            .ok();
        })
        .detach();
    }

    pub(crate) fn submit_onboarding(&mut self, window: &mut Window, cx: &mut Context<Self>) {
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
            self.onboarding_mode,
            OnboardingMode::TeamsOrg | OnboardingMode::TeamsPersonal
        ) {
            let kind = if self.onboarding_mode == OnboardingMode::TeamsOrg {
                TeamsAccountKind::Org
            } else {
                TeamsAccountKind::Personal
            };
            let display = if name.is_empty() {
                self.hub.teams_account_preset(kind).to_string()
            } else {
                name
            };
            match self
                .hub
                .add_teams_account(&display, kind, self.onboarding_context)
            {
                Ok(spec) => {
                    self.hub.back_to_settings_account();
                    self.launch_teams_session(&spec, TeamsLaunchMode::Visible);
                }
                Err(err) => {
                    self.onboarding_status = Some(onboarding_notice(
                        self.hub.settings_save_teams_failed(&err.to_string()),
                        false,
                    ));
                }
            }
            return;
        }

        if self.onboarding_mode == OnboardingMode::GoogleCalendar {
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
                    Err(shown) => {
                        self.onboarding_status = Some(onboarding_notice(shown, false));
                        return;
                    }
                };

            let display = if name.is_empty() {
                String::from("Google Calendar")
            } else {
                name
            };
            let context = self.onboarding_context;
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
                    match result {
                        Ok((oauth_secret, calendars)) => {
                            let count = calendars.len();
                            match view.hub.add_google_calendar_sources(
                                display.clone(),
                                None,
                                context,
                                &oauth_secret,
                                GOOGLE_CALENDAR_API_BASE,
                                calendars,
                            ) {
                                Ok(_) => {
                                    view.onboarding_status = Some(onboarding_notice(
                                        view.hub.settings_google_connected(count, &display),
                                        false,
                                    ));
                                    view.trigger_sync(cx);
                                }
                                Err(err) => {
                                    view.onboarding_status = Some(onboarding_notice(
                                        view.hub.settings_google_save_failed(&err.to_string()),
                                        false,
                                    ));
                                }
                            }
                        }
                        Err(err) => {
                            view.onboarding_status = Some(onboarding_notice(
                                view.hub.settings_google_oauth_failed(
                                    &view.hub.settings_shown_message(&err),
                                ),
                                false,
                            ));
                        }
                    }
                    cx.notify();
                });
            })
            .detach();
            return;
        }

        if raw_url.is_empty()
            && self.onboarding_mode != OnboardingMode::SlackChat
            && self.onboarding_mode != OnboardingMode::MatrixChat
        {
            self.onboarding_status = Some(onboarding_notice(self.hub.settings_need_url(), false));
            return;
        }

        if self.onboarding_mode == OnboardingMode::IcsFeed {
            let display = if name.is_empty() {
                self.hub.settings_ics_default_name().to_string()
            } else {
                name
            };
            match self.hub.add_ics_source(
                &display,
                &raw_url,
                self.onboarding_context,
                self.onboarding_color,
            ) {
                Ok(_) => {
                    self.hub.back_to_settings_account();
                    self.onboarding_status = Some(onboarding_notice(
                        self.hub.settings_ics_added(&display),
                        false,
                    ));
                    self.onboarding_inputs
                        .name
                        .update(cx, |input, cx| input.set_value("", window, cx));
                    self.trigger_sync(cx);
                }
                Err(err) => {
                    self.onboarding_status = Some(onboarding_notice(
                        self.hub.visible_failure(&err.to_string()),
                        true,
                    ))
                }
            }
            return;
        }

        if self.onboarding_mode == OnboardingMode::ImapMail {
            if raw_url.is_empty() {
                self.onboarding_status =
                    Some(onboarding_notice(self.hub.settings_need_imap_host(), false));
                return;
            }
            if username.is_empty() || password.is_empty() {
                self.onboarding_status = Some(onboarding_notice(
                    self.hub.settings_need_imap_secret(),
                    false,
                ));
                return;
            }
            let (host, port) = parse_imap_host_port(&raw_url);
            match self.hub.add_imap_mail_source(
                &name,
                &host,
                &username,
                &password,
                self.onboarding_context,
                port,
            ) {
                Ok(_) => {
                    let label = if name.is_empty() {
                        format!("IMAP · {username}")
                    } else {
                        name
                    };
                    self.onboarding_status = Some(onboarding_notice(
                        self.hub.settings_imap_connected(&label),
                        false,
                    ));
                    self.onboarding_inputs
                        .name
                        .update(cx, |input, cx| input.set_value("", window, cx));
                    self.onboarding_inputs
                        .password
                        .update(cx, |input, cx| input.set_value("", window, cx));
                    self.trigger_sync(cx);
                }
                Err(err) => {
                    self.onboarding_status = Some(onboarding_notice(
                        self.hub.visible_failure(&err.to_string()),
                        true,
                    ))
                }
            }
            return;
        }

        if self.onboarding_mode == OnboardingMode::CardDavContacts {
            if raw_url.is_empty() {
                self.onboarding_status = Some(onboarding_notice(
                    self.hub.settings_need_carddav_url(),
                    false,
                ));
                return;
            }
            if username.is_empty() || password.is_empty() {
                self.onboarding_status = Some(onboarding_notice(
                    self.hub.settings_need_carddav_secret(),
                    false,
                ));
                return;
            }
            match self.hub.add_carddav_address_book(
                &name,
                &raw_url,
                &username,
                &password,
                self.onboarding_context,
            ) {
                Ok(_) => {
                    let label = if name.is_empty() {
                        format!("CardDAV · {username}")
                    } else {
                        name
                    };
                    self.onboarding_status = Some(onboarding_notice(
                        self.hub.settings_carddav_connected(&label),
                        false,
                    ));
                    self.onboarding_inputs
                        .name
                        .update(cx, |input, cx| input.set_value("", window, cx));
                    self.onboarding_inputs
                        .password
                        .update(cx, |input, cx| input.set_value("", window, cx));
                    self.trigger_sync(cx);
                }
                Err(err) => {
                    self.onboarding_status = Some(onboarding_notice(
                        self.hub.visible_failure(&err.to_string()),
                        true,
                    ))
                }
            }
            return;
        }

        if self.onboarding_mode == OnboardingMode::MatrixChat {
            match self
                .hub
                .connect_matrix_from_onboarding(self.onboarding_context)
            {
                Ok(matrix_id) => {
                    let connected = self
                        .hub
                        .config()
                        .matrix_accounts
                        .iter()
                        .find(|account| account.id == matrix_id)
                        .map(|account| {
                            (
                                account.account_id.clone(),
                                account.user_id.clone(),
                                account.device_id.clone(),
                            )
                        });
                    if let Some((account_id, user_id, device_id)) = connected {
                        self.hub.select_settings_account(account_id);
                        self.onboarding_status = Some(onboarding_notice(
                            self.hub.settings_matrix_connected(&user_id, &device_id),
                            false,
                        ));
                    }
                    self.onboarding_inputs
                        .name
                        .update(cx, |input, cx| input.set_value("", window, cx));
                    self.onboarding_inputs
                        .password
                        .update(cx, |input, cx| input.set_value("", window, cx));
                    self.trigger_sync(cx);
                }
                Err(err) => {
                    self.onboarding_status = Some(onboarding_notice(
                        self.hub.settings_shown_message(&err),
                        false,
                    ));
                }
            }
            return;
        }

        if self.onboarding_mode == OnboardingMode::SlackChat {
            if password.is_empty() {
                self.onboarding_status = Some(onboarding_notice(
                    self.hub.settings_slack_need_secret(),
                    false,
                ));
                return;
            }
            if self.hub.slack_user_token_refused(&password) {
                self.onboarding_status = Some(onboarding_notice(
                    self.hub
                        .visible_failure("Slack Session needs a classic user token"),
                    true,
                ));
                return;
            }
            match self
                .hub
                .begin_slack_user_token_paste(&name, &password, self.onboarding_context)
            {
                Ok(()) => {
                    self.onboarding_status =
                        Some(onboarding_notice(self.hub.settings_browser_slack(), false));
                }
                Err(err) => {
                    self.onboarding_status = Some(onboarding_notice(
                        self.hub.visible_failure(&err.to_string()),
                        true,
                    ));
                }
            }
            return;
        }

        if self.onboarding_mode == OnboardingMode::TalkChat {
            if raw_url.is_empty() {
                self.onboarding_status =
                    Some(onboarding_notice(self.hub.settings_need_talk_url(), false));
                return;
            }
            if username.is_empty() || password.is_empty() {
                self.onboarding_status = Some(onboarding_notice(
                    self.hub.settings_need_talk_secret(),
                    false,
                ));
                return;
            }
            let display = if name.is_empty() {
                String::new()
            } else {
                name.clone()
            };
            match self.hub.add_talk_account(
                &display,
                &raw_url,
                &username,
                &password,
                self.onboarding_context,
            ) {
                Ok(_) => {
                    let label = if name.is_empty() {
                        format!("Talk · {username}")
                    } else {
                        name.clone()
                    };
                    self.onboarding_status = Some(onboarding_notice(
                        self.hub.settings_talk_connected(&label),
                        false,
                    ));
                    self.onboarding_inputs
                        .name
                        .update(cx, |input, cx| input.set_value("", window, cx));
                    self.onboarding_inputs
                        .password
                        .update(cx, |input, cx| input.set_value("", window, cx));
                    self.trigger_sync(cx);
                }
                Err(err) => {
                    self.onboarding_status = Some(onboarding_notice(
                        self.hub.visible_failure(&err.to_string()),
                        true,
                    ))
                }
            }
            return;
        }

        if self.onboarding_mode == OnboardingMode::ChatPlugin {
            if raw_url.is_empty() {
                self.onboarding_status = Some(onboarding_notice(
                    self.hub.settings_need_plugin_path(),
                    false,
                ));
                return;
            }
            let args: Vec<String> = if username.is_empty() {
                Vec::new()
            } else {
                username.split_whitespace().map(str::to_string).collect()
            };
            match self
                .hub
                .add_plugin_account(&name, &raw_url, &args, self.onboarding_context, None)
            {
                Ok(_) => {
                    let label = if name.is_empty() {
                        raw_url.clone()
                    } else {
                        name
                    };
                    self.onboarding_status = Some(onboarding_notice(
                        self.hub.settings_plugin_started(&label),
                        false,
                    ));
                    self.onboarding_inputs
                        .name
                        .update(cx, |input, cx| input.set_value("", window, cx));
                    self.trigger_sync(cx);
                }
                Err(err) => {
                    self.onboarding_status = Some(onboarding_notice(
                        self.hub.visible_failure(&err.to_string()),
                        true,
                    ))
                }
            }
            return;
        }

        if self.onboarding_mode == OnboardingMode::SipAccount {
            if raw_url.is_empty() {
                self.onboarding_status = Some(onboarding_notice(
                    self.hub.settings_need_sip_registrar(),
                    false,
                ));
                return;
            }
            if username.is_empty() || password.is_empty() {
                self.onboarding_status = Some(onboarding_notice(
                    self.hub.settings_need_sip_secret(),
                    false,
                ));
                return;
            }
            match self.hub.add_sip_account(
                &name,
                &raw_url,
                &username,
                &password,
                self.onboarding_context,
                xbabel_core::SipTransport::Udp,
            ) {
                Ok(_) => {
                    let label = if name.is_empty() {
                        format!("SIP · {username}")
                    } else {
                        name
                    };
                    self.onboarding_status = Some(onboarding_notice(
                        self.hub.settings_sip_connected(&label),
                        false,
                    ));
                    self.onboarding_inputs
                        .name
                        .update(cx, |input, cx| input.set_value("", window, cx));
                    self.onboarding_inputs
                        .password
                        .update(cx, |input, cx| input.set_value("", window, cx));
                }
                Err(err) => {
                    self.onboarding_status = Some(onboarding_notice(
                        self.hub.visible_failure(&err.to_string()),
                        true,
                    ))
                }
            }
            return;
        }

        if username.is_empty() || password.is_empty() {
            self.onboarding_status = Some(onboarding_notice(
                self.hub.settings_need_caldav_secret(),
                false,
            ));
            return;
        }

        let preset = match self.onboarding_mode {
            OnboardingMode::AppleIcloud => CalDavPreset::AppleIcloud,
            OnboardingMode::Nextcloud => CalDavPreset::Nextcloud,
            OnboardingMode::CustomCaldav => CalDavPreset::Custom,
            OnboardingMode::GoogleCalendar
            | OnboardingMode::TeamsOrg
            | OnboardingMode::TeamsPersonal
            | OnboardingMode::IcsFeed
            | OnboardingMode::ImapMail
            | OnboardingMode::CardDavContacts
            | OnboardingMode::MatrixChat
            | OnboardingMode::SlackChat
            | OnboardingMode::TalkChat
            | OnboardingMode::ChatPlugin
            | OnboardingMode::SipAccount => return,
        };
        let normalized_url = preset.normalize_url(&raw_url);
        let display = if name.is_empty() {
            username.clone()
        } else {
            name
        };
        let context = self.onboarding_context;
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
                match result {
                    Ok(calendars) if calendars.is_empty() => {
                        view.onboarding_status =
                            Some(onboarding_notice(view.hub.settings_caldav_empty(), false));
                    }
                    Ok(calendars) => {
                        let count = calendars.len();
                        match view
                            .hub
                            .add_caldav_sources(&display, &username, &password, context, calendars)
                        {
                            Ok(_) => {
                                view.onboarding_status = Some(onboarding_notice(
                                    view.hub.settings_caldav_connected(count, &display),
                                    false,
                                ));
                                view.trigger_sync(cx);
                            }
                            Err(err) => {
                                view.onboarding_status = Some(onboarding_notice(
                                    view.hub.calendar_save_failed(
                                        &view.hub.settings_shown_message(&err.to_string()),
                                    ),
                                    false,
                                ));
                            }
                        }
                    }
                    Err(err) => {
                        view.onboarding_status = Some(onboarding_notice(
                            view.hub
                                .settings_caldav_failed(&view.hub.settings_shown_message(&err)),
                            false,
                        ));
                    }
                }
                cx.notify();
            });
        })
        .detach();
    }
}

/// Split `host` or `host:port` for IMAP onboarding (default port stays unset → 993).
fn parse_imap_host_port(raw: &str) -> (String, Option<u16>) {
    let raw = raw.trim();
    if let Some((host, port)) = raw.rsplit_once(':')
        && !host.is_empty()
        && !host.contains(']')
        && let Ok(port) = port.parse::<u16>()
    {
        return (host.to_string(), Some(port));
    }
    (raw.to_string(), None)
}
