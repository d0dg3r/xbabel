use super::*;

impl XbabelHubView {
    pub(crate) fn render_drafts(&mut self, cx: &mut Context<Self>) -> impl IntoElement {
        let drafts = self
            .hub
            .list_drafts_for_active_context()
            .unwrap_or_default();
        // Accept and Discard act on a draft the list shows, not on one of another **Context**.
        let selected_id = self
            .hub
            .selected_draft_id()
            .filter(|id| drafts.iter().any(|draft| draft.id == *id))
            .map(str::to_string);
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
        let front = if selected_id.is_some() {
            surface::DraftsFront::Enter
        } else {
            surface::DraftsFront::Idle
        };
        let mut shell = surface::drafts_shell(front);
        shell.page_header.size_px = self.step_size(surface::ShellStep::Title);
        shell.body.size_px = self.step_size(surface::ShellStep::Body);
        shell.meta.size_px = self.step_size(surface::ShellStep::Meta);
        if let Some(enter) = shell.filled_gold.as_mut() {
            let (fill, text) =
                surface::section_button(self.front_surface(), enter.fill, enter.text);
            enter.fill = fill;
            enter.text = text;
        }

        let geometry = surface::shell_geometry();
        let obsidian = surface::drafts_obsidian_surface();
        let preview_measure = surface::drafts_preview_content_max_measure_px();
        let list_scroll = surface::content_pane_scroll_ownership(
            surface::ContentPaneScrollRegion::DraftProposalDraftsList,
        );
        let preview_scroll = surface::content_pane_scroll_ownership(
            surface::ContentPaneScrollRegion::DraftProposalDraftsPreview,
        );

        let header = self.hub.drafts_list_header();
        let list_rows = if let Some(sentence) = self.hub.drafts_list_placeholder() {
            vec![self.obsidian_empty_state("drafts-empty", surface::LucideIcon::FileText, sentence)]
        } else {
            drafts
                .into_iter()
                .map(|draft| {
                    let id = draft.id.clone();
                    let id_for_select = id.clone();
                    let row_id = format!("draft-row-{id}");
                    let active = selected_id.as_deref() == Some(id.as_str());
                    let title =
                        draft_list_title(&draft.body, self.hub.draft_kind_label(draft.kind));
                    Self::navigation_control(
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
        };

        h_flex()
            .flex_1()
            .min_h_0()
            .h_full()
            .min_w_0()
            .items_stretch()
            .child(
                v_flex()
                    .w(surface::shell_geometry_px(geometry.drafts_list_width_px))
                    .flex_none()
                    .min_h_0()
                    .h_full()
                    .p(px(14.))
                    .bg(surface_rgba(obsidian.list_panel_bg))
                    .border_r_1()
                    .border_color(surface_rgba(obsidian.border_subtle))
                    .gap_2()
                    .child(drafts_header(header))
                    .child(drafts_type(
                        surface::drafts_filter_note(),
                        self.hub.drafts_context_filter(),
                    ))
                    .child(
                        v_flex()
                            .id("drafts-list-scroll")
                            .flex_1()
                            .min_h_0()
                            .when(surface::vertical_scrollbar_owned(list_scroll), |col| {
                                col.overflow_y_scroll()
                            })
                            .gap_2()
                            .children(list_rows),
                    ),
            )
            .child(
                v_flex()
                    .flex_1()
                    .min_h_0()
                    .min_w_0()
                    .h_full()
                    .p(px(28.))
                    .items_center()
                    .child(
                        v_flex()
                            .w_full()
                            .max_w(surface::shell_geometry_px(preview_measure))
                            .min_w_0()
                            .map(|card| match surface::drafts_preview_card_height() {
                                surface::DraftsPreviewCardHeight::Content => {
                                    card.flex_initial().max_h_full()
                                }
                            })
                            .min_h_0()
                            .gap_3()
                            .p_4()
                            .rounded_lg()
                            .bg(surface_rgba(obsidian.preview_card_bg))
                            .border_1()
                            .border_color(surface_rgba(obsidian.border_default))
                            .child(drafts_type(
                                shell.body,
                                selected_kind.unwrap_or(self.hub.drafts_preview_title()),
                            ))
                            .child(
                                v_flex()
                                    .id("drafts-preview-scroll")
                                    .flex_initial()
                                    .min_h_0()
                                    .when(
                                        surface::vertical_scrollbar_owned(preview_scroll),
                                        |col| col.overflow_y_scroll(),
                                    )
                                    .child(if preview_body.is_empty() {
                                        drafts_type(shell.meta, self.hub.drafts_preview_prompt())
                                            .into_any_element()
                                    } else {
                                        drafts_type(shell.body, preview_body).into_any_element()
                                    }),
                            )
                            .when_some(shell.filled_gold, |el, enter| {
                                let accept_id = selected_id.clone().unwrap_or_default();
                                let discard_id = selected_id.clone().unwrap_or_default();
                                el.child(
                                    h_flex()
                                        .gap_2()
                                        .child(drafts_action(
                                            "draft-accept",
                                            self.hub.drafts_accept(),
                                            enter,
                                            move |this, window, cx| {
                                                if this.hub.accept_draft(&accept_id).is_ok() {
                                                    this.apply_accepted_draft_prefill(window, cx);
                                                }
                                                cx.notify();
                                            },
                                            shell.body.size_px,
                                            cx,
                                        ))
                                        .child(drafts_action(
                                            "draft-discard",
                                            self.hub.drafts_discard(),
                                            shell.secondary,
                                            move |this, _, cx| {
                                                let _ = this.hub.discard_draft(&discard_id);
                                                cx.notify();
                                            },
                                            shell.body.size_px,
                                            cx,
                                        )),
                                )
                            }),
                    ),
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

fn drafts_action<U, V>(
    id: &'static str,
    label: U,
    action: surface::ActionRole,
    on_click: V,
    body_px: u16,
    cx: &mut Context<XbabelHubView>,
) -> impl IntoElement + use<U, V>
where
    U: Into<SharedString>,
    V: Fn(&mut XbabelHubView, &mut Window, &mut Context<XbabelHubView>) + 'static,
{
    let mut copy = surface::drafts_shell(surface::DraftsFront::Idle).body;
    copy.size_px = body_px;
    div()
        .id(id)
        .debug_selector(move || id.into())
        .px_3()
        .py_2()
        .rounded_md()
        .font_family(copy.family)
        .font_weight(FontWeight(f32::from(copy.weight)))
        .text_size(px(f32::from(copy.size_px)))
        .text_color(surface_rgba(action.text))
        .when_some(action.fill, |row, fill| row.bg(surface_rgba(fill)))
        .cursor_pointer()
        .on_click(cx.listener(move |this, _, window, cx| {
            on_click(this, window, cx);
            cx.notify();
        }))
        .child(label.into())
}

/// `FileText` icon, localized title, and the muted count pill of **DraftProposal**s.
fn drafts_header(header: crate::controller::DraftsListHeader) -> impl IntoElement {
    let unread = surface::today_unread_surface();
    h_flex()
        .id("drafts-header")
        .items_center()
        .gap(px(8.))
        .pb(px(6.))
        .child(
            svg()
                .path(surface::LucideIcon::FileText.asset_path())
                .size(px(15.))
                .text_color(surface_rgba(surface::ObsidianText::Secondary.color())),
        )
        .child(
            div()
                .font_family("Inter")
                .text_size(px(14.))
                .font_weight(FontWeight::SEMIBOLD)
                .text_color(surface_rgba(surface::ObsidianText::Primary.color()))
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
        )
}

fn drafts_type(role: surface::TypeRole, label: impl Into<SharedString>) -> impl IntoElement {
    div()
        .font_family(role.family)
        .font_weight(FontWeight(f32::from(role.weight)))
        .text_size(px(f32::from(role.size_px)))
        .text_color(surface_rgba(role.color))
        .child(label.into())
}

fn draft_list_title(body: &str, kind: &str) -> String {
    let snippet: String = body.chars().take(48).collect();
    let suffix = if body.chars().count() > 48 { "…" } else { "" };
    format!("{kind} · {snippet}{suffix}")
}
