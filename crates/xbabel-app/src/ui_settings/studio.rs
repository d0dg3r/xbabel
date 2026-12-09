use super::*;

impl XbabelHubView {
    pub(crate) fn render_settings(&self, cx: &mut Context<Self>) -> impl IntoElement {
        let detail_scroll = surface::content_pane_scroll_ownership(
            surface::ContentPaneScrollRegion::SettingsDetail,
        );
        let area_nav_hidden = surface::shell_chrome_overflow_hidden(
            surface::ShellChromeScrollRegion::SettingsAreaNavigation,
        );
        let stage_header_hidden =
            surface::shell_chrome_overflow_hidden(surface::ShellChromeScrollRegion::StageHeader);
        let _ = self.hub.settings_onboarding_front_actions();
        let show_catalog_pane = matches!(
            self.hub.settings_studio_pane_mode(),
            SettingsStudioPaneMode::AddProviderCatalog(_)
        );

        let sources = self.hub.settings_mixed_calendar_rows();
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
        let show_news_feeds = fields.contains(&SettingsField::NewsFeeds);
        let show_transcription = fields.contains(&SettingsField::TranscriptionEnabled);
        let news_feeds_flat =
            self.hub.settings_page_shape(SettingsArea::NewsFeeds) == SettingsPageShape::Flat;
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
        let card_measure = surface::settings_card_measure();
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
            .w_full()
            .flex_1()
            .min_h_0()
            .min_w_0()
            .h_full()
            .child(
            v_flex()
            .id("settings-detail-scroll")
            // A definite width down to every card: a stretched width makes the layout pass
            // measure each card again per nesting level, which cost Settings about 10 ms a frame.
            .w_full()
            .flex_1()
            .min_h_0()
            .when(surface::vertical_scrollbar_owned(detail_scroll), |el| {
                el.overflow_y_scroll()
            })
            .gap_4()
            .px(px(28.))
            .py(px(24.))
            .max_w(surface::shell_geometry_px(card_measure.max_measure_px))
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
                            .w_full()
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
                            .w_full()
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
                column.child(self.render_settings_onboarding_form(&filled_gold, cx))
            })
            .when(show_remove && !chat_account_rows.is_empty(), |el| {
                el.child(
                    v_flex()
                        .p_4()
                        .rounded_lg()
                        .w_full()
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
                                    .child(div().font_family(surface::settings_body().family).font_weight(FontWeight(f32::from(surface::settings_body().weight))).text_size(px(f32::from(self.step_size(surface::ShellStep::Body)))).text_color(Self::settings_rgba(surface::settings_body().color)).child(label.clone()))
                                    .child(
                                        h_flex()
                                            .gap_2()
                                            .items_center()
                                            .child(self.obsidian_switch(
                                                ("chat-toggle", idx),
                                                enabled,
                                                label.clone(),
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
                    .w_full()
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
                        .w_full()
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
                                                this.hub.refresh_teams_graph_tokens();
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
                let (language_card, quiet_card) = self.render_settings_hub_cards(&filled_gold, cx);
                el.when_some(language_card, |column, card| column.child(card))
                    .when_some(quiet_card, |column, card| column.child(card))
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
            .when(show_news_feeds && news_feeds_flat, |el| {
                el.child(self.news_feeds_page(identified, cx))
            })
            .when(show_transcription, |el| {
                el.child(self.transcription_page(identified, cx))
            })
            .when(show_babelfish, |el| {
                el.child(self.render_settings_babelfish_card(&filled_gold, cx))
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
}
