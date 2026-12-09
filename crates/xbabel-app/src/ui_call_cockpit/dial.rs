use super::*;

/// Hand a pasted meeting link to the **Hub**. Returns the error line to show, if any.
pub(crate) fn submit_meeting_link(
    hub: &mut HubController,
    text: &str,
    now_epoch_secs: i64,
) -> Option<String> {
    hub.join_meeting_link(text, now_epoch_secs)
        .err()
        .map(|err| hub.settings_shown_message(&err.to_string()))
}

/// The cockpit «Transkript» control pressed: capture starts, or ends and the speech run begins.
/// Returns the control to show next.
pub(crate) fn press_call_transcript(
    hub: &mut HubController,
) -> Option<controller::CallTranscriptControl> {
    hub.toggle_call_transcript();
    hub.call_transcript_control()
}

/// The cockpit «Ganzer Call» pressed: the microphone runs and the request waits for the click.
/// Returns the consent strip to show.
pub(crate) fn press_whole_call_transcript(
    hub: &mut HubController,
) -> Option<controller::TranscriptConsentView> {
    hub.start_whole_call_transcript();
    hub.transcript_consent_view()
}

/// The cockpit «Anfrage senden» pressed: the user's click sends the request into the
/// **Conversation** of the **Call** (ADR-0013). A failed send shows as the chat error.
pub(crate) fn press_send_consent_request(
    hub: &mut HubController,
) -> Option<controller::TranscriptConsentView> {
    let _ = hub.send_transcript_consent_request();
    hub.transcript_consent_view()
}

/// The cockpit «Erneut anfragen» pressed after a newcomer joined: the user's click sends the
/// request again (ADR-0013). A failed send shows as the chat error.
pub(crate) fn press_ask_consent_again(
    hub: &mut HubController,
) -> Option<controller::TranscriptConsentView> {
    let _ = hub.ask_transcript_consent_again();
    hub.transcript_consent_view()
}

/// The cockpit «mündlich» pressed on a chip: the **Participant** agreed aloud, now.
pub(crate) fn press_spoken_consent(
    hub: &mut HubController,
    participant_id: &str,
) -> Option<controller::TranscriptConsentView> {
    hub.mark_transcript_consent_spoken(participant_id, chrono::Utc::now().timestamp());
    hub.transcript_consent_view()
}

