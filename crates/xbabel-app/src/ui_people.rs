//! Person sheet UI for mail-on-participant (ADR-0007).

use crate::controller::PersonenListEntry;
use crate::*;

fn comma_fields(raw: &str) -> Vec<String> {
    raw.split(',')
        .map(str::trim)
        .filter(|part| !part.is_empty())
        .map(str::to_string)
        .collect()
}

impl XbabelHubView {
    pub(crate) fn render_personen(&mut self, cx: &mut Context<Self>) -> impl IntoElement {
        let selected = self
            .hub
            .person_sheet()
            .and_then(|sheet| sheet.person_id.clone());
        let search_error = self
            .hub
            .people_search()
            .personen_error()
            .map(str::to_string);
        let rows = self.hub.personen_search_rows();
        let paints = self.chats_and_calls_paints();
        let new_open = self.personen_new_open;
        let new_source = self.personen_new_source.clone();
        let sources = self.hub.switched_on_address_book_sources();
        let header = self.hub.personen_list_header();
        let placeholder = self.hub.personen_list_placeholder();
        let directory_heading = self.hub.personen_directory_heading();
        let unread = surface::today_unread_surface();
        let text_primary = surface_rgba(surface::ObsidianText::Primary.color());
        let text_secondary = surface_rgba(surface::ObsidianText::Secondary.color());
        let text_muted = surface_rgba(surface::ObsidianText::Muted.color());
        let champagne = surface_rgba(surface::ObsidianAccent::Champagne.color());
        let body_size = px(f32::from(self.step_size(surface::ShellStep::Body)));
        let meta_size = px(f32::from(self.step_size(surface::ShellStep::Meta)));
        let row_bg = surface_rgba(unread.row_bg);
        let row_hover_bg = surface_rgba(unread.row_hover_bg);
        let row_border = surface_rgba(unread.row_border);
        let header_row = h_flex()
            .id("personen-header")
            .h(px(50.))
            .flex_none()
            .px(px(14.))
            .items_center()
            .justify_between()
            .border_b_1()
            .border_color(surface_rgba(surface::ObsidianBorder::Subtle.color()))
            .child(
                h_flex()
                    .items_center()
                    .gap(px(8.))
                    .child(
                        svg()
                            .path(surface::LucideIcon::Users.asset_path())
                            .size(px(15.))
                            .text_color(text_secondary),
                    )
                    .child(
                        div()
                            .font_family("Inter")
                            .text_size(px(14.))
                            .font_weight(FontWeight::SEMIBOLD)
                            .text_color(text_primary)
                            .child(header.title),
                    )
                    .child(
                        div()
                            .px(px(7.))
                            .py(px(1.))
                            .rounded_full()
                            .bg(surface_rgba(unread.muted_pill_bg))
                            .border_1()
                            .border_color(surface_rgba(unread.muted_pill_border))
                            .font_family("JetBrains Mono")
                            .text_size(px(11.))
                            .font_weight(FontWeight::SEMIBOLD)
                            .text_color(surface_rgba(unread.muted_pill_text))
                            .child(header.count.to_string()),
                    ),
            )
            .child(self.obsidian_icon_button(
                "personen-new",
                surface::LucideIcon::UserPlus,
                self.hub.personen_new_label(),
                |this, _, _| {
                    this.personen_new_open = !this.personen_new_open;
                    this.personen_edit_source = None;
                    if !this.personen_new_open {
                        this.hub.cancel_new_person();
                        this.personen_new_source = None;
                    }
                },
                cx,
            ));
        let mut list = v_flex()
            .id("personen-list")
            .w(px(320.))
            .h_full()
            .flex_none()
            .overflow_y_scroll()
            .bg(surface_rgba(surface::ObsidianElevation::Panel.color()))
            .border_r_1()
            .border_color(surface_rgba(surface::ObsidianBorder::Subtle.color()))
            .child(header_row)
            .child(
                div()
                    .id("personen-search")
                    .px(px(10.))
                    .py(px(8.))
                    .child(Input::new(&self.personen_search_input)),
            );
        let mut rows_column = v_flex().px(px(10.)).pb(px(10.)).gap(px(6.));
        if new_open {
            list = list
                .child(Input::new(&self.personen_write_name))
                .child(Input::new(&self.personen_write_email))
                .child(Input::new(&self.personen_write_phone));
            for source in &sources {
                let source_id = source.id.clone();
                let selected_source = new_source.as_deref() == Some(source.id.as_str());
                list = list.child(Self::navigation_control(
                    format!("personen-new-source-{}", source.id),
                    source.name.clone(),
                    selected_source,
                    move |this, _, cx| {
                        this.personen_new_source = Some(source_id.clone());
                        cx.notify();
                    },
                    cx,
                ));
            }
            list = list
                .child(Self::shell_action(
                    "personen-new-save",
                    self.hub.personen_save_label(),
                    surface::ShellAction::OpenPerson,
                    &paints,
                    |this, _, cx| {
                        let Some(source_id) = this.personen_new_source.clone() else {
                            return;
                        };
                        let name = this.personen_write_name.read(cx).value().to_string();
                        let emails = comma_fields(&this.personen_write_email.read(cx).value());
                        let phones = comma_fields(&this.personen_write_phone.read(cx).value());
                        this.hub
                            .stage_new_person(&name, &emails, &phones, &source_id);
                        if this.hub.confirm_new_person() {
                            this.personen_new_open = false;
                            this.personen_new_source = None;
                        }
                        cx.notify();
                    },
                    cx,
                ))
                .child(Self::shell_action(
                    "personen-new-cancel",
                    self.hub.neuer_chat_cancel_label(),
                    surface::ShellAction::Back,
                    &paints,
                    |this, _, cx| {
                        this.hub.cancel_new_person();
                        this.personen_new_open = false;
                        this.personen_new_source = None;
                        cx.notify();
                    },
                    cx,
                ));
        }
        if let Some(search_error) = search_error {
            let warning = surface::status(surface::StatusRole::Warning);
            list = list.child(
                div()
                    .id("personen-search-error")
                    .px_2()
                    .text_color(surface_rgba(warning.color))
                    .child(search_error),
            );
        }
        let mut directory_heading_shown = false;
        for (index, row) in rows.into_iter().enumerate() {
            match row {
                PersonenListEntry::Person(row) => {
                    let person_id = row.person_id.clone();
                    let active = selected.as_ref() == Some(&row.person_id);
                    let avatar = crate::ui_calendar::obsidian_avatar(
                        crate::ui_calendar::ObsidianAvatarProps {
                            image: row.image.as_deref(),
                            initials: crate::ui_call_cockpit::call_participant_monogram(
                                &row.display_name,
                            ),
                            shape: surface::AvatarShape::Circle,
                            size: px(34.),
                            text_size: meta_size,
                            bg_override: Some(surface_rgba(unread.avatar_bg)),
                            border_override: Some(surface_rgba(unread.avatar_border)),
                            text_color_override: Some(text_primary),
                        },
                    );
                    let detail = row.emails_or_phones.first().cloned();
                    rows_column = rows_column.child(
                        h_flex()
                            .id(("personen-row", index))
                            .relative()
                            .items_center()
                            .gap(px(10.))
                            .p(px(9.))
                            .rounded(px(7.))
                            .bg(row_bg)
                            .border_1()
                            .border_color(if active {
                                surface_rgba(unread.count_pill_border)
                            } else {
                                row_border
                            })
                            .cursor_pointer()
                            .hover(move |s| s.bg(row_hover_bg))
                            .on_click(cx.listener(move |this, _, _, cx| {
                                this.hub
                                    .choose_personen_row(&person_id, Utc::now().timestamp());
                                cx.notify();
                            }))
                            .when(active, |card| {
                                card.child(
                                    div()
                                        .absolute()
                                        .left(px(0.))
                                        .top(px(9.))
                                        .bottom(px(9.))
                                        .w(px(2.))
                                        .rounded_full()
                                        .bg(champagne),
                                )
                            })
                            .child(avatar)
                            .child(
                                v_flex()
                                    .flex_1()
                                    .min_w_0()
                                    .gap(px(2.))
                                    .child(
                                        div()
                                            .font_family("Inter")
                                            .text_size(body_size)
                                            .font_weight(FontWeight::MEDIUM)
                                            .text_color(text_primary)
                                            .truncate()
                                            .child(row.display_name),
                                    )
                                    .when_some(detail, |body, detail| {
                                        body.child(
                                            div()
                                                .font_family("Inter")
                                                .text_size(meta_size)
                                                .text_color(text_muted)
                                                .truncate()
                                                .child(detail),
                                        )
                                    }),
                            ),
                    );
                }
                PersonenListEntry::Directory {
                    directory_person,
                    account_label,
                    offers_add,
                } => {
                    if !directory_heading_shown {
                        directory_heading_shown = true;
                        rows_column = rows_column.child(
                            div()
                                .id("personen-directory-heading")
                                .pt(px(8.))
                                .px(px(4.))
                                .font_family("Inter")
                                .text_size(px(11.))
                                .font_weight(FontWeight::SEMIBOLD)
                                .text_color(text_muted)
                                .child(directory_heading.to_uppercase()),
                        );
                    }
                    let chat_person = directory_person.clone();
                    let call_person = directory_person.clone();
                    let add_person = directory_person.clone();
                    let avatar = crate::ui_calendar::obsidian_avatar(
                        crate::ui_calendar::ObsidianAvatarProps {
                            image: None,
                            initials: crate::ui_call_cockpit::call_participant_monogram(
                                &directory_person.display_name,
                            ),
                            shape: surface::AvatarShape::Circle,
                            size: px(30.),
                            text_size: meta_size,
                            bg_override: Some(surface_rgba(unread.avatar_bg)),
                            border_override: Some(surface_rgba(unread.avatar_border)),
                            text_color_override: Some(text_secondary),
                        },
                    );
                    let mut actions = h_flex()
                        .flex_none()
                        .gap(px(4.))
                        .child(self.obsidian_icon_button(
                            format!("personen-directory-{index}"),
                            surface::LucideIcon::MessageSquare,
                            self.hub.neuer_chat_label(),
                            move |this, _, _| {
                                let _ = this.hub.open_personen_directory_chat(&chat_person);
                            },
                            cx,
                        ))
                        .child(self.obsidian_icon_button(
                            format!("personen-directory-call-{index}"),
                            surface::LucideIcon::Phone,
                            self.hub.chats_place_call_label().to_string(),
                            move |this, _, _| {
                                let _ = this.hub.call_personen_directory_person(
                                    &call_person,
                                    xbabel_core::CallStartMedia::Audio,
                                );
                            },
                            cx,
                        ));
                    if offers_add {
                        actions = actions.child(self.obsidian_icon_button(
                            format!("personen-directory-add-{index}"),
                            surface::LucideIcon::UserPlus,
                            self.hub.personen_add_label(),
                            move |this, _, _| {
                                let _ = this.hub.save_directory_person(&add_person);
                            },
                            cx,
                        ));
                    }
                    rows_column = rows_column.child(
                        h_flex()
                            .id(("personen-directory-row", index))
                            .items_center()
                            .gap(px(10.))
                            .p(px(8.))
                            .rounded(px(7.))
                            .border_1()
                            .border_color(row_border)
                            .hover(move |s| s.bg(row_hover_bg))
                            .child(avatar)
                            .child(
                                v_flex()
                                    .flex_1()
                                    .min_w_0()
                                    .gap(px(2.))
                                    .child(
                                        div()
                                            .font_family("Inter")
                                            .text_size(body_size)
                                            .text_color(text_primary)
                                            .truncate()
                                            .child(directory_person.display_name.clone()),
                                    )
                                    .child(
                                        div()
                                            .font_family("Inter")
                                            .text_size(meta_size)
                                            .text_color(text_muted)
                                            .truncate()
                                            .child(account_label),
                                    ),
                            )
                            .child(actions),
                    );
                }
            }
        }
        if let Some(sentence) = placeholder {
            rows_column = rows_column.child(self.obsidian_empty_state(
                "personen-empty",
                surface::LucideIcon::Users,
                sentence,
            ));
        }
        list = list.child(rows_column);

        h_flex()
            .id("personen-section")
            .flex_1()
            .h_full()
            .min_w_0()
            .items_stretch()
            .child(list)
            .child(self.render_person_sheet(cx))
    }

