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
        let default_url = match mode {
            OnboardingMode::AppleIcloud => CalDavPreset::AppleIcloud.default_url(),
            OnboardingMode::Nextcloud => CalDavPreset::Nextcloud.default_url(),
            OnboardingMode::CustomCaldav => CalDavPreset::Custom.default_url(),
            OnboardingMode::GoogleCalendar => GOOGLE_CALENDAR_API_BASE,
            OnboardingMode::TeamsOrg => "https://teams.cloud.microsoft/",
            OnboardingMode::TeamsPersonal => "https://teams.live.com/v2/",
            OnboardingMode::IcsFeed => "https://example.com/calendar.ics",
            OnboardingMode::ImapMail => "imap.example.com",
            OnboardingMode::CardDavContacts => "https://example.com/addressbooks/user/default/",
            OnboardingMode::MatrixChat => "https://matrix.example.com",
            OnboardingMode::SlackChat => "T01234567",
            OnboardingMode::TalkChat => "https://cloud.example.lan",
            OnboardingMode::ChatPlugin => "/usr/local/bin/xbabel-chat-plugin",
            OnboardingMode::SipAccount => "sip:pbx.example.com",
        };
        self.url_input
            .update(cx, |input, cx| input.set_value(default_url, window, cx));
        if mode == OnboardingMode::GoogleCalendar {
            let env_id = std::env::var("XBABEL_GOOGLE_CLIENT_ID").unwrap_or_default();
            let env_secret = std::env::var("XBABEL_GOOGLE_CLIENT_SECRET").unwrap_or_default();
            self.username_input
                .update(cx, |input, cx| input.set_value(env_id, window, cx));
            self.password_input
                .update(cx, |input, cx| input.set_value(env_secret, window, cx));
        } else if mode == OnboardingMode::SlackChat {
            let env_id = std::env::var("XBABEL_SLACK_CLIENT_ID").unwrap_or_default();
            let env_secret = std::env::var("XBABEL_SLACK_CLIENT_SECRET").unwrap_or_default();
            if !env_id.is_empty() {
                self.username_input
                    .update(cx, |input, cx| input.set_value(env_id, window, cx));
            }
            if !env_secret.is_empty() {
                self.password_input
                    .update(cx, |input, cx| input.set_value(env_secret, window, cx));
            }
        } else if mode == OnboardingMode::TeamsOrg {
            self.onboarding_context = ContextKind::Work;
        } else if mode == OnboardingMode::TeamsPersonal {
            self.onboarding_context = ContextKind::Personal;
        }
    }

    pub(crate) fn submit_onboarding(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let name = self.name_input.read(cx).value().trim().to_string();
        let raw_url = self.url_input.read(cx).value().trim().to_string();
        let username = self.username_input.read(cx).value().trim().to_string();
        let password = self.password_input.read(cx).value().trim().to_string();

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
            let mut listener = match OAuthLoopbackListener::bind() {
                Ok(l) => l,
                Err(err) => {
                    self.onboarding_status = Some(onboarding_notice(
                        self.hub.settings_shown_message(&err),
                        false,
                    ));
                    return;
                }
            };
            listener.set_connected_page(self.hub.settings_google_oauth_connected_page());
            listener.set_failed_page(self.hub.settings_google_oauth_failed_page());
            let redirect_uri = listener.redirect_uri();
            let pkce = PkceSession::generate();
            let auth_url = pkce.authorize_url(&client_id, &redirect_uri);
            let _ = XdgUrlOpener.open_url(&auth_url);

            let display = if name.is_empty() {
                String::from("Google Calendar")
            } else {
                name
            };
            let context = self.onboarding_context;
            let no_refresh = self.hub.settings_google_no_refresh().to_string();
            self.onboarding_status =
                Some(onboarding_notice(self.hub.settings_browser_google(), false));

            cx.spawn(async move |this, cx| {
                let result = cx
                    .background_executor()
                    .spawn(async move {
                        let code =
                            listener.wait_for_code(&pkce.state, StdDuration::from_secs(120))?;
                        let tokens = exchange_pkce_code(
                            GOOGLE_TOKEN_URL,
                            &client_id,
                            client_secret.as_deref(),
                            &code,
                            &redirect_uri,
                            &pkce.verifier,
                        )?;
                        let refresh_token =
                            tokens.refresh_token.ok_or_else(|| no_refresh.clone())?;
                        let calendars = discover_google_calendars(
                            GOOGLE_CALENDAR_API_BASE,
                            &tokens.access_token,
                        )?;
                        let oauth_secret = GoogleOAuthSecret {
                            client_id,
                            client_secret,
                            refresh_token,
                            token_endpoint: None,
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

        if raw_url.is_empty() {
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
                    self.name_input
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
                    self.name_input
                        .update(cx, |input, cx| input.set_value("", window, cx));
                    self.password_input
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
                    self.name_input
                        .update(cx, |input, cx| input.set_value("", window, cx));
                    self.password_input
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
            if raw_url.is_empty() {
                self.onboarding_status = Some(onboarding_notice(
                    self.hub.settings_need_matrix_url(),
                    false,
                ));
                return;
            }
            if username.is_empty() || password.is_empty() {
                self.onboarding_status = Some(onboarding_notice(
                    self.hub.settings_need_matrix_secret(),
                    false,
                ));
                return;
            }
            let device_id = if name.is_empty() {
                "XBABEL"
            } else {
                name.as_str()
            };
            match self.hub.add_matrix_account(
                &format!("Matrix · {username}"),
                &raw_url,
                &username,
                device_id,
                &password,
                self.onboarding_context,
            ) {
                Ok(_) => {
                    self.onboarding_status = Some(onboarding_notice(
                        self.hub.settings_matrix_connected(&username, device_id),
                        false,
                    ));
                    self.name_input
                        .update(cx, |input, cx| input.set_value("", window, cx));
                    self.password_input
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

        if self.onboarding_mode == OnboardingMode::SlackChat {
            if raw_url.eq_ignore_ascii_case("oauth") {
                let client_id = if username.is_empty() {
                    std::env::var("XBABEL_SLACK_CLIENT_ID").unwrap_or_default()
                } else {
                    username.clone()
                };
                let client_secret = if password.is_empty() {
                    std::env::var("XBABEL_SLACK_CLIENT_SECRET").unwrap_or_default()
                } else {
                    password.clone()
                };
                if client_id.is_empty() || client_secret.is_empty() {
                    self.onboarding_status = Some(onboarding_notice(
                        self.hub.settings_slack_need_client(),
                        false,
                    ));
                    return;
                }
                let mut listener = match OAuthLoopbackListener::bind() {
                    Ok(l) => l,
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
                let pkce = SlackOauthPkce::generate(&client_id, &redirect_uri);
                let auth_url = pkce.authorize_url();
                let _ = XdgUrlOpener.open_url(&auth_url);
                let display = name.clone();
                let context = self.onboarding_context;
                self.onboarding_status =
                    Some(onboarding_notice(self.hub.settings_browser_slack(), false));
                cx.spawn(async move |this, cx| {
                    let result = cx
                        .background_executor()
                        .spawn(async move {
                            let code =
                                listener.wait_for_code(&pkce.state, StdDuration::from_secs(120))?;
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
                                Ok(_) => {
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
                return;
            }
            if raw_url.is_empty() {
                self.onboarding_status = Some(onboarding_notice(
                    self.hub.settings_slack_need_team(),
                    false,
                ));
                return;
            }
            if username.is_empty() || password.is_empty() {
                self.onboarding_status = Some(onboarding_notice(
                    self.hub.settings_slack_need_secret(),
                    false,
                ));
                return;
            }
            let team_name = name.as_str();
            let display = if name.is_empty() {
                String::new()
            } else {
                format!("Slack · {name}")
            };
            match self.hub.add_slack_account(
                &display,
                &raw_url,
                team_name,
                &username,
                &password,
                self.onboarding_context,
            ) {
                Ok(_) => {
                    let label = if name.is_empty() {
                        raw_url.clone()
                    } else {
                        name.clone()
                    };
                    self.onboarding_status = Some(onboarding_notice(
                        self.hub.settings_slack_connected(&label),
                        false,
                    ));
                    self.name_input
                        .update(cx, |input, cx| input.set_value("", window, cx));
                    self.password_input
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
                    self.name_input
                        .update(cx, |input, cx| input.set_value("", window, cx));
                    self.password_input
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
                    self.name_input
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
                    self.name_input
                        .update(cx, |input, cx| input.set_value("", window, cx));
                    self.password_input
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
