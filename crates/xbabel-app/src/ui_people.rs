//! Person sheet UI for mail-on-participant (ADR-0007).

use crate::controller::PersonenListEntry;
use crate::*;

impl XbabelHubView {
    pub(crate) fn render_personen(&mut self, cx: &mut Context<Self>) -> impl IntoElement {
        let selected = self
            .hub
            .person_sheet()
            .and_then(|sheet| sheet.person_id.clone());
        let search_error = self.hub.personen_search_error().map(str::to_string);
        let rows = self.hub.personen_search_rows();
        let mut list = v_flex()
            .id("personen-list")
            .w(px(320.))
            .h_full()
            .flex_none()
            .overflow_y_scroll()
            .child(
                div()
                    .id("personen-search")
                    .px_2()
                    .py_1()
                    .child(Input::new(&self.personen_search_input)),
            );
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
        for (index, row) in rows.into_iter().enumerate() {
            match row {
                PersonenListEntry::Person(row) => {
                    let person_id = row.person_id.clone();
                    let active = selected.as_ref() == Some(&row.person_id);
                    let detail = row.emails_or_phones.join(", ");
                    let label = if detail.is_empty() {
                        row.display_name
                    } else {
                        format!("{}  {detail}", row.display_name)
                    };
                    list = list.child(Self::navigation_control(
                        format!("personen-row-{index}"),
                        label,
                        active,
                        move |this, _, cx| {
                            this.hub
                                .choose_personen_row(&person_id, Utc::now().timestamp());
                            cx.notify();
                        },
                        cx,
                    ));
                }
                PersonenListEntry::Directory {
                    directory_person,
                    account_label,
                    offers_add: _,
                } => {
                    let label = format!("{}  {account_label}", directory_person.display_name);
                    let chat_person = directory_person.clone();
                    let call_person = directory_person.clone();
                    list = list.child(Self::navigation_control(
                        format!("personen-directory-{index}"),
                        label,
                        false,
                        move |this, _, cx| {
                            let _ = this.hub.open_personen_directory_chat(&chat_person);
                            cx.notify();
                        },
                        cx,
                    ));
                    let call_label = self.hub.chats_place_call_label().to_string();
                    list = list.child(Self::navigation_control(
                        format!("personen-directory-call-{index}"),
                        call_label,
                        false,
                        move |this, _, cx| {
                            let _ = this.hub.call_personen_directory_person(
                                &call_person,
                                xbabel_core::CallStartMedia::Audio,
                            );
                            cx.notify();
                        },
                        cx,
                    ));
                }
            }
        }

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
            return div().id("person-sheet-empty");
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
        if let Some(person_id) = &sheet.person_id {
            for (index, source) in self
                .hub
                .person_address_book_source_fields(person_id)
                .into_iter()
                .enumerate()
            {
                let detail = format!(
                    "{}  {}  {}",
                    source.source_name,
                    source.emails.join(", "),
                    source.phones.join(", ")
                );
                list = list.child(
                    div()
                        .id(SharedString::from(format!(
                            "person-source-{index}-{}",
                            source.source_id
                        )))
                        .child(Self::shell_text(body_face, source.display_name))
                        .child(Self::shell_text(meta, detail)),
                );
            }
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
                    .justify_between()
                    .child(Self::shell_text(
                        title,
                        self.hub.person_sheet_title(&sheet.display_name),
                    ))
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
