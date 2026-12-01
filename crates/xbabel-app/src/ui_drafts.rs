use super::*;

impl XbabelHubView {
    pub(crate) fn render_drafts(&mut self, cx: &mut Context<Self>) -> impl IntoElement {
        let drafts = self
            .hub
            .list_drafts_for_active_context()
            .unwrap_or_default();
        let selected_id = self.hub.selected_draft_id().map(str::to_string);
        let preview_body = self
            .hub
            .selected_draft_preview()
            .ok()
            .flatten()
            .unwrap_or_default();
        let selected_kind = drafts
            .iter()
            .find(|d| Some(d.id.as_str()) == selected_id.as_deref())
            .map(|d| self.hub.draft_kind_label(d.kind));

        h_flex()
            .flex_1()
            .gap_4()
            .child(
                v_flex()
                    .w(px(280.))
                    .gap_2()
                    .child(
                        div()
                            .text_sm()
                            .font_semibold()
                            .text_color(rgb(TEXT_MAIN))
                            .child(self.hub.drafts_heading()),
                    )
                    .child(
                        div()
                            .text_xs()
                            .text_color(rgb(TEXT_MUTED))
                            .child(self.hub.drafts_context_filter()),
                    )
                    .children(if drafts.is_empty() {
                        vec![
                            div()
                                .text_xs()
                                .text_color(rgb(TEXT_MUTED))
                                .child(self.hub.drafts_empty())
                                .into_any_element(),
                        ]
                    } else {
                        drafts
                            .into_iter()
                            .map(|draft| {
                                let id = draft.id.clone();
                                let id_for_select = id.clone();
                                let row_id = format!("draft-row-{id}");
                                let active = selected_id.as_deref() == Some(id.as_str());
                                let title = draft_list_title(
                                    &draft.body,
                                    self.hub.draft_kind_label(draft.kind),
                                );
                                Self::pill_button(
                                    row_id,
                                    title,
                                    active,
                                    move |this, _, cx| {
                                        this.hub.select_draft(Some(&id_for_select));
                                        cx.notify();
                                    },
                                    cx,
                                )
                                .into_any_element()
                            })
                            .collect()
                    }),
            )
            .child(
                v_flex()
                    .flex_1()
                    .gap_3()
                    .p_4()
                    .rounded_lg()
                    .bg(rgb(PANEL_BG))
                    .border_1()
                    .border_color(rgb(BORDER_HEX))
                    .child(
                        div()
                            .text_sm()
                            .font_semibold()
                            .text_color(rgb(GOLD))
                            .child(selected_kind.unwrap_or(self.hub.drafts_preview_title())),
                    )
                    .child(div().text_sm().text_color(rgb(TEXT_MAIN)).child(
                        if preview_body.is_empty() {
                            self.hub.drafts_preview_prompt().into()
                        } else {
                            preview_body
                        },
                    ))
                    .when(selected_id.is_some(), |el| {
                        let accept_id = selected_id.clone().unwrap_or_default();
                        let discard_id = selected_id.clone().unwrap_or_default();
                        el.child(
                            h_flex()
                                .gap_2()
                                .child(Self::pill_button(
                                    "draft-accept",
                                    self.hub.drafts_accept(),
                                    false,
                                    move |this, window, cx| {
                                        if this.hub.accept_draft(&accept_id).is_ok() {
                                            this.apply_accepted_draft_prefill(window, cx);
                                        }
                                        cx.notify();
                                    },
                                    cx,
                                ))
                                .child(Self::pill_button(
                                    "draft-discard",
                                    self.hub.drafts_discard(),
                                    false,
                                    move |this, _, cx| {
                                        let _ = this.hub.discard_draft(&discard_id);
                                        cx.notify();
                                    },
                                    cx,
                                )),
                        )
                    }),
            )
    }

    pub(crate) fn apply_accepted_draft_prefill(
        &mut self,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        if let Some(prefill) = self.hub.take_composer_prefill() {
            if let Some(conversation_id) = prefill.conversation_id.as_deref() {
                let _ = self.hub.open_conversation(conversation_id);
            }
            self.chat_draft
                .update(cx, |input, cx| input.set_value(prefill.body, window, cx));
        }
        if let Some(prefill) = self.hub.take_event_editor_prefill() {
            self.open_prefilled_event_editor(prefill, window, cx);
        }
    }
}

fn draft_list_title(body: &str, kind: &str) -> String {
    let snippet: String = body.chars().take(48).collect();
    let suffix = if body.chars().count() > 48 { "…" } else { "" };
    format!("{kind} · {snippet}{suffix}")
}
