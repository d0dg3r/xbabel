use super::*;

impl XbabelHubView {
    pub(super) fn create_hub_backup_from_fields(
        &mut self,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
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

    pub(super) fn delete_listed_hub_backup(&mut self, name: &str, _cx: &mut Context<Self>) {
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

    pub(super) fn save_listed_hub_backup(&mut self, name: &str, cx: &mut Context<Self>) {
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

    pub(super) fn import_listed_hub_backup(&mut self, name: &str, cx: &mut Context<Self>) {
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

    pub(super) fn import_hub_backup_file(&mut self, cx: &mut Context<Self>) {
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

    pub(super) fn confirm_hub_backup_replace(&mut self, _cx: &mut Context<Self>) {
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

    /// One Backup page field label, on the shared label step of every other **Settings** page.
    fn hub_backup_field_label(
        &self,
        identified: Option<SettingsField>,
        field: SettingsField,
        id: &'static str,
    ) -> impl IntoElement + use<> {
        div()
            .when(identified == Some(field), Self::tint_identified)
            .id(id)
            .font_family(surface::settings_meta().family)
            .font_weight(FontWeight(f32::from(surface::settings_meta().weight)))
            .text_size(px(f32::from(self.step_size(surface::ShellStep::Meta))))
            .text_color(Self::settings_rgba(surface::settings_meta().color))
            .child(self.hub.settings_field_label(field))
    }

    /// The Backup page: the seal card, the list card, the pending replace question, and the
    /// config and database path line that no other page shows.
    pub(super) fn hub_backup_page(
        &self,
        identified: Option<SettingsField>,
        filled_gold: &std::cell::Cell<bool>,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        let hub_backups = self.hub.hub_backups();
        let hub_backup_seal = self.hub.hub_backup_seal_label();
        let hub_backup_delete = self.hub.hub_backup_delete_label();
        let hub_backup_save = self.hub.hub_backup_save_aside_label();
        let hub_backup_import = self.hub.hub_backup_import_label();
        let hub_backup_restore = self.hub.hub_backup_restore_label();
        let hub_backup_studio = self.hub.settings_hub_backup_studio_cards();
        let column = v_flex().w_full().gap_4();
        let page = {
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
            let list = hub_backup_studio
                .get(1)
                .cloned()
                .unwrap_or(SettingsStudioCard {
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
                                .font_weight(FontWeight(f32::from(surface::settings_body().weight)))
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
                                    .text_size(px(f32::from(
                                        self.step_size(surface::ShellStep::Meta),
                                    )))
                                    .text_color(Self::settings_rgba(surface::settings_meta().color))
                                    .child(subtitle),
                            )
                        })
                        .child(
                            v_flex()
                                .gap_3()
                                .child(
                                    v_flex()
                                        .gap_1()
                                        .child(self.hub_backup_field_label(
                                            identified,
                                            SettingsField::HubBackupName,
                                            "settings-field-hub-backup-name",
                                        ))
                                        .child(Input::new(&self.hub_backup_name_input)),
                                )
                                .child(
                                    h_flex()
                                        .gap_3()
                                        .child(
                                            v_flex()
                                                .flex_1()
                                                .gap_1()
                                                .child(self.hub_backup_field_label(
                                                    identified,
                                                    SettingsField::HubBackupPassphrase,
                                                    "settings-field-hub-backup-passphrase",
                                                ))
                                                .child(
                                                    Input::new(&self.hub_backup_passphrase_input)
                                                        .mask_toggle(),
                                                ),
                                        )
                                        .child(
                                            v_flex()
                                                .flex_1()
                                                .gap_1()
                                                .child(self.hub_backup_field_label(
                                                    identified,
                                                    SettingsField::HubBackupPassphraseAgain,
                                                    "settings-field-hub-backup-passphrase-again",
                                                ))
                                                .child(
                                                    Input::new(
                                                        &self.hub_backup_passphrase_again_input,
                                                    )
                                                    .mask_toggle(),
                                                ),
                                        ),
                                ),
                        )
                        .child(h_flex().justify_end().child(self.settings_action_button(
                            "hub-backup-create",
                            hub_backup_seal,
                            backup_create_commits,
                            filled_gold,
                            |this, window, cx| this.create_hub_backup_from_fields(window, cx),
                            cx,
                        ))),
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
                                    filled_gold,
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
                                        .child(self.hub_backup_field_label(
                                            identified,
                                            SettingsField::HubBackupPath,
                                            "settings-field-hub-backup-path",
                                        ))
                                        .child(Input::new(&self.hub_backup_path_input)),
                                )
                                .child(
                                    v_flex()
                                        .flex_1()
                                        .gap_1()
                                        .child(self.hub_backup_field_label(
                                            identified,
                                            SettingsField::HubBackupPassphrase,
                                            "settings-field-hub-backup-import-passphrase",
                                        ))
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
                                    filled_gold,
                                    move |this, _, cx| {
                                        this.import_listed_hub_backup(&restore_name, cx)
                                    },
                                    cx,
                                ))
                                .child(self.settings_action_button(
                                    ("hub-backup-save", index),
                                    hub_backup_save,
                                    false,
                                    filled_gold,
                                    move |this, _, cx| this.save_listed_hub_backup(&save_name, cx),
                                    cx,
                                ))
                                .child(self.settings_action_button(
                                    ("hub-backup-delete", index),
                                    hub_backup_delete,
                                    false,
                                    filled_gold,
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
                        .child(
                            self.settings_action_button(
                                "hub-backup-confirm",
                                self.hub
                                    .settings_field_label(SettingsField::HubBackupConfirm),
                                true,
                                filled_gold,
                                |this, _, cx| this.confirm_hub_backup_replace(cx),
                                cx,
                            ),
                        )
                        .child(
                            self.settings_action_button(
                                "hub-backup-cancel",
                                self.hub
                                    .settings_field_label(SettingsField::HubBackupCancel),
                                false,
                                filled_gold,
                                |this, _, cx| {
                                    this.hub.cancel_hub_backup_import();
                                    this.onboarding_status = None;
                                    cx.notify();
                                },
                                cx,
                            ),
                        )
                })
        };
        page.when_some(
            self.hub
                .settings_storage_line(&self.paths.config_file, &self.paths.sqlite_db),
            |page, line| {
                page.child(
                    div()
                        .font_family(surface::settings_meta().family)
                        .font_weight(FontWeight(f32::from(surface::settings_meta().weight)))
                        .text_size(px(f32::from(self.step_size(surface::ShellStep::Meta))))
                        .text_color(Self::settings_rgba(surface::settings_meta().color))
                        .child(line),
                )
            },
        )
        .into_any_element()
    }
}
