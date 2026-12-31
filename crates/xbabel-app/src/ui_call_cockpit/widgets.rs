use super::*;
use crate::ui_calendar::composer_primary_selection::ComposerTextarea;

impl XbabelHubView {
    pub(super) fn render_cockpit_widget_panel(
        &mut self,
        panel: CockpitWidgetPanel,
        body_height: super::chat_column::WidgetBodyHeight,
        cx: &mut Context<Self>,
    ) -> impl IntoElement {
        let card = surface_rgba(surface::page_shell(surface::ShellPage::Calls).card);
        let body_face = self.shell_face(surface::ShellPage::Calls, surface::ShellStep::Body);
        let meta_face = self.shell_face(surface::ShellPage::Calls, surface::ShellStep::Meta);
        let widget = panel.widget;
        let slot = panel.slot;
        let tag = widget_element_tag(widget);
        let slot_tag = slot_element_tag(slot);
        let widget_icon = surface::call_cockpit_widget_icon(widget);

        let body_el = match widget {
            CompanionWidget::Chat => self
                .render_cockpit_chat_body(meta_face, cx)
                .into_any_element(),
            CompanionWidget::Mails => self
                .render_cockpit_mails_body(body_face, meta_face, cx)
                .into_any_element(),
            CompanionWidget::Kalender => self
                .render_cockpit_kalender_body(body_face, meta_face, cx)
                .into_any_element(),
        };

        let calls_surface = surface::calls_obsidian_surface();
        let recessed_bg = surface_rgba(surface::ObsidianElevation::Input.color());
        let border_subtle = surface_rgba(calls_surface.border_subtle);
        let champagne = surface_rgba(surface::ObsidianAccent::Champagne.color());
        let champagne_tint = surface_rgba(surface::ObsidianAccent::Tint.color());
        let champagne_border = surface_rgba(surface::ObsidianAccent::Border.color());
        let icon_primary = surface_rgba(surface::ObsidianText::Primary.color());
        let icon_secondary = surface_rgba(surface::ObsidianText::Secondary.color());
        let icon_muted = surface_rgba(surface::ObsidianText::Muted.color());
        let hover_bg = surface_rgba(surface::ObsidianElevation::SubtleHover.color());
        let close_tooltip = panel.collapse_label;
        let header_group: SharedString = format!("cockpit-head-group-{tag}").into();

        v_flex()
            .id(format!("cockpit-slot-{slot_tag}"))
            .flex_1()
            .min_h_0()
            .min_w_0()
            .p_3()
            .gap_2()
            .rounded_lg()
            .bg(card)
            .border_1()
            .border_color(surface_rgba(calls_surface.border_default))
            .drag_over::<DraggedCockpitWidget>(move |style, _, _, _| {
                style
                    .border_2()
                    .border_color(surface_rgba(calls_surface.active_border))
            })
            .on_drop(
                cx.listener(move |this, dragged: &DraggedCockpitWidget, _, cx| {
                    dispatch_cockpit_widget_header_action(
                        &mut this.hub,
                        dragged.widget,
                        CockpitWidgetHeaderAction::MoveToSlot(slot),
                    );
                    cx.notify();
                }),
            )
            .child(
                h_flex()
                    .id(format!("cockpit-head-{tag}"))
                    .group(header_group.clone())
                    .items_center()
                    .justify_between()
                    .gap_2()
                    .pb_2()
                    .border_b_1()
                    .border_color(border_subtle)
                    .cursor_grab()
                    .on_drag(DraggedCockpitWidget { widget }, move |dragged, _, _, cx| {
                        let label = match dragged.widget {
                            CompanionWidget::Chat => "Chat",
                            CompanionWidget::Mails => "Mails",
                            CompanionWidget::Kalender => "Kalender",
                        };
                        cx.new(|_| DraggedCockpitPreview {
                            label: label.into(),
                        })
                    })
                    .child(
                        h_flex()
                            .items_center()
                            .gap_1p5()
                            .min_w_0()
                            .child(
                                div()
                                    .flex()
                                    .flex_none()
                                    .items_center()
                                    .justify_center()
                                    .opacity(0.0)
                                    .group_hover(header_group, |s| s.opacity(0.85))
                                    .child(
                                        svg()
                                            .path(surface::LucideIcon::GripVertical.asset_path())
                                            .size(px(13.))
                                            .text_color(icon_muted),
                                    ),
                            )
                            .child(
                                svg()
                                    .path(widget_icon.asset_path())
                                    .size(px(14.))
                                    .flex_none()
                                    .text_color(icon_secondary),
                            )
                            .child(
                                div()
                                    .text_size(px(12.5))
                                    .font_weight(FontWeight::SEMIBOLD)
                                    .text_color(icon_primary)
                                    .truncate()
                                    .child(panel.title),
                            ),
                    )
                    .child(
                        h_flex()
                            .items_center()
                            .flex_none()
                            .gap_1()
                            .child(
                                h_flex()
                                    .id(format!("cockpit-slot-segment-{tag}"))
                                    .items_center()
                                    .gap(px(2.))
                                    .p(px(2.))
                                    .rounded(px(6.))
                                    .bg(recessed_bg)
                                    .border_1()
                                    .border_color(border_subtle)
                                    .children(panel.slot_buttons.into_iter().map(|btn| {
                                        let target_slot = btn.slot;
                                        let active = btn.active;
                                        let tooltip_label = btn.label;
                                        let slot_icon =
                                            surface::call_cockpit_slot_icon(target_slot);
                                        div()
                                            .spoken(
                                                SharedString::from(format!(
                                                    "cockpit-move-{}-{}",
                                                    tag,
                                                    slot_element_tag(target_slot)
                                                )),
                                                Role::Button,
                                                tooltip_label,
                                            )
                                            .aria_selected(active)
                                            .flex()
                                            .items_center()
                                            .justify_center()
                                            .size(px(20.))
                                            .rounded(px(4.))
                                            .cursor_pointer()
                                            .border_1()
                                            .when(active, |el| {
                                                el.bg(champagne_tint).border_color(champagne_border)
                                            })
                                            .when(!active, |el| {
                                                el.border_color(gpui::transparent_black())
                                                    .hover(move |s| s.bg(hover_bg))
                                            })
                                            .tooltip(move |window, cx| {
                                                gpui_kit::component::tooltip::Tooltip::new(
                                                    tooltip_label,
                                                )
                                                .build(window, cx)
                                            })
                                            .on_click(cx.listener(move |this, _, _, cx| {
                                                dispatch_cockpit_widget_header_action(
                                                    &mut this.hub,
                                                    widget,
                                                    CockpitWidgetHeaderAction::MoveToSlot(
                                                        target_slot,
                                                    ),
                                                );
                                                cx.notify();
                                            }))
                                            .child(
                                                svg()
                                                    .path(slot_icon.asset_path())
                                                    .size(px(13.))
                                                    .text_color(if active {
                                                        champagne
                                                    } else {
                                                        icon_muted
                                                    }),
                                            )
                                    })),
                            )
                            .child(
                                div()
                                    .spoken(
                                        SharedString::from(format!("cockpit-collapse-{tag}")),
                                        Role::Button,
                                        close_tooltip,
                                    )
                                    .flex()
                                    .items_center()
                                    .justify_center()
                                    .size(px(22.))
                                    .rounded(px(5.))
                                    .cursor_pointer()
                                    .hover(move |s| s.bg(hover_bg))
                                    .tooltip(move |window, cx| {
                                        gpui_kit::component::tooltip::Tooltip::new(close_tooltip)
                                            .build(window, cx)
                                    })
                                    .on_click(cx.listener(move |this, _, _, cx| {
                                        dispatch_cockpit_widget_header_action(
                                            &mut this.hub,
                                            widget,
                                            CockpitWidgetHeaderAction::Close,
                                        );
                                        cx.notify();
                                    }))
                                    .child(
                                        svg()
                                            .path(surface::LucideIcon::Close.asset_path())
                                            .size(px(13.))
                                            .text_color(icon_secondary),
                                    ),
                            ),
                    ),
            )
            .child(super::chat_column::cockpit_widget_body(
                tag,
                body_el,
                body_height,
            ))
    }