impl XbabelHubView {
    /// The SIP/phone dial field: Enter places the **Call**.
    pub(crate) fn new_dial_input(
        hub: &HubController,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> (Entity<InputState>, Subscription) {
        let input =
            cx.new(|cx| InputState::new(window, cx).placeholder(hub.dial_field_placeholder()));
        let sub = cx.subscribe(&input, |this: &mut Self, input, event: &InputEvent, cx| {
            if let InputEvent::PressEnter { .. } = event {
                let query = input.read(cx).value().to_string();
                let _ = this.hub.place_from_dial_field(&query);
                cx.notify();
            }
        });
        (input, sub)
    }

    /// The meeting-link field: Enter joins the pasted link.
    pub(crate) fn new_meeting_link_input(
        hub: &HubController,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> (Entity<InputState>, Subscription) {
        let input =
            cx.new(|cx| InputState::new(window, cx).placeholder(hub.meeting_link_placeholder()));
        let sub = cx.subscribe_in(
            &input,
            window,
            |this: &mut Self, input, event: &InputEvent, window, cx| {
                if let InputEvent::PressEnter { .. } = event {
                    this.join_pasted_meeting_link(input, window, cx);
                }
            },
        );
        (input, sub)
    }

    /// Join what the meeting-link field holds; a started join empties the field.
    fn join_pasted_meeting_link(
        &mut self,
        input: &Entity<InputState>,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let text = input.read(cx).value().to_string();
        self.stage_status = submit_meeting_link(&mut self.hub, &text, Utc::now().timestamp());
        if self.stage_status.is_none() {
            input.update(cx, |input, cx| input.set_value("", window, cx));
        }
        cx.notify();
    }

    fn render_meeting_link_field(
        &self,
        paints: &[surface::ShellActionPaint],
        cx: &mut Context<Self>,
    ) -> impl IntoElement {
        let link_input = self.meeting_link_input.clone();
        h_flex()
            .gap_1()
            .items_center()
            .child(
                div()
                    .flex_1()
                    .min_w_0()
                    .child(Input::new(&self.meeting_link_input)),
            )
            .child(Self::shell_action(
                "meeting-link-join",
                self.hub.meeting_link_join_label(),
                surface::ShellAction::PlaceCall,
                paints,
                move |this, window, cx| this.join_pasted_meeting_link(&link_input, window, cx),
                cx,
            ))
    }

    pub(crate) fn render_dial_and_speed_dials(
        &self,
        meta: surface::TypeFace,
        paints: &[surface::ShellActionPaint],
        cx: &mut Context<Self>,
    ) -> impl IntoElement {
        let target = self.dial_input.read(cx).value().to_string();
        let offers = self.hub.dial_account_offers(&target);
        let choice = self.hub.dial_account_choice();
        let sentence = self.hub.dial_field_sentence();
        let speed_dials = self.hub.speed_dials();
        let dial_input = self.dial_input.clone();
        v_flex()
            .gap_2()
            .child(self.render_meeting_link_field(paints, cx))
            .child(
                h_flex()
                    .gap_1()
                    .items_center()
                    .child(div().flex_1().min_w_0().child(Input::new(&self.dial_input))),
            )
            .child(Self::shell_action(
                "dial-place",
                self.hub.dial_place_label(),
                surface::ShellAction::PlaceCall,
                paints,
                move |this, _, cx| {
                    let value = dial_input.read(cx).value().to_string();
                    let _ = this.hub.place_from_dial_field(&value);
                },
                cx,
            ))
            .when_some(sentence, |col, sentence| {
                col.child(Self::shell_text(meta, sentence))
            })
            .when(!choice.is_empty(), |col| {
                col.child(
                    h_flex()
                        .gap_1()
                        .children(choice.into_iter().enumerate().map(|(idx, account_id)| {
                            let label = self.hub.account_display_name(&account_id);
                            Self::shell_action(
                                ("dial-choice", idx),
                                label,
                                surface::ShellAction::PlaceCall,
                                paints,
                                move |this, _, _cx| {
                                    let _ = this.hub.choose_dial_account(&account_id);
                                },
                                cx,
                            )
                        })),
                )
            })
            .when(!target.trim().is_empty() && !offers.is_empty(), |col| {
                let dial_input = self.dial_input.clone();
                col.child(
                    h_flex()
                        .gap_1()
                        .children(offers.into_iter().enumerate().map(|(idx, account_id)| {
                            let label = format!(
                                "{} · {}",
                                self.hub.dial_save_speed_dial_label(),
                                self.hub.account_display_name(&account_id)
                            );
                            let dial_input = dial_input.clone();
                            Self::shell_action(
                                ("dial-save", idx),
                                label,
                                surface::ShellAction::Refresh,
                                paints,
                                move |this, _, cx| {
                                    let value = dial_input.read(cx).value().to_string();
                                    let _ = this.hub.save_speed_dial(&value, &account_id);
                                },
                                cx,
                            )
                        })),
                )
            })
            .child(Self::shell_text(meta, self.hub.speed_dial_heading()))
            .child(
                v_flex()
                    .gap_1()
                    .children(speed_dials.into_iter().enumerate().map(|(idx, row)| {
                        let id = row.id.clone();
                        let label = format!("{} · {}", row.label, row.account_badge);
                        Self::shell_action(
                            ("speed-dial", idx),
                            label,
                            surface::ShellAction::PlaceCall,
                            paints,
                            move |this, _, _cx| {
                                let _ = this.hub.place_speed_dial(&id);
                            },
                            cx,
                        )
                    })),
            )
    }

    pub(crate) fn render_call_history(
        &self,
        meta: surface::TypeFace,
        cx: &mut Context<Self>,
    ) -> impl IntoElement {
        let labels = self.hub.call_history_filter_labels();
        let selected = self.hub.call_history_filter();
        let filters = [
            controller::CallHistoryFilter::All,
            controller::CallHistoryFilter::Missed,
            controller::CallHistoryFilter::Incoming,
            controller::CallHistoryFilter::Outgoing,
        ];
        let rows = self.hub.call_history();
        let empty = rows.is_empty();
        v_flex()
            .flex_1()
            .min_h_0()
            .gap_2()
            .child(
                h_flex()
                    .gap_1()
                    .children(filters.into_iter().enumerate().map(|(idx, filter)| {
                        let calls_surface = surface::calls_obsidian_surface();
                        let label = labels[idx];
                        let active = filter == selected;
                        div()
                            .id(("call-history-filter", idx))
                            .px_2()
                            .py_1()
                            .rounded_sm()
                            .cursor_pointer()
                            .border_1()
                            .border_color(surface_rgba(if active {
                                calls_surface.active_border
                            } else {
                                calls_surface.border_default
                            }))
                            .on_click(cx.listener(move |this, _, _, cx| {
                                this.hub.set_call_history_filter(filter);
                                cx.notify();
                            }))
                            .child(Self::shell_text(meta, label))
                    })),
            )
            .child(if empty {
                v_flex()
                    .flex_1()
                    .min_h_0()
                    .justify_center()
                    .child(Self::shell_text(meta, self.hub.calls_empty_label()))
                    .into_any_element()
            } else {
                let calls_surface = surface::calls_obsidian_surface();
                v_flex()
                    .id("call-history-scroll")
                    .flex_1()
                    .min_h_0()
                    .overflow_y_scroll()
                    .gap_1()
                    .children(rows.into_iter().enumerate().map(|(idx, row)| {
                        h_flex()
                            .id(("call-history-row", idx))
                            .items_center()
                            .justify_between()
                            .gap_2()
                            .p_2()
                            .rounded_sm()
                            .bg(surface_rgba(calls_surface.card_bg))
                            .border_1()
                            .border_color(surface_rgba(calls_surface.border_subtle))
                            .child(
                                v_flex()
                                    .min_w_0()
                                    .child(Self::shell_text(meta, row.counterpart.clone()))
                                    .child(Self::shell_text(
                                        meta,
                                        format!("{} · {}", row.direction_label, row.time),
                                    )),
                            )
                            .child(
                                v_flex()
                                    .items_end()
                                    .child(
                                        div()
                                            .font_family(calls_surface.timer_font_family)
                                            .child(Self::shell_text(meta, row.duration.clone())),
                                    )
                                    .child(Self::shell_text(meta, row.account_badge.clone())),
                            )
                    }))
                    .into_any_element()
            })
    }

    pub(crate) fn render_call_cockpit(
        &mut self,
        account_id: AccountId,
        cx: &mut Context<Self>,
    ) -> impl IntoElement {
        let view = self.hub.call_cockpit_view();
        let paints = self.chats_and_calls_paints();

        v_flex()
            .flex_1()
            .min_h_0()
            .gap_2()
            .child(self.render_cockpit_toolbar(&account_id, &view.pills, view.reset_label, cx))
            .when_some(self.hub.transcript_consent_view(), |col, consent| {
                col.child(self.render_transcript_consent_strip(consent, cx))
            })
            .child(
                super::cockpit_workspace_row()
                    .child(
                        v_flex()
                            .flex_1()
                            .min_w_0()
                            .min_h_0()
                            .gap_2()
                            .child(self.render_call_media_stage(&account_id, &paints, cx))
                            .when_some(view.bottom, |col, panel| {
                                col.child(
                                    div()
                                        .h(px(260.))
                                        .min_h_0()
                                        .flex()
                                        .flex_col()
                                        .child(self.render_cockpit_widget_panel(panel, cx)),
                                )
                            }),
                    )
                    .when(view.geometry.has_right_column, |row| {
                        let fills = view.geometry.right_widget_fills;
                        let side_scroll = surface::content_pane_scroll_ownership(
                            surface::ContentPaneScrollRegion::CallsSide,
                        );
                        row.child(
                            v_flex()
                                .id("calls-side-column")
                                .w(px(330.))
                                .min_h_0()
                                .h_full()
                                .gap_2()
                                .child(
                                    v_flex()
                                        .id("calls-side-scroll")
                                        .flex_1()
                                        .min_h_0()
                                        .gap_2()
                                        .when(
                                            surface::vertical_scrollbar_owned(side_scroll),
                                            |col| col.overflow_y_scroll(),
                                        )
                                        .when_some(view.right_top, |col, panel| {
                                            col.child(
                                                div()
                                                    .when(fills, |slot| slot.flex_1())
                                                    .min_h_0()
                                                    .flex()
                                                    .flex_col()
                                                    .child(
                                                        self.render_cockpit_widget_panel(panel, cx),
                                                    ),
                                            )
                                        })
                                        .when_some(view.right_bottom, |col, panel| {
                                            col.child(
                                                div()
                                                    .when(fills, |slot| slot.flex_1())
                                                    .min_h_0()
                                                    .flex()
                                                    .flex_col()
                                                    .child(
                                                        self.render_cockpit_widget_panel(panel, cx),
                                                    ),
                                            )
                                        }),
                                ),
                        )
                    }),
            )
    }

    /// *Whole call*: the request before it is sent with its send button, and one chip per remote
    /// **Participant** with the «mündlich» mark while they have not answered.
    fn render_transcript_consent_strip(
        &self,
        consent: controller::TranscriptConsentView,
        cx: &mut Context<Self>,
    ) -> impl IntoElement {
        let calls_surface = surface::calls_obsidian_surface();
        let secondary = surface_rgba(surface::ObsidianText::Secondary.color());
        let primary = surface_rgba(surface::ObsidianText::Primary.color());
        let champagne = surface_rgba(surface::ObsidianAccent::Champagne.color());
        let champagne_tint = surface_rgba(surface::ObsidianAccent::Tint.color());
        let champagne_border = surface_rgba(surface::ObsidianAccent::Border.color());
        let hover_bg = surface_rgba(surface::ObsidianElevation::SubtleHover.color());
        let controller::TranscriptConsentView {
            preview,
            send_label,
            spoken_label,
            chips,
            paused,
            ask_again_label,
        } = consent;
        v_flex()
            .id("cockpit-transcript-consent")
            .flex_none()
            .gap_2()
            .px_3()
            .py_2()
            .rounded_md()
            .bg(surface_rgba(calls_surface.side_panel_bg))
            .border_1()
            .border_color(surface_rgba(calls_surface.border_default))
            .when_some(preview, |col, preview| {
                col.child(
                    h_flex()
                        .items_start()
                        .gap_2()
                        .child(
                            div()
                                .id("cockpit-transcript-request-preview")
                                .flex_1()
                                .min_w_0()
                                .text_size(px(12.))
                                .text_color(secondary)
                                .child(preview),
                        )
                        .child(
                            div()
                                .id("cockpit-transcript-request-send")
                                .flex_none()
                                .h(px(26.))
                                .px(px(8.))
                                .flex()
                                .items_center()
                                .rounded(px(6.))
                                .cursor_pointer()
                                .border_1()
                                .bg(champagne_tint)
                                .border_color(champagne_border)
                                .text_size(px(12.))
                                .text_color(champagne)
                                .on_click(cx.listener(|this, _, _, cx| {
                                    press_send_consent_request(&mut this.hub);
                                    cx.notify();
                                }))
                                .child(send_label),
                        ),
                )
            })
            .when_some(paused, |col, paused| {
                col.child(
                    div()
                        .id("cockpit-transcript-paused")
                        .text_size(px(12.))
                        .text_color(champagne)
                        .child(paused),
                )
            })
            .when_some(ask_again_label, |col, label| {
                col.child(
                    div()
                        .id("cockpit-transcript-ask-again")
                        .flex_none()
                        .h(px(26.))
                        .px(px(8.))
                        .flex()
                        .items_center()
                        .rounded(px(6.))
                        .cursor_pointer()
                        .border_1()
                        .bg(champagne_tint)
                        .border_color(champagne_border)
                        .text_size(px(12.))
                        .text_color(champagne)
                        .on_click(cx.listener(|this, _, _, cx| {
                            press_ask_consent_again(&mut this.hub);
                            cx.notify();
                        }))
                        .child(label),
                )
            })
            .child(
                h_flex()
                    .flex_wrap()
                    .gap_1()
                    .children(chips.into_iter().enumerate().map(|(index, chip)| {
                        let participant_id = chip.participant_id;
                        let spoken_label = spoken_label.clone();
                        h_flex()
                            .id(("cockpit-transcript-chip", index))
                            .items_center()
                            .gap_1()
                            .h(px(24.))
                            .px(px(8.))
                            .rounded(px(12.))
                            .border_1()
                            .border_color(surface_rgba(calls_surface.border_default))
                            .text_size(px(12.))
                            .text_color(primary)
                            .child(chip.label)
                            .when(chip.waiting, |row| {
                                row.child(
                                    div()
                                        .id(("cockpit-transcript-spoken", index))
                                        .px(px(6.))
                                        .rounded(px(6.))
                                        .cursor_pointer()
                                        .text_color(secondary)
                                        .hover(move |s| s.bg(hover_bg))
                                        .on_click(cx.listener(move |this, _, _, cx| {
                                            press_spoken_consent(&mut this.hub, &participant_id);
                                            cx.notify();
                                        }))
                                        .child(spoken_label),
                                )
                            })
                    })),
            )
    }

    fn render_cockpit_toolbar(
        &self,
        account_id: &AccountId,
        pills: &[CockpitWidgetPill; 3],
        reset_label: &'static str,
        cx: &mut Context<Self>,
    ) -> impl IntoElement {
        let paints = self.chats_and_calls_paints();
        let meta = self.shell_face(surface::ShellPage::Calls, surface::ShellStep::Meta);
        let calls_surface = surface::calls_obsidian_surface();
        let name = self.hub.account_display_name(account_id);
        let title = self
            .hub
            .call_banner()
            .map(|banner| self.hub.call_banner_label(banner.state, &name))
            .unwrap_or_else(|| self.hub.calls_session_window_label(&name));
        let call_health = self.hub.call_health_indicator();
        let people_tooltip = self.hub.directory_search_placeholder();
        let people_open = self.call_people_popover_open;
        let champagne = surface_rgba(surface::ObsidianAccent::Champagne.color());
        let champagne_tint = surface_rgba(surface::ObsidianAccent::Tint.color());
        let champagne_border = surface_rgba(surface::ObsidianAccent::Border.color());
        let icon_inactive = surface_rgba(surface::ObsidianText::Secondary.color());
        let hover_bg = surface_rgba(surface::ObsidianElevation::SubtleHover.color());
        let transcript = self.hub.call_transcript_control();
        let whole_call = transcript
            .as_ref()
            .and_then(|control| control.whole_call_label.clone());

        h_flex()
            .id("call-cockpit-toolbar")
            .relative()
            .h(surface::shell_geometry_px(calls_surface.header_height_px))
            .flex_none()
            .items_center()
            .justify_between()
            .gap_2()
            .px_3()
            .rounded_md()
            .bg(surface_rgba(calls_surface.side_panel_bg))
            .border_1()
            .border_color(surface_rgba(calls_surface.border_default))
            .child(
                h_flex()
                    .items_center()
                    .gap_2()
                    .min_w_0()
                    .child(
                        div()
                            .id("call-header-title")
                            .text_size(px(13.))
                            .font_weight(FontWeight::SEMIBOLD)
                            .text_color(surface_rgba(surface::ObsidianText::Primary.color()))
                            .truncate()
                            .child(title),
                    )
                    .when_some(call_health, |row, health| {
                        let summary = health.summary;
                        let signal_color =
                            surface_rgba(surface::call_signal_icon_color(health.level));
                        row.child(
                            div()
                                .id("call-header-signal-icon")
                                .flex()
                                .items_center()
                                .justify_center()
                                .size(px(24.))
                                .rounded(px(6.))
                                .tooltip(move |window, cx| {
                                    gpui_kit::component::tooltip::Tooltip::new(summary.clone())
                                        .build(window, cx)
                                })
                                .child(
                                    svg()
                                        .path(surface::LucideIcon::Signal.asset_path())
                                        .size(px(15.))
                                        .text_color(signal_color),
                                ),
                        )
                    }),
            )
            .child(
                h_flex()
                    .items_center()
                    .gap_1()
                    .when_some(transcript, |row, control| {
                        row.child(
                            div()
                                .id("cockpit-transcript")
                                .h(px(26.))
                                .px(px(8.))
                                .flex()
                                .items_center()
                                .rounded(px(6.))
                                .cursor_pointer()
                                .border_1()
                                .text_size(px(12.))
                                .when(control.running, |el| {
                                    el.bg(champagne_tint)
                                        .border_color(champagne_border)
                                        .text_color(champagne)
                                })
                                .when(!control.running, |el| {
                                    el.border_color(gpui::transparent_black())
                                        .text_color(icon_inactive)
                                        .hover(move |s| s.bg(hover_bg))
                                })
                                .on_click(cx.listener(|this, _, _, cx| {
                                    press_call_transcript(&mut this.hub);
                                    cx.notify();
                                }))
                                .child(control.label),
                        )
                    })
                    .when_some(whole_call, |row, label| {
                        row.child(
                            div()
                                .id("cockpit-transcript-whole-call")
                                .h(px(26.))
                                .px(px(8.))
                                .flex()
                                .items_center()
                                .rounded(px(6.))
                                .cursor_pointer()
                                .border_1()
                                .border_color(gpui::transparent_black())
                                .text_size(px(12.))
                                .text_color(icon_inactive)
                                .hover(move |s| s.bg(hover_bg))
                                .on_click(cx.listener(|this, _, _, cx| {
                                    press_whole_call_transcript(&mut this.hub);
                                    cx.notify();
                                }))
                                .child(label),
                        )
                    })
                    .child(
                        div()
                            .id("cockpit-people-toggle")
                            .flex()
                            .items_center()
                            .justify_center()
                            .size(px(26.))
                            .rounded(px(6.))
                            .cursor_pointer()
                            .border_1()
                            .when(people_open, |el| {
                                el.bg(champagne_tint).border_color(champagne_border)
                            })
                            .when(!people_open, |el| {
                                el.border_color(gpui::transparent_black())
                                    .hover(move |s| s.bg(hover_bg))
                            })
                            .tooltip(move |window, cx| {
                                gpui_kit::component::tooltip::Tooltip::new(people_tooltip)
                                    .build(window, cx)
                            })
                            .on_click(cx.listener(|this, _, _, cx| {
                                this.call_people_popover_open = !this.call_people_popover_open;
                                if this.call_people_popover_open {
                                    this.camera_picker_open = false;
                                    this.share_picker_open = false;
                                    this.audio_popover_open = false;
                                } else {
                                    this.hub.close_directory_dropdown();
                                }
                                cx.notify();
                            }))
                            .child(
                                svg()
                                    .path(surface::LucideIcon::UserPlus.asset_path())
                                    .size(px(15.))
                                    .text_color(if people_open {
                                        champagne
                                    } else {
                                        icon_inactive
                                    }),
                            ),
                    )
                    .children(pills.iter().map(|pill| {
                        let widget = pill.widget;
                        let active = pill.open;
                        let tooltip_label = pill.label.clone();
                        let unread = pill.unread_count;
                        let icon = surface::call_cockpit_widget_icon(widget);
                        h_flex()
                            .id(SharedString::from(format!(
                                "cockpit-pill-{}",
                                widget_element_tag(widget)
                            )))
                            .items_center()
                            .justify_center()
                            .gap_1()
                            .h(px(26.))
                            .px(px(6.))
                            .rounded(px(6.))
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
                                gpui_kit::component::tooltip::Tooltip::new(tooltip_label.clone())
                                    .build(window, cx)
                            })
                            .on_click(cx.listener(move |this, _, _, cx| {
                                let _ = this.hub.toggle_cockpit_widget(widget);
                                cx.notify();
                            }))
                            .child(
                                svg()
                                    .path(icon.asset_path())
                                    .size(px(15.))
                                    .text_color(if active { champagne } else { icon_inactive }),
                            )
                            .when(unread > 0, |el| {
                                el.child(
                                    div()
                                        .text_size(px(10.))
                                        .font_weight(FontWeight::SEMIBOLD)
                                        .text_color(champagne)
                                        .child(unread.to_string()),
                                )
                            })
                    }))
                    .child(
                        div()
                            .id("cockpit-reset")
                            .flex()
                            .items_center()
                            .justify_center()
                            .size(px(26.))
                            .rounded(px(6.))
                            .cursor_pointer()
                            .border_1()
                            .border_color(gpui::transparent_black())
                            .hover(move |s| s.bg(hover_bg))
                            .tooltip(move |window, cx| {
                                gpui_kit::component::tooltip::Tooltip::new(reset_label)
                                    .build(window, cx)
                            })
                            .on_click(cx.listener(|this, _, _, cx| {
                                let _ = this.hub.reset_cockpit_layout();
                                cx.notify();
                            }))
                            .child(
                                svg()
                                    .path(surface::LucideIcon::RotateCcw.asset_path())
                                    .size(px(15.))
                                    .text_color(icon_inactive),
                            ),
                    ),
            )
            .when(people_open, |header| {
                header.child(deferred(
                    div()
                        .id("call-cockpit-people-popover")
                        .occlude()
                        .absolute()
                        .top_full()
                        .right_0()
                        .mt_1()
                        .p_2()
                        .rounded_md()
                        .bg(surface_rgba(calls_surface.floating_dock_bg))
                        .border_1()
                        .border_color(surface_rgba(calls_surface.border_default))
                        .child(self.render_compact_directory_search(
                            "call-cockpit",
                            meta,
                            &paints,
                            cx,
                        )),
                ))
            })
    }

