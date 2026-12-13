use super::*;
use crate::controller::SettingsAccountReauthenticationKind;

impl XbabelHubView {
    pub(super) fn render_settings_account_master(
        &self,
        cx: &mut Context<Self>,
    ) -> impl IntoElement {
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
                            .min_w_0()
                            .truncate()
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

    /// The **Account** label field of the card, saved on Enter or when it loses focus.
    pub(crate) fn account_label_field(
        window: &mut Window,
        cx: &mut Context<Self>,
        hub: &HubController,
    ) -> (Entity<InputState>, Subscription) {
        let input =
            cx.new(|cx| InputState::new(window, cx).placeholder(hub.settings_name_placeholder()));
        let sub = cx.subscribe_in(
            &input,
            window,
            |this: &mut Self, _, event: &InputEvent, window, cx| {
                if matches!(event, InputEvent::PressEnter { .. } | InputEvent::Blur) {
                    this.commit_account_label_field(window, cx);
                }
            },
        );
        (input, sub)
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

    pub(super) fn render_settings_account_detail(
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
            .w_full()
            .bg(Self::settings_rgba(surface::settings_card()))
            .border_1()
            .border_color(Self::settings_rgba(
                surface::settings_obsidian_surface().border_default,
            ))
            .gap_3()
            .child(
                h_flex()
                    .w_full()
                    .min_w_0()
                    .items_start()
                    .justify_between()
                    .gap_3()
                    .child(
                        h_flex()
                            .flex_1()
                            .min_w_0()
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
                                    .flex_1()
                                    .min_w_0()
                                    .gap_1()
                                    .child(
                                        h_flex()
                                            .flex_wrap()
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
                                            .id("settings-account-identity")
                                            .w_full()
                                            .min_w_0()
                                            .truncate()
                                            .font_family(meta.family)
                                            .font_weight(FontWeight(f32::from(meta.weight)))
                                            .text_size(px(f32::from(meta.size_px)))
                                            .text_color(Self::settings_rgba(meta.color))
                                            .child(detail.subtitle()),
                                    ),
                            ),
                    ),
            )
            .child(
                h_flex()
                    .id("settings-account-actions-row")
                    .flex_wrap()
                    .items_center()
                    .gap_3()
                    .when_some(
                        self.hub.settings_account_reauthentication_form(&account_id),
                        |card, form| {
                            let asks_secret =
                                form.kind == SettingsAccountReauthenticationKind::Secret;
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
                                    .when(asks_secret, |form_col| {
                                        form_col.child(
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
                                        )
                                    }),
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
                        let mut actions = h_flex().flex_wrap().gap_2().items_center();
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
                                            this.hub.refresh_teams_graph_tokens();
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
                                            if !this.sign_google_account_in_again(&account_id, cx) {
                                                this.commit_secret_reauthentication(
                                                    &account_id,
                                                    window,
                                                    cx,
                                                );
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
                        actions.children(self.render_source_connect_offers(
                            &account_id,
                            filled_gold,
                            cx,
                        ))
                    }),
            );
        if let Some(banner) = detail.error_banner.clone() {
            let warn = surface::status_banner_paint(surface::StatusRole::Warning);
            let sign_in = self.hub.offers_google_sign_in(&account_id).then(|| {
                let account_id = account_id.clone();
                self.settings_action_button(
                    "settings-account-banner-sign-in",
                    self.hub
                        .settings_account_action_label(SettingsAccountAction::SignInAgain),
                    true,
                    filled_gold,
                    move |this, _, cx| {
                        this.sign_google_account_in_again(&account_id, cx);
                    },
                    cx,
                )
            });
            card = card.child(
                h_flex()
                    .id("settings-account-error-banner")
                    .items_center()
                    .justify_between()
                    .gap_3()
                    .p_3()
                    .rounded_md()
                    .bg(Self::settings_rgba(warn.background))
                    .border_1()
                    .border_color(Self::settings_rgba(warn.border))
                    .font_family(meta.family)
                    .font_weight(FontWeight(f32::from(meta.weight)))
                    .text_size(px(f32::from(meta.size_px)))
                    .text_color(Self::settings_rgba(warn.text))
                    .child(div().flex_1().min_w_0().child(banner))
                    .children(sign_in),
            );
        }
        card = card
            .child(
                h_flex()
                    .id("settings-account-capabilities")
                    .flex_wrap()
                    .gap_1()
                    .children(
                        detail
                            .capability_tags
                            .iter()
                            .map(|tag| self.account_capability_chip(tag)),
                    ),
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
                                        let written =
                                            this.hub.set_source_color(&id_color, next_color);
                                        this.show_write(written);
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
                let mut actions = h_flex().gap_2().items_center().child(self.obsidian_switch(
                    ("detail-src-toggle", idx),
                    source.enabled,
                    source.name.clone(),
                    move |this, _, _| {
                        let written = this.hub.toggle_calendar_source(&id_toggle, next_enabled);
                        this.show_write(written);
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
                            let written = this.hub.set_context_default_calendar(
                                default_context,
                                Some(id_default.clone()),
                            );
                            this.show_write(written);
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
                        let written = this.hub.toggle_mail_source(&id_toggle, next_enabled);
                        this.show_write(written);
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
                let actions = actions.children(self.render_source_activation(
                    &source.source_id,
                    ("detail-mail-activate", idx),
                    filled_gold,
                    cx,
                ));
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
                            .child(source.name.clone())
                            .when_some(
                                self.hub.settings_mail_source_status(&source.source_id),
                                |name, status| {
                                    name.child(
                                        div()
                                            .font_family(meta.family)
                                            .font_weight(FontWeight(f32::from(meta.weight)))
                                            .text_size(px(f32::from(meta.size_px)))
                                            .text_color(Self::settings_rgba(meta.color))
                                            .child(status),
                                    )
                                },
                            ),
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
        card = card.children(self.render_invitation_calendar_cards(&detail.account_id, cx));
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
                let actions = actions.children(self.render_source_activation(
                    &source.source_id,
                    ("detail-ab-activate", idx),
                    filled_gold,
                    cx,
                ));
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
                            .child(source.name.clone())
                            .when_some(
                                self.hub
                                    .settings_address_book_source_status(&source.source_id),
                                |name, status| {
                                    name.child(
                                        div()
                                            .font_family(meta.family)
                                            .font_weight(FontWeight(f32::from(meta.weight)))
                                            .text_size(px(f32::from(meta.size_px)))
                                            .text_color(Self::settings_rgba(meta.color))
                                            .child(status),
                                    )
                                },
                            ),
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

    /// «Erneut anmelden» on a secret **Account** (CalDAV, IMAP, …): the pasted secret
    /// replaces the keyring secret.
    fn commit_secret_reauthentication(
        &mut self,
        account_id: &AccountId,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let secret = self.reauth_secret_input.read(cx).value().trim().to_string();
        match self
            .hub
            .commit_settings_account_reauthentication(account_id, &secret)
        {
            Ok(()) => {
                self.reauth_secret_input.update(cx, |input, cx| {
                    input.set_value("", window, cx);
                });
            }
            Err(err) => {
                self.onboarding_status = Some(onboarding_notice(
                    self.hub.settings_shown_message(&err.to_string()),
                    false,
                ));
            }
        }
    }

    /// «Erneut anmelden» on a Google **Account**: the browser sign-in with the OAuth client
    /// of its grant, for the calendar and the permission of every Google source the
    /// **Account** still has, then the **Hub** commit and a sync. A cancelled or failed sign-in keeps
    /// the old grant and shows why. `false` when the **Account** asks for a secret instead.
    pub(crate) fn sign_google_account_in_again(
        &mut self,
        account_id: &AccountId,
        cx: &mut Context<Self>,
    ) -> bool {
        let Some(form) = self.hub.settings_account_reauthentication_form(account_id) else {
            return false;
        };
        let SettingsAccountReauthenticationKind::GoogleBrowserSignIn {
            client_id,
            client_secret,
        } = form.kind
        else {
            return false;
        };
        let scopes = self.hub.settings_google_reauthentication_scopes(account_id);
        let scopes: Vec<&str> = scopes.iter().map(String::as_str).collect();
        let sign_in = match self.start_google_browser_consent(client_id, client_secret, &scopes) {
            Ok(sign_in) => sign_in,
            Err(shown) => {
                self.onboarding_status = Some(onboarding_notice(shown, false));
                return true;
            }
        };
        self.onboarding_status = Some(onboarding_notice(self.hub.settings_browser_google(), false));
        let account_id = account_id.clone();
        let identity = form.identity;
        cx.spawn(async move |this, cx| {
            let result = cx
                .background_executor()
                .spawn(async move { sign_in.finish() })
                .await;
            let _ = this.update(cx, |view, cx| {
                let committed = result.and_then(|tokens| {
                    view.hub
                        .commit_settings_account_google_reauthentication(
                            &account_id,
                            &tokens.refresh_token,
                            &tokens.granted_scopes,
                            tokens.granted_at_epoch_secs,
                        )
                        .map_err(|err| err.to_string())
                });
                view.onboarding_status = Some(match committed {
                    Ok(()) => {
                        view.trigger_sync(cx);
                        onboarding_notice(
                            view.hub.settings_google_signed_in_again(&identity),
                            false,
                        )
                    }
                    Err(err) => onboarding_notice(
                        view.hub
                            .settings_google_oauth_failed(&view.hub.settings_shown_message(&err)),
                        false,
                    ),
                });
                cx.notify();
            });
        })
        .detach();
        true
    }

    /// One plain-word capability of the open **Account** as a quiet chip.
    fn account_capability_chip(&self, tag: &str) -> Div {
        let meta = surface::settings_meta();
        div()
            .px(px(7.))
            .py(px(1.))
            .rounded(px(6.))
            .bg(Self::settings_rgba(
                surface::ObsidianElevation::Input.color(),
            ))
            .border_1()
            .border_color(Self::settings_rgba(
                surface::settings_obsidian_surface().border_subtle,
            ))
            .font_family(meta.family)
            .font_weight(FontWeight(f32::from(meta.weight)))
            .text_size(px(f32::from(meta.size_px)))
            .text_color(Self::settings_rgba(meta.color))
            .child(tag.to_string())
    }
}