    /// Retry and Discard under a not-sent **PendingMessage** of the **Call** chat.
    fn render_cockpit_pending_controls(
        &self,
        line_id: &str,
        champagne: Rgba,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        let retry_id = line_id.to_string();
        let discard_id = line_id.to_string();
        h_flex()
            .gap_2()
            .text_xs()
            .text_color(champagne)
            .child(
                div()
                    .spoken(
                        SharedString::from(format!("cockpit-pending-retry-{line_id}")),
                        Role::Button,
                        self.hub.chats_pending_retry_label(),
                    )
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
                        SharedString::from(format!("cockpit-pending-discard-{line_id}")),
                        Role::Button,
                        self.hub.chats_pending_discard_label(),
                    )
                    .cursor_pointer()
                    .on_click(cx.listener(move |this, _, _, cx| {
                        this.hub.discard_pending_message(&discard_id);
                        cx.notify();
                    }))
                    .child(self.hub.chats_pending_discard_label()),
            )
            .into_any_element()
    }

    fn render_cockpit_chat_body(
        &mut self,
        meta: surface::TypeFace,
        cx: &mut Context<Self>,
    ) -> impl IntoElement {
        let conv_id = self
            .hub
            .active_call_conversation_id()
            .map(ToOwned::to_owned);
        let lines = self.hub.call_chat_lines();
        let typing = self.hub.call_chat_typing_hints();
        let error = surface::status(surface::StatusRole::Error);
        let border_subtle = surface_rgba(surface::ObsidianBorder::Subtle.color());
        let border_default = surface_rgba(surface::ObsidianBorder::Default.color());
        let muted_text = surface_rgba(surface::ObsidianText::Muted.color());
        let input_bg = surface_rgba(surface::ObsidianElevation::Input.color());
        let champagne = surface_rgba(surface::ObsidianAccent::Champagne.color());
        let champagne_hover = surface_rgba(surface::ObsidianAccent::ChampagneHover.color());
        let on_champagne = surface_rgba(surface::ObsidianAccent::OnChampagne.color());
        let send_tooltip = self.hub.chats_send_label();
        let meeting_chat = self.hub.active_call_meeting_chat();

        let typing_note = typing.first().map(|typist| {
            Self::shell_text(
                meta,
                match self.hub.interface_language() {
                    InterfaceLanguage::German => format!("{} tippt…", typist.display_name),
                    InterfaceLanguage::English => format!("{} is typing…", typist.display_name),
                },
            )
        });
        let notes = v_flex()
            .gap_2()
            .children(meeting_chat.map(|entry| {
                h_flex()
                    .items_center()
                    .justify_between()
                    .gap_2()
                    .child(Self::shell_text(meta, entry.title))
                    .child(
                        div()
                            .spoken("cockpit-meeting-chat-open", Role::Button, entry.open_label)
                            .px_2()
                            .py_0p5()
                            .rounded_sm()
                            .border_1()
                            .border_color(border_default)
                            .text_xs()
                            .text_color(champagne)
                            .cursor_pointer()
                            .hover(move |s| s.border_color(champagne_hover))
                            .on_click(cx.listener(|this, _, _, cx| {
                                let _ = this.hub.open_active_call_meeting_chat();
                                cx.notify();
                            }))
                            .child(entry.open_label),
                    )
            }))
            .children(self.hub.shown_status_error().map(|sentence| {
                div()
                    .text_xs()
                    .text_color(surface_rgba(error.color))
                    .child(sentence)
            }))
            .children(typing_note)
            .into_any_element();
        let line_els: Vec<AnyElement> = lines
            .into_iter()
            .filter(|line| !line.deleted)
            .map(|line| {
                if is_call_chat_system_event(&line) {
                    return h_flex()
                        .items_center()
                        .gap_2()
                        .py_1()
                        .child(div().flex_1().h(px(1.)).bg(border_subtle))
                        .child(
                            div()
                                .text_size(px(11.))
                                .text_color(muted_text)
                                .child(line.body),
                        )
                        .child(div().flex_1().h(px(1.)).bg(border_subtle))
                        .into_any_element();
                }

                let side = if line.from_self {
                    surface::MessageSide::Own
                } else {
                    surface::MessageSide::Other
                };
                let row_paint = surface::pro_stream_message(side);
                let sender = line.sender_name.clone().filter(|_| !line.from_self);
                let body = crate::ui_calendar::transcript::transcript_line(
                    line.deleted,
                    line.edited,
                    &line.body_with_addresses(),
                )
                .unwrap_or_default();
                let pending_mark = self
                    .hub
                    .pending_mark(&line.id)
                    .map(|mark| Self::shell_text(meta, self.hub.chats_pending_mark_label(mark)));
                let pending_controls = self
                    .hub
                    .pending_message_offers_retry(&line.id)
                    .then(|| self.render_cockpit_pending_controls(&line.id, champagne, cx));

                div()
                    .px_2()
                    .py_1()
                    .rounded_sm()
                    .text_sm()
                    .when_some(row_paint.background, |el, bg| el.bg(surface_rgba(bg)))
                    .when_some(row_paint.accent_bar_color, |el, bar| {
                        el.border_l(px(f32::from(row_paint.accent_bar_width_px)))
                            .border_color(surface_rgba(bar))
                    })
                    .text_color(surface_rgba(row_paint.body_color))
                    .children(sender.map(|name| {
                        div()
                            .text_xs()
                            .font_weight(FontWeight::SEMIBOLD)
                            .text_color(muted_text)
                            .child(name)
                    }))
                    .child(body)
                    .children(pending_mark)
                    .children(pending_controls)
                    .into_any_element()
            })
            .collect();
        let composer = if conv_id.is_some() {
            h_flex()
                .id("cockpit-chat-composer")
                .items_center()
                .gap_1p5()
                .px_2()
                .py_1()
                .rounded_md()
                .bg(input_bg)
                .border_1()
                .border_color(border_default)
                .child(div().flex_1().min_w_0().child(ComposerTextarea {
                    name: self.hub.composer_spoken(self.hub.call_chat_name()).into(),
                    draft: self.call_chat_draft.clone(),
                }))
                .child(
                    div()
                        .spoken("cockpit-chat-send", Role::Button, send_tooltip)
                        .flex()
                        .flex_none()
                        .items_center()
                        .justify_center()
                        .size(px(26.))
                        .rounded(px(6.))
                        .bg(champagne)
                        .cursor_pointer()
                        .hover(move |s| s.bg(champagne_hover))
                        .tooltip(move |window, cx| {
                            gpui_kit::component::tooltip::Tooltip::new(send_tooltip)
                                .build(window, cx)
                        })
                        .on_click(cx.listener(move |this, _, window, cx| {
                            let Some(text) = composer_text_on_enter(
                                false,
                                &this.call_chat_draft.read(cx).value(),
                            ) else {
                                return;
                            };
                            if this.hub.send_call_chat_text(&text).is_ok() {
                                this.call_chat_draft.update(cx, |input, cx| {
                                    input.set_value("", window, cx);
                                });
                            }
                            cx.notify();
                        }))
                        .child(
                            svg()
                                .path(surface::LucideIcon::Send.asset_path())
                                .size(px(13.))
                                .text_color(on_champagne),
                        ),
                )
                .into_any_element()
        } else {
            Self::shell_text(
                meta,
                match self.hub.interface_language() {
                    InterfaceLanguage::German => "Keine Chat-Conversation für diesen Call.",
                    InterfaceLanguage::English => "No chat Conversation for this Call.",
                },
            )
            .into_any_element()
        };
        let scroll = self.cockpit_ui.chat_scroll(line_els.len());
        super::chat_column::cockpit_chat_column(notes, line_els, &scroll, composer)
    }

    fn render_cockpit_participant_chips(
        &self,
        prefix: &'static str,
        meta: surface::TypeFace,
        chips: &[CockpitParticipantChip],
        cx: &mut Context<Self>,
    ) -> impl IntoElement {
        h_flex()
            .flex_wrap()
            .items_center()
            .gap_1()
            .child(Self::shell_text(meta, "Participant:"))
            .children(chips.iter().enumerate().map(|(idx, chip)| {
                let participant_id = chip.id.clone();
                let avatar =
                    crate::ui_calendar::obsidian_avatar(crate::ui_calendar::ObsidianAvatarProps {
                        image: chip.image.as_deref(),
                        initials: crate::surface::monogram(&chip.display_name),
                        shape: surface::AvatarShape::Circle,
                        size: px(18.),
                        text_size: px(9.),
                        bg_override: None,
                        border_override: None,
                        text_color_override: None,
                    });
                h_flex()
                    .items_center()
                    .gap_1()
                    .child(avatar)
                    .child(Self::pill_button(
                        format!("{prefix}-{idx}"),
                        chip.display_name.clone(),
                        chip.selected,
                        move |this, _, cx| {
                            this.hub.select_cockpit_participant(&participant_id);
                            cx.notify();
                        },
                        cx,
                    ))
                    .children(chip.origin_mark.map(|mark| {
                        let color = surface_rgba(surface::ObsidianText::Secondary.color());
                        super::tile_marks::origin_badge(mark, color)
                    }))
            }))
    }

    fn render_cockpit_mails_body(
        &self,
        body: surface::TypeFace,
        meta: surface::TypeFace,
        cx: &mut Context<Self>,
    ) -> impl IntoElement {
        let vm = self.hub.call_cockpit_mails(Local::now().timestamp());
        let attachments_label = self.hub.call_cockpit_attachments_label();
        let companion_scroll = surface::content_pane_scroll_ownership(
            surface::ContentPaneScrollRegion::CallsCompanion,
        );
        let calls_surface = surface::calls_obsidian_surface();
        let show_switcher = vm.participant_chips.len() > 1;
        let muted_text = surface_rgba(surface::ObsidianText::Muted.color());
        let badge_bg = surface_rgba(surface::ObsidianElevation::Elevated.color());
        let border_subtle = surface_rgba(calls_surface.border_subtle);
        let border_default = surface_rgba(calls_surface.border_default);

        v_flex()
            .id("cockpit-mails-body")
            .flex_1()
            .min_h_0()
            .gap_2()
            .when(surface::vertical_scrollbar_owned(companion_scroll), |col| {
                col.overflow_y_scroll()
            })
            .when(show_switcher, |col| {
                col.child(self.render_cockpit_participant_chips(
                    "cockpit-mails-participant",
                    meta,
                    &vm.participant_chips,
                    cx,
                ))
            })
            .when_some(vm.email.as_deref(), |col, email| {
                let label = if show_switcher {
                    match vm.active_participant.as_ref() {
                        Some(participant) => format!("{} ({email})", participant.display_name),
                        None => email.to_string(),
                    }
                } else {
                    email.to_string()
                };
                col.child(Self::shell_text(meta, label))
            })
            .when_some(vm.missing_identity_notice, |col, notice| {
                col.child(
                    v_flex()
                        .id("cockpit-mails-empty-identity")
                        .flex_1()
                        .items_center()
                        .justify_center()
                        .gap_2()
                        .p_4()
                        .rounded_md()
                        .bg(surface_rgba(calls_surface.side_panel_bg))
                        .border_1()
                        .border_color(border_subtle)
                        .child(
                            div()
                                .size(px(36.))
                                .rounded_full()
                                .bg(badge_bg)
                                .border_1()
                                .border_color(border_default)
                                .flex()
                                .items_center()
                                .justify_center()
                                .child(
                                    svg()
                                        .path(surface::LucideIcon::Mail.asset_path())
                                        .size(px(16.))
                                        .text_color(muted_text),
                                ),
                        )
                        .child(
                            div()
                                .text_xs()
                                .text_color(muted_text)
                                .text_center()
                                .child(notice),
                        ),
                )
            })
            .when_some(vm.empty_notice, |col, notice| {
                col.child(Self::shell_text(meta, notice))
            })
            .children(vm.items.into_iter().map(|item| {
                let message_id = item.message.id.clone();
                let ctx_tag = match item.message.context {
                    ContextKind::Work => "Work",
                    ContextKind::Personal => "Personal",
                };
                let attachment_line = if item.attachments.is_empty() {
                    None
                } else {
                    Some(
                        item.attachments
                            .iter()
                            .map(|a| {
                                format!("{} ({} B · {})", a.name, a.size_bytes, a.content_type)
                            })
                            .collect::<Vec<_>>()
                            .join(", "),
                    )
                };
                v_flex()
                    .spoken(
                        SharedString::from(format!("cockpit-mail-{message_id}")),
                        Role::ListItem,
                        format!("{}, {}", item.display_subject, item.message.snippet),
                    )
                    .aria_expanded(item.expanded)
                    .p_2()
                    .gap_1()
                    .rounded_md()
                    .bg(surface_rgba(calls_surface.side_panel_bg))
                    .border_1()
                    .border_color(surface_rgba(if item.expanded {
                        calls_surface.active_border
                    } else {
                        calls_surface.border_subtle
                    }))
                    .cursor_pointer()
                    .on_click(cx.listener(move |this, _, _, cx| {
                        this.hub.toggle_cockpit_mail_open(&message_id);
                        cx.notify();
                    }))
                    .child(
                        h_flex()
                            .items_center()
                            .justify_between()
                            .gap_2()
                            .child(Self::shell_text(body, item.display_subject))
                            .child(Self::shell_text(meta, ctx_tag)),
                    )
                    .child(Self::shell_text(meta, item.message.snippet))
                    .when(item.expanded, |row| {
                        row.when_some(item.body, |row, text| {
                            row.child(
                                div()
                                    .pt_1()
                                    .text_xs()
                                    .text_color(surface_rgba(
                                        surface::ObsidianText::Primary.color(),
                                    ))
                                    .child(text),
                            )
                        })
                        .when_some(attachment_line, |row, line| {
                            row.child(Self::shell_text(
                                meta,
                                format!("{attachments_label}: {line}"),
                            ))
                        })
                    })
            }))
    }

    fn render_cockpit_kalender_body(
        &self,
        body: surface::TypeFace,
        meta: surface::TypeFace,
        cx: &mut Context<Self>,
    ) -> impl IntoElement {
        let now = Local::now();
        let vm = self.hub.call_cockpit_kalender(now);
        let create_label = self.hub.call_cockpit_create_event_with_person_label();
        let pick_label = self.hub.call_cockpit_pick_slot_label();
        let free_heading = self.hub.call_cockpit_free_slots_heading();
        let companion_scroll = surface::content_pane_scroll_ownership(
            surface::ContentPaneScrollRegion::CallsCompanion,
        );
        let calls_surface = surface::calls_obsidian_surface();
        let show_switcher = vm.participant_chips.len() > 1;
        let champagne = surface_rgba(surface::ObsidianAccent::Champagne.color());
        let champagne_tint = surface_rgba(surface::ObsidianAccent::Tint.color());
        let champagne_border = surface_rgba(surface::ObsidianAccent::Border.color());
        let primary_text = surface_rgba(surface::ObsidianText::Primary.color());
        let muted_text = surface_rgba(surface::ObsidianText::Muted.color());
        let elevated_bg = surface_rgba(surface::ObsidianElevation::Elevated.color());
        let hover_bg = surface_rgba(surface::ObsidianElevation::Hover.color());
        let border_subtle = surface_rgba(calls_surface.border_subtle);

        v_flex()
            .id("cockpit-kalender-body")
            .flex_1()
            .min_h_0()
            .gap_2()
            .when(surface::vertical_scrollbar_owned(companion_scroll), |col| {
                col.overflow_y_scroll()
            })
            .when(show_switcher, |col| {
                col.child(self.render_cockpit_participant_chips(
                    "cockpit-kalender-participant",
                    meta,
                    &vm.participant_chips,
                    cx,
                ))
            })
            .child(
                h_flex()
                    .items_center()
                    .justify_between()
                    .gap_2()
                    .when(show_switcher, |row| {
                        row.child(Self::shell_text(
                            meta,
                            vm.active_participant
                                .as_ref()
                                .map(|p| p.display_name.clone())
                                .unwrap_or_default(),
                        ))
                    })
                    .child(
                        h_flex()
                            .spoken("cockpit-kalender-create", Role::Button, create_label)
                            .items_center()
                            .gap_1p5()
                            .px_2p5()
                            .py_1()
                            .rounded_md()
                            .bg(champagne_tint)
                            .border_1()
                            .border_color(champagne_border)
                            .cursor_pointer()
                            .hover(move |s| s.bg(hover_bg))
                            .on_click(cx.listener(|this, _, window, cx| {
                                if this
                                    .hub
                                    .schedule_event_with_cockpit_participant(None, Local::now())
                                    .is_ok()
                                    && let Some(prefill) = this.hub.take_event_editor_prefill()
                                {
                                    this.open_prefilled_event_editor(prefill, window, cx);
                                }
                                cx.notify();
                            }))
                            .child(
                                svg()
                                    .path(surface::LucideIcon::CalendarPlus.asset_path())
                                    .size(px(13.))
                                    .flex_none()
                                    .text_color(champagne),
                            )
                            .child(
                                div()
                                    .text_xs()
                                    .font_weight(FontWeight::MEDIUM)
                                    .text_color(primary_text)
                                    .child(create_label),
                            ),
                    ),
            )
            .when(vm.shared_events.is_empty(), |col| {
                col.child(Self::shell_text(
                    meta,
                    self.hub.call_cockpit_no_shared_events_label(),
                ))
            })
            .children(vm.shared_events.into_iter().map(|ev| {
                let start = DateTime::from_timestamp(ev.start_epoch_secs, 0)
                    .map(|dt| {
                        dt.with_timezone(&Local)
                            .format("%Y-%m-%d %H:%M")
                            .to_string()
                    })
                    .unwrap_or_default();
                v_flex()
                    .p_2()
                    .gap_0p5()
                    .rounded_md()
                    .bg(surface_rgba(calls_surface.side_panel_bg))
                    .border_1()
                    .border_color(border_subtle)
                    .child(Self::shell_text(body, ev.title))
                    .child(
                        div()
                            .font_family(calls_surface.timer_font_family)
                            .child(Self::shell_text(meta, start)),
                    )
            }))
            .child(Self::shell_text(meta, free_heading))
            .children(vm.free_slots.into_iter().enumerate().map(|(idx, slot)| {
                let label = slot.label.clone();
                h_flex()
                    .items_center()
                    .justify_between()
                    .gap_2()
                    .px_2()
                    .py_1p5()
                    .rounded_md()
                    .bg(surface_rgba(calls_surface.side_panel_bg))
                    .border_1()
                    .border_color(border_subtle)
                    .child(
                        h_flex()
                            .items_center()
                            .gap_1p5()
                            .min_w_0()
                            .child(
                                svg()
                                    .path(surface::LucideIcon::Clock.asset_path())
                                    .size(px(13.))
                                    .flex_none()
                                    .text_color(muted_text),
                            )
                            .child(
                                div()
                                    .font_family(calls_surface.timer_font_family)
                                    .truncate()
                                    .child(Self::shell_text(meta, label)),
                            ),
                    )
                    .child(
                        div()
                            .spoken(
                                SharedString::from(format!("cockpit-pick-slot-{idx}")),
                                Role::Button,
                                pick_label,
                            )
                            .flex()
                            .flex_none()
                            .items_center()
                            .justify_center()
                            .size(px(24.))
                            .rounded(px(5.))
                            .bg(elevated_bg)
                            .border_1()
                            .border_color(border_subtle)
                            .cursor_pointer()
                            .hover(move |s| s.bg(champagne_tint).border_color(champagne_border))
                            .tooltip(move |window, cx| {
                                gpui_kit::component::tooltip::Tooltip::new(pick_label)
                                    .build(window, cx)
                            })
                            .on_click(cx.listener(move |this, _, window, cx| {
                                if this
                                    .hub
                                    .schedule_event_with_cockpit_participant(
                                        Some(slot.clone()),
                                        Local::now(),
                                    )
                                    .is_ok()
                                    && let Some(prefill) = this.hub.take_event_editor_prefill()
                                {
                                    this.open_prefilled_event_editor(prefill, window, cx);
                                }
                                cx.notify();
                            }))
                            .child(
                                svg()
                                    .path(surface::LucideIcon::CalendarPlus.asset_path())
                                    .size(px(13.))
                                    .text_color(champagne),
                            ),
                    )
            }))
    }
}
