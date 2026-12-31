use std::rc::Rc;
use std::sync::Arc;

use super::chat_header::{ChatHeader, ChatHeaderAction};
use super::composer_primary_selection::ComposerTextarea;
use super::stream_avatar::author_avatar;
use super::*;
use crate::controller::stream_parts::PreparedPart;
use crate::surface::ConversationHeaderAction;

/// Line height of a message body: what the toolkit gives its text size of 13.5.
const BODY_LINE_PX: f32 = 22.;

impl XbabelHubView {
    pub(crate) fn render_chats(&mut self, cx: &mut Context<Self>) -> impl IntoElement {
        let border_subtle = surface_rgba(surface::ObsidianBorder::Subtle.color());
        let border_default = surface_rgba(surface::ObsidianBorder::Default.color());
        let text_primary = surface_rgba(surface::ObsidianText::Primary.color());
        let text_secondary = surface_rgba(surface::ObsidianText::Secondary.color());
        let text_muted = surface_rgba(surface::ObsidianText::Muted.color());
        let elevated_bg = surface_rgba(surface::ObsidianElevation::Elevated.color());
        let active_bg = surface_rgba(surface::ObsidianElevation::Active.color());
        let hover_bg = surface_rgba(surface::ObsidianElevation::Hover.color());
        let accent_tint = surface_rgba(surface::ObsidianAccent::Tint.color());

        let meta = self.shell_face(surface::ShellPage::Chats, surface::ShellStep::Meta);
        let pro_stream = surface::pro_stream_layout();
        let composer_paint = surface::composer_surface(false);
        let sheet = self
            .hub
            .person_sheet()
            .is_some()
            .then(|| self.render_person_sheet(cx).into_any_element());
        let left_pane = self.render_chat_list_column(cx);
        self.hub
            .set_stream_clock(hub_clock_now(&self.hub).timestamp(), self.hub.hub_tz());

        if self.hub.open_thread().is_none() {
            self.stream_ui.scroll.close();
        }
        if let Some(message_id) = self.hub.linked_message_to_show() {
            self.stream_ui.scroll.show(message_id);
        }

        let stage_pane = v_flex()
            .id("chat-stage-pane")
            .flex_1()
            .min_w_0()
            .h_full()
            .min_h_0()
            .bg(surface_rgba(pro_stream.canvas_bg))
            .children(sheet)
            .child(if let Some(prepared) = self.hub.prepared_stream() {
                let title = prepared.title.clone();
                let conversation_id = prepared.id.clone();
                let header_call_actions =
                    self.hub.conversation_header_call_actions(&conversation_id);
                let peer = self.hub.open_chat_peer();
                let peer_line = peer.as_ref().and_then(|peer| {
                    let status = peer.presence.map(|status| self.hub.presence_label(status));
                    match (peer.email.as_deref(), status) {
                        (Some(email), Some(status)) => Some(format!("{email} · {status}")),
                        (Some(email), None) => Some(email.to_string()),
                        (None, Some(status)) => Some(status.to_string()),
                        (None, None) => None,
                    }
                });
                let show_babelfish = crate::babelfish::babelfish_actions_visible(self.hub.config());
                let composer_identity = self.hub.open_composer_identity();
                let inline_draft = self.hub.open_conversation_inline_draft();
                let code_fallback_lang = self.hub.chats_code_block_label();
                let code_copy_label = self.hub.code_block_copy_label();
                let code_copied_label = self.hub.code_block_copied_label();
                let copied_block_id = self.stream_ui.copied_code_block_id.clone();
                let draft_badge_label = self.hub.chats_inline_draft_badge();
                let draft_apply_label = self.hub.chats_inline_draft_apply_label();
                let draft_dismiss_label = self.hub.chats_inline_draft_dismiss_label();
                let composer_markdown_hint = self.hub.chats_composer_markdown_hint();
                let send_label = self.hub.chats_send_label();

                let inspector_open = self.hub.context_inspector_open();
                let header_shape = match self.hub.section() {
                    HubSection::Channels | HubSection::Groups => surface::AvatarShape::Squircle,
                    _ => surface::AvatarShape::Circle,
                };
                let header_avatar = obsidian_avatar(ObsidianAvatarProps {
                    image: prepared.header_image.as_deref(),
                    initials: crate::surface::monogram(&title),
                    shape: header_shape,
                    size: px(30.),
                    text_size: px(11.5),
                    bg_override: Some(active_bg),
                    border_override: Some(border_default),
                    text_color_override: Some(text_primary),
                });
                let mut header_actions: Vec<ChatHeaderAction> = Vec::new();
                if let Some(actions) = header_call_actions
                    .filter(|actions| actions.can_dial || actions.wave2_unavailable)
                {
                    for (action, id, icon, label, media) in [
                        (
                            ConversationHeaderAction::Call,
                            "chat-header-call-audio",
                            surface::LucideIcon::Phone,
                            actions.audio_label,
                            xbabel_core::CallStartMedia::Audio,
                        ),
                        (
                            ConversationHeaderAction::Video,
                            "chat-header-call-video",
                            surface::LucideIcon::Video,
                            actions.video_label,
                            xbabel_core::CallStartMedia::Video,
                        ),
                    ] {
                        let target = conversation_id.clone();
                        header_actions.push(ChatHeaderAction {
                            action,
                            id,
                            icon,
                            label: label.into(),
                            switched_on: None,
                            busy: false,
                            on_click: Rc::new(cx.listener(move |this, _, _, cx| {
                                let _ = this.hub.place_call_with_media(&target, media);
                                cx.notify();
                            })),
                        });
                    }
                }
                if show_babelfish {
                    header_actions.push(ChatHeaderAction {
                        action: ConversationHeaderAction::Summary,
                        id: "chat-babelfish-summary",
                        icon: surface::LucideIcon::Sparkles,
                        label: self
                            .hub
                            .babelfish_control_label(self.hub.chats_summarize_label())
                            .into(),
                        switched_on: None,
                        busy: self.hub.babelfish_busy(),
                        on_click: Rc::new(cx.listener(|this, _, _, cx| {
                            this.start_babelfish(|hub| hub.start_open_conversation_summary());
                            cx.notify();
                        })),
                    });
                    header_actions.push(ChatHeaderAction {
                        action: ConversationHeaderAction::Translate,
                        id: "chat-babelfish-translate",
                        icon: surface::LucideIcon::Languages,
                        label: self
                            .hub
                            .babelfish_control_label(self.hub.chats_translate_label())
                            .into(),
                        switched_on: None,
                        busy: self.hub.babelfish_busy(),
                        on_click: Rc::new(cx.listener(|this, _, _, cx| {
                            this.start_babelfish(|hub| {
                                hub.start_open_conversation_translation(None)
                            });
                            cx.notify();
                        })),
                    });
                }
                header_actions.push(ChatHeaderAction {
                    action: ConversationHeaderAction::Mails,
                    id: "chat-mails",
                    icon: surface::LucideIcon::Mail,
                    label: self.hub.chats_mails_label().into(),
                    switched_on: None,
                    busy: false,
                    on_click: Rc::new(cx.listener(|this, _, _, cx| {
                        this.hub
                            .open_person_sheet_for_open_conversation(Utc::now().timestamp());
                        cx.notify();
                    })),
                });
                header_actions.push(ChatHeaderAction {
                    action: ConversationHeaderAction::Inspector,
                    id: "chat-toggle-inspector",
                    icon: surface::LucideIcon::PanelRight,
                    label: self.hub.chats_inspector_heading().into(),
                    switched_on: Some(inspector_open),
                    busy: false,
                    on_click: Rc::new(cx.listener(|this, _, _, cx| {
                        this.hub.toggle_context_inspector();
                        cx.notify();
                    })),
                });
                let stage_header = ChatHeader {
                    conversation_id: conversation_id.clone(),
                    back: self.obsidian_icon_button(
                        "chat-back",
                        surface::LucideIcon::ArrowLeft,
                        self.hub.chats_back_label(),
                        |this, _, _| this.hub.close_thread(),
                        cx,
                    ),
                    avatar: header_avatar.into_any_element(),
                    title: title.clone().into(),
                    peer_line: peer_line.map(SharedString::from),
                    actions: header_actions,
                    more_label: self.hub.chats_more_actions_label().into(),
                };

                let typing = self
                    .hub
                    .open_typing_hints(&conversation_id)
                    .unwrap_or_default();
                let receipts = self.hub.open_read_receipts(&conversation_id);
                let scheduled_n = self.hub.scheduled_messages().len();
                let meta_bits = [
                    (!typing.is_empty())
                        .then(|| self.hub.chats_typing_hint(&typing[0].display_name)),
                    (!receipts.is_empty()).then(|| self.hub.chats_read_receipt(receipts.len())),
                    (scheduled_n > 0).then(|| self.hub.chats_scheduled_count(scheduled_n)),
                ]
                .into_iter()
                .flatten()
                .collect::<Vec<_>>()
                .join(" · ");

                let mut block_at = 0usize;
                let mut stream_rows = Vec::new();
                if !meta_bits.is_empty() {
                    stream_rows.push(
                        div()
                            .px(px(12.))
                            .py(px(4.))
                            .child(Self::shell_text(meta, meta_bits))
                            .into_any_element(),
                    );
                }
                if let Some(older) = self.render_older_messages_button(cx) {
                    stream_rows.push(older);
                }
                let fold = surface::stream_message_fold();
                let show_more_label = self.hub.chats_show_more_label();
                for (message_at, item) in prepared.messages.iter().enumerate() {
                    let Some(body_text) =
                        super::transcript::transcript_line(item.deleted, item.edited, &item.body)
                    else {
                        continue;
                    };
                    if let Some(day) = item.divider.clone() {
                        let rule = || div().flex_1().h(px(1.)).bg(border_subtle);
                        stream_rows.push(
                            h_flex()
                                .spoken(("stream-day", message_at), Role::Heading, day.clone())
                                .w_full()
                                .items_center()
                                .gap(px(10.))
                                .px(px(12.))
                                .py(px(6.))
                                .child(rule())
                                .child(div().text_size(px(11.)).text_color(text_muted).child(day))
                                .child(rule())
                                .into_any_element(),
                        );
                    }
                    let side = if item.from_self {
                        surface::MessageSide::Own
                    } else {
                        surface::MessageSide::Other
                    };
                    let row_paint = surface::pro_stream_message(side);
                    let row_group = SharedString::from(format!("chat-message-{}", item.id));
                    let gutter = div()
                        .w(px(f32::from(pro_stream.gutter_width_px)))
                        .flex_shrink_0()
                        .flex()
                        .justify_center()
                        .pt(px(2.))
                        .when(!item.grouped, |el| {
                            let avatar = obsidian_avatar(ObsidianAvatarProps {
                                image: item.sender_image.as_deref(),
                                initials: item.initials.clone(),
                                shape: surface::AvatarShape::Circle,
                                size: px(f32::from(pro_stream.avatar_size_px)),
                                text_size: px(11.),
                                bg_override: Some(if item.from_self {
                                    accent_tint
                                } else {
                                    elevated_bg
                                }),
                                border_override: Some(if item.from_self {
                                    surface_rgba(surface::ObsidianAccent::Border.color())
                                } else {
                                    border_default
                                }),
                                text_color_override: Some(surface_rgba(row_paint.author_color)),
                            });
                            if item.from_self {
                                return el.child(avatar);
                            }
                            let message_id = item.id.clone();
                            let view = cx.entity();
                            el.child(author_avatar(
                                &item.id,
                                self.hub.author_card_spoken(&item.author_label),
                                avatar,
                                move |_, cx| {
                                    view.update(cx, |this, cx| {
                                        this.hub.open_person_sheet_from_message(
                                            &message_id,
                                            Utc::now().timestamp(),
                                        );
                                        cx.notify();
                                    });
                                },
                            ))
                        })
                        .when_some(
                            item.time_label.clone().filter(|_| item.grouped),
                            |el, time| {
                                el.child(
                                    div()
                                        .text_size(px(10.))
                                        .text_color(text_muted)
                                        .invisible()
                                        .group_hover(row_group.clone(), |s| s.visible())
                                        .child(time),
                                )
                            },
                        );
                    let mut body_col = v_flex().flex_1().min_w_0().gap(px(4.));
                    if !item.grouped {
                        body_col = body_col.child(
                            h_flex()
                                .items_baseline()
                                .gap(px(8.))
                                .child(
                                    div()
                                        .text_size(px(13.))
                                        .font_weight(FontWeight::SEMIBOLD)
                                        .text_color(surface_rgba(row_paint.author_color))
                                        .child(item.author_label.clone()),
                                )
                                .children(item.time_label.clone().map(|time| {
                                    div().text_size(px(11.)).text_color(text_muted).child(time)
                                })),
                        );
                    }
                    if !body_text.is_empty() {
                        let view = cx.entity().downgrade();
                        let words = super::stream_link_text::linked_text(
                            SharedString::from(format!("chat-body-{conversation_id}#{message_at}")),
                            body_text.clone().into(),
                            item.links.clone(),
                            surface_rgba(surface::ObsidianAccent::Champagne.color()).into(),
                            move |target, _, cx| {
                                let _ = view.update(cx, |this, cx| {
                                    this.hub.open_stream_link(target, &XdgUrlOpener);
                                    cx.notify();
                                });
                            },
                        );
                        let fold_key = format!("{conversation_id}#{}", item.id);
                        let folded = surface::stream_message_folds(&body_text)
                            && !self.stream_ui.expanded_messages.contains(&fold_key);
                        body_col = body_col.child(
                            div()
                                .text_size(px(13.5))
                                .text_color(surface_rgba(row_paint.body_color))
                                // The clamp counts wrapped lines only; the height also ends a body with
                                // many line breaks.
                                .when(folded, |el| {
                                    let line = px(BODY_LINE_PX);
                                    el.line_height(line)
                                        .line_clamp(fold.max_lines)
                                        .max_h(line * fold.max_lines)
                                        .overflow_hidden()
                                })
                                .child(words),
                        );
                        if folded {
                            body_col = body_col.child(
                                div()
                                    .spoken(
                                        SharedString::from(format!("chat-show-more-{fold_key}")),
                                        Role::Button,
                                        show_more_label,
                                    )
                                    .debug_selector(|| format!("stream-show-more-{}", item.id))
                                    .text_size(px(12.))
                                    .text_color(surface_rgba(
                                        surface::ObsidianAccent::Champagne.color(),
                                    ))
                                    .cursor_pointer()
                                    .on_click(cx.listener(move |this, _, _, cx| {
                                        this.stream_ui.expanded_messages.insert(fold_key.clone());
                                        this.stream_ui.scroll.hold();
                                        cx.notify();
                                    }))
                                    .child(show_more_label),
                            );
                        }
                    }
                    if let Some(mark) = item.pending {
                        body_col = body_col.child(Self::shell_text(
                            meta,
                            self.hub.chats_pending_mark_label(mark),
                        ));
                    }
                    if self.hub.pending_message_offers_retry(&item.id) {
                        body_col = body_col.child(self.render_pending_controls(&item.id, cx));
                    }
                    let mut reactions: Vec<(String, usize)> = Vec::new();
                    for (part_at, (part, prepared_part)) in
                        item.parts.iter().zip(item.prepared.iter()).enumerate()
                    {
                        match part {
                            xbabel_core::MessagePart::CodeBlock { source, language } => {
                                let PreparedPart::Code {
                                    source: shown,
                                    colours,
                                } = prepared_part
                                else {
                                    continue;
                                };
                                block_at += 1;
                                let language = language.as_deref();
                                let clipboard_text = source.clone();
                                let copy_key =
                                    format!("code-block-copy-{conversation_id}-{block_at}");
                                let is_copied =
                                    copied_block_id.as_deref() == Some(copy_key.as_str());
                                body_col = body_col.child(code_block_card_el(
                                    CodeBlockCardProps {
                                        source: super::code_text::code_text(shown, colours),
                                        language,
                                        fallback_language: code_fallback_lang,
                                        copy_label: code_copy_label,
                                        copied_label: code_copied_label,
                                        copied: is_copied,
                                        copy_key,
                                        clipboard_text,
                                    },
                                    cx,
                                ));
                            }
                            xbabel_core::MessagePart::Image { url, alt } => {
                                match self.chat_media.get(url) {
                                    Some(ChatMediaItem::Ready(picture)) => {
                                        body_col = body_col
                                            .child(super::chat_media::stream_image(picture));
                                    }
                                    Some(ChatMediaItem::Failed) => {
                                        let fallback = if alt.is_empty() {
                                            format!("🖼 {}", url)
                                        } else {
                                            format!("🖼 {alt}")
                                        };
                                        body_col = body_col.child(
                                            div()
                                                .debug_selector(|| "stream-picture-failed".into())
                                                .child(Self::shell_text(meta, fallback)),
                                        );
                                    }
                                    None => {
                                        let loading = if alt.is_empty() {
                                            "🖼 …".to_string()
                                        } else {
                                            format!("🖼 {alt} …")
                                        };
                                        body_col = body_col.child(
                                            div()
                                                .px(px(10.))
                                                .py(px(6.))
                                                .rounded(px(8.))
                                                .bg(elevated_bg)
                                                .border_1()
                                                .border_color(border_default)
                                                .child(Self::shell_text(meta, loading)),
                                        );
                                    }
                                }
                            }
                            xbabel_core::MessagePart::Gif { url, title } => {
                                match self.chat_media.get(url) {
                                    Some(ChatMediaItem::Ready(picture)) => {
                                        body_col = body_col
                                            .child(super::chat_media::stream_image(picture));
                                    }
                                    Some(ChatMediaItem::Failed) | None => {
                                        let label = if title.is_empty() {
                                            "GIF …".to_string()
                                        } else {
                                            format!("GIF · {title}")
                                        };
                                        body_col = body_col.child(
                                            div()
                                                .px(px(10.))
                                                .py(px(6.))
                                                .rounded(px(8.))
                                                .bg(elevated_bg)
                                                .border_1()
                                                .border_color(border_default)
                                                .child(Self::shell_text(meta, label)),
                                        );
                                    }
                                }
                            }
                            xbabel_core::MessagePart::File { name, url } => {
                                if is_image_filename(name)
                                    && let Some(ChatMediaItem::Ready(picture)) =
                                        self.chat_media.get(url)
                                {
                                    body_col =
                                        body_col.child(super::chat_media::stream_image(picture));
                                }
                                let chip_label = format!("📎 {name}");
                                body_col = body_col.child(
                                    h_flex()
                                        .spoken(
                                            SharedString::from(format!(
                                                "stream-file-{}-{part_at}",
                                                item.id
                                            )),
                                            Role::Group,
                                            self.hub.file_spoken(name),
                                        )
                                        .items_center()
                                        .gap(px(6.))
                                        .px(px(8.))
                                        .py(px(4.))
                                        .rounded(px(6.))
                                        .bg(elevated_bg)
                                        .border_1()
                                        .border_color(border_default)
                                        .child(Self::shell_text(meta, chip_label)),
                                );
                            }
                            xbabel_core::MessagePart::Voice { url, seconds } => {
                                body_col =
                                    body_col.child(self.render_voice_note(url, *seconds, cx));
                            }
                            xbabel_core::MessagePart::Policy(mark) => {
                                let paint = surface::chrome_status(
                                    surface::ShellChrome::CommandPalette,
                                    surface::StatusRole::Warning,
                                );
                                let words = self.hub.policy_mark_text(*mark, item.from_self);
                                body_col = body_col.child(
                                    div()
                                        .debug_selector(|| format!("policy-mark-{}", item.id))
                                        .text_size(px(12.5))
                                        .text_color(surface_rgba(paint.color))
                                        .child(words),
                                );
                            }
                            xbabel_core::MessagePart::AdaptiveCard { .. } => {
                                let mut card_box = v_flex()
                                    .spoken(
                                        SharedString::from(format!(
                                            "stream-card-{}-{part_at}",
                                            item.id
                                        )),
                                        Role::Group,
                                        self.hub.card_spoken(prepared_part),
                                    )
                                    .gap(px(4.))
                                    .px(px(12.))
                                    .py(px(8.))
                                    .max_w(px(520.))
                                    .rounded(px(8.))
                                    .bg(elevated_bg)
                                    .border_1()
                                    .border_color(border_default);
                                if let PreparedPart::CardWithoutText(word) = prepared_part {
                                    card_box =
                                        card_box.child(Self::shell_text(meta, word.to_string()));
                                } else if let PreparedPart::Card(lines) = prepared_part {
                                    for (idx, text) in lines.iter().enumerate() {
                                        card_box = card_box.child(
                                            div()
                                                .text_size(px(if idx == 0 { 13. } else { 12.5 }))
                                                .font_weight(if idx == 0 {
                                                    FontWeight::SEMIBOLD
                                                } else {
                                                    FontWeight::NORMAL
                                                })
                                                .text_color(if idx == 0 {
                                                    text_primary
                                                } else {
                                                    text_secondary
                                                })
                                                .child(SharedString::from(Arc::clone(text))),
                                        );
                                    }
                                }
                                body_col = body_col.child(card_box);
                            }
                            xbabel_core::MessagePart::Reaction { key, .. } => {
                                let emoji = format_reaction_emoji(key);
                                if let Some((_, count)) = reactions
                                    .iter_mut()
                                    .find(|(existing, _)| *existing == emoji)
                                {
                                    *count += 1;
                                } else {
                                    reactions.push((emoji, 1));
                                }
                            }
                        }
                    }
                    if !reactions.is_empty() {
                        let mut strip = h_flex().flex_wrap().gap(px(6.)).pt(px(2.));
                        for (emoji, count) in reactions {
                            let pill = if count > 1 {
                                format!("{emoji} {count}")
                            } else {
                                emoji
                            };
                            strip = strip.child(
                                div()
                                    .px(px(8.))
                                    .py(px(2.))
                                    .rounded_full()
                                    .bg(elevated_bg)
                                    .border_1()
                                    .border_color(border_default)
                                    .text_size(px(12.))
                                    .text_color(text_primary)
                                    .child(pill),
                            );
                        }
                        body_col = body_col.child(strip);
                    }
                    if let Some(actions) = self.render_message_action_bar(&item.id, cx) {
                        body_col = body_col.child(actions);
                    }
                    let message_id = item.id.clone();
                    let spoken = self.hub.message_spoken(item);
                    let mut row = h_flex()
                        .spoken(
                            SharedString::from(format!("chat-message-{message_id}")),
                            Role::ListItem,
                            spoken,
                        )
                        .debug_selector(|| format!("stream-message-{}", item.id))
                        .group(row_group)
                        .on_click(cx.listener(move |this, _, _, cx| {
                            this.select_stream_message(&message_id, cx);
                        }))
                        .w_full()
                        .items_start()
                        .gap(px(12.))
                        .px(px(12.))
                        .rounded(px(7.))
                        .border_l(px(f32::from(row_paint.accent_bar_width_px)))
                        .border_color(
                            row_paint
                                .accent_bar_color
                                .map(surface_rgba)
                                .unwrap_or_else(|| gpui::rgba(0x0000_0000)),
                        )
                        .when_some(row_paint.background, |el, bg| el.bg(surface_rgba(bg)));
                    if item.grouped {
                        row = row
                            .pt(px(f32::from(pro_stream.grouped_pad_top_px)))
                            .pb(px(f32::from(pro_stream.grouped_pad_bottom_px)));
                    } else {
                        row = row.py(px(7.));
                    }
                    let row = row.child(gutter).child(body_col);
                    stream_rows.push(self.stream_ui.scroll.row(&item.id, row));
                }

                if let (Some(mark), Some(text)) = (
                    self.hub.open_history_mark(),
                    self.hub.open_history_mark_text(),
                ) {
                    stream_rows.push(self.render_history_mark(mark, text, meta, cx));
                }
                let stream_scroll = div()
                    .spoken(
                        "chat-pro-stream-scroll",
                        Role::List,
                        self.hub.stream_spoken(&title),
                    )
                    .debug_selector(|| "stream-scroll".into())
                    .flex_1()
                    .min_h_0()
                    .w_full()
                    .px(px(24.))
                    .pt(px(18.))
                    .pb(px(12.))
                    .child(
                        h_flex().w_full().justify_center().child(
                            v_flex()
                                .w_full()
                                .max_w(surface::shell_geometry_px(pro_stream.max_measure_px))
                                .min_w_0()
                                .gap(px(f32::from(pro_stream.row_gap_px)))
                                .children(stream_rows),
                        ),
                    );

                let sending = prepared
                    .messages
                    .iter()
                    .filter(|item| crate::controller::has_local_line_id(&item.id))
                    .map(|item| item.id.clone())
                    .collect();
                let opening = format!("{conversation_id}#{}", self.hub.openings());
                let stream_scroll = self
                    .stream_ui
                    .scroll
                    .stream(&opening, sending, stream_scroll);

                let inline_draft_banner = inline_draft.map(|draft| {
                    let apply_id = draft.draft_id.clone();
                    let dismiss_id = draft.draft_id.clone();
                    h_flex()
                        .id("chat-inline-draft-banner")
                        .w_full()
                        .items_center()
                        .justify_between()
                        .gap(px(12.))
                        .px(px(12.))
                        .py(px(8.))
                        .rounded(px(8.))
                        .bg(surface_rgba(composer_paint.draft_banner_bg))
                        .border_1()
                        .border_color(surface_rgba(composer_paint.draft_banner_border))
                        .child(
                            h_flex()
                                .flex_1()
                                .min_w_0()
                                .items_center()
                                .gap(px(8.))
                                .child(
                                    div()
                                        .flex_shrink_0()
                                        .px(px(6.))
                                        .py(px(2.))
                                        .rounded(px(4.))
                                        .bg(surface_rgba(composer_paint.draft_badge_bg))
                                        .text_size(px(10.5))
                                        .font_weight(FontWeight::SEMIBOLD)
                                        .text_color(surface_rgba(composer_paint.draft_badge_text))
                                        .child(draft_badge_label),
                                )
                                .child(
                                    div()
                                        .flex_1()
                                        .min_w_0()
                                        .truncate()
                                        .text_size(px(12.))
                                        .text_color(text_secondary)
                                        .child(draft.body),
                                ),
                        )
                        .child(
                            h_flex()
                                .flex_shrink_0()
                                .gap(px(6.))
                                .child(
                                    div()
                                        .spoken(
                                            "chat-inline-draft-apply",
                                            Role::Button,
                                            draft_apply_label,
                                        )
                                        .h(px(24.))
                                        .px(px(8.))
                                        .rounded(px(5.))
                                        .bg(active_bg)
                                        .border_1()
                                        .border_color(border_default)
                                        .flex()
                                        .items_center()
                                        .text_size(px(11.5))
                                        .font_weight(FontWeight::MEDIUM)
                                        .text_color(text_primary)
                                        .cursor_pointer()
                                        .on_click(cx.listener(move |this, _, window, cx| {
                                            if let Ok(body) =
                                                this.hub.apply_inline_conversation_draft(&apply_id)
                                            {
                                                let _ = this.hub.take_composer_prefill();
                                                this.chat_draft.update(cx, |input, cx| {
                                                    input.set_value(body, window, cx);
                                                });
                                            }
                                            cx.notify();
                                        }))
                                        .child(draft_apply_label),
                                )
                                .child(
                                    div()
                                        .spoken(
                                            "chat-inline-draft-dismiss",
                                            Role::Button,
                                            draft_dismiss_label,
                                        )
                                        .h(px(24.))
                                        .px(px(8.))
                                        .rounded(px(5.))
                                        .flex()
                                        .items_center()
                                        .text_size(px(11.5))
                                        .text_color(text_muted)
                                        .cursor_pointer()
                                        .on_click(cx.listener(move |this, _, _, cx| {
                                            let _ = this
                                                .hub
                                                .dismiss_inline_conversation_draft(&dismiss_id);
                                            cx.notify();
                                        }))
                                        .child(draft_dismiss_label),
                                ),
                        )
                });

                let voice_composer = self.render_voice_composer(cx);
                let types_text = voice_composer.is_none();
                let composer_box = v_flex()
                    .w_full()
                    .rounded(px(9.))
                    .bg(surface_rgba(composer_paint.background))
                    .border_1()
                    .border_color(surface_rgba(composer_paint.border))
                    .overflow_hidden()
                    .when_some(composer_identity, |box_el, identity| {
                        box_el.child(
                            h_flex()
                                .id("chat-composer-identity")
                                .w_full()
                                .px(px(12.))
                                .py(px(6.))
                                .items_center()
                                .justify_between()
                                .border_b_1()
                                .border_color(surface_rgba(composer_paint.identity_divider))
                                .child(
                                    h_flex()
                                        .gap(px(4.))
                                        .text_size(px(11.5))
                                        .child(
                                            div()
                                                .text_color(surface_rgba(
                                                    composer_paint.identity_text,
                                                ))
                                                .child(identity.prefix),
                                        )
                                        .child(
                                            div()
                                                .font_weight(FontWeight::MEDIUM)
                                                .text_color(surface_rgba(
                                                    composer_paint.identity_account_text,
                                                ))
                                                .child(identity.account_provider),
                                        ),
                                )
                                .child(
                                    div()
                                        .font_family(pro_stream.timestamp_font_family)
                                        .text_size(px(10.5))
                                        .text_color(surface_rgba(composer_paint.identity_text))
                                        .child(composer_markdown_hint),
                                ),
                        )
                    })
                    .children(voice_composer)
                    .when(types_text, |box_el| {
                        box_el
                            .child(div().w_full().px(px(12.)).pt(px(8.)).pb(px(4.)).child(
                                ComposerTextarea {
                                    name: self.hub.composer_spoken(&title).into(),
                                    draft: self.chat_draft.clone(),
                                },
                            ))
                            .child(
                                h_flex()
                                    .w_full()
                                    .px(px(10.))
                                    .pt(px(4.))
                                    .pb(px(8.))
                                    .items_center()
                                    .justify_between()
                                    .gap_2()
                                    .child(
                                        h_flex()
                                            .items_center()
                                            .gap(px(4.))
                                            .child(
                                                div()
                                                    .spoken(
                                                        "chat-insert-code",
                                                        Role::Button,
                                                        self.hub.chats_insert_code_label(),
                                                    )
                                                    .size(px(28.))
                                                    .rounded(px(6.))
                                                    .flex()
                                                    .items_center()
                                                    .justify_center()
                                                    .text_color(text_secondary)
                                                    .hover(move |s| {
                                                        s.bg(hover_bg).text_color(text_primary)
                                                    })
                                                    .cursor_pointer()
                                                    .on_click(cx.listener(|this, _, window, cx| {
                                                        this.chat_draft.update(cx, |input, cx| {
                                                            let cur = input.value().to_string();
                                                            let (next, cursor_line) =
                                                                insert_code_fence(&cur);
                                                            input.set_value(next, window, cx);
                                                            input.set_cursor_position(
                                                                Position::new(cursor_line, 0),
                                                                window,
                                                                cx,
                                                            );
                                                        });
                                                        cx.notify();
                                                    }))
                                                    .child(
                                                        svg()
                                                            .path(
                                                                surface::LucideIcon::Code
                                                                    .asset_path(),
                                                            )
                                                            .size(px(15.))
                                                            .text_color(text_secondary),
                                                    ),
                                            )
                                            .children(self.render_voice_record_button(cx))
                                            .child(
                                                div()
                                                    .spoken(
                                                        "chat-open-drafts",
                                                        Role::Button,
                                                        self.hub.drafts_heading(),
                                                    )
                                                    .size(px(28.))
                                                    .rounded(px(6.))
                                                    .flex()
                                                    .items_center()
                                                    .justify_center()
                                                    .text_color(text_secondary)
                                                    .hover(move |s| {
                                                        s.bg(hover_bg).text_color(text_primary)
                                                    })
                                                    .cursor_pointer()
                                                    .on_click(cx.listener(|this, _, _, cx| {
                                                        this.hub.set_section(HubSection::Drafts);
                                                        cx.notify();
                                                    }))
                                                    .child(
                                                        svg()
                                                            .path(
                                                                surface::LucideIcon::Sparkles
                                                                    .asset_path(),
                                                            )
                                                            .size(px(15.))
                                                            .text_color(text_secondary),
                                                    ),
                                            ),
                                    )
                                    .child(
                                        div()
                                            .spoken("chat-send", Role::Button, send_label)
                                            .h(px(28.))
                                            .px(px(12.))
                                            .rounded(px(6.))
                                            .bg(surface_rgba(composer_paint.send_fill))
                                            .text_size(px(12.))
                                            .font_weight(FontWeight::SEMIBOLD)
                                            .text_color(surface_rgba(composer_paint.send_text))
                                            .flex()
                                            .items_center()
                                            .cursor_pointer()
                                            .on_click(cx.listener({
                                                let conversation_id = conversation_id.clone();
                                                move |this, _, window, cx| {
                                                    let Some(text) = composer_text_on_enter(
                                                        false,
                                                        &this.chat_draft.read(cx).value(),
                                                    ) else {
                                                        return;
                                                    };
                                                    let sent = this.hub.submit_open_composer(
                                                        &conversation_id,
                                                        &text,
                                                    );
                                                    if sent.is_ok()
                                                        && !this.hub.composer_keeps_text()
                                                    {
                                                        this.chat_draft.update(cx, |input, cx| {
                                                            input.set_value("", window, cx);
                                                        });
                                                    }
                                                    cx.notify();
                                                }
                                            }))
                                            .child(send_label),
                                    ),
                            )
                    });

                let undo_delete_bar = self.render_undo_delete_bar(cx);
                let composer_mode_bar = self.render_composer_mode_bar(cx);
                let voice_notice = self.render_voice_notice(cx);
                let request_bar = self.render_chat_request_bar(cx);
                let composer_wrap = div()
                    .w_full()
                    .flex_shrink_0()
                    .px(px(24.))
                    .pt(px(8.))
                    .pb(px(16.))
                    .child(
                        h_flex().w_full().justify_center().child(
                            v_flex()
                                .w_full()
                                .max_w(surface::shell_geometry_px(pro_stream.max_measure_px))
                                .min_w_0()
                                .gap(px(8.))
                                .children(inline_draft_banner)
                                .children(undo_delete_bar)
                                .children(composer_mode_bar)
                                .children(voice_notice)
                                .children(request_bar)
                                .child(composer_box),
                        ),
                    );

                v_flex()
                    .flex_1()
                    .w_full()
                    .h_full()
                    .min_h_0()
                    .min_w_0()
                    .child(stage_header)
                    .children(self.render_conversation_transcripts(&conversation_id, cx))
                    .child(stream_scroll)
                    .child(composer_wrap)
                    .into_any_element()
            } else {
                self.render_conversation_empty_view()
            });

        let inspector_pane = self.render_chat_context_inspector(cx);

        h_flex()
            .flex_1()
            .w_full()
            .h_full()
            .min_h_0()
            .min_w_0()
            .items_stretch()
            .when(self.hub.today_browse_list_beside_stream(), |row| {
                row.child(left_pane)
            })
            .child(stage_pane)
            .children(inspector_pane)
    }

