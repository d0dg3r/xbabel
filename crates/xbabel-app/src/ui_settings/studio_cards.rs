use super::*;

impl XbabelHubView {
    pub(super) fn render_settings_onboarding_form(
        &self,
        filled_gold: &std::cell::Cell<bool>,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        let onboarding_form = self.hub.settings_onboarding_form();
        let hint = onboarding_form.security_hint.clone();
        let commit_label = onboarding_form.primary_commit_label.clone();
        let pending = self.hub.connect_pending();
        let catalog_groups = self.hub.settings_onboarding_catalog_groups();
        let catalog = self.hub.settings_onboarding_catalog_tiles();
        let selected_group = onboarding_form.group;
        let selected_kind = onboarding_form.kind;
        let back_label = self.hub.settings_back_to_account_label();
        let identified = self.hub.selected_settings_field();
        let mut field_rows = Vec::new();
        for field in onboarding_form.fields.iter() {
            let input = match field.id {
                OnboardingConnectFieldId::Name => Input::new(&self.onboarding_inputs.name),
                OnboardingConnectFieldId::Url => Input::new(&self.onboarding_inputs.url),
                OnboardingConnectFieldId::Username => Input::new(&self.onboarding_inputs.username),
                OnboardingConnectFieldId::Secret => {
                    Input::new(&self.onboarding_inputs.password).mask_toggle()
                }
                OnboardingConnectFieldId::DeviceId => Input::new(&self.onboarding_inputs.device_id),
            };
            let row = format!("onb-field-{:?}", field.id);
            let label = format!("onb-label {}", field.label);
            field_rows.push(
                v_flex()
                    .debug_selector(move || row)
                    .gap_1()
                    .child(
                        div()
                            .font_family(surface::settings_meta().family)
                            .font_weight(FontWeight(f32::from(surface::settings_meta().weight)))
                            .text_size(px(f32::from(self.step_size(surface::ShellStep::Meta))))
                            .text_color(Self::settings_rgba(surface::settings_meta().color))
                            .child(field.label.clone())
                            .debug_selector(move || label),
                    )
                    .child(input)
                    .into_any_element(),
            );
        }
        let card = v_flex()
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
                    .when(
                        identified == Some(SettingsField::AccountConnect),
                        Self::tint_identified,
                    )
                    .id("settings-field-account-connect")
                    .font_family(surface::settings_body().family)
                    .font_weight(FontWeight(f32::from(surface::settings_body().weight)))
                    .text_size(px(f32::from(self.step_size(surface::ShellStep::Body))))
                    .text_color(Self::settings_rgba(surface::settings_body().color))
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
            .child(h_flex().gap_2().flex_wrap().children(
                catalog_groups.into_iter().enumerate().map(|(idx, group)| {
                    let selected = selected_group == group.group;
                    let kind = group.group;
                    let id = SharedString::from(format!("preset-group-{idx}"));
                    self.settings_choice_button(
                        id,
                        group.label,
                        selected,
                        move |this, _, _| {
                            this.hub.select_onboarding_group(kind);
                        },
                        cx,
                    )
                }),
            ))
            .child(
                h_flex()
                    .gap_2()
                    .flex_wrap()
                    .children(catalog.into_iter().enumerate().map(|(idx, entry)| {
                        let kind = entry.kind;
                        let selected = selected_kind == kind;
                        let title = entry.title.clone();
                        let id = SharedString::from(format!("preset-catalog-{idx}"));
                        self.settings_choice_button(
                            id,
                            title,
                            selected,
                            move |this, _, _| this.hub.select_onboarding_provider(kind),
                            cx,
                        )
                    })),
            )
            .child(
                div()
                    .font_family(surface::settings_meta().family)
                    .font_weight(FontWeight(f32::from(surface::settings_meta().weight)))
                    .text_size(px(f32::from(self.step_size(surface::ShellStep::Meta))))
                    .text_color(Self::settings_rgba(surface::settings_meta().color))
                    .child(hint),
            )
            .children(field_rows)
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
                                |this, _, _| this.onboarding_context = ContextKind::Personal,
                                cx,
                            )),
                    )
                    .when(onboarding_form.show_connect_color, |row| {
                        let swatches = h_flex()
                            .debug_selector(|| "onb-color".into())
                            .gap_2()
                            .items_center()
                            .child(
                                div()
                                    .font_family(surface::settings_meta().family)
                                    .text_size(px(f32::from(
                                        self.step_size(surface::ShellStep::Meta),
                                    )))
                                    .text_color(Self::settings_rgba(surface::settings_meta().color))
                                    .child(self.hub.settings_connect_color_label()),
                            );
                        row.child(swatches.children(COLOR_SWATCHES.iter().enumerate().map(
                            |(idx, hex)| {
                                let selected = self.onboarding_color == *hex;
                                let color_u32 = parse_hex_color(hex);
                                div()
                                    .spoken(
                                        ("swatch", idx),
                                        Role::Button,
                                        self.hub.swatch_label(idx + 1),
                                    )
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
                            },
                        )))
                    }),
            )
            .when(
                self.hub.settings_onboarding_slack_browser_sign_in_offered(),
                |card| {
                    card.child(self.settings_choice_button(
                        "onb-slack-browser",
                        self.hub.settings_start_slack_sign_in(),
                        false,
                        |this, window, cx| this.start_slack_browser_sign_in(window, cx),
                        cx,
                    ))
                },
            )
            .child(
                h_flex()
                    .items_center()
                    .gap_3()
                    .when(!pending, |row| {
                        row.child(self.settings_action_button(
                            "onb-submit",
                            commit_label.clone(),
                            true,
                            filled_gold,
                            |this, window, cx| this.submit_onboarding(window, cx),
                            cx,
                        ))
                    })
                    .when(pending, |row| {
                        row.child(
                            self.settings_meta_text()
                                .opacity(0.5)
                                .child(commit_label.clone())
                                .debug_selector(|| "onb-submit-pending".into()),
                        )
                    })
                    .when_some(self.onboarding_status.clone(), |el, status| {
                        el.child(self.settings_notice(status))
                    }),
            );
        card.into_any_element()
    }

    pub(super) fn render_settings_hub_cards(
        &self,
        filled_gold: &std::cell::Cell<bool>,
        cx: &mut Context<Self>,
    ) -> (Option<AnyElement>, Option<AnyElement>) {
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
        let work_window = self.hub.settings_quiet_hours_window(ContextKind::Work);
        let personal_window = self.hub.settings_quiet_hours_window(ContextKind::Personal);
        let selected = self.hub.selected_settings_area();
        let fields = self.hub.settings_fields(selected);
        let show_jitsi = fields.contains(&SettingsField::JitsiBaseUrl);
        let show_quiet_hours = fields.contains(&SettingsField::WorkQuietHours)
            || fields.contains(&SettingsField::PersonalQuietHours);
        let show_default_calendars = fields.contains(&SettingsField::WorkDefaultCalendar)
            || fields.contains(&SettingsField::PersonalDefaultCalendar);
        let show_language = fields.contains(&SettingsField::InterfaceLanguage);
        let show_text_size = fields.contains(&SettingsField::HubTextSize);
        let identified = self.hub.selected_settings_field();
        let hub_studio = self.hub.settings_hub_studio_cards();
        let control = self.hub.interface_language_control();
        let active = self.hub.interface_language();
        let hub_save = self.hub.settings_hub_studio_save_label();
        let language = hub_studio.first().cloned().map(|card| {
            let card_el = v_flex()
                .w_full()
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
                                        identified == Some(SettingsField::InterfaceLanguage),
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
                                    .text_color(Self::settings_rgba(surface::settings_meta().color))
                                    .child(
                                        self.hub
                                            .settings_field_label(SettingsField::InterfaceLanguage),
                                    ),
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
                                        identified == Some(SettingsField::HubTextSize),
                                        Self::tint_identified,
                                    )
                                    .id("settings-field-text-size")
                                    .font_family(surface::settings_meta().family)
                                    .font_weight(FontWeight(f32::from(
                                        surface::settings_meta().weight,
                                    )))
                                    .text_size(px(f32::from(
                                        self.step_size(surface::ShellStep::Meta),
                                    )))
                                    .text_color(Self::settings_rgba(surface::settings_meta().color))
                                    .child(
                                        self.hub.settings_field_label(SettingsField::HubTextSize),
                                    ),
                            )
                            .child(
                                h_flex()
                                    .gap_1()
                                    .child(self.settings_choice_button(
                                        "text-size-standard",
                                        control.standard_option.clone(),
                                        active == HubTextSize::Standard,
                                        |this, _, _| {
                                            let _ =
                                                this.hub.set_hub_text_size(HubTextSize::Standard);
                                        },
                                        cx,
                                    ))
                                    .child(self.settings_choice_button(
                                        "text-size-larger",
                                        control.larger_option.clone(),
                                        active == HubTextSize::Larger,
                                        |this, _, _| {
                                            let written =
                                                this.hub.set_hub_text_size(HubTextSize::Larger);
                                            this.show_write(written);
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
                                    .text_color(Self::settings_rgba(surface::settings_meta().color))
                                    .child(
                                        self.hub.settings_field_label(SettingsField::JitsiBaseUrl),
                                    ),
                            )
                            .child(div().flex_1().child(Input::new(&self.jitsi_base_input))),
                    )
                });
            card_el.into_any_element()
        });
        let quiet = hub_studio.get(1).cloned().map(|card| {
            let card_el = v_flex()
                .w_full()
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
                                            identified == Some(SettingsField::WorkQuietHours),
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
                                        .child(
                                            self.hub.settings_field_label(
                                                SettingsField::WorkQuietHours,
                                            ),
                                        ),
                                )
                                .child(self.quiet_hours_switch(
                                    work_window.clone(),
                                    self.obsidian_switch(
                                        "qh-work-toggle",
                                        work_qh.enabled,
                                        work_window,
                                        move |this, _, _| {
                                            let written = this.hub.set_quiet_hours(
                                                ContextKind::Work,
                                                !work_qh.enabled,
                                            );
                                            this.show_write(written);
                                        },
                                        cx,
                                    ),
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
                                            identified == Some(SettingsField::PersonalQuietHours),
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
                                .child(self.quiet_hours_switch(
                                    personal_window.clone(),
                                    self.obsidian_switch(
                                        "qh-pers-toggle",
                                        pers_qh.enabled,
                                        personal_window,
                                        move |this, _, _| {
                                            let written = this.hub.set_quiet_hours(
                                                ContextKind::Personal,
                                                !pers_qh.enabled,
                                            );
                                            this.show_write(written);
                                        },
                                        cx,
                                    ),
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
                                                        == Some(SettingsField::WorkDefaultCalendar),
                                                    Self::tint_identified,
                                                )
                                                .id("settings-field-work-calendar")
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
                                                        let _ =
                                                            this.hub.set_context_default_calendar(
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
                                                    SettingsField::PersonalDefaultCalendar,
                                                )),
                                        )
                                        .children(personal_default_sources.iter().enumerate().map(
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
                                                        let _ =
                                                            this.hub.set_context_default_calendar(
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
                    },
                )
                .child(h_flex().justify_end().child(self.settings_action_button(
                    "cfg-save-jitsi",
                    hub_save,
                    true,
                    filled_gold,
                    |this, _, cx| {
                        let val = this.jitsi_base_input.read(cx).value().to_string();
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
                )));
            card_el.into_any_element()
        });
        let _ = sources;
        (language, quiet)
    }

    pub(super) fn render_settings_babelfish_card(
        &self,
        filled_gold: &std::cell::Cell<bool>,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        let babelfish_card = self.hub.settings_babelfish_studio_card();
        let babelfish_save = self.hub.settings_babelfish_studio_save_label();
        let babelfish_enabled = self.hub.babelfish_enabled();
        let translate_target = self.hub.babelfish_translate_target();
        let identified = self.hub.selected_settings_field();
        let _ = surface::settings_babelfish_studio_actions();
        let card = v_flex()
            .w_full()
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
                                    .text_color(Self::settings_rgba(surface::settings_body().color))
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
                                        identified == Some(SettingsField::BabelfishOptIn),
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
                                    .text_color(Self::settings_rgba(surface::settings_meta().color))
                                    .child(
                                        self.hub
                                            .settings_field_label(SettingsField::BabelfishOptIn),
                                    ),
                            )
                            .child(self.obsidian_switch(
                                "babelfish-toggle",
                                babelfish_enabled,
                                self.hub.settings_field_label(SettingsField::BabelfishOptIn),
                                move |this, _, cx| {
                                    let next = !this.hub.babelfish_enabled();
                                    match this.hub.set_babelfish_enabled(next) {
                                        Ok(()) => {
                                            this.onboarding_status = Some(onboarding_notice(
                                                if next {
                                                    "Babelfish eingeschaltet."
                                                } else {
                                                    "Babelfish ausgeschaltet."
                                                },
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
                                        identified == Some(SettingsField::BabelfishOllamaUrl),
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
                                    .text_color(Self::settings_rgba(surface::settings_meta().color))
                                    .child(
                                        self.hub.settings_field_label(
                                            SettingsField::BabelfishOllamaUrl,
                                        ),
                                    ),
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
                                        identified == Some(SettingsField::BabelfishModel),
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
                                    .text_color(Self::settings_rgba(surface::settings_meta().color))
                                    .child(
                                        self.hub
                                            .settings_field_label(SettingsField::BabelfishModel),
                                    ),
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
                                            == Some(SettingsField::BabelfishTranslateDefault),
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
                                    .text_color(Self::settings_rgba(surface::settings_meta().color))
                                    .child(self.hub.settings_field_label(
                                        SettingsField::BabelfishTranslateDefault,
                                    )),
                            )
                            .child(
                                h_flex().gap_1().flex_wrap().children(
                                    self.hub
                                        .babelfish_translate_target_choices()
                                        .into_iter()
                                        .enumerate()
                                        .map(|(index, (language, label))| {
                                            self.settings_choice_button(
                                                ("babelfish-translate-target", index),
                                                label,
                                                translate_target == Some(language),
                                                move |this, _, _| {
                                                    if let Err(err) = this
                                                        .hub
                                                        .set_babelfish_translate_target(language)
                                                    {
                                                        this.onboarding_status =
                                                            Some(onboarding_notice(
                                                                this.hub.visible_failure(
                                                                    &err.to_string(),
                                                                ),
                                                                true,
                                                            ));
                                                    }
                                                },
                                                cx,
                                            )
                                        }),
                                ),
                            ),
                    )
                    .child(div().flex_1()),
            )
            .child(h_flex().justify_end().child(self.settings_action_button(
                "babelfish-save",
                babelfish_save,
                true,
                filled_gold,
                |this, _, cx| {
                    let ollama = this.babelfish_ollama_input.read(cx).value().to_string();
                    let model = this.babelfish_model_input.read(cx).value().to_string();
                    let result = this
                        .hub
                        .set_babelfish_ollama_base_url(&ollama)
                        .and_then(|_| this.hub.set_babelfish_model(&model));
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
            )));
        card.into_any_element()
    }

    /// The **QuietHours** window text next to its switch, «Work (08-18h)».
    fn quiet_hours_switch(&self, window: String, switch: AnyElement) -> Div {
        h_flex()
            .items_center()
            .gap_2()
            .child(
                div()
                    .font_family(surface::settings_meta().family)
                    .font_weight(FontWeight(f32::from(surface::settings_meta().weight)))
                    .text_size(px(f32::from(self.step_size(surface::ShellStep::Meta))))
                    .text_color(Self::settings_rgba(surface::settings_meta().color))
                    .child(window),
            )
            .child(switch)
    }
}
