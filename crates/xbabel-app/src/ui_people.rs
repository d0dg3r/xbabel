//! Person sheet UI for mail-on-participant (ADR-0007).

use crate::controller::PersonenListEntry;
use crate::controller::PersonenNewEntry;
use crate::ui_calendar::Segment;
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
        let new_open = self.hub.personen_new_entry_open();
        let header = self.hub.personen_list_header();
        let placeholder = self.hub.personen_list_placeholder();
        let directory_heading = self.hub.personen_directory_heading();
        let unread = surface::today_unread_surface();
        let text_primary = surface_rgba(surface::ObsidianText::Primary.color());
        let text_secondary = surface_rgba(surface::ObsidianText::Secondary.color());
        let text_muted = surface_rgba(surface::ObsidianText::Muted.color());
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
                    let open = this.hub.toggle_personen_new_entry();
                    this.personen_edit_source = None;
                    if !open {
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
            list = list.child(self.render_personen_new_entry(cx));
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
                    let detail = row.emails_or_phones.first().cloned();
                    let initials = crate::surface::monogram(&row.display_name);
                    rows_column = rows_column.child(self.obsidian_row_card(
                        crate::ui_calendar::RowCard {
                            id: ("personen-row", index).into(),
                            image: row.image,
                            initials,
                            shape: surface::AvatarShape::Circle,
                            name: row.display_name.into(),
                            secondary: detail.map(Into::into),
                            spoken: None,
                            place: None,
                            active,
                            trailing: None,
                            on_click: Some(Box::new(move |this, _, _| {
                                this.hub
                                    .choose_personen_row(&person_id, Utc::now().timestamp());
                            })),
                        },
                        cx,
                    ));
                }
                PersonenListEntry::Directory {
                    directory_person,
                    offers_add,
                    ..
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
                                .child(directory_heading),
                        );
                    }
                    let chat_person = directory_person.clone();
                    let call_person = directory_person.clone();
                    let add_person = directory_person.clone();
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
                                // `false` is a duplicate; a failed cache write is noted by the Hub.
                                let _ = this.hub.save_directory_person(&add_person);
                            },
                            cx,
                        ));
                    }
                    let initials = crate::surface::monogram(&directory_person.display_name);
                    let secondary = self.hub.personen_directory_secondary(&directory_person);
                    rows_column = rows_column.child(self.obsidian_row_card(
                        crate::ui_calendar::RowCard {
                            id: ("personen-directory-row", index).into(),
                            image: None,
                            initials,
                            shape: surface::AvatarShape::Circle,
                            name: directory_person.display_name.clone().into(),
                            secondary: secondary.map(Into::into),
                            spoken: None,
                            place: None,
                            active: false,
                            trailing: Some(actions.into_any_element()),
                            on_click: None,
                        },
                        cx,
                    ));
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

    /// `UserPlus` card: the labelled new-**Person** form with its **AddressBookSource** choice,
    /// or the hint that opens **Settings** when no address book is switched on.
    fn render_personen_new_entry(&mut self, cx: &mut Context<Self>) -> AnyElement {
        let text_primary = surface_rgba(surface::ObsidianText::Primary.color());
        let text_muted = surface_rgba(surface::ObsidianText::Muted.color());
        let body_size = px(f32::from(self.step_size(surface::ShellStep::Body)));
        let paints = self.chats_and_calls_paints();
        let card = v_flex()
            .id("personen-new-card")
            .mx(px(10.))
            .mb(px(8.))
            .p(px(12.))
            .gap(px(8.))
            .rounded(px(10.))
            .bg(surface_rgba(surface::ObsidianElevation::Elevated.color()))
            .border_1()
            .border_color(surface_rgba(surface::ObsidianBorder::Default.color()));
        let field_label = |text: &'static str| {
            div()
                .font_family("Inter")
                .text_size(px(11.))
                .font_weight(FontWeight::SEMIBOLD)
                .text_color(text_muted)
                .child(text)
        };
        match self.hub.personen_new_entry() {
            PersonenNewEntry::Hint(hint) => card
                .child(
                    div()
                        .font_family("Inter")
                        .text_size(body_size)
                        .text_color(text_primary)
                        .child(hint.sentence),
                )
                .child(
                    h_flex()
                        .items_center()
                        .gap(px(6.))
                        .child(
                            svg()
                                .path(hint.settings_area.icon().asset_path())
                                .size(px(14.))
                                .text_color(text_muted),
                        )
                        .child(Self::shell_action(
                            "personen-new-hint-settings",
                            hint.action,
                            surface::ShellAction::OpenPerson,
                            &paints,
                            |this, _, cx| {
                                this.hub.open_personen_address_book_settings();
                                cx.notify();
                            },
                            cx,
                        )),
                )
                .into_any_element(),
            PersonenNewEntry::Form(form) => {
                let chosen_is_listed = self
                    .personen_new_source
                    .as_ref()
                    .is_some_and(|id| form.sources.iter().any(|source| &source.id == id));
                if !chosen_is_listed {
                    self.personen_new_source = form.sources.first().map(|source| source.id.clone());
                }
                let chosen = self.personen_new_source.clone();
                let segments = form
                    .sources
                    .iter()
                    .map(|source| {
                        let source_id = source.id.clone();
                        Segment {
                            id: SharedString::from(format!("personen-new-source-{}", source.id))
                                .into(),
                            label: source.name.clone().into(),
                            active: chosen.as_deref() == Some(source.id.as_str()),
                            on_click: Box::new(move |this, _, cx| {
                                this.personen_new_source = Some(source_id.clone());
                                cx.notify();
                            }),
                        }
                    })
                    .collect();
                card.child(field_label(form.name_label))
                    .child(Input::new(&self.personen_write_name))
                    .child(field_label(form.email_label))
                    .child(Input::new(&self.personen_write_email))
                    .child(field_label(form.phone_label))
                    .child(Input::new(&self.personen_write_phone))
                    .child(field_label(form.source_label))
                    .child(self.obsidian_segmented_control("personen-new-source", segments, cx))
                    .child(
                        h_flex()
                            .pt(px(4.))
                            .gap(px(6.))
                            .justify_end()
                            .child(Self::shell_action(
                                "personen-new-cancel",
                                self.hub.neuer_chat_cancel_label(),
                                surface::ShellAction::Back,
                                &paints,
                                |this, _, cx| {
                                    this.hub.cancel_new_person();
                                    this.hub.close_personen_new_entry();
                                    this.personen_new_source = None;
                                    cx.notify();
                                },
                                cx,
                            ))
                            .child(Self::shell_action(
                                "personen-new-save",
                                self.hub.personen_save_label(),
                                surface::ShellAction::OpenPerson,
                                &paints,
                                |this, _, cx| {
                                    let Some(source_id) = this.personen_new_source.clone() else {
                                        return;
                                    };
                                    let name =
                                        this.personen_write_name.read(cx).value().to_string();
                                    let emails =
                                        comma_fields(&this.personen_write_email.read(cx).value());
                                    let phones =
                                        comma_fields(&this.personen_write_phone.read(cx).value());
                                    this.hub
                                        .stage_new_person(&name, &emails, &phones, &source_id);
                                    if this.hub.confirm_new_person() {
                                        this.hub.close_personen_new_entry();
                                        this.personen_new_source = None;
                                    }
                                    cx.notify();
                                },
                                cx,
                            )),
                    )
                    .into_any_element()
            }
        }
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
        let mut actions = h_flex()
            .id("person-detail-actions")
            .items_center()
            .gap(px(6.));
        for action in self.hub.person_detail_actions() {
            let index = action.path_index;
            actions = actions.child(self.obsidian_marked_icon_button(
                format!("person-path-{index}"),
                action.icon,
                Some(action.provider),
                action.tooltip,
                move |this, _, _| {
                    let _ = this.hub.activate_person_path(index);
                },
                cx,
            ));
        }
        actions = actions.child(self.obsidian_icon_button(
            "person-sheet-close",
            surface::LucideIcon::Close,
            self.hub.person_close(),
            |this, _, _| this.hub.close_person_sheet(),
            cx,
        ));
        let text_muted = surface_rgba(surface::ObsidianText::Muted.color());
        let mut reach_rows = v_flex().id("person-detail-rows").gap(px(2.));
        for (index, row) in self.hub.person_detail_rows().into_iter().enumerate() {
            reach_rows = reach_rows.child(
                h_flex()
                    .id(("person-detail-row", index))
                    .items_center()
                    .gap(px(8.))
                    .px(px(10.))
                    .py(px(6.))
                    .rounded(px(8.))
                    .bg(card)
                    .child(
                        svg()
                            .path(row.icon.asset_path())
                            .size(px(14.))
                            .text_color(text_muted),
                    )
                    .child(Self::shell_text(body_face, row.value)),
            );
        }

        let mut list = v_flex().gap(px(6.)).w_full();
        if let Some(person_id) = sheet.person_id.clone() {
            list = list.child(self.render_person_detail_sources(&person_id, card, cx));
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
                    .spoken(
                        SharedString::from(format!("mail-row-{id}")),
                        Role::ListItem,
                        format!("{subject}, {snippet}"),
                    )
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
                                    initials: crate::surface::monogram(&sheet.display_name),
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
                                self.hub
                                    .person_detail_heading()
                                    .unwrap_or_else(|| sheet.display_name.clone()),
                            )),
                    )
                    .child(actions),
            )
            .child(reach_rows)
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

    /// The **AddressBookSource** cards under the rows: Edit / Remove on a source that holds the
    /// **Person**, Add on a switched-on one that does not, then the reconcile choice. Each write
    /// goes to the one source it names (ADR-0028).
    fn render_person_detail_sources(
        &mut self,
        person_id: &xbabel_core::PersonId,
        card: Rgba,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        let body_face = self.shell_face(surface::ShellPage::PersonSheet, surface::ShellStep::Body);
        let meta = self.shell_face(surface::ShellPage::PersonSheet, surface::ShellStep::Meta);
        let text_muted = surface_rgba(surface::ObsidianText::Muted.color());
        let editing = self.personen_edit_source.clone();
        let mut section = v_flex()
            .id("person-detail-sources")
            .gap(px(4.))
            .pt(px(8.))
            .child(
                div()
                    .font_family("Inter")
                    .text_size(px(11.))
                    .font_weight(FontWeight::SEMIBOLD)
                    .text_color(text_muted)
                    .child(self.hub.person_detail_sources_heading()),
            );
        let sources = self.hub.person_detail_sources();
        for (index, source) in sources.iter().enumerate() {
            let mut buttons = h_flex().flex_none().items_center().gap(px(6.));
            if !source.holds_person {
                let add_person = person_id.clone();
                let source_id = source.source_id.clone();
                buttons = buttons.child(self.obsidian_text_button(
                    format!("person-source-add-{index}"),
                    Some(surface::LucideIcon::Plus),
                    self.hub.personen_add_label(),
                    move |this, _, _| {
                        let _ = this
                            .hub
                            .add_person_to_address_book_source(&add_person, &source_id);
                    },
                    cx,
                ));
            } else if editing.as_deref() == Some(source.source_id.as_str()) {
                let save_person = person_id.clone();
                buttons = buttons
                    .child(self.obsidian_text_button(
                        "person-source-cancel",
                        None,
                        self.hub.neuer_chat_cancel_label(),
                        |this, _, _| this.personen_edit_source = None,
                        cx,
                    ))
                    .child(self.obsidian_text_button(
                        "person-source-save",
                        Some(surface::LucideIcon::Check),
                        self.hub.personen_save_label(),
                        move |this, _, _| {
                            let Some(source_id) = this.personen_edit_source.clone() else {
                                return;
                            };
                            let _ = this
                                .hub
                                .replace_person_on_address_book_source(&save_person, &source_id);
                            this.personen_edit_source = None;
                        },
                        cx,
                    ));
            } else {
                let edit_id = source.source_id.clone();
                let remove_id = source.source_id.clone();
                let remove_person = person_id.clone();
                buttons = buttons
                    .child(self.obsidian_text_button(
                        format!("person-source-edit-{index}"),
                        None,
                        self.hub.personen_edit_label(),
                        move |this, _, _| {
                            this.hub.close_personen_new_entry();
                            this.hub.cancel_new_person();
                            this.personen_edit_source = Some(edit_id.clone());
                        },
                        cx,
                    ))
                    .child(self.obsidian_text_button(
                        format!("person-source-remove-{index}"),
                        None,
                        self.hub.personen_remove_label(),
                        move |this, _, _| {
                            let _ = this
                                .hub
                                .remove_person_from_address_book_source(&remove_person, &remove_id);
                        },
                        cx,
                    ));
            }
            let name_face = if source.holds_person { body_face } else { meta };
            section = section.child(
                h_flex()
                    .id(SharedString::from(format!(
                        "person-source-{index}-{}",
                        source.source_id
                    )))
                    .items_center()
                    .gap(px(8.))
                    .px(px(10.))
                    .py(px(6.))
                    .rounded(px(8.))
                    .bg(card)
                    .child(
                        svg()
                            .path(surface::LucideIcon::Users.asset_path())
                            .size(px(14.))
                            .text_color(text_muted),
                    )
                    .child(
                        v_flex()
                            .flex_1()
                            .min_w_0()
                            .child(Self::shell_text(name_face, source.name.clone()))
                            .when_some(source.note.clone(), |column, note| {
                                column.child(Self::shell_text(meta, note))
                            }),
                    )
                    .child(buttons),
            );
        }
        let reconcile_selected = self.personen_reconcile_selected.clone();
        let segments: Vec<Segment> = sources
            .iter()
            .map(|source| {
                let source_id = source.source_id.clone();
                Segment {
                    id: SharedString::from(format!("person-reconcile-source-{}", source.source_id))
                        .into(),
                    label: source.name.clone().into(),
                    active: reconcile_selected.iter().any(|id| id == &source.source_id),
                    on_click: Box::new(move |this, _, cx| {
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
                    }),
                }
            })
            .collect();
        if !segments.is_empty() {
            let reconcile_person = person_id.clone();
            section = section.child(
                h_flex()
                    .pt(px(4.))
                    .gap(px(8.))
                    .items_center()
                    .child(self.obsidian_segmented_control(
                        "person-reconcile-sources",
                        segments,
                        cx,
                    ))
                    .child(self.obsidian_text_button(
                        "person-reconcile",
                        Some(surface::LucideIcon::RefreshCw),
                        self.hub.personen_reconcile_label(),
                        move |this, _, _| {
                            let source_ids = this.personen_reconcile_selected.clone();
                            let _ = this
                                .hub
                                .reconcile_person_onto_selected_address_book_sources(
                                    &reconcile_person,
                                    &source_ids,
                                );
                        },
                        cx,
                    )),
            );
        }
        section.into_any_element()
    }
}