    pub(crate) fn render_person_sheet(&mut self, cx: &mut Context<Self>) -> impl IntoElement {
        let Some(sheet) = self.hub.person_sheet().cloned() else {
            let sentence = self.hub.person_sheet_placeholder().unwrap_or_default();
            return div()
                .id("person-sheet-empty")
                .flex_1()
                .h_full()
                .flex()
                .items_center()
                .justify_center()
                .child(self.obsidian_empty_state(
                    "person-sheet-placeholder",
                    surface::LucideIcon::Users,
                    sentence,
                ));
        };
        let shell = surface::page_shell(surface::ShellPage::PersonSheet);
        let card = surface_rgba(shell.card);
        let title = self.shell_face(surface::ShellPage::PersonSheet, surface::ShellStep::Title);
        let body_face = self.shell_face(surface::ShellPage::PersonSheet, surface::ShellStep::Body);
        let meta = self.shell_face(surface::ShellPage::PersonSheet, surface::ShellStep::Meta);
        let warning = surface::status(surface::StatusRole::Warning);
        let paints = self.chats_and_calls_paints();
        let path_buttons = self.hub.person_path_buttons();

        let mut list = v_flex().gap_1().w_full();
        if let Some(person_id) = sheet.person_id.clone() {
            let fields = self.hub.person_address_book_source_fields(&person_id);
            let on_source: Vec<String> = fields
                .iter()
                .map(|source| source.source_id.clone())
                .collect();
            let editing = self.personen_edit_source.clone();
            let switched_on = self.hub.switched_on_address_book_sources();
            let reconcile_selected = self.personen_reconcile_selected.clone();
            for (index, source) in fields.into_iter().enumerate() {
                let detail = format!(
                    "{}  {}  {}",
                    source.source_name,
                    source.emails.join(", "),
                    source.phones.join(", ")
                );
                let edit_id = source.source_id.clone();
                let remove_id = source.source_id.clone();
                let remove_person = person_id.clone();
                list = list.child(
                    div()
                        .id(SharedString::from(format!(
                            "person-source-{index}-{}",
                            source.source_id
                        )))
                        .child(Self::shell_text(body_face, source.display_name))
                        .child(Self::shell_text(meta, detail))
                        .child(Self::shell_action(
                            format!("person-source-edit-{index}"),
                            self.hub.personen_edit_label(),
                            surface::ShellAction::OpenPerson,
                            &paints,
                            move |this, _, cx| {
                                this.personen_new_open = false;
                                this.hub.cancel_new_person();
                                this.personen_edit_source = Some(edit_id.clone());
                                cx.notify();
                            },
                            cx,
                        ))
                        .child(Self::shell_action(
                            format!("person-source-remove-{index}"),
                            self.hub.personen_remove_label(),
                            surface::ShellAction::Back,
                            &paints,
                            move |this, _, cx| {
                                let _ = this.hub.remove_person_from_address_book_source(
                                    &remove_person,
                                    &remove_id,
                                );
                                cx.notify();
                            },
                            cx,
                        )),
                );
            }
            if editing.is_some() {
                let save_person = person_id.clone();
                list = list
                    .child(Self::shell_action(
                        "person-source-save",
                        self.hub.personen_save_label(),
                        surface::ShellAction::OpenPerson,
                        &paints,
                        move |this, _, cx| {
                            let Some(source_id) = this.personen_edit_source.clone() else {
                                return;
                            };
                            let _ = this
                                .hub
                                .replace_person_on_address_book_source(&save_person, &source_id);
                            this.personen_edit_source = None;
                            cx.notify();
                        },
                        cx,
                    ))
                    .child(Self::shell_action(
                        "person-source-cancel",
                        self.hub.neuer_chat_cancel_label(),
                        surface::ShellAction::Back,
                        &paints,
                        |this, _, cx| {
                            this.personen_edit_source = None;
                            cx.notify();
                        },
                        cx,
                    ));
            }
            for (index, source) in switched_on.iter().enumerate() {
                if on_source.iter().any(|id| id == &source.id) {
                    continue;
                }
                let source_id = source.id.clone();
                let add_person = person_id.clone();
                list = list.child(Self::shell_action(
                    format!("person-source-add-{index}"),
                    format!(
                        "{}  {}",
                        self.hub.personen_add_to_source_label(),
                        source.name
                    ),
                    surface::ShellAction::OpenPerson,
                    &paints,
                    move |this, _, cx| {
                        let _ = this
                            .hub
                            .add_person_to_address_book_source(&add_person, &source_id);
                        cx.notify();
                    },
                    cx,
                ));
            }
            for (index, source) in switched_on.iter().enumerate() {
                let source_id = source.id.clone();
                let selected = reconcile_selected.iter().any(|id| id == &source.id);
                list = list.child(Self::navigation_control(
                    format!("person-reconcile-source-{index}"),
                    source.name.clone(),
                    selected,
                    move |this, _, cx| {
                        if let Some(pos) = this
                            .personen_reconcile_selected
                            .iter()
                            .position(|id| id == &source_id)
                        {
                            this.personen_reconcile_selected.remove(pos);
                        } else {
                            this.personen_reconcile_selected.push(source_id.clone());
                        }
                        cx.notify();
                    },
                    cx,
                ));
            }
            let reconcile_person = person_id.clone();
            list = list.child(Self::shell_action(
                "person-reconcile",
                self.hub.personen_reconcile_label(),
                surface::ShellAction::OpenPerson,
                &paints,
                move |this, _, cx| {
                    let source_ids = this.personen_reconcile_selected.clone();
                    let _ = this
                        .hub
                        .reconcile_person_onto_selected_address_book_sources(
                            &reconcile_person,
                            &source_ids,
                        );
                    cx.notify();
                },
                cx,
            ));
        }
        if let Some(reason) = &sheet.empty_reason {
            list = list.child(
                div()
                    .text_color(surface_rgba(warning.color))
                    .when_some(warning.button_background, |row, background| {
                        row.bg(surface_rgba(background))
                    })
                    .child(reason.clone()),
            );
        }
        for message in &sheet.messages {
            let id = message.id.clone();
            let subject = message.subject.clone();
            let snippet = message.snippet.clone();
            let opened = sheet.opened_ids.contains(&id);
            list = list.child(
                div()
                    .id(SharedString::from(format!("mail-row-{id}")))
                    .px_2()
                    .py_1()
                    .rounded_md()
                    .bg(card)
                    .when(opened, |row| {
                        row.bg(surface_rgba(surface::ChromeRole::QuietGoldTint.color()))
                    })
                    .cursor_pointer()
                    .on_click(cx.listener(move |this, _, _, cx| {
                        let _ = this.hub.open_mail_message_in_sheet(&id, None, Vec::new());
                        cx.notify();
                    }))
                    .child(Self::shell_text(
                        body_face,
                        if subject.is_empty() {
                            self.hub.person_missing_subject().to_string()
                        } else {
                            subject
                        },
                    ))
                    .child(Self::shell_text(meta, snippet)),
            );
        }

        let body = sheet.selected_body.clone().unwrap_or_default();
        let attachments = sheet
            .selected_attachments
            .iter()
            .map(|a| format!("{} ({} B)", a.name, a.size_bytes))
            .collect::<Vec<_>>()
            .join(", ");

        v_flex()
            .id("person-sheet")
            .gap_2()
            .p_3()
            .w_full()
            .bg(surface_rgba(surface::ObsidianElevation::Panel.color()))
            .border_1()
            .border_color(surface_rgba(surface::ObsidianBorder::Default.color()))
            .rounded_md()
            .child(
                h_flex()
                    .items_center()
                    .justify_between()
                    .gap_2()
                    .child(
                        h_flex()
                            .items_center()
                            .gap_2()
                            .child(crate::ui_calendar::obsidian_avatar(
                                crate::ui_calendar::ObsidianAvatarProps {
                                    image: sheet.image.as_deref(),
                                    initials: crate::ui_call_cockpit::call_participant_monogram(
                                        &sheet.display_name,
                                    ),
                                    shape: surface::AvatarShape::Circle,
                                    size: px(40.),
                                    text_size: px(14.),
                                    bg_override: None,
                                    border_override: None,
                                    text_color_override: None,
                                },
                            ))
                            .child(Self::shell_text(
                                title,
                                self.hub.person_sheet_heading().unwrap_or_else(|| {
                                    self.hub.person_sheet_title(&sheet.display_name)
                                }),
                            )),
                    )
                    .child(Self::shell_action(
                        "person-sheet-close",
                        self.hub.person_close(),
                        surface::ShellAction::ClosePerson,
                        &paints,
                        |this, _, cx| {
                            this.hub.close_person_sheet();
                            cx.notify();
                        },
                        cx,
                    )),
            )
            .when(!path_buttons.is_empty(), |card| {
                let mut row = h_flex().id("person-path-buttons").gap_2();
                for (index, button) in path_buttons.iter().enumerate() {
                    let label = button.label.clone();
                    row = row.child(Self::shell_action(
                        format!("person-path-{index}"),
                        label,
                        surface::ShellAction::OpenPerson,
                        &paints,
                        move |this, _, cx| {
                            let _ = this.hub.activate_person_path(index);
                            cx.notify();
                        },
                        cx,
                    ));
                }
                card.child(row)
            })
            .child(list)
            .when(!body.is_empty(), |el| {
                el.child(
                    div()
                        .mt_2()
                        .p_2()
                        .rounded_md()
                        .bg(card)
                        .border_1()
                        .border_color(surface_rgba(surface::ObsidianBorder::Subtle.color()))
                        .text_color(surface_rgba(surface::ObsidianText::Primary.color()))
                        .child(body),
                )
            })
            .when(!attachments.is_empty(), |el| {
                el.child(Self::shell_text(meta, attachments))
            })
    }
}
