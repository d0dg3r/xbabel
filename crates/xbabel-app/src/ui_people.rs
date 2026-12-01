//! Person sheet UI for mail-on-participant (ADR-0007).

use crate::*;

impl XbabelHubView {
    pub(crate) fn render_person_sheet(&mut self, cx: &mut Context<Self>) -> impl IntoElement {
        let Some(sheet) = self.hub.person_sheet().cloned() else {
            return div().id("person-sheet-empty");
        };

        let mut list = v_flex().gap_1().w_full();
        if let Some(reason) = &sheet.empty_reason {
            list = list.child(
                div()
                    .text_color(rgb(AMBER_WARN_TEXT))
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
                    .bg(rgb(if opened { CARD_BG } else { PANEL_BG }))
                    .cursor_pointer()
                    .on_click(cx.listener(move |this, _, _, cx| {
                        let _ = this.hub.open_mail_message_in_sheet(&id, None, Vec::new());
                        cx.notify();
                    }))
                    .child(
                        div()
                            .text_color(rgb(TEXT_MAIN))
                            .child(if subject.is_empty() {
                                "(ohne Betreff)".to_string()
                            } else {
                                subject
                            }),
                    )
                    .child(div().text_color(rgb(TEXT_MUTED)).child(snippet)),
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
            .bg(rgb(PANEL_BG))
            .rounded_md()
            .child(
                h_flex()
                    .justify_between()
                    .child(
                        div()
                            .text_color(rgb(GOLD))
                            .child(format!("Person · {}", sheet.display_name)),
                    )
                    .child(
                        div()
                            .id("person-sheet-close")
                            .cursor_pointer()
                            .text_color(rgb(TEXT_MUTED))
                            .child("Schliessen")
                            .on_click(cx.listener(|this, _, _, cx| {
                                this.hub.close_person_sheet();
                                cx.notify();
                            })),
                    ),
            )
            .child(list)
            .when(!body.is_empty(), |el| {
                el.child(
                    div()
                        .mt_2()
                        .p_2()
                        .rounded_md()
                        .bg(rgb(CARD_BG))
                        .text_color(rgb(TEXT_MAIN))
                        .child(body),
                )
            })
            .when(!attachments.is_empty(), |el| {
                el.child(div().text_color(rgb(TEXT_MUTED)).child(attachments))
            })
    }
}