    pub(super) fn apply_call_dock_action(
        &mut self,
        account_id: &AccountId,
        action: CallDockAction,
        cx: &mut Context<Self>,
    ) {
        let mut popovers = CallDockPopoverState {
            audio_open: self.audio_popover_open,
            camera_open: self.camera_picker_open,
            share_open: self.share_picker_open,
            people_open: self.call_people_popover_open,
        };
        let sync_pictures =
            dispatch_call_dock_action(&mut self.hub, account_id, &mut popovers, action);
        self.audio_popover_open = popovers.audio_open;
        self.camera_picker_open = popovers.camera_open;
        self.share_picker_open = popovers.share_open;
        self.call_people_popover_open = popovers.people_open;
        if action == CallDockAction::HangUp {
            self.camera_strip_collapsed = false;
        }
        if sync_pictures {
            self.sync_call_pictures(cx);
        }
        cx.notify();
    }
}

#[cfg(test)]
mod transcript_control_tests {
    use super::{
        press_ask_consent_again, press_call_transcript, press_send_consent_request,
        press_spoken_consent, press_whole_call_transcript,
    };
    use crate::controller::call_transcript_fixture::{
        InCall, in_call, jitsi_meeting, meeting_writes, one_to_one, report_tiles, ungated,
    };

    /// A Jitsi meeting where Grace agreed, then Alan joined and the **Hub** ticked.
    fn alan_joined() -> InCall {
        let mut call = jitsi_meeting(ungated(), &[("c9d8e7f6", "Grace")]);
        press_whole_call_transcript(&mut call.hub);
        press_send_consent_request(&mut call.hub);
        meeting_writes(&mut call, "c9d8e7f6", "ja");
        report_tiles(&mut call, &[("c9d8e7f6", "Grace"), ("a1b2c3d4", "Alan")]);
        call.hub.poll_call_transcripts();
        call
    }

