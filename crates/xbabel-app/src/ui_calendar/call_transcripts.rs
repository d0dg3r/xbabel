//! The **Transcript**s of native **Call**s at their **Conversation**: a running speech run and
//! one card per stored **Transcript**, with copy and delete (ADR-0036).

use super::*;

/// What «Kopieren» on a **Transcript** card puts on the clipboard.
pub(crate) fn transcript_clipboard_text(hub: &HubController, id: i64) -> Option<String> {
    hub.transcript_copy_text(id)
}

/// «Löschen» on a **Transcript** card. Returns the error line to show, if any.
pub(crate) fn delete_transcript_card(hub: &mut HubController, id: i64) -> Option<String> {
    hub.delete_transcript(id)
        .err()
        .map(|err| hub.settings_shown_message(&err.to_string()))
}

/// «Jetzt schreiben» at the **Conversation**: the **Call**s waiting there go to their speech run.
pub(crate) fn write_transcript_now_at(hub: &mut HubController, conversation_id: &str) {
    hub.write_transcript_now(conversation_id);
}

impl XbabelHubView {
    /// Above the messages of the open **Conversation**: «Jetzt schreiben» for a waiting **Call**,
    /// a running speech run and its stored **Transcript**s. Nothing when it has none of them.
    pub(super) fn render_conversation_transcripts(
        &self,
        conversation_id: &str,
        cx: &mut Context<Self>,
    ) -> Option<AnyElement> {
        let view = self.hub.conversation_transcripts(conversation_id);
        if view.progress.is_none() && view.write_now.is_none() && view.cards.is_empty() {
            return None;
        }
        let card_bg = surface_rgba(surface::ObsidianElevation::Elevated.color());
        let border = surface_rgba(surface::ObsidianBorder::Subtle.color());
        let text_primary = surface_rgba(surface::ObsidianText::Primary.color());
        let text_secondary = surface_rgba(surface::ObsidianText::Secondary.color());
        let text_muted = surface_rgba(surface::ObsidianText::Muted.color());
        let hover_bg = surface_rgba(surface::ObsidianElevation::Hover.color());
        let copy_label = self.hub.transcript_copy_label();
        let delete_label = self.hub.transcript_delete_label();
        let action = move |id: (&'static str, usize), label: &'static str| {
            div()
                .spoken(id, Role::Button, label)
                .px(px(8.))
                .py(px(2.))
                .rounded(px(5.))
                .cursor_pointer()
                .text_size(px(11.5))
                .text_color(text_secondary)
                .hover(move |s| s.bg(hover_bg))
                .child(label)
        };
        let cards = view.cards.into_iter().enumerate().map(|(idx, card)| {
            let id = card.id;
            v_flex()
                .id(("conversation-transcript", idx))
                .gap(px(4.))
                .p(px(10.))
                .rounded(px(7.))
                .bg(card_bg)
                .border_1()
                .border_color(border)
                .child(
                    h_flex()
                        .items_center()
                        .justify_between()
                        .child(
                            div()
                                .text_size(px(12.))
                                .font_weight(FontWeight::SEMIBOLD)
                                .text_color(text_primary)
                                .child(card.heading),
                        )
                        .child(
                            h_flex()
                                .gap(px(4.))
                                .child(action(("transcript-copy", idx), copy_label).on_click(
                                    cx.listener(move |this, _, _, cx| {
                                        if let Some(text) = transcript_clipboard_text(&this.hub, id)
                                        {
                                            cx.write_to_clipboard(gpui::ClipboardItem::new_string(
                                                text,
                                            ));
                                        }
                                    }),
                                ))
                                .child(action(("transcript-delete", idx), delete_label).on_click(
                                    cx.listener(move |this, _, _, cx| {
                                        this.stage_status =
                                            delete_transcript_card(&mut this.hub, id);
                                        cx.notify();
                                    }),
                                )),
                        ),
                )
                .children(card.lines.into_iter().map(|line| {
                    div()
                        .text_size(px(12.))
                        .text_color(text_secondary)
                        .child(line)
                }))
        });
        Some(
            v_flex()
                .id("conversation-transcripts")
                .flex_shrink_0()
                .max_h(px(240.))
                .overflow_y_scroll()
                .px(px(24.))
                .py(px(8.))
                .gap(px(8.))
                .when_some(view.write_now, |col, label| {
                    let conversation_id = conversation_id.to_string();
                    col.child(
                        h_flex()
                            .items_center()
                            .gap(px(8.))
                            .child(
                                div()
                                    .spoken(
                                        "conversation-transcript-write-now",
                                        Role::Button,
                                        label.clone(),
                                    )
                                    .px(px(8.))
                                    .py(px(2.))
                                    .rounded(px(5.))
                                    .cursor_pointer()
                                    .text_size(px(12.))
                                    .text_color(text_primary)
                                    .hover(move |s| s.bg(hover_bg))
                                    .child(label)
                                    .on_click(cx.listener(move |this, _, _, cx| {
                                        write_transcript_now_at(&mut this.hub, &conversation_id);
                                        cx.notify();
                                    })),
                            )
                            .when_some(view.write_now_hint, |row, hint| {
                                row.child(
                                    div().text_size(px(11.5)).text_color(text_muted).child(hint),
                                )
                            }),
                    )
                })
                .when_some(view.progress, |col, progress| {
                    col.child(
                        div()
                            .text_size(px(12.))
                            .text_color(text_muted)
                            .child(progress),
                    )
                })
                .children(cards)
                .into_any_element(),
        )
    }
}

#[cfg(test)]
mod tests {
    use super::{delete_transcript_card, transcript_clipboard_text, write_transcript_now_at};
    use crate::controller::call_transcript_fixture::{
        in_call, speak_and_hang_up, ungated, wait_for_cards,
    };

    #[test]
    fn copy_at_the_conversation_gives_the_transcript_as_plain_text() {
        let mut call = in_call(ungated());
        speak_and_hang_up(&mut call);
        let id = wait_for_cards(&mut call.hub, "19:ada")[0].id;
        assert_eq!(
            transcript_clipboard_text(&call.hub, id).as_deref(),
            Some("00:00 Ich: Hallo Ada\n01:05 Ich: Bis morgen")
        );
    }

    #[test]
    fn delete_at_the_conversation_removes_its_card() {
        let mut call = in_call(ungated());
        speak_and_hang_up(&mut call);
        let id = wait_for_cards(&mut call.hub, "19:ada")[0].id;
        delete_transcript_card(&mut call.hub, id);
        assert!(call.hub.conversation_transcripts("19:ada").cards.is_empty());
    }

    #[test]
    fn jetzt_schreiben_at_the_conversation_writes_the_waiting_transcript() {
        let mut call = in_call(ungated());
        call.hub
            .set_transcript_write_mode(crate::controller::TranscriptWriteMode::OnClick)
            .expect("write mode");
        speak_and_hang_up(&mut call);
        write_transcript_now_at(&mut call.hub, "19:ada");
        assert_eq!(wait_for_cards(&mut call.hub, "19:ada").len(), 1);
    }
}
