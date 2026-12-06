use super::*;

fn onboarding_kind_from_mode(mode: OnboardingMode) -> OnboardingProviderKind {
    match mode {
        OnboardingMode::TeamsOrg => OnboardingProviderKind::TeamsOrg,
        OnboardingMode::TeamsPersonal => OnboardingProviderKind::TeamsPersonal,
        OnboardingMode::GoogleCalendar => OnboardingProviderKind::GoogleWorkspace,
        OnboardingMode::AppleIcloud => OnboardingProviderKind::AppleIcloud,
        OnboardingMode::Nextcloud => OnboardingProviderKind::Nextcloud,
        OnboardingMode::CustomCaldav => OnboardingProviderKind::CustomCaldav,
        OnboardingMode::IcsFeed => OnboardingProviderKind::Ics,
        OnboardingMode::SlackChat => OnboardingProviderKind::Slack,
        OnboardingMode::MatrixChat => OnboardingProviderKind::Matrix,
        OnboardingMode::TalkChat => OnboardingProviderKind::NextcloudTalk,
        OnboardingMode::SipAccount => OnboardingProviderKind::SipVoip,
        OnboardingMode::ImapMail => OnboardingProviderKind::Imap,
        OnboardingMode::CardDavContacts => OnboardingProviderKind::CardDav,
        OnboardingMode::ChatPlugin => OnboardingProviderKind::IpcPlugin,
    }
}

fn onboarding_mode_from_kind(kind: OnboardingProviderKind) -> OnboardingMode {
    match kind {
        OnboardingProviderKind::TeamsOrg => OnboardingMode::TeamsOrg,
        OnboardingProviderKind::TeamsPersonal => OnboardingMode::TeamsPersonal,
        OnboardingProviderKind::GoogleWorkspace => OnboardingMode::GoogleCalendar,
        OnboardingProviderKind::AppleIcloud => OnboardingMode::AppleIcloud,
        OnboardingProviderKind::Nextcloud => OnboardingMode::Nextcloud,
        OnboardingProviderKind::CustomCaldav => OnboardingMode::CustomCaldav,
        OnboardingProviderKind::Ics => OnboardingMode::IcsFeed,
        OnboardingProviderKind::Slack => OnboardingMode::SlackChat,
        OnboardingProviderKind::Matrix => OnboardingMode::MatrixChat,
        OnboardingProviderKind::NextcloudTalk => OnboardingMode::TalkChat,
        OnboardingProviderKind::SipVoip => OnboardingMode::SipAccount,
        OnboardingProviderKind::Imap => OnboardingMode::ImapMail,
        OnboardingProviderKind::CardDav => OnboardingMode::CardDavContacts,
        OnboardingProviderKind::IpcPlugin => OnboardingMode::ChatPlugin,
    }
}

fn settings_area_button_id(area: SettingsArea) -> &'static str {
    match area {
        SettingsArea::Accounts => "settings-area-accounts",
        SettingsArea::Devices => "settings-area-devices",
        SettingsArea::Notifications => "settings-area-notifications",
        SettingsArea::Startup => "settings-area-startup",
        SettingsArea::Sync => "settings-area-sync",
        SettingsArea::Hub => "settings-area-hub",
        SettingsArea::Babelfish => "settings-area-babelfish",
        SettingsArea::HubBackup => "settings-area-backup",
    }
}

impl XbabelHubView {
    fn render_settings_area_entry<V>(
        &self,
        entry: SettingsAreaEntry,
        active: bool,
        on_click: V,
        cx: &mut Context<Self>,
    ) -> impl IntoElement + use<V>
    where
        V: Fn(&mut Self, &mut Window, &mut Context<Self>) + 'static,
    {
        let obsidian = surface::settings_obsidian_surface();
        let mut body = surface::settings_body();
        body.size_px = self.step_size(surface::ShellStep::Body);
        let mut meta = surface::settings_meta();
        meta.size_px = self.step_size(surface::ShellStep::Meta);
        let id = settings_area_button_id(entry.area);
        let subtitle = entry.subtitle.clone();
        let badge = entry.count_badge.clone();
        let hover_bg = Self::settings_rgba(surface::ObsidianElevation::Hover.color());
        let active_text = Self::settings_rgba(surface::ObsidianAccent::Champagne.color());
        let text_secondary = Self::settings_rgba(surface::ObsidianText::Secondary.color());
        let text_primary = Self::settings_rgba(surface::ObsidianText::Primary.color());
        div()
            .id(id)
            .px(px(10.))
            .py(px(7.))
            .gap_0p5()
            .rounded(px(6.))
            .cursor_pointer()
            .when(active, |row| {
                row.bg(Self::settings_rgba(obsidian.active_tint))
            })
            .when(!active, |row| {
                row.hover(move |s| s.bg(hover_bg).text_color(text_primary))
            })
            .on_click(cx.listener(move |this, _, window, cx| {
                on_click(this, window, cx);
                cx.notify();
            }))
            .child(
                h_flex()
                    .w_full()
                    .items_center()
                    .justify_between()
                    .gap_2()
                    .child(
                        div()
                            .font_family(body.family)
                            .font_weight(if active {
                                FontWeight::MEDIUM
                            } else {
                                FontWeight(f32::from(body.weight))
                            })
                            .text_size(px(13.))
                            .text_color(if active { active_text } else { text_secondary })
                            .child(entry.name),
                    )
                    .when_some(badge, |row, badge| {
                        row.child(
                            div()
                                .font_family(meta.family)
                                .font_weight(FontWeight(f32::from(meta.weight)))
                                .text_size(px(f32::from(meta.size_px)))
                                .text_color(Self::settings_rgba(meta.color))
                                .child(badge),
                        )
                    }),
            )
            .child(
                div()
                    .font_family(meta.family)
                    .font_weight(FontWeight(f32::from(meta.weight)))
                    .text_size(px(f32::from(meta.size_px)))
                    .text_color(Self::settings_rgba(meta.color))
                    .child(subtitle),
            )
    }

    fn render_settings_account_master(&self, cx: &mut Context<Self>) -> impl IntoElement {
        let groups = self.hub.settings_account_groups();
        let selected = self.hub.selected_settings_account_id().cloned();
        let mut meta = surface::settings_meta();
        meta.size_px = self.step_size(surface::ShellStep::Meta);
        let mut body = surface::settings_body();
        body.size_px = self.step_size(surface::ShellStep::Body);
        let master_scroll = surface::content_pane_scroll_ownership(
            surface::ContentPaneScrollRegion::SettingsMaster,
        );
        let obsidian = surface::settings_obsidian_surface();
        let mut list = v_flex()
            .id("settings-account-master")
            .w(px(280.))
            .min_h_0()
            .h_full()
            .gap_3()
            .p_4()
            .when(surface::vertical_scrollbar_owned(master_scroll), |el| {
                el.overflow_y_scroll()
            })
            .bg(Self::settings_rgba(obsidian.nav_panel_bg))
            .border_r_1()
            .border_color(Self::settings_rgba(obsidian.border_subtle));
        for group in groups {
            let heading = self.hub.settings_account_group_heading(group.context);
            list = list.child(
                div()
                    .font_family(meta.family)
                    .font_weight(FontWeight(f32::from(meta.weight)))
                    .text_size(px(f32::from(meta.size_px)))
                    .text_color(Self::settings_rgba(meta.color))
                    .child(format!("{heading} ({})", group.accounts.len())),
            );
            for account in group.accounts {
                let account_id = account.account_id.clone();
                let is_selected = selected.as_ref() == Some(&account.account_id);
                let badge_color = parse_hex_color(&account.provider_badge_accent_hex);
                let status_color = match account.status {
                    SettingsAccountStatus::Ok => meta.color,
                    SettingsAccountStatus::Warning => {
                        surface::settings_status(surface::SettingsStatus::Warning)
                    }
                    SettingsAccountStatus::Error => {
                        surface::settings_status(surface::SettingsStatus::Error)
                    }
                };
                let caps = account.capability_tags.join(" · ");
                let mut row = v_flex()
                    .id(SharedString::from(format!(
                        "settings-account-row-{}",
                        account.account_id.0
                    )))
                    .gap_1()
                    .px_2()
                    .py_2()
                    .rounded_md()
                    .cursor_pointer()
                    .on_click(cx.listener(move |this, _, window, cx| {
                        this.commit_account_label_field(window, cx);
                        this.hub.select_settings_account(account_id.clone());
                        this.sync_account_label_field(window, cx);
                        cx.notify();
                    }));
                if is_selected {
                    let tint = surface::settings_choice(surface::NavigationState::Active)
                        .background
                        .expect("active settings choice");
                    row = row.bg(Self::settings_rgba(tint));
                }
                list = list.child(
                    row.child(
                        h_flex()
                            .items_center()
                            .gap_2()
                            .child(
                                div()
                                    .w(px(28.))
                                    .h(px(28.))
                                    .rounded_md()
                                    .bg(rgb(badge_color))
                                    .flex()
                                    .items_center()
                                    .justify_center()
                                    .font_family(body.family)
                                    .font_weight(FontWeight(600.))
                                    .text_size(px(11.))
                                    .text_color(Self::settings_rgba(
                                        surface::ObsidianText::Primary.color(),
                                    ))
                                    .child(account.provider_badge_code.clone()),
                            )
                            .child(
                                v_flex()
                                    .gap_0p5()
                                    .child(
                                        div()
                                            .font_family(body.family)
                                            .font_weight(FontWeight(f32::from(body.weight)))
                                            .text_size(px(f32::from(body.size_px)))
                                            .text_color(Self::settings_rgba(body.color))
                                            .child(account.title.clone()),
                                    )
                                    .child(
                                        div()
                                            .font_family(meta.family)
                                            .font_weight(FontWeight(f32::from(meta.weight)))
                                            .text_size(px(f32::from(meta.size_px)))
                                            .text_color(Self::settings_rgba(meta.color))
                                            .child(account.provider_kind_label.clone()),
                                    ),
                            ),
                    )
                    .child(
                        div()
                            .font_family(meta.family)
                            .font_weight(FontWeight(f32::from(meta.weight)))
                            .text_size(px(f32::from(meta.size_px)))
                            .text_color(Self::settings_rgba(meta.color))
                            .child(account.identity.clone()),
                    )
                    .child(
                        div()
                            .font_family(meta.family)
                            .font_weight(FontWeight(f32::from(meta.weight)))
                            .text_size(px(f32::from(meta.size_px)))
                            .text_color(Self::settings_rgba(status_color))
                            .child(account.status_text.clone()),
                    )
                    .child(
                        div()
                            .font_family(meta.family)
                            .font_weight(FontWeight(f32::from(meta.weight)))
                            .text_size(px(f32::from(meta.size_px)))
                            .text_color(Self::settings_rgba(meta.color))
                            .child(caps),
                    ),
                );
            }
        }
        list
    }

    pub(crate) fn commit_account_label_field(
        &mut self,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let Some(account_id) = self.account_label_bound.clone() else {
            return;
        };
        let typed = self.account_label_input.read(cx).value().to_string();
        if self
            .hub
            .commit_settings_account_label(&account_id, &typed)
            .is_err()
        {
            return;
        }
        let Some(stored) = self
            .hub
            .settings_account_detail()
            .filter(|detail| detail.account_id == account_id)
            .map(|detail| detail.title)
        else {
            return;
        };
        if self.account_label_input.read(cx).value() != stored {
            self.account_label_input.update(cx, |input, cx| {
                input.set_value(stored, window, cx);
            });
        }
        cx.notify();
    }

    pub(crate) fn schedule_account_label_sync(
        &mut self,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let needs_sync = self
            .hub
            .settings_account_detail()
            .is_some_and(|detail| self.account_label_bound.as_ref() != Some(&detail.account_id));
        if needs_sync {
            cx.on_next_frame(window, |this: &mut Self, window, cx| {
                this.sync_account_label_field(window, cx);
                cx.notify();
            });
        }
    }

    pub(crate) fn sync_account_label_field(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let Some(detail) = self.hub.settings_account_detail() else {
            return;
        };
        if self.account_label_bound.as_ref() == Some(&detail.account_id) {
            return;
        }
        let title = detail.title.clone();
        self.account_label_bound = Some(detail.account_id);
        if self.account_label_input.read(cx).value() != title {
            self.account_label_input.update(cx, |input, cx| {
                input.set_value(title, window, cx);
            });
        }
    }