    #[test]
    fn the_cockpit_strip_offers_erneut_anfragen_after_a_newcomer_joined() {
        let call = alan_joined();
        let view = call.hub.transcript_consent_view().expect("consent strip");
        assert_eq!(view.ask_again_label.as_deref(), Some("Erneut anfragen"));
    }

    #[test]
    fn pressing_erneut_anfragen_in_the_cockpit_posts_the_request_again() {
        let mut call = alan_joined();
        press_ask_consent_again(&mut call.hub);
        assert_eq!(call.meeting_chat.lock().unwrap().len(), 2);
    }

    #[test]
    fn the_cockpit_strip_shows_the_pause_while_a_newcomer_has_not_agreed() {
        let call = alan_joined();
        let view = call.hub.transcript_consent_view().expect("consent strip");
        assert_eq!(
            view.paused.as_deref(),
            Some("Pausiert, bis zugestimmt hat: Alan")
        );
    }

    #[test]
    fn pressing_ganzer_call_in_the_cockpit_shows_the_request_before_it_is_sent() {
        let mut call = one_to_one(ungated());
        let view = press_whole_call_transcript(&mut call.hub).expect("consent strip");
        assert!(
            view.preview
                .is_some_and(|text| text.starts_with("Arbeit möchte diesen Call"))
        );
    }

