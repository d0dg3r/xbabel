use super::*;
use crate::controller::TranscriptPick;

impl XbabelHubView {
    /// «Vorhandene Datei wählen…» / «Ordner wählen…»: the XDG file chooser portal, then the Hub.
    fn pick_transcript_path(&mut self, pick: TranscriptPick, cx: &mut Context<Self>) {
        let picked = cx.prompt_for_paths(PathPromptOptions {
            files: !pick.is_folder(),
            directories: pick.is_folder(),
            multiple: false,
            prompt: None,
        });
        cx.spawn(async move |this, cx| {
            let paths = picked.await.ok().and_then(Result::ok).flatten();
            let _ = this.update(cx, |view, cx| {
                for path in paths.iter().flatten() {
                    let _ = view.hub.take_transcript_path(pick, path);
                }
                cx.notify();
            });
        })
        .detach();
    }

    pub(super) fn startup_page(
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

    pub(super) fn notification_sound_page(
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

    pub(super) fn devices_page_choices(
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
        let jitsi_stage = self.hub.hub_jitsi_always_meeting_stage();
        let jitsi_stage_label = self
            .hub
            .settings_field_label(SettingsField::JitsiAlwaysMeetingStage);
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
            .child(self.devices_switch_row(
                "devices-jitsi-stage",
                jitsi_stage_label,
                identified == Some(SettingsField::JitsiAlwaysMeetingStage),
                jitsi_stage,
                |this, enabled| {
                    let _ = this.hub.set_hub_jitsi_always_meeting_stage(enabled);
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

    pub(super) fn hub_call_devices_settings_card(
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

    pub(super) fn news_feeds_page(
        &self,
        identified: Option<SettingsField>,
        cx: &mut Context<Self>,
    ) -> impl IntoElement + use<> {
        self.render_news_feeds_page(identified, cx)
    }

    /// **Settings** «Transkription»: switch, model choice, model folder, per model its status
    /// with «Herunterladen» / «Abbrechen» / «Löschen» and «Vorhandene Datei wählen…», then
    /// «Rechenwerk» with the GPU found, «CPU-Kerne» and «Sprache», then «Startmodus»,
    /// «Rückfall auf eigene Stimme», «Sprache der Anfrage» with the request text,
    /// «Transkript schreiben», then «Aufbewahren», «Pro Account» and «Speicher».
    pub(super) fn transcription_page(
        &self,
        identified: Option<SettingsField>,
        cx: &mut Context<Self>,
    ) -> impl IntoElement + use<> {
        let enabled = self.hub.transcription_enabled();
        let chosen = self.hub.transcript_model();
        let choices = self.hub.transcript_model_choices();
        let switch_label = self
            .hub
            .settings_field_label(SettingsField::TranscriptionEnabled);
        let model_label = self
            .hub
            .settings_field_label(SettingsField::TranscriptionModel);
        let pick_label = self
            .hub
            .settings_field_label(SettingsField::TranscriptionModelFile);
        let folder_label = self
            .hub
            .settings_field_label(SettingsField::TranscriptionModelFolder);
        let (choose_folder, take_models) = self.hub.transcript_folder_labels();
        let notice = self.hub.transcript_model_notice();
        let meta = |marked: bool, text: String| {
            div()
                .when(marked, Self::tint_identified)
                .font_family(surface::settings_meta().family)
                .font_weight(FontWeight(f32::from(surface::settings_meta().weight)))
                .text_size(px(f32::from(self.step_size(surface::ShellStep::Meta))))
                .text_color(Self::settings_rgba(surface::settings_meta().color))
                .child(text)
        };
        let model_buttons = choices.iter().enumerate().map(|(index, (model, label))| {
            let model = *model;
            self.settings_choice_button(
                ("transcription-model", index),
                label.clone(),
                model == chosen,
                move |this, _, _| {
                    let _ = this.hub.set_transcript_model(model);
                },
                cx,
            )
        });
        let model_buttons: Vec<_> = model_buttons.collect();
        let model_files = choices.iter().enumerate().map(|(index, (model, label))| {
            let model = *model;
            let status = self.hub.transcript_model_status_label(model);
            let action = self.hub.transcript_model_action(model);
            h_flex()
                .gap_2()
                .items_center()
                .child(meta(false, format!("{label}: {status}")))
                .children(action.map(|(_, action_label)| {
                    self.settings_choice_button(
                        ("transcription-model-action", index),
                        action_label,
                        false,
                        move |this, _, _| this.hub.press_transcript_model_action(model),
                        cx,
                    )
                }))
                .child(self.settings_choice_button(
                    ("transcription-model-file", index),
                    pick_label.clone(),
                    false,
                    move |this, _, cx| {
                        this.pick_transcript_path(TranscriptPick::ModelFile(model), cx)
                    },
                    cx,
                ))
        });
        let model_files: Vec<_> = model_files.collect();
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
                "transcription-enabled",
                switch_label,
                identified == Some(SettingsField::TranscriptionEnabled),
                enabled,
                |this, enabled| {
                    let _ = this.hub.set_transcription_enabled(enabled);
                },
                cx,
            ))
            .child(
                v_flex()
                    .id("transcription-model")
                    .gap_2()
                    .child(meta(
                        identified == Some(SettingsField::TranscriptionModel),
                        model_label,
                    ))
                    .child(h_flex().gap_1().flex_wrap().children(model_buttons)),
            )
            .child(
                v_flex()
                    .id("transcription-model-folder")
                    .gap_2()
                    .child(meta(
                        identified == Some(SettingsField::TranscriptionModelFolder),
                        folder_label,
                    ))
                    .child(
                        h_flex()
                            .gap_2()
                            .items_center()
                            .flex_wrap()
                            .child(meta(false, self.hub.transcript_model_folder_line()))
                            .child(self.settings_choice_button(
                                "transcription-model-folder-pick",
                                choose_folder,
                                false,
                                |this, _, cx| this.pick_transcript_path(TranscriptPick::Folder, cx),
                                cx,
                            ))
                            .when(self.hub.transcript_model_move_offered(), |row| {
                                row.child(self.settings_choice_button(
                                    "transcription-model-move",
                                    take_models,
                                    false,
                                    |this, _, _| this.hub.move_transcript_models(),
                                    cx,
                                ))
                            }),
                    ),
            )
            .child(
                v_flex()
                    .id("transcription-model-files")
                    .gap_2()
                    .when(
                        identified == Some(SettingsField::TranscriptionModelFile),
                        |column| column.child(meta(true, pick_label.clone())),
                    )
                    .children(model_files)
                    .children(notice.map(|notice| meta(false, notice))),
            )
            .child(self.transcript_choice_row(
                "transcription-compute",
                SettingsField::TranscriptionCompute,
                identified,
                self.hub.transcript_compute_choices(),
                self.hub.transcript_compute(),
                Some(self.hub.transcript_gpu_line()),
                |hub, compute| hub.set_transcript_compute(compute),
                cx,
            ))
            .child(self.transcript_choice_row(
                "transcription-cpu-cores",
                SettingsField::TranscriptionCpuCores,
                identified,
                self.hub.transcript_cpu_core_choices(),
                self.hub.transcript_cpu_cores(),
                None,
                |hub, cores| hub.set_transcript_cpu_cores(cores),
                cx,
            ))
            .child(self.transcript_choice_row(
                "transcription-language",
                SettingsField::TranscriptionLanguage,
                identified,
                self.hub.transcript_language_choices(),
                self.hub.transcript_language(),
                None,
                |hub, language| hub.set_transcript_language(language),
                cx,
            ))
            .child(self.transcript_choice_row(
                "transcription-start-mode",
                SettingsField::TranscriptionStartMode,
                identified,
                self.hub.transcript_start_mode_choices(),
                self.hub.transcript_start_mode(),
                None,
                |hub, mode| hub.set_transcript_start_mode(mode),
                cx,
            ))
            .child(
                self.devices_switch_row(
                    "transcription-fallback",
                    self.hub
                        .settings_field_label(SettingsField::TranscriptionFallback),
                    identified == Some(SettingsField::TranscriptionFallback),
                    self.hub.transcript_own_voice_fallback(),
                    |this, on| {
                        let _ = this.hub.set_transcript_own_voice_fallback(on);
                    },
                    cx,
                ),
            )
            .child(self.transcript_choice_row(
                "transcription-request-language",
                SettingsField::TranscriptionRequestLanguage,
                identified,
                self.hub.transcript_request_language_choices(),
                self.hub.transcript_request_language(),
                Some(self.hub.transcript_request_preview()),
                |hub, language| hub.set_transcript_request_language(language),
                cx,
            ))
            .child(self.transcript_choice_row(
                "transcription-write-mode",
                SettingsField::TranscriptionWriteMode,
                identified,
                self.hub.transcript_write_mode_choices(),
                self.hub.transcript_write_mode(),
                None,
                |hub, mode| hub.set_transcript_write_mode(mode),
                cx,
            ))
            .child(self.transcript_choice_row(
                "transcription-retention",
                SettingsField::TranscriptionRetention,
                identified,
                self.hub.transcript_retention_choices(),
                self.hub.transcript_retention(),
                None,
                |hub, retention| hub.set_transcript_retention(retention),
                cx,
            ))
            .child(self.transcript_accounts_rows(identified, cx))
            .child(self.transcript_storage_rows(identified, cx))
    }

    /// «Pro Account»: per **Account** its name with «Ein» / «Aus».
    fn transcript_accounts_rows(
        &self,
        identified: Option<SettingsField>,
        cx: &mut Context<Self>,
    ) -> impl IntoElement + use<> {
        let field = SettingsField::TranscriptionAccounts;
        let meta = |marked: bool, text: String| {
            div()
                .when(marked, Self::tint_identified)
                .font_family(surface::settings_meta().family)
                .font_weight(FontWeight(f32::from(surface::settings_meta().weight)))
                .text_size(px(f32::from(self.step_size(surface::ShellStep::Meta))))
                .text_color(Self::settings_rgba(surface::settings_meta().color))
                .child(text)
        };
        let rows: Vec<_> = self
            .hub
            .transcript_account_rows()
            .into_iter()
            .enumerate()
            .map(|(index, (account_id, name, allowed))| {
                let buttons = [true, false].map(|allow| {
                    let account_id = account_id.clone();
                    self.settings_choice_button(
                        ("transcription-account", index * 2 + usize::from(!allow)),
                        self.hub.settings_switch_label(allow).to_owned(),
                        allowed == allow,
                        move |this, _, _| {
                            let _ = this.hub.set_transcript_account_allowed(&account_id, allow);
                        },
                        cx,
                    )
                });
                h_flex()
                    .gap_2()
                    .items_center()
                    .child(meta(false, name))
                    .children(buttons)
            })
            .collect();
        v_flex()
            .id("transcription-accounts")
            .gap_2()
            .child(meta(
                identified == Some(field),
                self.hub.settings_field_label(field),
            ))
            .children(rows)
    }

    /// «Speicher»: models and **Transcript**s in MB, «Alle Transkripte löschen» and its
    /// question with «Löschen» / «Abbrechen».
    fn transcript_storage_rows(
        &self,
        identified: Option<SettingsField>,
        cx: &mut Context<Self>,
    ) -> impl IntoElement + use<> {
        let field = SettingsField::TranscriptionStorage;
        let meta = |marked: bool, text: String| {
            div()
                .when(marked, Self::tint_identified)
                .font_family(surface::settings_meta().family)
                .font_weight(FontWeight(f32::from(surface::settings_meta().weight)))
                .text_size(px(f32::from(self.step_size(surface::ShellStep::Meta))))
                .text_color(Self::settings_rgba(surface::settings_meta().color))
                .child(text)
        };
        let [delete_all, delete, cancel] = self.hub.transcript_delete_all_labels();
        let question = self.hub.transcript_delete_all_question();
        v_flex()
            .id("transcription-storage")
            .gap_2()
            .child(meta(
                identified == Some(field),
                self.hub.settings_field_label(field),
            ))
            .child(
                h_flex()
                    .gap_2()
                    .items_center()
                    .flex_wrap()
                    .child(meta(false, self.hub.transcript_storage_line()))
                    .child(self.settings_choice_button(
                        "transcription-delete-all",
                        delete_all,
                        false,
                        |this, _, _| this.hub.ask_delete_all_transcripts(),
                        cx,
                    )),
            )
            .when_some(question, |column, question| {
                column.child(
                    h_flex()
                        .gap_2()
                        .items_center()
                        .flex_wrap()
                        .child(
                            self.settings_status_line(question, surface::SettingsStatus::Warning),
                        )
                        .child(self.settings_choice_button(
                            "transcription-delete-all-confirm",
                            delete,
                            true,
                            |this, _, _| {
                                let _ = this.hub.confirm_delete_all_transcripts();
                            },
                            cx,
                        ))
                        .child(self.settings_choice_button(
                            "transcription-delete-all-cancel",
                            cancel,
                            false,
                            |this, _, _| this.hub.cancel_delete_all_transcripts(),
                            cx,
                        )),
                )
            })
    }

    /// One «Transkription» field: its label, a note under it, and one button per choice that
    /// stores the choice through `store`.
    #[allow(clippy::too_many_arguments)]
    fn transcript_choice_row<T: Copy + PartialEq + 'static>(
        &self,
        id: &'static str,
        field: SettingsField,
        identified: Option<SettingsField>,
        choices: Vec<(T, String)>,
        chosen: T,
        note: Option<String>,
        store: fn(&mut HubController, T) -> Result<(), xbabel_store::StoreError>,
        cx: &mut Context<Self>,
    ) -> impl IntoElement + use<T> {
        let meta = |marked: bool, text: String| {
            div()
                .when(marked, Self::tint_identified)
                .font_family(surface::settings_meta().family)
                .font_weight(FontWeight(f32::from(surface::settings_meta().weight)))
                .text_size(px(f32::from(self.step_size(surface::ShellStep::Meta))))
                .text_color(Self::settings_rgba(surface::settings_meta().color))
                .child(text)
        };
        let buttons: Vec<_> = choices
            .into_iter()
            .enumerate()
            .map(|(index, (choice, label))| {
                self.settings_choice_button(
                    (id, index),
                    label,
                    choice == chosen,
                    move |this, _, _| {
                        let _ = store(&mut this.hub, choice);
                    },
                    cx,
                )
            })
            .collect();
        v_flex()
            .id(id)
            .gap_2()
            .child(meta(
                identified == Some(field),
                self.hub.settings_field_label(field),
            ))
            .children(note.map(|note| meta(false, note)))
            .child(h_flex().gap_1().flex_wrap().children(buttons))
    }
}