    fn render_settings_account_detail(
        &self,
        filled_gold: &Cell<bool>,
        cx: &mut Context<Self>,
    ) -> Option<impl IntoElement> {
        let detail = self.hub.settings_account_detail()?;
        let mut meta = surface::settings_meta();
        meta.size_px = self.step_size(surface::ShellStep::Meta);
        let mut body = surface::settings_body();
        body.size_px = self.step_size(surface::ShellStep::Body);
        let badge_color = parse_hex_color(&detail.provider_badge_accent_hex);
        let account_id = detail.account_id.clone();
        let teams_spec = self
            .hub
            .teams_session_specs()
            .into_iter()
            .find(|spec| spec.account_id == detail.account_id);
        let mut card = v_flex()
            .id("settings-account-detail")
            .p_4()
            .rounded_lg()
            .bg(Self::settings_rgba(surface::settings_card()))
            .border_1()
            .border_color(Self::settings_rgba(
                surface::settings_obsidian_surface().border_default,
            ))
            .gap_3()
            .child(
                h_flex()
                    .items_start()
                    .justify_between()
                    .gap_3()
                    .child(
                        h_flex()
                            .items_center()
                            .gap_3()
                            .child(
                                div()
                                    .w(px(36.))
                                    .h(px(36.))
                                    .rounded_md()
                                    .bg(rgb(badge_color))
                                    .flex()
                                    .items_center()
                                    .justify_center()
                                    .font_family(body.family)
                                    .font_weight(FontWeight(600.))
                                    .text_size(px(12.))
                                    .text_color(Self::settings_rgba(
                                        surface::ObsidianText::Primary.color(),
                                    ))
                                    .child(detail.provider_badge_code.clone()),
                            )
                            .child(
                                v_flex()
                                    .gap_1()
                                    .child(
                                        h_flex()
                                            .items_center()
                                            .gap_2()
                                            .child(
                                                v_flex()
                                                    .gap_1()
                                                    .w(px(240.))
                                                    .child(
                                                        div()
                                                            .font_family(meta.family)
                                                            .font_weight(FontWeight(f32::from(
                                                                meta.weight,
                                                            )))
                                                            .text_size(px(f32::from(meta.size_px)))
                                                            .text_color(Self::settings_rgba(
                                                                meta.color,
                                                            ))
                                                            .child(self.hub.settings_name_label()),
                                                    )
                                                    .child(
                                                        div()
                                                            .px(px(9.))
                                                            .py(px(5.))
                                                            .rounded(px(6.))
                                                            .bg(Self::settings_rgba(
                                                                surface::ObsidianElevation::Input
                                                                    .color(),
                                                            ))
                                                            .border_1()
                                                            .border_color(Self::settings_rgba(
                                                                surface::ObsidianBorder::Default
                                                                    .color(),
                                                            ))
                                                            .child(
                                                                Input::new(
                                                                    &self.account_label_input,
                                                                )
                                                                .appearance(false),
                                                            )
                                                            .id("settings-account-label"),
                                                    ),
                                            )
                                            .child(
                                                h_flex()
                                                    .gap_2()
                                                    .child(self.settings_choice_button(
                                                        "settings-account-ctx-work",
                                                        self.hub.context_choice_label(
                                                            ContextKind::Work,
                                                        ),
                                                        detail.context == ContextKind::Work,
                                                        {
                                                            let account_id = account_id.clone();
                                                            move |this, _, _| {
                                                                let _ = this
                                                                    .hub
                                                                    .set_settings_account_context(
                                                                        &account_id,
                                                                        ContextKind::Work,
                                                                    );
                                                            }
                                                        },
                                                        cx,
                                                    ))
                                                    .child(self.settings_choice_button(
                                                        "settings-account-ctx-personal",
                                                        self.hub.context_choice_label(
                                                            ContextKind::Personal,
                                                        ),
                                                        detail.context == ContextKind::Personal,
                                                        {
                                                            let account_id = account_id.clone();
                                                            move |this, _, _| {
                                                                let _ = this
                                                                    .hub
                                                                    .set_settings_account_context(
                                                                        &account_id,
                                                                        ContextKind::Personal,
                                                                    );
                                                            }
                                                        },
                                                        cx,
                                                    )),
                                            )
                                            .child(
                                                div()
                                                    .font_family(meta.family)
                                                    .font_weight(FontWeight(f32::from(meta.weight)))
                                                    .text_size(px(f32::from(meta.size_px)))
                                                    .text_color(Self::settings_rgba(meta.color))
                                                    .child(detail.status_text.clone()),
                                            ),
                                    )
                                    .child(
                                        div()
                                            .font_family(meta.family)
                                            .font_weight(FontWeight(f32::from(meta.weight)))
                                            .text_size(px(f32::from(meta.size_px)))
                                            .text_color(Self::settings_rgba(meta.color))
                                            .child(format!(
                                                "{} · {}",
                                                detail.provider_kind_label, detail.identity
                                            )),
                                    ),
                            ),
                    )
                    .when_some(
                        self.hub.settings_account_reauthentication_form(&account_id),
                        |card, form| {
                            card.child(
                                v_flex()
                                    .id("settings-account-reauthentication")
                                    .gap_1()
                                    .child(
                                        div()
                                            .id("settings-account-reauthentication-identity")
                                            .min_w_0()
                                            .truncate()
                                            .font_family(meta.family)
                                            .font_weight(FontWeight(f32::from(meta.weight)))
                                            .text_size(px(f32::from(meta.size_px)))
                                            .text_color(Self::settings_rgba(meta.color))
                                            .child(form.identity),
                                    )
                                    .child(
                                        div()
                                            .px(px(9.))
                                            .py(px(5.))
                                            .rounded(px(6.))
                                            .bg(Self::settings_rgba(
                                                surface::ObsidianElevation::Input.color(),
                                            ))
                                            .border_1()
                                            .border_color(Self::settings_rgba(
                                                surface::ObsidianBorder::Default.color(),
                                            ))
                                            .child(
                                                Input::new(&self.reauth_secret_input)
                                                    .appearance(false)
                                                    .mask_toggle(),
                                            ),
                                    ),
                            )
                        },
                    )
                    .when_some(
                        self.hub.settings_account_removal_question(),
                        |card, question| {
                            card.child(
                                div()
                                    .id("settings-account-removal-question")
                                    .font_family(meta.family)
                                    .font_weight(FontWeight(f32::from(meta.weight)))
                                    .text_size(px(f32::from(meta.size_px)))
                                    .text_color(Self::settings_rgba(meta.color))
                                    .child(question.prompt),
                            )
                        },
                    )
                    .child({
                        let mut actions = h_flex().gap_2().items_center();
                        for (idx, action) in detail.actions.iter().copied().enumerate() {
                            let label = self.hub.settings_account_action_label(action);
                            let commit = matches!(
                                action,
                                SettingsAccountAction::OpenTeamsWindow
                                    | SettingsAccountAction::SyncNow
                            );
                            let account_id = account_id.clone();
                            let teams_spec = teams_spec.clone();
                            actions = actions.child(self.settings_action_button(
                                ("settings-account-action", idx),
                                label,
                                commit,
                                filled_gold,
                                move |this, window, cx| {
                                    match action {
                                        SettingsAccountAction::OpenTeamsWindow => {
                                            this.hub.open_teams_window_from_settings(&account_id);
                                            this.refresh_teams_graph_tokens();
                                        }
                                        SettingsAccountAction::HeadlessStart => {
                                            if let Some(spec) = teams_spec.as_ref() {
                                                this.launch_teams_session(
                                                    spec,
                                                    TeamsLaunchMode::Headless,
                                                );
                                            }
                                        }
                                        SettingsAccountAction::ProbeSession => {
                                            this.probe_teams_account_session(&account_id);
                                        }
                                        SettingsAccountAction::Stop => {
                                            this.hub.stop_teams_account(&account_id);
                                        }
                                        SettingsAccountAction::SyncNow => {
                                            this.trigger_sync(cx);
                                        }
                                        SettingsAccountAction::ToggleEnable => {
                                            let next =
                                                !this.hub.settings_account_enabled(&account_id);
                                            if let Err(err) = this
                                                .hub
                                                .set_settings_account_enabled(&account_id, next)
                                            {
                                                this.onboarding_status = Some(onboarding_notice(
                                                    this.hub
                                                        .settings_shown_message(&err.to_string()),
                                                    false,
                                                ));
                                            }
                                        }
                                        SettingsAccountAction::SignInAgain => {
                                            let secret = this
                                                .reauth_secret_input
                                                .read(cx)
                                                .value()
                                                .trim()
                                                .to_string();
                                            match this.hub.commit_settings_account_reauthentication(
                                                &account_id,
                                                &secret,
                                            ) {
                                                Ok(()) => {
                                                    this.reauth_secret_input.update(
                                                        cx,
                                                        |input, cx| {
                                                            input.set_value("", window, cx);
                                                        },
                                                    );
                                                }
                                                Err(err) => {
                                                    this.onboarding_status =
                                                        Some(onboarding_notice(
                                                            this.hub.settings_shown_message(
                                                                &err.to_string(),
                                                            ),
                                                            false,
                                                        ));
                                                }
                                            }
                                        }
                                        SettingsAccountAction::Remove => {
                                            let _ =
                                                this.hub.arm_settings_account_removal(&account_id);
                                        }
                                        SettingsAccountAction::Disconnect => {
                                            match this.hub.commit_settings_account_removal() {
                                                Ok(()) => {
                                                    this.onboarding_status =
                                                        Some(onboarding_notice(
                                                            this.hub.settings_account_deleted(),
                                                            false,
                                                        ));
                                                }
                                                Err(err) => {
                                                    this.onboarding_status =
                                                        Some(onboarding_notice(
                                                            this.hub.settings_delete_failed(
                                                                &err.to_string(),
                                                            ),
                                                            false,
                                                        ));
                                                }
                                            }
                                        }
                                        SettingsAccountAction::CancelRemoval => {
                                            this.hub.cancel_settings_account_removal();
                                        }
                                    }
                                    cx.notify();
                                },
                                cx,
                            ));
                        }
                        actions
                    }),
            );
        if let Some(banner) = detail.error_banner.clone() {
            let warn = surface::status_banner_paint(surface::StatusRole::Warning);
            card = card.child(
                div()
                    .id("settings-account-error-banner")
                    .p_3()
                    .rounded_md()
                    .bg(Self::settings_rgba(warn.background))
                    .border_1()
                    .border_color(Self::settings_rgba(warn.border))
                    .font_family(meta.family)
                    .font_weight(FontWeight(f32::from(meta.weight)))
                    .text_size(px(f32::from(meta.size_px)))
                    .text_color(Self::settings_rgba(warn.text))
                    .child(banner),
            );
        }
        card = card
            .child(
                div()
                    .font_family(meta.family)
                    .font_weight(FontWeight(f32::from(meta.weight)))
                    .text_size(px(f32::from(meta.size_px)))
                    .text_color(Self::settings_rgba(meta.color))
                    .child(detail.capability_tags.join(" · ")),
            )
            .child(
                div()
                    .font_family(meta.family)
                    .font_weight(FontWeight(f32::from(meta.weight)))
                    .text_size(px(f32::from(meta.size_px)))
                    .text_color(Self::settings_rgba(meta.color))
                    .child(detail.security_session_line.clone()),
            );
        if !detail.calendar_sources.is_empty() {
            let mut calendars = v_flex().id("settings-account-calendars").gap_2().child(
                div()
                    .font_family(body.family)
                    .font_weight(FontWeight(f32::from(body.weight)))
                    .text_size(px(f32::from(body.size_px)))
                    .text_color(Self::settings_rgba(body.color))
                    .child(
                        self.hub
                            .settings_calendar_sources_heading(detail.calendar_sources.len()),
                    ),
            );
            for (idx, source) in detail.calendar_sources.iter().enumerate() {
                let id_toggle = source.source_id.clone();
                let id_color = source.source_id.clone();
                let next_enabled = !source.enabled;
                let next_color = next_swatch(&source.color_hex);
                let dot_color = parse_hex_color(&source.color_hex);
                let mut row = h_flex()
                    .items_center()
                    .justify_between()
                    .p_2()
                    .rounded_md()
                    .bg(Self::settings_rgba(surface::settings_card()))
                    .child(
                        h_flex()
                            .items_center()
                            .gap_2()
                            .child(
                                div()
                                    .id(("detail-src-color", idx))
                                    .w(px(12.))
                                    .h(px(12.))
                                    .rounded_full()
                                    .bg(rgb(dot_color))
                                    .cursor_pointer()
                                    .on_click(cx.listener(move |this, _, _, cx| {
                                        let _ = this.hub.set_source_color(&id_color, next_color);
                                        cx.notify();
                                    })),
                            )
                            .child(
                                div()
                                    .font_family(body.family)
                                    .font_weight(FontWeight(f32::from(body.weight)))
                                    .text_size(px(f32::from(body.size_px)))
                                    .text_color(Self::settings_rgba(body.color))
                                    .child(source.name.clone()),
                            )
                            .child(
                                div()
                                    .font_family(meta.family)
                                    .font_weight(FontWeight(f32::from(meta.weight)))
                                    .text_size(px(f32::from(meta.size_px)))
                                    .text_color(Self::settings_rgba(meta.color))
                                    .child(source.access_label.clone()),
                            ),
                    );
                if source.default_for_work {
                    row = row.child(
                        div()
                            .font_family(meta.family)
                            .font_weight(FontWeight(f32::from(meta.weight)))
                            .text_size(px(f32::from(meta.size_px)))
                            .text_color(Self::settings_rgba(meta.color))
                            .child(self.hub.settings_default_calendar_badge(ContextKind::Work)),
                    );
                }
                if source.default_for_personal {
                    row = row.child(
                        div()
                            .font_family(meta.family)
                            .font_weight(FontWeight(f32::from(meta.weight)))
                            .text_size(px(f32::from(meta.size_px)))
                            .text_color(Self::settings_rgba(meta.color))
                            .child(
                                self.hub
                                    .settings_default_calendar_badge(ContextKind::Personal),
                            ),
                    );
                }
                let id_remove = source.source_id.clone();
                let id_default = source.source_id.clone();
                let default_context = detail.context;
                let can_set_as_default = source.can_set_as_default;
                let removal_armed = source.removal_armed;
                let mut actions = h_flex().gap_2().child(self.settings_choice_button(
                    ("detail-src-toggle", idx),
                    self.hub.settings_switch_label(source.enabled),
                    source.enabled,
                    move |this, _, _| {
                        let _ = this.hub.toggle_calendar_source(&id_toggle, next_enabled);
                    },
                    cx,
                ));
                if can_set_as_default {
                    actions = actions.child(self.settings_action_button(
                        ("detail-src-default", idx),
                        self.hub.settings_set_as_default_label(),
                        false,
                        filled_gold,
                        move |this, _, cx| {
                            let _ = this.hub.set_context_default_calendar(
                                default_context,
                                Some(id_default.clone()),
                            );
                            cx.notify();
                        },
                        cx,
                    ));
                }
                if removal_armed {
                    actions =
                        actions
                            .child(self.settings_action_button(
                                ("detail-src-disconnect", idx),
                                self.hub.settings_account_action_label(
                                    SettingsAccountAction::Disconnect,
                                ),
                                false,
                                filled_gold,
                                move |this, _, cx| {
                                    if let Err(err) = this.hub.commit_settings_source_removal() {
                                        this.onboarding_status = Some(onboarding_notice(
                                            this.hub.settings_delete_failed(&err.to_string()),
                                            false,
                                        ));
                                    }
                                    cx.notify();
                                },
                                cx,
                            ))
                            .child(self.settings_action_button(
                                ("detail-src-cancel", idx),
                                self.hub.settings_account_action_label(
                                    SettingsAccountAction::CancelRemoval,
                                ),
                                false,
                                filled_gold,
                                move |this, _, cx| {
                                    this.hub.cancel_settings_source_removal();
                                    cx.notify();
                                },
                                cx,
                            ));
                } else if source.can_remove {
                    actions = actions.child(self.settings_action_button(
                        ("detail-src-remove", idx),
                        self.hub.settings_remove_source(),
                        false,
                        filled_gold,
                        move |this, _, cx| {
                            let _ = this.hub.arm_settings_source_removal(&id_remove);
                            cx.notify();
                        },
                        cx,
                    ));
                }
                row = row.child(actions);
                if removal_armed
                    && let Some(question) = self.hub.settings_source_removal_question()
                    && question.source_id == source.source_id
                {
                    calendars = calendars.child(
                        v_flex().gap_1().child(row).child(
                            div()
                                .font_family(meta.family)
                                .font_weight(FontWeight(f32::from(meta.weight)))
                                .text_size(px(f32::from(meta.size_px)))
                                .text_color(Self::settings_rgba(meta.color))
                                .child(question.prompt),
                        ),
                    );
                } else {
                    calendars = calendars.child(row);
                }
            }
            card = card.child(calendars);
        }
        if !detail.mail_sources.is_empty() {
            let mut mails = v_flex().id("settings-account-mail-sources").gap_2().child(
                div()
                    .font_family(body.family)
                    .font_weight(FontWeight(f32::from(body.weight)))
                    .text_size(px(f32::from(body.size_px)))
                    .text_color(Self::settings_rgba(body.color))
                    .child(
                        self.hub
                            .settings_mail_sources_heading(detail.mail_sources.len()),
                    ),
            );
            for (idx, source) in detail.mail_sources.iter().enumerate() {
                let id_toggle = source.source_id.clone();
                let id_remove = source.source_id.clone();
                let next_enabled = !source.enabled;
                let removal_armed = source.removal_armed;
                let mut actions = h_flex().gap_2().child(self.settings_choice_button(
                    ("detail-mail-toggle", idx),
                    self.hub.settings_switch_label(source.enabled),
                    source.enabled,
                    move |this, _, _| {
                        let _ = this.hub.toggle_mail_source(&id_toggle, next_enabled);
                    },
                    cx,
                ));
                if removal_armed {
                    actions =
                        actions
                            .child(self.settings_action_button(
                                ("detail-mail-disconnect", idx),
                                self.hub.settings_account_action_label(
                                    SettingsAccountAction::Disconnect,
                                ),
                                false,
                                filled_gold,
                                move |this, _, cx| {
                                    if let Err(err) = this.hub.commit_settings_source_removal() {
                                        this.onboarding_status = Some(onboarding_notice(
                                            this.hub.settings_delete_failed(&err.to_string()),
                                            false,
                                        ));
                                    }
                                    cx.notify();
                                },
                                cx,
                            ))
                            .child(self.settings_action_button(
                                ("detail-mail-cancel", idx),
                                self.hub.settings_account_action_label(
                                    SettingsAccountAction::CancelRemoval,
                                ),
                                false,
                                filled_gold,
                                move |this, _, cx| {
                                    this.hub.cancel_settings_source_removal();
                                    cx.notify();
                                },
                                cx,
                            ));
                } else if source.can_remove {
                    actions = actions.child(self.settings_action_button(
                        ("detail-mail-remove", idx),
                        self.hub.settings_remove_source(),
                        false,
                        filled_gold,
                        move |this, _, cx| {
                            let _ = this.hub.arm_settings_source_removal(&id_remove);
                            cx.notify();
                        },
                        cx,
                    ));
                }
                let row = h_flex()
                    .items_center()
                    .justify_between()
                    .p_2()
                    .rounded_md()
                    .bg(Self::settings_rgba(surface::settings_card()))
                    .child(
                        div()
                            .font_family(body.family)
                            .font_weight(FontWeight(f32::from(body.weight)))
                            .text_size(px(f32::from(body.size_px)))
                            .text_color(Self::settings_rgba(body.color))
                            .child(source.name.clone()),
                    )
                    .child(actions);
                if removal_armed
                    && let Some(question) = self.hub.settings_source_removal_question()
                    && question.source_id == source.source_id
                {
                    mails = mails.child(
                        v_flex().gap_1().child(row).child(
                            div()
                                .font_family(meta.family)
                                .font_weight(FontWeight(f32::from(meta.weight)))
                                .text_size(px(f32::from(meta.size_px)))
                                .text_color(Self::settings_rgba(meta.color))
                                .child(question.prompt),
                        ),
                    );
                } else {
                    mails = mails.child(row);
                }
            }
            card = card.child(mails);
        }
        if !detail.address_book_sources.is_empty() {
            let mut books = v_flex()
                .id("settings-account-address-book-sources")
                .gap_2()
                .child(
                    div()
                        .font_family(body.family)
                        .font_weight(FontWeight(f32::from(body.weight)))
                        .text_size(px(f32::from(body.size_px)))
                        .text_color(Self::settings_rgba(body.color))
                        .child(self.hub.settings_address_book_sources_heading(
                            detail.address_book_sources.len(),
                        )),
                );
            for (idx, source) in detail.address_book_sources.iter().enumerate() {
                let id_toggle = source.source_id.clone();
                let id_remove = source.source_id.clone();
                let next_enabled = !source.enabled;
                let removal_armed = source.removal_armed;
                let mut actions = h_flex().gap_2().child(self.settings_choice_button(
                    ("detail-ab-toggle", idx),
                    self.hub.settings_switch_label(source.enabled),
                    source.enabled,
                    move |this, _, _| {
                        let _ = this
                            .hub
                            .toggle_address_book_source(&id_toggle, next_enabled);
                    },
                    cx,
                ));
                if removal_armed {
                    actions =
                        actions
                            .child(self.settings_action_button(
                                ("detail-ab-disconnect", idx),
                                self.hub.settings_account_action_label(
                                    SettingsAccountAction::Disconnect,
                                ),
                                false,
                                filled_gold,
                                move |this, _, cx| {
                                    if let Err(err) = this.hub.commit_settings_source_removal() {
                                        this.onboarding_status = Some(onboarding_notice(
                                            this.hub.settings_delete_failed(&err.to_string()),
                                            false,
                                        ));
                                    }
                                    cx.notify();
                                },
                                cx,
                            ))
                            .child(self.settings_action_button(
                                ("detail-ab-cancel", idx),
                                self.hub.settings_account_action_label(
                                    SettingsAccountAction::CancelRemoval,
                                ),
                                false,
                                filled_gold,
                                move |this, _, cx| {
                                    this.hub.cancel_settings_source_removal();
                                    cx.notify();
                                },
                                cx,
                            ));
                } else if source.can_remove {
                    actions = actions.child(self.settings_action_button(
                        ("detail-ab-remove", idx),
                        self.hub.settings_remove_source(),
                        false,
                        filled_gold,
                        move |this, _, cx| {
                            let _ = this.hub.arm_settings_source_removal(&id_remove);
                            cx.notify();
                        },
                        cx,
                    ));
                }
                let row = h_flex()
                    .items_center()
                    .justify_between()
                    .p_2()
                    .rounded_md()
                    .bg(Self::settings_rgba(surface::settings_card()))
                    .child(
                        div()
                            .font_family(body.family)
                            .font_weight(FontWeight(f32::from(body.weight)))
                            .text_size(px(f32::from(body.size_px)))
                            .text_color(Self::settings_rgba(body.color))
                            .child(source.name.clone()),
                    )
                    .child(actions);
                if removal_armed
                    && let Some(question) = self.hub.settings_source_removal_question()
                    && question.source_id == source.source_id
                {
                    books = books.child(
                        v_flex().gap_1().child(row).child(
                            div()
                                .font_family(meta.family)
                                .font_weight(FontWeight(f32::from(meta.weight)))
                                .text_size(px(f32::from(meta.size_px)))
                                .text_color(Self::settings_rgba(meta.color))
                                .child(question.prompt),
                        ),
                    );
                } else {
                    books = books.child(row);
                }
            }
            card = card.child(books);
        }
        Some(card)
    }