    /// Retry and Discard under a not-sent **PendingMessage** of the open stream.
    fn render_pending_controls(&self, line_id: &str, cx: &mut Context<Self>) -> AnyElement {
        let champagne = surface_rgba(surface::ObsidianAccent::Champagne.color());
        let retry_id = line_id.to_string();
        let discard_id = line_id.to_string();
        h_flex()
            .gap(px(12.))
            .child(
                div()
                    .spoken(
                        SharedString::from(format!("chat-pending-retry-{line_id}")),
                        Role::Button,
                        self.hub.chats_pending_retry_label(),
                    )
                    .text_size(px(12.))
                    .text_color(champagne)
                    .cursor_pointer()
                    .on_click(cx.listener(move |this, _, _, cx| {
                        this.hub.retry_pending_message(&retry_id);
                        cx.notify();
                    }))
                    .child(self.hub.chats_pending_retry_label()),
            )
            .child(
                div()
                    .spoken(
                        SharedString::from(format!("chat-pending-discard-{line_id}")),
                        Role::Button,
                        self.hub.chats_pending_discard_label(),
                    )
                    .text_size(px(12.))
                    .text_color(champagne)
                    .cursor_pointer()
                    .on_click(cx.listener(move |this, _, _, cx| {
                        this.hub.discard_pending_message(&discard_id);
                        cx.notify();
                    }))
                    .child(self.hub.chats_pending_discard_label()),
            )
            .into_any_element()
    }

    /// The loading mark of the open stream, or could-not-load with Retry.
    fn render_history_mark(
        &self,
        mark: crate::controller::HistoryMark,
        label: String,
        meta: surface::TypeFace,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        let mut row = h_flex()
            .px(px(12.))
            .py(px(4.))
            .gap(px(8.))
            .items_center()
            .child(Self::shell_text(meta, label));
        if mark == crate::controller::HistoryMark::CouldNotLoad {
            row = row.child(
                div()
                    .spoken(
                        "chat-history-retry",
                        Role::Button,
                        self.hub.chats_history_retry_label(),
                    )
                    .text_size(px(12.))
                    .text_color(surface_rgba(surface::ObsidianAccent::Champagne.color()))
                    .cursor_pointer()
                    .on_click(cx.listener(|this, _, _, cx| {
                        this.hub.retry_open_history();
                        cx.notify();
                    }))
                    .child(self.hub.chats_history_retry_label()),
            );
        }
        row.into_any_element()
    }
}