    #[test]
    fn the_cockpit_chip_shows_ada_waiting_until_she_answers() {
        let mut call = one_to_one(ungated());
        let view = press_whole_call_transcript(&mut call.hub).expect("consent strip");
        let labels: Vec<String> = view.chips.into_iter().map(|chip| chip.label).collect();
        assert_eq!(labels, vec!["Ada · wartet"]);
    }

    #[test]
    fn pressing_anfrage_senden_in_the_cockpit_sends_the_request_and_ends_the_preview() {
        let mut call = one_to_one(ungated());
        press_whole_call_transcript(&mut call.hub);
        let view = press_send_consent_request(&mut call.hub).expect("consent strip");
        assert_eq!(view.preview, None);
    }

    #[test]
    fn pressing_muendlich_in_the_cockpit_marks_ada_as_agreed_aloud() {
        let mut call = one_to_one(ungated());
        press_whole_call_transcript(&mut call.hub);
        let view = press_spoken_consent(&mut call.hub, "8:orgid:ada").expect("consent strip");
        assert_eq!(view.chips[0].label, "Ada · zugestimmt (mündlich)");
    }

    #[test]
    fn pressing_transkript_in_the_cockpit_shows_transkript_laeuft() {
        let mut call = in_call(ungated());
        let control = press_call_transcript(&mut call.hub).expect("control");
        assert_eq!(control.label, "Transkript läuft");
    }
}