    fn apply_interface_language(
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
    fn create_hub_backup_from_fields(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let name = self
            .hub_backup_name_input
            .read(cx)
            .value()
            .trim()
            .to_string();
        let passphrase = self
            .hub_backup_passphrase_input
            .read(cx)
            .value()
            .to_string();
        let again = self
            .hub_backup_passphrase_again_input
            .read(cx)
            .value()
            .to_string();
        match self.hub.create_hub_backup(&name, &passphrase, &again) {
            Ok(()) => {
                self.onboarding_status = None;
                self.hub_backup_passphrase_input
                    .update(cx, |input, cx| input.set_value(String::new(), window, cx));
                self.hub_backup_passphrase_again_input
                    .update(cx, |input, cx| input.set_value(String::new(), window, cx));
            }
            Err(err) => {
                self.onboarding_status = Some(onboarding_notice(
                    self.hub.visible_failure(&err.to_string()),
                    true,
                ));
            }
        }
    }

    fn delete_listed_hub_backup(&mut self, name: &str, _cx: &mut Context<Self>) {
        match self.hub.delete_hub_backup(name) {
            Ok(()) => self.onboarding_status = None,
            Err(err) => {
                self.onboarding_status = Some(onboarding_notice(
                    self.hub.visible_failure(&err.to_string()),
                    true,
                ));
            }
        }
    }

    fn save_listed_hub_backup(&mut self, name: &str, cx: &mut Context<Self>) {
        let path = self
            .hub_backup_path_input
            .read(cx)
            .value()
            .trim()
            .to_string();
        match self
            .hub
            .save_hub_backup_aside(name, std::path::Path::new(&path))
        {
            Ok(()) => self.onboarding_status = None,
            Err(err) => {
                self.onboarding_status = Some(onboarding_notice(
                    self.hub.visible_failure(&err.to_string()),
                    true,
                ));
            }
        }
    }

    fn import_listed_hub_backup(&mut self, name: &str, cx: &mut Context<Self>) {
        let passphrase = self
            .hub_backup_import_passphrase_input
            .read(cx)
            .value()
            .to_string();
        match self
            .hub
            .begin_hub_backup_import_from_list(name, &passphrase)
        {
            Ok(_) => self.onboarding_status = None,
            Err(err) => {
                self.onboarding_status = Some(onboarding_notice(
                    self.hub.visible_failure(&err.to_string()),
                    true,
                ));
            }
        }
    }

    fn import_hub_backup_file(&mut self, cx: &mut Context<Self>) {
        let path = self
            .hub_backup_path_input
            .read(cx)
            .value()
            .trim()
            .to_string();
        let passphrase = self
            .hub_backup_import_passphrase_input
            .read(cx)
            .value()
            .to_string();
        match self
            .hub
            .begin_hub_backup_import_from_file(std::path::Path::new(&path), &passphrase)
        {
            Ok(_) => self.onboarding_status = None,
            Err(err) => {
                self.onboarding_status = Some(onboarding_notice(
                    self.hub.visible_failure(&err.to_string()),
                    true,
                ));
            }
        }
    }

    fn confirm_hub_backup_replace(&mut self, _cx: &mut Context<Self>) {
        match self.hub.confirm_hub_backup_import() {
            Ok(()) => self.onboarding_status = None,
            Err(err) => {
                self.onboarding_status = Some(onboarding_notice(
                    self.hub.visible_failure(&err.to_string()),
                    true,
                ));
            }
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
    pub(crate) fn trigger_sync(&mut self, cx: &mut Context<Self>) {
        if self.sync_in_flight {
            return;
        }
        self.sync_in_flight = true;
        self.refresh_teams_graph_tokens();
        let config_snapshot: HubConfig = self.hub.config().clone();
        let now_secs = Utc::now().timestamp();

        cx.spawn(async move |this, cx| {
            let first = cx
                .background_executor()
                .spawn({
                    let config_snapshot = config_snapshot.clone();
                    async move {
                        let secrets = OsKeyringSecretStore;
                        let _ = &secrets as &dyn SecretStore;
                        fetch_all_enabled_sources(
                            &config_snapshot.calendar_sources,
                            &secrets,
                            now_secs,
                        )
                    }
                })
                .await;

            let renewed = this
                .update(cx, |view, _cx| {
                    view.hub
                        .renew_graph_tokens_after_outlook_lifetime_errors(&first.2)
                })
                .unwrap_or(0);

            let (events, synced, errors) = if renewed > 0 {
                cx.background_executor()
                    .spawn(async move {
                        let secrets = OsKeyringSecretStore;
                        let _ = &secrets as &dyn SecretStore;
                        fetch_all_enabled_sources(
                            &config_snapshot.calendar_sources,
                            &secrets,
                            now_secs,
                        )
                    })
                    .await
            } else {
                first
            };

            let _ = this.update(cx, |view, cx| {
                view.sync_in_flight = false;
                let _ = view
                    .hub
                    .apply_fetched_sync(events, synced, errors, now_secs);
                let mail_report = view.hub.sync_person_mail_now(now_secs);
                if !mail_report.errors.is_empty() {
                    let first = &mail_report.errors[0];
                    view.onboarding_status = Some(onboarding_notice(
                        view.hub
                            .settings_mail_sync_notice(&first.message, &first.source_name),
                        false,
                    ));
                }
                view.poll_and_notify_reminders(cx);
                cx.notify();
            });
        })
        .detach();
    }
    pub(crate) fn render_settings(&self, cx: &mut Context<Self>) -> impl IntoElement {
        let detail_scroll = surface::content_pane_scroll_ownership(
            surface::ContentPaneScrollRegion::SettingsDetail,
        );
        let area_nav_hidden = surface::shell_chrome_overflow_hidden(
            surface::ShellChromeScrollRegion::SettingsAreaNavigation,
        );
        let stage_header_hidden =
            surface::shell_chrome_overflow_hidden(surface::ShellChromeScrollRegion::StageHeader);
        let mode = self.onboarding_mode;
        let onboarding_form = self.hub.settings_onboarding_form();
        let required = onboarding_form.required_fields;
        let _ = self.hub.settings_onboarding_front_actions();
        let is_imap = mode == OnboardingMode::ImapMail;
        let is_carddav = mode == OnboardingMode::CardDavContacts;
        let is_matrix = mode == OnboardingMode::MatrixChat;
        let is_slack = mode == OnboardingMode::SlackChat;
        let is_talk = mode == OnboardingMode::TalkChat;
        let is_plugin = mode == OnboardingMode::ChatPlugin;
        let is_sip = mode == OnboardingMode::SipAccount;
        let is_google = mode == OnboardingMode::GoogleCalendar;
        let hint = onboarding_form.security_hint.clone();
        let commit_label = onboarding_form.primary_commit_label.clone();
        let show_catalog_pane = matches!(
            self.hub.settings_studio_pane_mode(),
            SettingsStudioPaneMode::AddProviderCatalog(_)
        );
        let catalog = self.hub.settings_onboarding_catalog();
        let back_label = self.hub.settings_back_to_account_label();

        let sources = self.hub.settings_mixed_calendar_rows();
        let work_default_sources = self
            .hub
            .settings_eligible_default_calendars(ContextKind::Work);
        let personal_default_sources = self
            .hub
            .settings_eligible_default_calendars(ContextKind::Personal);
        let work_default_id = self.hub.config().work_default_calendar_id.clone();
        let pers_default_id = self.hub.config().personal_default_calendar_id.clone();
        let work_qh = self.hub.config().work_quiet_hours.clone();
        let pers_qh = self.hub.config().personal_quiet_hours.clone();
        let babelfish_enabled = self.hub.babelfish_enabled();
        let teams_specs = self.hub.teams_session_specs();
        let hub_config = self.hub.config();
        let mut chat_account_rows: Vec<(String, String, bool, String, AccountId)> = Vec::new();
        for account in &hub_config.matrix_accounts {
            chat_account_rows.push((
                account.id.clone(),
                format!("Matrix · {}", account.name),
                account.enabled,
                "matrix".into(),
                account.account_id.clone(),
            ));
        }
        for account in &hub_config.slack_accounts {
            chat_account_rows.push((
                account.id.clone(),
                format!("Slack · {}", account.name),
                account.enabled,
                "slack".into(),
                account.account_id.clone(),
            ));
        }
        for account in &hub_config.talk_accounts {
            chat_account_rows.push((
                account.id.clone(),
                format!("Talk · {}", account.name),
                account.enabled,
                "talk".into(),
                account.account_id.clone(),
            ));
        }
        for account in &hub_config.plugin_accounts {
            chat_account_rows.push((
                account.id.clone(),
                format!("Plugin · {}", account.name),
                account.enabled,
                "plugin".into(),
                account.account_id.clone(),
            ));
        }

        let selected = self.hub.selected_settings_area();
        let fields = self.hub.settings_fields(selected);
        let show_connect = fields.contains(&SettingsField::AccountConnect) && show_catalog_pane;
        let show_remove = fields.contains(&SettingsField::AccountRemove);
        let show_jitsi = fields.contains(&SettingsField::JitsiBaseUrl);
        let show_quiet_hours = fields.contains(&SettingsField::WorkQuietHours)
            || fields.contains(&SettingsField::PersonalQuietHours);
        let show_default_calendars = fields.contains(&SettingsField::WorkDefaultCalendar)
            || fields.contains(&SettingsField::PersonalDefaultCalendar);
        let show_language = fields.contains(&SettingsField::InterfaceLanguage);
        let show_text_size = fields.contains(&SettingsField::HubTextSize);
        let show_call_devices = fields.contains(&SettingsField::HubCallMicrophone)
            || fields.contains(&SettingsField::HubCallSpeaker)
            || fields.contains(&SettingsField::HubCallCamera);
        let devices_flat =
            self.hub.settings_page_shape(SettingsArea::Devices) == SettingsPageShape::Flat;
        let show_notification_sound = fields.contains(&SettingsField::NotificationSound);
        let notifications_flat =
            self.hub.settings_page_shape(SettingsArea::Notifications) == SettingsPageShape::Flat;
        let show_startup = fields.contains(&SettingsField::StartAtLogin)
            || fields.contains(&SettingsField::LaunchSection);
        let startup_flat =
            self.hub.settings_page_shape(SettingsArea::Startup) == SettingsPageShape::Flat;
        let show_sync = fields.contains(&SettingsField::SyncInterval)
            || fields.contains(&SettingsField::TimeZone);
        let sync_flat = self.hub.settings_page_shape(SettingsArea::Sync) == SettingsPageShape::Flat;
        let show_hub = show_jitsi
            || show_quiet_hours
            || show_default_calendars
            || show_language
            || show_text_size;
        let show_babelfish = fields.contains(&SettingsField::BabelfishOptIn)
            || fields.contains(&SettingsField::BabelfishOllamaUrl)
            || fields.contains(&SettingsField::BabelfishModel)
            || fields.contains(&SettingsField::BabelfishTranslateDefault);
        let selected_name = self
            .hub
            .settings_areas()
            .into_iter()
            .find(|entry| entry.area == selected)
            .map(|entry| entry.name)
            .unwrap_or_default();
        let hub_backups = self.hub.hub_backups();
        let hub_backup_seal = self.hub.hub_backup_seal_label();
        let hub_backup_delete = self.hub.hub_backup_delete_label();
        let hub_backup_save = self.hub.hub_backup_save_aside_label();
        let hub_backup_import = self.hub.hub_backup_import_label();
        let hub_backup_restore = self.hub.hub_backup_restore_label();
        let hub_backup_studio = self.hub.settings_hub_backup_studio_cards();
        let identified = self.hub.selected_settings_field();
        let search_hits = self.hub.settings_search_hits();
        let search_empty = self.hub.settings_search_empty_result();
        let filled_gold = std::cell::Cell::new(false);
        let obsidian = surface::settings_obsidian_surface();
        let mut areas = v_flex()
            .id("settings-area-navigation")
            .w(px(224.))
            .flex_none()
            .min_h_0()
            .h_full()
            .gap_2()
            .p(px(14.))
            .when(area_nav_hidden, |col| col.overflow_hidden())
            .bg(Self::settings_rgba(obsidian.nav_panel_bg))
            .border_r_1()
            .border_color(Self::settings_rgba(obsidian.border_subtle))
            .child(
                div()
                    .w_full()
                    .px(px(9.))
                    .py(px(5.))
                    .rounded(px(6.))
                    .bg(Self::settings_rgba(
                        surface::ObsidianElevation::Input.color(),
                    ))
                    .border_1()
                    .border_color(Self::settings_rgba(obsidian.border_subtle))
                    .child(Input::new(&self.settings_search_input).appearance(false)),
            );
        if let Some(message) = search_empty {
            areas = areas.child(
                div()
                    .id("settings-search-empty")
                    .font_family(surface::settings_meta().family)
                    .font_weight(FontWeight(f32::from(surface::settings_meta().weight)))
                    .text_size(px(f32::from(self.step_size(surface::ShellStep::Meta))))
                    .text_color(Self::settings_rgba(surface::settings_meta().color))
                    .child(message),
            );
        }
        for (index, hit) in search_hits.into_iter().enumerate() {
            let area = hit.area;
            let field = hit.field;
            areas = areas.child(self.settings_action_button(
                ("settings-search-hit", index),
                hit.label,
                false,
                &filled_gold,
                move |this, _, _| {
                    this.hub.choose_settings_search_hit(area, field);
                    if area == SettingsArea::Devices {
                        let _ = this.hub.open_devices_page();
                    }
                },
                cx,
            ));
        }
        for entry in self.hub.settings_areas() {
            let area = entry.area;
            areas = areas.child(self.render_settings_area_entry(
                entry,
                area == selected,
                move |this, _, _| {
                    if area == SettingsArea::Devices {
                        let _ = this.hub.open_devices_page();
                    } else {
                        this.hub.select_settings_area(area);
                    }
                },
                cx,
            ));
        }

        h_flex()
            .flex_1()
            .min_h_0()
            .h_full()
            .min_w_0()
            .items_stretch()
            .child(areas)
            .child(
            v_flex()
            .id("settings-stage")
            .flex_1()
            .min_h_0()
            .min_w_0()
            .h_full()
            .child(
                h_flex()
                    .id("settings-stage-header")
                    .when(stage_header_hidden, |row| row.overflow_hidden())
                    .h(px(50.))
                    .flex_none()
                    .items_center()
                    .justify_between()
                    .gap_4()
                    .px(px(20.))
                    .border_b_1()
                    .border_color(Self::settings_rgba(obsidian.border_subtle))
                    .child(self.settings_page_header(selected_name))
                    .when(selected == SettingsArea::Accounts, |row| {
                        row.child(self.settings_choice_button(
                            "settings-open-provider-catalog",
                            self.hub.settings_connect_account_or_service(),
                            matches!(
                                self.hub.settings_studio_pane_mode(),
                                SettingsStudioPaneMode::AddProviderCatalog(_)
                            ),
                            |this, _, cx| {
                                this.hub.open_settings_provider_catalog();
                                cx.notify();
                            },
                            cx,
                        ))
                    }),
            )
            .child(
            h_flex()
            .id("settings-master-detail-split")
            .flex_1()
            .min_h_0()
            .min_w_0()
            .h_full()
            .items_stretch()
            .when(selected == SettingsArea::Accounts, |row| {
                row.child(self.render_settings_account_master(cx))
            })
            .child(
            v_flex()
            .id("settings-detail-column")
            .flex_1()
            .min_h_0()
            .min_w_0()
            .h_full()
            .child(
            v_flex()
            .id("settings-detail-scroll")
            .flex_1()
            .min_h_0()
            .when(surface::vertical_scrollbar_owned(detail_scroll), |el| {
                el.overflow_y_scroll()
            })
            .gap_4()
            .px(px(28.))
            .py(px(24.))
            .max_w(px(820.))
            .when(selected == SettingsArea::Accounts, |column| {
                if let Some(detail) = self.render_settings_account_detail(&filled_gold, cx) {
                    column.child(detail)
                } else {
                    column
                }
            })
            .when(selected == SettingsArea::HubBackup, |column| {
                let pending = self.hub.hub_backup_accounts_that_will_disappear();
                let backup_create_commits = pending.is_none();
                let _ = surface::settings_hub_backup_studio_actions();
                let seal = hub_backup_studio
                    .first()
                    .cloned()
                    .unwrap_or(SettingsStudioCard {
                        title: String::new(),
                        subtitle: None,
                        fields: Vec::new(),
                    });
                let list = hub_backup_studio.get(1).cloned().unwrap_or(SettingsStudioCard {
                    title: String::new(),
                    subtitle: None,
                    fields: Vec::new(),
                });
                column
                    .child(
                        v_flex()
                            .p_4()
                            .rounded_lg()
                            .bg(Self::settings_rgba(surface::settings_card()))
                            .border_1()
                            .border_color(Self::settings_rgba(
    surface::settings_obsidian_surface().border_default,
))
                            .gap_3()
                            .child(
                                div()
                                    .font_family(surface::settings_body().family)
                                    .font_weight(FontWeight(f32::from(
                                        surface::settings_body().weight,
                                    )))
                                    .text_size(px(f32::from(self.step_size(surface::ShellStep::Body))))
                                    .text_color(Self::settings_rgba(surface::settings_body().color))
                                    .child(seal.title),
                            )
                            .when_some(seal.subtitle, |card, subtitle| {
                                card.child(
                                    div()
                                        .font_family(surface::settings_meta().family)
                                        .font_weight(FontWeight(f32::from(
                                            surface::settings_meta().weight,
                                        )))
                                        .text_size(px(f32::from(self.step_size(surface::ShellStep::Meta))))
                                        .text_color(Self::settings_rgba(
                                            surface::settings_meta().color,
                                        ))
                                        .child(subtitle),
                                )
                            })
                            .child(
                                v_flex()
                                    .gap_3()
                                    .child(
                                        v_flex()
                                            .gap_1()
                                            .child(
                                                div()
                                                    .when(
                                                        identified
                                                            == Some(SettingsField::HubBackupName),
                                                        Self::tint_identified,
                                                    )
                                                    .id("settings-field-hub-backup-name")
                                                    .child(self.hub.settings_field_label(
                                                        SettingsField::HubBackupName,
                                                    )),
                                            )
                                            .child(Input::new(&self.hub_backup_name_input)),
                                    )
                                    .child(
                                        h_flex()
                                            .gap_3()
                                            .child(
                                                v_flex()
                                                    .flex_1()
                                                    .gap_1()
                                                    .child(
                                                        div()
                                                            .when(
                                                                identified
                                                                    == Some(
                                                                        SettingsField::HubBackupPassphrase,
                                                                    ),
                                                                Self::tint_identified,
                                                            )
                                                            .id("settings-field-hub-backup-passphrase")
                                                            .child(self.hub.settings_field_label(
                                                                SettingsField::HubBackupPassphrase,
                                                            )),
                                                    )
                                                    .child(
                                                        Input::new(
                                                            &self.hub_backup_passphrase_input,
                                                        )
                                                        .mask_toggle(),
                                                    ),
                                            )
                                            .child(
                                                v_flex()
                                                    .flex_1()
                                                    .gap_1()
                                                    .child(
                                                        div()
                                                            .when(
                                                                identified
                                                                    == Some(
                                                                        SettingsField::HubBackupPassphraseAgain,
                                                                    ),
                                                                Self::tint_identified,
                                                            )
                                                            .id(
                                                                "settings-field-hub-backup-passphrase-again",
                                                            )
                                                            .child(self.hub.settings_field_label(
                                                                SettingsField::HubBackupPassphraseAgain,
                                                            )),
                                                    )
                                                    .child(
                                                        Input::new(
                                                            &self.hub_backup_passphrase_again_input,
                                                        )
                                                        .mask_toggle(),
                                                    ),
                                            ),
                                    ),
                            )
                            .child(
                                h_flex().justify_end().child(self.settings_action_button(
                                    "hub-backup-create",
                                    hub_backup_seal,
                                    backup_create_commits,
                                    &filled_gold,
                                    |this, window, cx| {
                                        this.create_hub_backup_from_fields(window, cx)
                                    },
                                    cx,
                                )),
                            ),
                    )
                    .child(
                        v_flex()
                            .p_4()
                            .rounded_lg()
                            .bg(Self::settings_rgba(surface::settings_card()))
                            .border_1()
                            .border_color(Self::settings_rgba(
    surface::settings_obsidian_surface().border_default,
))
                            .gap_3()
                            .child(
                                h_flex()
                                    .items_center()
                                    .justify_between()
                                    .child(
                                        div()
                                            .font_family(surface::settings_body().family)
                                            .font_weight(FontWeight(f32::from(
                                                surface::settings_body().weight,
                                            )))
                                            .text_size(px(f32::from(
                                                self.step_size(surface::ShellStep::Body),
                                            )))
                                            .text_color(Self::settings_rgba(
                                                surface::settings_body().color,
                                            ))
                                            .child(list.title),
                                    )
                                    .child(self.settings_action_button(
                                        "hub-backup-import-file",
                                        hub_backup_import,
                                        false,
                                        &filled_gold,
                                        |this, _, cx| this.import_hub_backup_file(cx),
                                        cx,
                                    )),
                            )
                            .child(
                                h_flex()
                                    .gap_3()
                                    .child(
                                        v_flex()
                                            .flex_1()
                                            .gap_1()
                                            .child(
                                                div()
                                                    .when(
                                                        identified
                                                            == Some(SettingsField::HubBackupPath),
                                                        Self::tint_identified,
                                                    )
                                                    .id("settings-field-hub-backup-path")
                                                    .child(self.hub.settings_field_label(
                                                        SettingsField::HubBackupPath,
                                                    )),
                                            )
                                            .child(Input::new(&self.hub_backup_path_input)),
                                    )
                                    .child(
                                        v_flex()
                                            .flex_1()
                                            .gap_1()
                                            .child(
                                                div()
                                                    .when(
                                                        identified
                                                            == Some(
                                                                SettingsField::HubBackupPassphrase,
                                                            ),
                                                        Self::tint_identified,
                                                    )
                                                    .id("settings-field-hub-backup-import-passphrase")
                                                    .child(self.hub.settings_field_label(
                                                        SettingsField::HubBackupPassphrase,
                                                    )),
                                            )
                                            .child(
                                                Input::new(&self.hub_backup_import_passphrase_input)
                                                    .mask_toggle(),
                                            ),
                                    ),
                            )
                            .children(hub_backups.into_iter().enumerate().map(|(index, name)| {
                                let delete_name = name.clone();
                                let save_name = name.clone();
                                let restore_name = name.clone();
                                h_flex()
                                    .gap_2()
                                    .items_center()
                                    .child(
                                        div()
                                            .flex_1()
                                            .font_family(surface::settings_body().family)
                                            .font_weight(FontWeight(f32::from(
                                                surface::settings_body().weight,
                                            )))
                                            .text_size(px(f32::from(
                                                self.step_size(surface::ShellStep::Body),
                                            )))
                                            .text_color(Self::settings_rgba(
                                                surface::settings_body().color,
                                            ))
                                            .child(name),
                                    )
                                    .child(self.settings_action_button(
                                        ("hub-backup-import", index),
                                        hub_backup_restore,
                                        false,
                                        &filled_gold,
                                        move |this, _, cx| {
                                            this.import_listed_hub_backup(&restore_name, cx)
                                        },
                                        cx,
                                    ))
                                    .child(self.settings_action_button(
                                        ("hub-backup-save", index),
                                        hub_backup_save,
                                        false,
                                        &filled_gold,
                                        move |this, _, cx| {
                                            this.save_listed_hub_backup(&save_name, cx)
                                        },
                                        cx,
                                    ))
                                    .child(self.settings_action_button(
                                        ("hub-backup-delete", index),
                                        hub_backup_delete,
                                        false,
                                        &filled_gold,
                                        move |this, _, cx| {
                                            this.delete_listed_hub_backup(&delete_name, cx)
                                        },
                                        cx,
                                    ))
                            })),
                    )
                    .when_some(pending, |column, names| {
                        column
                            .child(self.settings_status_line(
                                self.hub.hub_backup_replace_warning(&names),
                                surface::SettingsStatus::Warning,
                            ))
                            .child(self.settings_action_button(
                                "hub-backup-confirm",
                                self.hub.settings_field_label(SettingsField::HubBackupConfirm),
                                true,
                                &filled_gold,
                                |this, _, cx| this.confirm_hub_backup_replace(cx),
                                cx,
                            ))
                            .child(self.settings_action_button(
                                "hub-backup-cancel",
                                self.hub.settings_field_label(SettingsField::HubBackupCancel),
                                false,
                                &filled_gold,
                                |this, _, cx| {
                                    this.hub.cancel_hub_backup_import();
                                    this.onboarding_status = None;
                                    cx.notify();
                                },
                                cx,
                            ))
                    })
            })
            .when(show_connect, |column| {
                column.child(
                v_flex()
                    .p_4()
                    .rounded_lg()
                    .bg(Self::settings_rgba(surface::settings_card()))
                    .border_1()
                    .border_color(Self::settings_rgba(
    surface::settings_obsidian_surface().border_default,
))
                    .gap_3()
                    .child(
                        div()
                            .when(identified == Some(SettingsField::AccountConnect), Self::tint_identified).id("settings-field-account-connect")
                            .font_family(surface::settings_body().family).font_weight(FontWeight(f32::from(surface::settings_body().weight))).text_size(px(f32::from(self.step_size(surface::ShellStep::Body)))).text_color(Self::settings_rgba(surface::settings_body().color))
                            .child(self.hub.settings_field_label(SettingsField::AccountConnect)),
                    )
                    .when_some(back_label, |el, label| {
                        el.child(self.settings_choice_button(
                            "settings-back-to-account",
                            label,
                            false,
                            |this, _, cx| {
                                this.hub.back_to_settings_account();
                                cx.notify();
                            },
                            cx,
                        ))
                    })
                    .child(
                        h_flex()
                            .gap_2()
                            .flex_wrap()
                            .children(catalog.into_iter().enumerate().map(|(idx, entry)| {
                                let kind = entry.kind;
                                let selected = onboarding_kind_from_mode(mode) == kind;
                                let title = entry.title.clone();
                                let id = SharedString::from(format!("preset-catalog-{idx}"));
                                self.settings_choice_button(
                                    id,
                                    title,
                                    selected,
                                    move |this, window, cx| {
                                        this.select_onboarding_mode(
                                            onboarding_mode_from_kind(kind),
                                            window,
                                            cx,
                                        )
                                    },
                                    cx,
                                )
                            })),
                    )
                    .child(div().font_family(surface::settings_meta().family).font_weight(FontWeight(f32::from(surface::settings_meta().weight))).text_size(px(f32::from(self.step_size(surface::ShellStep::Meta)))).text_color(Self::settings_rgba(surface::settings_meta().color)).child(hint))
                    .when(required.name, |el| {
                        el.child(
                            v_flex()
                                .gap_1()
                                .child(
                                    div()
                                        .font_family(surface::settings_meta().family).font_weight(FontWeight(f32::from(surface::settings_meta().weight))).text_size(px(f32::from(self.step_size(surface::ShellStep::Meta)))).text_color(Self::settings_rgba(surface::settings_meta().color))
                                        .child(if is_matrix {
                                            self.hub.settings_matrix_device_label()
                                        } else if is_slack {
                                            self.hub.settings_team_name_label()
                                        } else if is_talk || is_plugin {
                                            self.hub.settings_display_name_label()
                                        } else {
                                            self.hub.settings_name_label()
                                        }),
                                )
                                .child(Input::new(&self.name_input)),
                        )
                    })
                    .when(required.url, |el| {
                        el.child(
                            v_flex()
                                .gap_1()
                                .child(
                                    div()
                                        .font_family(surface::settings_meta().family).font_weight(FontWeight(f32::from(surface::settings_meta().weight))).text_size(px(f32::from(self.step_size(surface::ShellStep::Meta)))).text_color(Self::settings_rgba(surface::settings_meta().color))
                                        .child(if is_imap {
                                            self.hub.settings_imap_host_label()
                                        } else if is_carddav {
                                            self.hub.settings_carddav_url_label()
                                        } else if is_matrix {
                                            self.hub.settings_matrix_url_label()
                                        } else if is_slack {
                                            self.hub.settings_slack_team_label()
                                        } else if is_talk {
                                            self.hub.settings_talk_url_label()
                                        } else if is_plugin {
                                            self.hub.settings_plugin_command_label()
                                        } else if is_sip {
                                            self.hub.settings_sip_registrar_label()
                                        } else {
                                            self.hub.settings_server_url_label()
                                        }),
                                )
                                .child(Input::new(&self.url_input)),
                        )
                    })
                    .when(required.username, |el| {
                        el.child(
                            v_flex()
                                .gap_1()
                                .child(div().font_family(surface::settings_meta().family).font_weight(FontWeight(f32::from(surface::settings_meta().weight))).text_size(px(f32::from(self.step_size(surface::ShellStep::Meta)))).text_color(Self::settings_rgba(surface::settings_meta().color)).child(
                                    if is_google {
                                        self.hub.settings_google_client_label()
                                    } else if is_imap {
                                        self.hub.settings_imap_user_label()
                                    } else if is_carddav {
                                        self.hub.settings_carddav_user_label()
                                    } else if is_matrix {
                                        self.hub.settings_matrix_user_label()
                                    } else if is_slack {
                                        self.hub.settings_slack_user_label()
                                    } else if is_talk {
                                        self.hub.settings_talk_user_label()
                                    } else if is_plugin {
                                        self.hub.settings_plugin_args_label()
                                    } else if is_sip {
                                        self.hub.settings_sip_user_label()
                                    } else {
                                        self.hub.settings_username_label()
                                    },
                                ))
                                .child(Input::new(&self.username_input)),
                        )
                        .when(required.secret, |el| {
                            el.child(
                                v_flex()
                                    .gap_1()
                                    .child(div().font_family(surface::settings_meta().family).font_weight(FontWeight(f32::from(surface::settings_meta().weight))).text_size(px(f32::from(self.step_size(surface::ShellStep::Meta)))).text_color(Self::settings_rgba(surface::settings_meta().color)).child(
                                        if is_google {
                                            self.hub.settings_google_secret_label()
                                        } else if is_imap {
                                            self.hub.settings_imap_secret_label()
                                        } else if is_carddav {
                                            self.hub.settings_carddav_secret_label()
                                        } else if is_matrix {
                                            self.hub.settings_matrix_secret_label()
                                        } else if is_slack {
                                            self.hub.settings_slack_secret_label()
                                        } else if is_talk {
                                            self.hub.settings_talk_secret_label()
                                        } else if is_sip {
                                            self.hub.settings_sip_secret_label()
                                        } else {
                                            self.hub.settings_secret_label()
                                        },
                                    ))
                                    .child(Input::new(&self.password_input).mask_toggle()),
                            )
                        })
                    })
                    .child(
                        h_flex()
                            .items_center()
                            .justify_between()
                            .child(
                                h_flex()
                                    .gap_2()
                                    .child(self.settings_choice_button(
                                        "onb-ctx-work",
                                        self.hub.context_choice_label(ContextKind::Work),
                                        self.onboarding_context == ContextKind::Work,
                                        |this, _, _| this.onboarding_context = ContextKind::Work,
                                        cx,
                                    ))
                                    .child(self.settings_choice_button(
                                        "onb-ctx-pers",
                                        self.hub.context_choice_label(ContextKind::Personal),
                                        self.onboarding_context == ContextKind::Personal,
                                        |this, _, _| {
                                            this.onboarding_context = ContextKind::Personal
                                        },
                                        cx,
                                    )),
                            )
                            .child(h_flex().gap_2().children(
                                COLOR_SWATCHES.iter().enumerate().map(|(idx, hex)| {
                                    let selected = self.onboarding_color == *hex;
                                    let color_u32 = parse_hex_color(hex);
                                    div()
                                        .id(("swatch", idx))
                                        .w(px(22.))
                                        .h(px(22.))
                                        .rounded_full()
                                        .bg(rgb(color_u32))
                                        .border_2()
                                        .border_color(Self::settings_rgba(if selected {
                                            surface::settings_body().color
                                        } else {
                                            surface::settings_obsidian_surface().border_default
                                        }))
                                        .cursor_pointer()
                                        .on_click(cx.listener(move |this, _, _, cx| {
                                            this.onboarding_color = hex;
                                            cx.notify();
                                        }))
                                }),
                            )),
                    )
                    .child(
                        h_flex()
                            .items_center()
                            .gap_3()
                            .child(self.settings_action_button(
                                "onb-submit",
                                commit_label.clone(),
                                true, &filled_gold,
                                |this, window, cx| this.submit_onboarding(window, cx),
                                cx,
                            ))
                            .when_some(self.onboarding_status.clone(), |el, status| {
                                el.child(self.settings_notice(status))
                            }),
                    ),
                )
            })
            .when(show_remove && !chat_account_rows.is_empty(), |el| {
                el.child(
                    v_flex()
                        .p_4()
                        .rounded_lg()
                        .bg(Self::settings_rgba(surface::settings_card()))
                        .border_1()
                        .border_color(Self::settings_rgba(
    surface::settings_obsidian_surface().border_default,
))
                        .gap_2()
                        .child(
                            div()
                                .font_family(surface::settings_body().family).font_weight(FontWeight(f32::from(surface::settings_body().weight))).text_size(px(f32::from(self.step_size(surface::ShellStep::Body)))).text_color(Self::settings_rgba(surface::settings_body().color))
                                .child(self.hub.settings_connected_chats()),
                        )
                        .children(chat_account_rows.into_iter().enumerate().map(
                            |(idx, (config_id, label, enabled, kind, account_id))| {
                                let id_toggle = config_id.clone();
                                let kind_toggle = kind.clone();
                                let next_enabled = !enabled;
                                let delete_id = account_id.clone();
                                h_flex()
                                    .items_center()
                                    .justify_between()
                                    .p_2()
                                    .rounded_md()
                                    .bg(Self::settings_rgba(surface::settings_card()))
                                    .child(div().font_family(surface::settings_body().family).font_weight(FontWeight(f32::from(surface::settings_body().weight))).text_size(px(f32::from(self.step_size(surface::ShellStep::Body)))).text_color(Self::settings_rgba(surface::settings_body().color)).child(label))
                                    .child(
                                        h_flex()
                                            .gap_2()
                                            .child(self.settings_choice_button(
                                                ("chat-toggle", idx),
                                                self.hub.settings_switch_label(enabled),
                                                enabled,
                                                move |this, _, cx| {
                                                    let result = match kind_toggle.as_str() {
                                                        "matrix" => this
                                                            .hub
                                                            .set_matrix_account_enabled(
                                                                &id_toggle,
                                                                next_enabled,
                                                            ),
                                                        "slack" => this
                                                            .hub
                                                            .set_slack_account_enabled(
                                                                &id_toggle,
                                                                next_enabled,
                                                            ),
                                                        "talk" => this
                                                            .hub
                                                            .set_talk_account_enabled(
                                                                &id_toggle,
                                                                next_enabled,
                                                            ),
                                                        "plugin" => this
                                                            .hub
                                                            .set_plugin_account_enabled(
                                                                &id_toggle,
                                                                next_enabled,
                                                            ),
                                                        _ => Ok(()),
                                                    };
                                                    if let Err(err) = result {
                                                        this.onboarding_status = Some(onboarding_notice(
                                                            this.hub.settings_toggle_failed(&err.to_string()),
                                                            false,
                                                        ));
                                                    } else {
                                                        this.trigger_sync(cx);
                                                    }
                                                    cx.notify();
                                                },
                                                cx,
                                            ))
                                            .child(self.settings_action_button(
                                                ("chat-delete", idx),
                                                self.hub.settings_delete_account(),
                                                false, &filled_gold,
                                                move |this, _, cx| {
                                                    match this.hub.remove_account(&delete_id) {
                                                        Ok(()) => {
                                                            this.onboarding_status =
                                                                Some(onboarding_notice(this.hub.settings_chat_account_deleted(), false));
                                                        }
                                                        Err(err) => {
                                                            this.onboarding_status = Some(onboarding_notice(this.hub.settings_delete_failed(&err.to_string()), false));
                                                        }
                                                    }
                                                    cx.notify();
                                                },
                                                cx,
                                            )),
                                    )
                            },
                        )),
                )
            })
            .when(show_remove, |el| {
                el.child(
                v_flex()
                    .p_4()
                    .rounded_lg()
                    .bg(Self::settings_rgba(surface::settings_card()))
                    .border_1()
                    .border_color(Self::settings_rgba(
    surface::settings_obsidian_surface().border_default,
))
                    .gap_2()
                    .child(
                        div()
                            .when(identified == Some(SettingsField::AccountRemove), Self::tint_identified).id("settings-field-account-remove")
                            .font_family(surface::settings_body().family).font_weight(FontWeight(f32::from(surface::settings_body().weight))).text_size(px(f32::from(self.step_size(surface::ShellStep::Body)))).text_color(Self::settings_rgba(surface::settings_body().color))
                            .child(self.hub.settings_field_label(SettingsField::AccountRemove)),
                    )
                    .when(sources.is_empty(), |el| {
                        el.child(
                            div()
                                .font_family(surface::settings_meta().family).font_weight(FontWeight(f32::from(surface::settings_meta().weight))).text_size(px(f32::from(self.step_size(surface::ShellStep::Meta)))).text_color(Self::settings_rgba(surface::settings_meta().color))
                                .child(self.hub.settings_empty_sources()),
                        )
                    })
                    .children(sources.into_iter().enumerate().map(|(idx, src)| {
                        let id_toggle = src.source_id.clone();
                        let id_color = src.source_id.clone();
                        let source_id = src.source_id.clone();
                        let next_enabled = !src.enabled;
                        let dot_color = parse_hex_color(&src.color_hex);
                        let next_color = next_swatch(&src.color_hex);
                        let access_badge = src.access_label.clone();
                        let armed_question = self
                            .hub
                            .settings_source_removal_question()
                            .filter(|q| q.source_id == src.source_id);
                        let armed = src.removal_armed;
                        let mut actions = h_flex().gap_2().child(self.settings_choice_button(
                            ("src-toggle", idx),
                            self.hub.settings_switch_label(src.enabled),
                            src.enabled,
                            move |this, _, _| {
                                let _ = this
                                    .hub
                                    .toggle_calendar_source(&id_toggle, next_enabled);
                            },
                            cx,
                        ));
                        if armed {
                            actions = actions
                                .child(self.settings_action_button(
                                    ("src-disconnect", idx),
                                    self.hub.settings_account_action_label(
                                        SettingsAccountAction::Disconnect,
                                    ),
                                    false,
                                    &filled_gold,
                                    move |this, _, cx| {
                                        if let Err(err) = this.hub.commit_settings_source_removal()
                                        {
                                            this.onboarding_status = Some(onboarding_notice(
                                                this.hub.settings_delete_failed(&err.to_string()),
                                                false,
                                            ));
                                        }
                                        cx.notify();
                                    },
                                    cx,
                                ))
                                .child(self.settings_action_button(
                                    ("src-cancel", idx),
                                    self.hub.settings_account_action_label(
                                        SettingsAccountAction::CancelRemoval,
                                    ),
                                    false,
                                    &filled_gold,
                                    move |this, _, cx| {
                                        this.hub.cancel_settings_source_removal();
                                        cx.notify();
                                    },
                                    cx,
                                ));
                        } else {
                            actions = actions.child(self.settings_action_button(
                                ("src-delete", idx),
                                self.hub.settings_remove_source(),
                                false,
                                &filled_gold,
                                move |this, _, cx| {
                                    let _ = this.hub.arm_settings_source_removal(&source_id);
                                    cx.notify();
                                },
                                cx,
                            ));
                        }
                        let row = h_flex()
                            .items_center()
                            .justify_between()
                            .p_2()
                            .rounded_md()
                            .bg(Self::settings_rgba(surface::settings_card()))
                            .child(
                                h_flex()
                                    .items_center()
                                    .gap_2()
                                    .child(
                                        div()
                                            .id(("src-color", idx))
                                            .w(px(12.))
                                            .h(px(12.))
                                            .rounded_full()
                                            .bg(rgb(dot_color))
                                            .cursor_pointer()
                                            .on_click(cx.listener(move |this, _, _, cx| {
                                                let _ = this
                                                    .hub
                                                    .set_source_color(&id_color, next_color);
                                                cx.notify();
                                            })),
                                    )
                                    .child(
                                        v_flex()
                                            .gap_0()
                                            .child(
                                                div()
                                                    .font_family(surface::settings_body().family)
                                                    .font_weight(FontWeight(f32::from(
                                                        surface::settings_body().weight,
                                                    )))
                                                    .text_size(px(f32::from(
                                                        self.step_size(surface::ShellStep::Body),
                                                    )))
                                                    .text_color(Self::settings_rgba(
                                                        surface::settings_body().color,
                                                    ))
                                                    .child(src.name.clone()),
                                            )
                                            .child(
                                                div()
                                                    .font_family(surface::settings_meta().family)
                                                    .font_weight(FontWeight(f32::from(
                                                        surface::settings_meta().weight,
                                                    )))
                                                    .text_size(px(f32::from(
                                                        self.step_size(surface::ShellStep::Meta),
                                                    )))
                                                    .text_color(Self::settings_rgba(
                                                        surface::settings_meta().color,
                                                    ))
                                                    .child(src.account_label.clone()),
                                            ),
                                    )
                                    .child(
                                        div()
                                            .font_family(surface::settings_meta().family).font_weight(FontWeight(f32::from(surface::settings_meta().weight))).text_size(px(f32::from(self.step_size(surface::ShellStep::Meta)))).text_color(Self::settings_rgba(surface::settings_meta().color))
                                            .child(access_badge),
                                    ),
                            )
                            .child(actions);
                        if let Some(question) = armed_question {
                            v_flex()
                                .gap_1()
                                .child(row)
                                .child(
                                    div()
                                        .font_family(surface::settings_meta().family)
                                        .font_weight(FontWeight(f32::from(
                                            surface::settings_meta().weight,
                                        )))
                                        .text_size(px(f32::from(self.step_size(surface::ShellStep::Meta))))
                                        .text_color(Self::settings_rgba(
                                            surface::settings_meta().color,
                                        ))
                                        .child(question.prompt),
                                )
                                .into_any_element()
                        } else {
                            row.into_any_element()
                        }
                    })),
                )
            })
            .when(show_remove && !teams_specs.is_empty(), |el| {
                el.child(
                    v_flex()
                        .p_4()
                        .rounded_lg()
                        .bg(Self::settings_rgba(surface::settings_card()))
                        .border_1()
                        .border_color(Self::settings_rgba(
    surface::settings_obsidian_surface().border_default,
))
                        .gap_2()
                        .child(
                            div()
                                .font_family(surface::settings_body().family).font_weight(FontWeight(f32::from(surface::settings_body().weight))).text_size(px(f32::from(self.step_size(surface::ShellStep::Body)))).text_color(Self::settings_rgba(surface::settings_body().color))
                                .child(self.hub.settings_teams_sessions_heading()),
                        )
                        .children(teams_specs.into_iter().enumerate().map(|(idx, spec)| {
                            let spec_vis = spec.clone();
                            let spec_head = spec.clone();
                            let probe_id = spec.account_id.clone();
                            let delete_id = spec.account_id.clone();
                            let stop_id = spec.account_id.clone();
                            let active_mode = self.hub.teams_runtime().launch_mode(&spec.account_id);
                            let mode_txt = match active_mode {
                                Some(TeamsLaunchMode::Visible) => {
                                    self.hub.settings_teams_active_with_window().to_string()
                                }
                                Some(TeamsLaunchMode::Headless) => {
                                    self.hub.settings_teams_active_without_window().to_string()
                                }
                                None => self
                                    .hub
                                    .teams_start_status(&spec.account_id)
                                    .unwrap_or_else(|| self.hub.settings_teams_inactive().into()),
                            };
                            h_flex()
                                .items_center()
                                .justify_between()
                                .p_2()
                                .rounded_md()
                                .bg(Self::settings_rgba(surface::settings_card()))
                                .child(
                                    v_flex()
                                        .gap_1()
                                        .child(
                                            div().font_family(surface::settings_body().family).font_weight(FontWeight(f32::from(surface::settings_body().weight))).text_size(px(f32::from(self.step_size(surface::ShellStep::Body)))).text_color(Self::settings_rgba(surface::settings_body().color)).child(format!(
                                                "{} · {mode_txt}",
                                                spec.account_id.0
                                            )),
                                        )
                                        .child(div().font_family(surface::settings_meta().family).font_weight(FontWeight(f32::from(surface::settings_meta().weight))).text_size(px(f32::from(self.step_size(surface::ShellStep::Meta)))).text_color(Self::settings_rgba(surface::settings_meta().color)).child(
                                            self.hub.settings_teams_profile_line(
                                                &spec.partition_name,
                                                spec.entry_url(),
                                            ),
                                        )),
                                )
                                .child(
                                    h_flex()
                                        .gap_2()
                                        .child(self.settings_action_button(
                                            ("teams-vis", idx),
                                            self.hub.settings_teams_open_window(),
                                            true, &filled_gold,
                                            move |this, _, cx| {
                                                let account_id = spec_vis.account_id.clone();
                                                this.hub.open_teams_window_from_settings(&account_id);
                                                this.refresh_teams_graph_tokens();
                                                this.onboarding_status = Some(onboarding_notice(match this
                                                    .hub
                                                    .teams_runtime()
                                                    .launch_mode(&account_id)
                                                {
                                                    Some(TeamsLaunchMode::Visible) => {
                                                        "Teams-Session sichtbar."
                                                    }
                                                    _ => "Teams-Fenster konnte nicht geöffnet werden.",
                                                }, false));
                                                cx.notify();
                                            },
                                            cx,
                                        ))
                                        .child(self.settings_action_button(
                                            ("teams-stop", idx),
                                            "Stop",
                                            false, &filled_gold,
                                            move |this, _, cx| {
                                                this.hub.stop_teams_account(&stop_id);
                                                this.onboarding_status =
                                                    Some(onboarding_notice("Teams-Session gestoppt.", false));
                                                cx.notify();
                                            },
                                            cx,
                                        ))
                                        .child(self.settings_action_button(
                                            ("teams-head", idx),
                                            self.hub.settings_teams_without_window(),
                                            false, &filled_gold,
                                            move |this, _, _| {
                                                this.launch_teams_session(
                                                    &spec_head,
                                                    TeamsLaunchMode::Headless,
                                                );
                                            },
                                            cx,
                                        ))
                                        .child(self.settings_action_button(
                                            ("teams-probe", idx),
                                            self.hub.settings_teams_check_session(),
                                            false, &filled_gold,
                                            move |this, _, _| {
                                                this.probe_teams_account_session(&probe_id);
                                            },
                                            cx,
                                        ))
                                        .child(self.settings_action_button(
                                            ("teams-delete", idx),
                                            self.hub.settings_delete_account(),
                                            false, &filled_gold,
                                            move |this, _, cx| {
                                                this.hub.stop_teams_account(&delete_id);
                                                match this.hub.remove_account(&delete_id) {
                                                    Ok(()) => {
                                                        this.onboarding_status =
                                                            Some(onboarding_notice(this.hub.settings_account_deleted(), false));
                                                    }
                                                    Err(err) => {
                                                        this.onboarding_status = Some(onboarding_notice(this.hub.settings_delete_failed(&err.to_string()), false));
                                                    }
                                                }
                                                cx.notify();
                                            },
                                            cx,
                                        )),
                                )
                        })),
                )
            })
            .when(show_hub, |el| {
                let hub_studio = self.hub.settings_hub_studio_cards();
                let language_card = hub_studio.first().cloned();
                let quiet_card = hub_studio.get(1).cloned();
                let control = self.hub.interface_language_control();
                let active = self.hub.interface_language();
                let hub_save = self.hub.settings_hub_studio_save_label();
                el.when_some(language_card, |column, card| {
                    column.child(
                        v_flex()
                            .p_4()
                            .rounded_lg()
                            .bg(Self::settings_rgba(surface::settings_card()))
                            .border_1()
                            .border_color(Self::settings_rgba(
    surface::settings_obsidian_surface().border_default,
))
                            .gap_3()
                            .child(
                                div()
                                    .font_family(surface::settings_body().family)
                                    .font_weight(FontWeight(f32::from(
                                        surface::settings_body().weight,
                                    )))
                                    .text_size(px(f32::from(self.step_size(surface::ShellStep::Body))))
                                    .text_color(Self::settings_rgba(surface::settings_body().color))
                                    .child(card.title),
                            )
                            .when(show_language, |card_el| {
                                card_el.child(
                                    h_flex()
                                        .items_center()
                                        .justify_between()
                                        .gap_3()
                                        .child(
                                            div()
                                                .when(
                                                    identified
                                                        == Some(SettingsField::InterfaceLanguage),
                                                    Self::tint_identified,
                                                )
                                                .id("settings-field-language")
                                                .font_family(surface::settings_meta().family)
                                                .font_weight(FontWeight(f32::from(
                                                    surface::settings_meta().weight,
                                                )))
                                                .text_size(px(f32::from(
                                                    self.step_size(surface::ShellStep::Meta),
                                                )))
                                                .text_color(Self::settings_rgba(
                                                    surface::settings_meta().color,
                                                ))
                                                .child(self.hub.settings_field_label(
                                                    SettingsField::InterfaceLanguage,
                                                )),
                                        )
                                        .child(
                                            h_flex()
                                                .gap_1()
                                                .child(self.settings_choice_button(
                                                    "lang-de",
                                                    control.german_option.clone(),
                                                    active == InterfaceLanguage::German,
                                                    |this, window, cx| {
                                                        this.apply_interface_language(
                                                            InterfaceLanguage::German,
                                                            window,
                                                            cx,
                                                        );
                                                    },
                                                    cx,
                                                ))
                                                .child(self.settings_choice_button(
                                                    "lang-en",
                                                    control.english_option.clone(),
                                                    active == InterfaceLanguage::English,
                                                    |this, window, cx| {
                                                        this.apply_interface_language(
                                                            InterfaceLanguage::English,
                                                            window,
                                                            cx,
                                                        );
                                                    },
                                                    cx,
                                                )),
                                        ),
                                )
                            })
                            .when(show_text_size, |card_el| {
                                let control = self.hub.hub_text_size_control();
                                let active = self.hub.hub_text_size();
                                card_el.child(
                                    h_flex()
                                        .items_center()
                                        .justify_between()
                                        .gap_3()
                                        .child(
                                            div()
                                                .when(
                                                    identified
                                                        == Some(SettingsField::HubTextSize),
                                                    Self::tint_identified,
                                                )
                                                .id("settings-field-text-size")
                                                .font_family(surface::settings_meta().family)
                                                .font_weight(FontWeight(f32::from(
                                                    surface::settings_meta().weight,
                                                )))
                                                .text_size(px(f32::from(self.step_size(
                                                    surface::ShellStep::Meta,
                                                ))))
                                                .text_color(Self::settings_rgba(
                                                    surface::settings_meta().color,
                                                ))
                                                .child(self.hub.settings_field_label(
                                                    SettingsField::HubTextSize,
                                                )),
                                        )
                                        .child(
                                            h_flex()
                                                .gap_1()
                                                .child(self.settings_choice_button(
                                                    "text-size-standard",
                                                    control.standard_option.clone(),
                                                    active == HubTextSize::Standard,
                                                    |this, _, _| {
                                                        let _ = this
                                                            .hub
                                                            .set_hub_text_size(HubTextSize::Standard);
                                                    },
                                                    cx,
                                                ))
                                                .child(self.settings_choice_button(
                                                    "text-size-larger",
                                                    control.larger_option.clone(),
                                                    active == HubTextSize::Larger,
                                                    |this, _, _| {
                                                        let _ = this
                                                            .hub
                                                            .set_hub_text_size(HubTextSize::Larger);
                                                    },
                                                    cx,
                                                )),
                                        ),
                                )
                            })
                            .when(show_jitsi, |card_el| {
                                card_el.child(
                                    h_flex()
                                        .items_center()
                                        .gap_3()
                                        .child(
                                            div()
                                                .w(px(180.))
                                                .when(
                                                    identified == Some(SettingsField::JitsiBaseUrl),
                                                    Self::tint_identified,
                                                )
                                                .id("settings-field-jitsi")
                                                .font_family(surface::settings_meta().family)
                                                .font_weight(FontWeight(f32::from(
                                                    surface::settings_meta().weight,
                                                )))
                                                .text_size(px(f32::from(
                                                    self.step_size(surface::ShellStep::Meta),
                                                )))
                                                .text_color(Self::settings_rgba(
                                                    surface::settings_meta().color,
                                                ))
                                                .child(self.hub.settings_field_label(
                                                    SettingsField::JitsiBaseUrl,
                                                )),
                                        )
                                        .child(
                                            div()
                                                .flex_1()
                                                .child(Input::new(&self.jitsi_base_input)),
                                        ),
                                )
                            }),
                    )
                })
                .when_some(quiet_card, |column, card| {
                    column.child(
                        v_flex()
                            .p_4()
                            .rounded_lg()
                            .bg(Self::settings_rgba(surface::settings_card()))
                            .border_1()
                            .border_color(Self::settings_rgba(
    surface::settings_obsidian_surface().border_default,
))
                            .gap_3()
                            .child(
                                div()
                                    .font_family(surface::settings_body().family)
                                    .font_weight(FontWeight(f32::from(
                                        surface::settings_body().weight,
                                    )))
                                    .text_size(px(f32::from(self.step_size(surface::ShellStep::Body))))
                                    .text_color(Self::settings_rgba(surface::settings_body().color))
                                    .child(card.title),
                            )
                            .when(show_quiet_hours, |card_el| {
                                card_el
                                    .child(
                                        h_flex()
                                            .items_center()
                                            .justify_between()
                                            .gap_3()
                                            .child(
                                                div()
                                                    .when(
                                                        identified
                                                            == Some(SettingsField::WorkQuietHours),
                                                        Self::tint_identified,
                                                    )
                                                    .id("settings-field-work-quiet-hours")
                                                    .font_family(surface::settings_meta().family)
                                                    .font_weight(FontWeight(f32::from(
                                                        surface::settings_meta().weight,
                                                    )))
                                                    .text_size(px(f32::from(
                                                        self.step_size(surface::ShellStep::Meta),
                                                    )))
                                                    .text_color(Self::settings_rgba(
                                                        surface::settings_meta().color,
                                                    ))
                                                    .child(self.hub.settings_field_label(
                                                        SettingsField::WorkQuietHours,
                                                    )),
                                            )
                                            .child(self.settings_choice_button(
                                                "qh-work-toggle",
                                                format!(
                                                    "Arbeit ({:02}-{:02}h): {}",
                                                    work_qh.active_start_hour,
                                                    work_qh.active_end_hour,
                                                    self.hub.settings_switch_label(work_qh.enabled)
                                                ),
                                                work_qh.enabled,
                                                move |this, _, _| {
                                                    let _ = this.hub.set_quiet_hours(
                                                        ContextKind::Work,
                                                        !work_qh.enabled,
                                                    );
                                                },
                                                cx,
                                            )),
                                    )
                                    .child(
                                        h_flex()
                                            .items_center()
                                            .justify_between()
                                            .gap_3()
                                            .child(
                                                div()
                                                    .when(
                                                        identified
                                                            == Some(
                                                                SettingsField::PersonalQuietHours,
                                                            ),
                                                        Self::tint_identified,
                                                    )
                                                    .id("settings-field-personal-quiet-hours")
                                                    .font_family(surface::settings_meta().family)
                                                    .font_weight(FontWeight(f32::from(
                                                        surface::settings_meta().weight,
                                                    )))
                                                    .text_size(px(f32::from(
                                                        self.step_size(surface::ShellStep::Meta),
                                                    )))
                                                    .text_color(Self::settings_rgba(
                                                        surface::settings_meta().color,
                                                    ))
                                                    .child(self.hub.settings_field_label(
                                                        SettingsField::PersonalQuietHours,
                                                    )),
                                            )
                                            .child(self.settings_choice_button(
                                                "qh-pers-toggle",
                                                format!(
                                                    "Privat ({:02}-{:02}h): {}",
                                                    pers_qh.active_start_hour,
                                                    pers_qh.active_end_hour,
                                                    self.hub.settings_switch_label(pers_qh.enabled)
                                                ),
                                                pers_qh.enabled,
                                                move |this, _, _| {
                                                    let _ = this.hub.set_quiet_hours(
                                                        ContextKind::Personal,
                                                        !pers_qh.enabled,
                                                    );
                                                },
                                                cx,
                                            )),
                                    )
                            })
                            .when(
                                show_default_calendars
                                    && (!work_default_sources.is_empty()
                                        || !personal_default_sources.is_empty()),
                                |card_el| {
                                card_el.child(
                                    h_flex()
                                        .gap_3()
                                        .child(
                                            v_flex()
                                                .flex_1()
                                                .gap_2()
                                                .child(
                                                    div()
                                                        .when(
                                                            identified
                                                                == Some(
                                                                    SettingsField::WorkDefaultCalendar,
                                                                ),
                                                            Self::tint_identified,
                                                        )
                                                        .id("settings-field-work-calendar")
                                                        .font_family(
                                                            surface::settings_meta().family,
                                                        )
                                                        .font_weight(FontWeight(f32::from(
                                                            surface::settings_meta().weight,
                                                        )))
                                                        .text_size(px(f32::from(
                                                            self.step_size(surface::ShellStep::Meta),
                                                        )))
                                                        .text_color(Self::settings_rgba(
                                                            surface::settings_meta().color,
                                                        ))
                                                        .child(self.hub.settings_field_label(
                                                            SettingsField::WorkDefaultCalendar,
                                                        )),
                                                )
                                                .children(work_default_sources.iter().enumerate().map(
                                                    |(i, s)| {
                                                        let sid = s.source_id.clone();
                                                        let active = work_default_id.as_deref()
                                                            == Some(sid.as_str());
                                                        self.settings_labeled_choice_button(
                                                            ("def-work", i),
                                                            s.name.clone(),
                                                            s.account_label.clone(),
                                                            active,
                                                            move |this, _, _| {
                                                                let _ = this
                                                                    .hub
                                                                    .set_context_default_calendar(
                                                                        ContextKind::Work,
                                                                        Some(sid.clone()),
                                                                    );
                                                            },
                                                            cx,
                                                        )
                                                    },
                                                )),
                                        )
                                        .child(
                                            v_flex()
                                                .flex_1()
                                                .gap_2()
                                                .child(
                                                    div()
                                                        .when(
                                                            identified
                                                                == Some(
                                                                    SettingsField::PersonalDefaultCalendar,
                                                                ),
                                                            Self::tint_identified,
                                                        )
                                                        .id("settings-field-personal-calendar")
                                                        .font_family(
                                                            surface::settings_meta().family,
                                                        )
                                                        .font_weight(FontWeight(f32::from(
                                                            surface::settings_meta().weight,
                                                        )))
                                                        .text_size(px(f32::from(
                                                            self.step_size(surface::ShellStep::Meta),
                                                        )))
                                                        .text_color(Self::settings_rgba(
                                                            surface::settings_meta().color,
                                                        ))
                                                        .child(self.hub.settings_field_label(
                                                            SettingsField::PersonalDefaultCalendar,
                                                        )),
                                                )
                                                .children(
                                                    personal_default_sources.iter().enumerate().map(
                                                    |(i, s)| {
                                                        let sid = s.source_id.clone();
                                                        let active = pers_default_id.as_deref()
                                                            == Some(sid.as_str());
                                                        self.settings_labeled_choice_button(
                                                            ("def-pers", i),
                                                            s.name.clone(),
                                                            s.account_label.clone(),
                                                            active,
                                                            move |this, _, _| {
                                                                let _ = this
                                                                    .hub
                                                                    .set_context_default_calendar(
                                                                        ContextKind::Personal,
                                                                        Some(sid.clone()),
                                                                    );
                                                            },
                                                            cx,
                                                        )
                                                    },
                                                )),
                                        ),
                                )
                            })
                            .child(
                                h_flex().justify_end().child(self.settings_action_button(
                                    "cfg-save-jitsi",
                                    hub_save,
                                    true,
                                    &filled_gold,
                                    |this, _, cx| {
                                        let val =
                                            this.jitsi_base_input.read(cx).value().to_string();
                                        match this.hub.set_default_jitsi_base_url(&val) {
                                            Ok(()) => {
                                                this.onboarding_status = Some(onboarding_notice(
                                                    this.hub.settings_hub_studio_save_label(),
                                                    false,
                                                ));
                                            }
                                            Err(err) => {
                                                this.onboarding_status = Some(onboarding_notice(
                                                    this.hub.visible_failure(&err.to_string()),
                                                    true,
                                                ));
                                            }
                                        }
                                    },
                                    cx,
                                )),
                            ),
                    )
                })
            })
            .when(show_call_devices && devices_flat, |el| {
                el.child(self.hub_call_devices_settings_card(identified, cx))
                    .child(self.devices_page_choices(identified, cx))
            })
            .when(show_notification_sound && notifications_flat, |el| {
                el.child(self.notification_sound_page(identified, cx))
            })
            .when(show_startup && startup_flat, |el| {
                el.child(self.startup_page(identified, cx))
            })
            .when(show_sync && sync_flat, |el| {
                el.child(self.sync_page(identified, cx))
            })
            .when(show_babelfish, |el| {
                let babelfish_card = self.hub.settings_babelfish_studio_card();
                let babelfish_save = self.hub.settings_babelfish_studio_save_label();
                let _ = surface::settings_babelfish_studio_actions();
                el.child(
                    v_flex()
                        .p_4()
                        .rounded_lg()
                        .bg(Self::settings_rgba(surface::settings_card()))
                        .border_1()
                        .border_color(Self::settings_rgba(
    surface::settings_obsidian_surface().border_default,
))
                        .gap_3()
                        .child(
                            h_flex()
                                .items_center()
                                .justify_between()
                                .gap_3()
                                .child(
                                    v_flex()
                                        .gap_1()
                                        .child(
                                            div()
                                                .font_family(surface::settings_body().family)
                                                .font_weight(FontWeight(f32::from(
                                                    surface::settings_body().weight,
                                                )))
                                                .text_size(px(f32::from(
                                                    self.step_size(surface::ShellStep::Body),
                                                )))
                                                .text_color(Self::settings_rgba(
                                                    surface::settings_body().color,
                                                ))
                                                .child(babelfish_card.title),
                                        )
                                        .when_some(babelfish_card.subtitle, |row, subtitle| {
                                            row.child(
                                                div()
                                                    .font_family(surface::settings_meta().family)
                                                    .font_weight(FontWeight(f32::from(
                                                        surface::settings_meta().weight,
                                                    )))
                                                    .text_size(px(f32::from(
                                                        self.step_size(surface::ShellStep::Meta),
                                                    )))
                                                    .text_color(Self::settings_rgba(
                                                        surface::settings_meta().color,
                                                    ))
                                                    .child(subtitle),
                                            )
                                        }),
                                )
                                .child(
                                    h_flex()
                                        .items_center()
                                        .gap_2()
                                        .child(
                                            div()
                                                .when(
                                                    identified
                                                        == Some(SettingsField::BabelfishOptIn),
                                                    Self::tint_identified,
                                                )
                                                .id("settings-field-babelfish")
                                                .font_family(surface::settings_meta().family)
                                                .font_weight(FontWeight(f32::from(
                                                    surface::settings_meta().weight,
                                                )))
                                                .text_size(px(f32::from(
                                                    self.step_size(surface::ShellStep::Meta),
                                                )))
                                                .text_color(Self::settings_rgba(
                                                    surface::settings_meta().color,
                                                ))
                                                .child(self.hub.settings_field_label(
                                                    SettingsField::BabelfishOptIn,
                                                )),
                                        )
                                        .child(self.settings_choice_button(
                                            "babelfish-toggle",
                                            self.hub.settings_switch_label(babelfish_enabled),
                                            babelfish_enabled,
                                            move |this, _, cx| {
                                                let next = !this.hub.babelfish_enabled();
                                                match this.hub.set_babelfish_enabled(next) {
                                                    Ok(()) => {
                                                        this.onboarding_status =
                                                            Some(onboarding_notice(
                                                                if next {
                                                                    "Babelfish eingeschaltet."
                                                                } else {
                                                                    "Babelfish ausgeschaltet."
                                                                },
                                                                false,
                                                            ));
                                                    }
                                                    Err(err) => {
                                                        this.onboarding_status =
                                                            Some(onboarding_notice(
                                                                this.hub.visible_failure(
                                                                    &err.to_string(),
                                                                ),
                                                                true,
                                                            ));
                                                    }
                                                }
                                                cx.notify();
                                            },
                                            cx,
                                        )),
                                ),
                        )
                        .child(
                            h_flex()
                                .gap_3()
                                .child(
                                    v_flex()
                                        .flex_1()
                                        .gap_1()
                                        .child(
                                            div()
                                                .when(
                                                    identified
                                                        == Some(SettingsField::BabelfishOllamaUrl),
                                                    Self::tint_identified,
                                                )
                                                .id("settings-field-ollama")
                                                .font_family(surface::settings_meta().family)
                                                .font_weight(FontWeight(f32::from(
                                                    surface::settings_meta().weight,
                                                )))
                                                .text_size(px(f32::from(
                                                    self.step_size(surface::ShellStep::Meta),
                                                )))
                                                .text_color(Self::settings_rgba(
                                                    surface::settings_meta().color,
                                                ))
                                                .child(self.hub.settings_field_label(
                                                    SettingsField::BabelfishOllamaUrl,
                                                )),
                                        )
                                        .child(Input::new(&self.babelfish_ollama_input)),
                                )
                                .child(
                                    v_flex()
                                        .flex_1()
                                        .gap_1()
                                        .child(
                                            div()
                                                .when(
                                                    identified
                                                        == Some(SettingsField::BabelfishModel),
                                                    Self::tint_identified,
                                                )
                                                .id("settings-field-model")
                                                .font_family(surface::settings_meta().family)
                                                .font_weight(FontWeight(f32::from(
                                                    surface::settings_meta().weight,
                                                )))
                                                .text_size(px(f32::from(
                                                    self.step_size(surface::ShellStep::Meta),
                                                )))
                                                .text_color(Self::settings_rgba(
                                                    surface::settings_meta().color,
                                                ))
                                                .child(self.hub.settings_field_label(
                                                    SettingsField::BabelfishModel,
                                                )),
                                        )
                                        .child(Input::new(&self.babelfish_model_input)),
                                ),
                        )
                        .child(
                            h_flex()
                                .gap_3()
                                .child(
                                    v_flex()
                                        .flex_1()
                                        .gap_1()
                                        .child(
                                            div()
                                                .when(
                                                    identified
                                                        == Some(
                                                            SettingsField::BabelfishTranslateDefault,
                                                        ),
                                                    Self::tint_identified,
                                                )
                                                .id("settings-field-translate")
                                                .font_family(surface::settings_meta().family)
                                                .font_weight(FontWeight(f32::from(
                                                    surface::settings_meta().weight,
                                                )))
                                                .text_size(px(f32::from(
                                                    self.step_size(surface::ShellStep::Meta),
                                                )))
                                                .text_color(Self::settings_rgba(
                                                    surface::settings_meta().color,
                                                ))
                                                .child(self.hub.settings_field_label(
                                                    SettingsField::BabelfishTranslateDefault,
                                                )),
                                        )
                                        .child(Input::new(&self.babelfish_translate_input)),
                                )
                                .child(div().flex_1()),
                        )
                        .child(
                            h_flex().justify_end().child(self.settings_action_button(
                                "babelfish-save",
                                babelfish_save,
                                true,
                                &filled_gold,
                                |this, _, cx| {
                                    let ollama =
                                        this.babelfish_ollama_input.read(cx).value().to_string();
                                    let model =
                                        this.babelfish_model_input.read(cx).value().to_string();
                                    let translate = this
                                        .babelfish_translate_input
                                        .read(cx)
                                        .value()
                                        .to_string();
                                    let result = this
                                        .hub
                                        .set_babelfish_ollama_base_url(&ollama)
                                        .and_then(|_| this.hub.set_babelfish_model(&model))
                                        .and_then(|_| {
                                            this.hub.set_babelfish_translate_default(&translate)
                                        });
                                    match result {
                                        Ok(()) => {
                                            this.onboarding_status = Some(onboarding_notice(
                                                this.hub.settings_babelfish_studio_save_label(),
                                                false,
                                            ));
                                        }
                                        Err(err) => {
                                            this.onboarding_status = Some(onboarding_notice(
                                                this.hub.visible_failure(&err.to_string()),
                                                true,
                                            ));
                                        }
                                    }
                                    cx.notify();
                                },
                                cx,
                            )),
                        ),
                )
            })
            .child(div().font_family(surface::settings_meta().family).font_weight(FontWeight(f32::from(surface::settings_meta().weight))).text_size(px(f32::from(self.step_size(surface::ShellStep::Meta)))).text_color(Self::settings_rgba(surface::settings_meta().color)).child(format!(
                "Config: {} | SQLite: {} | Secrets: OS-Keyring",
                self.paths.config_file.display(),
                self.paths.sqlite_db.display()
            ))),
            ),
            ),
            ),
        )
    }

    fn startup_page(
        &self,
        identified: Option<SettingsField>,
        cx: &mut Context<Self>,
    ) -> impl IntoElement + use<> {
        let enabled = self.hub.hub_start_at_login();
        let section = self.hub.hub_launch_section();
        let login_label = self.hub.settings_field_label(SettingsField::StartAtLogin);
        let section_label = self.hub.settings_field_label(SettingsField::LaunchSection);
        let choices = self
            .hub
            .hub_launch_section_choices()
            .into_iter()
            .map(|(choice_section, label)| (label, choice_section == section, choice_section))
            .collect();
        v_flex()
            .p_4()
            .rounded_lg()
            .bg(Self::settings_rgba(surface::settings_card()))
            .border_1()
            .border_color(Self::settings_rgba(
                surface::settings_obsidian_surface().border_default,
            ))
            .gap_3()
            .child(self.devices_switch_row(
                "startup-login",
                login_label,
                identified == Some(SettingsField::StartAtLogin),
                enabled,
                |this, enabled| {
                    let _ = this.hub.set_hub_start_at_login(enabled);
                },
                cx,
            ))
            .child(self.startup_section_row(
                "startup-section",
                section_label,
                identified == Some(SettingsField::LaunchSection),
                choices,
                cx,
            ))
    }

    fn startup_section_row(
        &self,
        id: &'static str,
        label: String,
        marked: bool,
        choices: Vec<(String, bool, HubSection)>,
        cx: &mut Context<Self>,
    ) -> impl IntoElement + use<> {
        v_flex()
            .id(id)
            .gap_2()
            .child(
                div()
                    .when(marked, Self::tint_identified)
                    .font_family(surface::settings_meta().family)
                    .font_weight(FontWeight(f32::from(surface::settings_meta().weight)))
                    .text_size(px(f32::from(self.step_size(surface::ShellStep::Meta))))
                    .text_color(Self::settings_rgba(surface::settings_meta().color))
                    .child(label),
            )
            .child(
                h_flex()
                    .gap_1()
                    .flex_wrap()
                    .children(choices.into_iter().enumerate().map(
                        |(index, (choice_label, active, section))| {
                            self.settings_choice_button(
                                (id, index),
                                choice_label,
                                active,
                                move |this, _, _| {
                                    let _ = this.hub.set_hub_launch_section(section);
                                },
                                cx,
                            )
                        },
                    )),
            )
    }

    fn sync_page(
        &self,
        identified: Option<SettingsField>,
        cx: &mut Context<Self>,
    ) -> impl IntoElement + use<> {
        let minutes = self.hub.hub_sync_interval_minutes();
        let interval_label = self.hub.settings_field_label(SettingsField::SyncInterval);
        let zone_label = self.hub.settings_field_label(SettingsField::TimeZone);
        let choices = [5_u16, 15, 60]
            .into_iter()
            .map(|choice| (choice.to_string(), choice == minutes, choice))
            .collect();
        v_flex()
            .p_4()
            .rounded_lg()
            .bg(Self::settings_rgba(surface::settings_card()))
            .border_1()
            .border_color(Self::settings_rgba(
                surface::settings_obsidian_surface().border_default,
            ))
            .gap_3()
            .child(self.sync_interval_row(
                "sync-interval",
                interval_label,
                identified == Some(SettingsField::SyncInterval),
                choices,
                cx,
            ))
            .child(
                v_flex()
                    .id("sync-time-zone")
                    .gap_2()
                    .child(
                        div()
                            .when(
                                identified == Some(SettingsField::TimeZone),
                                Self::tint_identified,
                            )
                            .font_family(surface::settings_meta().family)
                            .font_weight(FontWeight(f32::from(surface::settings_meta().weight)))
                            .text_size(px(f32::from(self.step_size(surface::ShellStep::Meta))))
                            .text_color(Self::settings_rgba(surface::settings_meta().color))
                            .child(zone_label),
                    )
                    .child(Input::new(&self.sync_time_zone_input)),
            )
    }

    fn sync_interval_row(
        &self,
        id: &'static str,
        label: String,
        marked: bool,
        choices: Vec<(String, bool, u16)>,
        cx: &mut Context<Self>,
    ) -> impl IntoElement + use<> {
        v_flex()
            .id(id)
            .gap_2()
            .child(
                div()
                    .when(marked, Self::tint_identified)
                    .font_family(surface::settings_meta().family)
                    .font_weight(FontWeight(f32::from(surface::settings_meta().weight)))
                    .text_size(px(f32::from(self.step_size(surface::ShellStep::Meta))))
                    .text_color(Self::settings_rgba(surface::settings_meta().color))
                    .child(label),
            )
            .child(
                h_flex()
                    .gap_1()
                    .flex_wrap()
                    .children(choices.into_iter().enumerate().map(
                        |(index, (choice_label, active, minutes))| {
                            self.settings_choice_button(
                                (id, index),
                                choice_label,
                                active,
                                move |this, _, _| {
                                    let _ = this.hub.set_hub_sync_interval_minutes(minutes);
                                },
                                cx,
                            )
                        },
                    )),
            )
    }

    fn notification_sound_page(
        &self,
        identified: Option<SettingsField>,
        cx: &mut Context<Self>,
    ) -> impl IntoElement + use<> {
        let enabled = self.hub.hub_notification_sound();
        let label = self
            .hub
            .settings_field_label(SettingsField::NotificationSound);
        v_flex()
            .p_4()
            .rounded_lg()
            .bg(Self::settings_rgba(surface::settings_card()))
            .border_1()
            .border_color(Self::settings_rgba(
                surface::settings_obsidian_surface().border_default,
            ))
            .gap_3()
            .child(self.devices_switch_row(
                "notifications-sound",
                label,
                identified == Some(SettingsField::NotificationSound),
                enabled,
                |this, enabled| {
                    let _ = this.hub.set_hub_notification_sound(enabled);
                },
                cx,
            ))
    }

    fn devices_page_choices(
        &self,
        identified: Option<SettingsField>,
        cx: &mut Context<Self>,
    ) -> impl IntoElement + use<> {
        let noise = self.hub.hub_noise_suppression();
        let music = self.hub.hub_music_mode();
        let mirror = self.hub.hub_mirror_self_view();
        let noise_label = self
            .hub
            .settings_field_label(SettingsField::NoiseSuppression);
        let music_label = self.hub.settings_field_label(SettingsField::MusicMode);
        let mirror_label = self.hub.settings_field_label(SettingsField::MirrorSelfView);
        let modes = [
            xbabel_core::NoiseSuppression::Auto,
            xbabel_core::NoiseSuppression::Low,
            xbabel_core::NoiseSuppression::Off,
        ];
        v_flex()
            .p_4()
            .rounded_lg()
            .bg(Self::settings_rgba(surface::settings_card()))
            .border_1()
            .border_color(Self::settings_rgba(
                surface::settings_obsidian_surface().border_default,
            ))
            .gap_3()
            .child(
                self.devices_choice_row(
                    "devices-noise",
                    noise_label,
                    identified == Some(SettingsField::NoiseSuppression),
                    modes
                        .into_iter()
                        .map(|mode| {
                            (
                                self.hub.calls_noise_suppression_label(mode).to_owned(),
                                noise == mode,
                                mode,
                            )
                        })
                        .collect(),
                    cx,
                ),
            )
            .child(self.devices_switch_row(
                "devices-music",
                music_label,
                identified == Some(SettingsField::MusicMode),
                music,
                |this, enabled| {
                    let _ = this.hub.set_hub_music_mode(enabled);
                },
                cx,
            ))
            .child(self.devices_switch_row(
                "devices-mirror",
                mirror_label,
                identified == Some(SettingsField::MirrorSelfView),
                mirror,
                |this, enabled| {
                    let _ = this.hub.set_hub_mirror_self_view(enabled);
                },
                cx,
            ))
    }

    fn devices_choice_row(
        &self,
        id: &'static str,
        label: String,
        marked: bool,
        choices: Vec<(String, bool, xbabel_core::NoiseSuppression)>,
        cx: &mut Context<Self>,
    ) -> impl IntoElement + use<> {
        v_flex()
            .id(id)
            .gap_2()
            .child(
                div()
                    .when(marked, Self::tint_identified)
                    .font_family(surface::settings_meta().family)
                    .font_weight(FontWeight(f32::from(surface::settings_meta().weight)))
                    .text_size(px(f32::from(self.step_size(surface::ShellStep::Meta))))
                    .text_color(Self::settings_rgba(surface::settings_meta().color))
                    .child(label),
            )
            .child(
                h_flex()
                    .gap_1()
                    .flex_wrap()
                    .children(choices.into_iter().enumerate().map(
                        |(index, (choice_label, active, mode))| {
                            self.settings_choice_button(
                                (id, index),
                                choice_label,
                                active,
                                move |this, _, _| {
                                    let _ = this.hub.set_hub_noise_suppression(mode);
                                },
                                cx,
                            )
                        },
                    )),
            )
    }

    fn devices_switch_row(
        &self,
        id: &'static str,
        label: String,
        marked: bool,
        enabled: bool,
        on_set: impl Fn(&mut Self, bool) + 'static,
        cx: &mut Context<Self>,
    ) -> impl IntoElement {
        let on_label = self.hub.settings_switch_label(true).to_owned();
        let off_label = self.hub.settings_switch_label(false).to_owned();
        let on_set = std::rc::Rc::new(on_set);
        let set_on = std::rc::Rc::clone(&on_set);
        let set_off = on_set;
        v_flex()
            .id(id)
            .gap_2()
            .child(
                div()
                    .when(marked, Self::tint_identified)
                    .font_family(surface::settings_meta().family)
                    .font_weight(FontWeight(f32::from(surface::settings_meta().weight)))
                    .text_size(px(f32::from(self.step_size(surface::ShellStep::Meta))))
                    .text_color(Self::settings_rgba(surface::settings_meta().color))
                    .child(label),
            )
            .child(
                h_flex()
                    .gap_1()
                    .child(self.settings_choice_button(
                        (id, 0usize),
                        on_label,
                        enabled,
                        move |this, _, _| set_on(this, true),
                        cx,
                    ))
                    .child(self.settings_choice_button(
                        (id, 1usize),
                        off_label,
                        !enabled,
                        move |this, _, _| set_off(this, false),
                        cx,
                    )),
            )
    }

    fn hub_call_devices_settings_card(
        &self,
        identified: Option<SettingsField>,
        cx: &mut Context<Self>,
    ) -> impl IntoElement + use<> {
        let card = self.hub.hub_call_devices_card();
        let check = self.hub.device_check();
        let hint = card.empty_hint.clone();
        let refresh = card.refresh_label.clone();
        let button_label = check.button_label.clone();
        let feedback = check.feedback.clone();
        let sentence = check.sentence.clone();
        let picture = check.picture.clone();
        let running = check.running;
        v_flex()
            .p_4()
            .rounded_lg()
            .bg(Self::settings_rgba(surface::settings_card()))
            .border_1()
            .border_color(Self::settings_rgba(
                surface::settings_obsidian_surface().border_default,
            ))
            .gap_3()
            .child(
                div()
                    .font_family(surface::settings_body().family)
                    .font_weight(FontWeight(f32::from(surface::settings_body().weight)))
                    .text_size(px(f32::from(self.step_size(surface::ShellStep::Body))))
                    .text_color(Self::settings_rgba(surface::settings_body().color))
                    .child(card.title.clone()),
            )
            .children(card.rows.iter().enumerate().map(|(index, row)| {
                let field = row.role.settings_field();
                let role = row.role;
                v_flex()
                    .gap_2()
                    .child(
                        div()
                            .when(identified == Some(field), Self::tint_identified)
                            .id(("hub-call-device-row", index))
                            .font_family(surface::settings_meta().family)
                            .font_weight(FontWeight(f32::from(surface::settings_meta().weight)))
                            .text_size(px(f32::from(self.step_size(surface::ShellStep::Meta))))
                            .text_color(Self::settings_rgba(surface::settings_meta().color))
                            .child(row.label.clone()),
                    )
                    .child(
                        h_flex()
                            .gap_1()
                            .flex_wrap()
                            .children(row.options.iter().enumerate().map(
                                |(option_index, option)| {
                                    let choice = option.choice.clone();
                                    let mut label = option.label.clone();
                                    if option.selected
                                        && let Some(mark) = row.missing_mark.as_ref()
                                    {
                                        label = format!("{label} · {mark}");
                                    }
                                    self.settings_choice_button(
                                        ("hub-call-device", index * 16 + option_index),
                                        label,
                                        option.selected,
                                        move |this, _, _| {
                                            let _ =
                                                this.hub.set_hub_call_device(role, choice.clone());
                                        },
                                        cx,
                                    )
                                },
                            )),
                    )
                    .when(
                        row.role.settings_field() == SettingsField::HubCallCamera,
                        |column| {
                            column.when_some(picture.clone(), |column, picture| {
                                column.child(
                                    div()
                                        .id("device-check-picture")
                                        .w(px(192.))
                                        .h(px(108.))
                                        .rounded_lg()
                                        .overflow_hidden()
                                        .border_1()
                                        .border_color(Self::settings_rgba(
                                            surface::settings_obsidian_surface().border_default,
                                        ))
                                        .bg(Self::settings_rgba(
                                            surface::settings_obsidian_surface().nav_panel_bg,
                                        ))
                                        .flex()
                                        .items_center()
                                        .px_3()
                                        .when(picture.mirrored, |frame| frame.justify_end())
                                        .when(!picture.mirrored, |frame| frame.justify_start())
                                        .child(div().w(px(36.)).h(px(36.)).rounded_full().bg(
                                            Self::settings_rgba(surface::settings_body().color),
                                        )),
                                )
                            })
                        },
                    )
            }))
            .child(self.settings_choice_button(
                "hub-device-check",
                button_label,
                running,
                |this, _, _| {
                    this.press_device_check();
                },
                cx,
            ))
            .when_some(feedback, |column, feedback| {
                column.child(
                    div()
                        .font_family(surface::settings_meta().family)
                        .font_weight(FontWeight(f32::from(surface::settings_meta().weight)))
                        .text_size(px(f32::from(self.step_size(surface::ShellStep::Meta))))
                        .text_color(Self::settings_rgba(surface::settings_meta().color))
                        .child(feedback),
                )
            })
            .when_some(sentence, |column, sentence| {
                column.child(
                    div()
                        .font_family(surface::settings_meta().family)
                        .font_weight(FontWeight(f32::from(surface::settings_meta().weight)))
                        .text_size(px(f32::from(self.step_size(surface::ShellStep::Meta))))
                        .text_color(Self::settings_rgba(surface::settings_meta().color))
                        .child(sentence),
                )
            })
            .when_some(hint, |column, hint| {
                column.child(
                    div()
                        .font_family(surface::settings_meta().family)
                        .font_weight(FontWeight(f32::from(surface::settings_meta().weight)))
                        .text_size(px(f32::from(self.step_size(surface::ShellStep::Meta))))
                        .text_color(Self::settings_rgba(surface::settings_meta().color))
                        .child(hint),
                )
            })
            .child(self.settings_choice_button(
                "hub-call-devices-refresh",
                refresh,
                false,
                |this, _, _| {
                    let _ = this.hub.refresh_hub_call_devices();
                },
                cx,
            ))
    }
}
