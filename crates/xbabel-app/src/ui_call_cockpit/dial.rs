use super::*;

/// Hand a pasted meeting link to the **Hub**. Returns the error line to show, if any.
pub(crate) fn submit_meeting_link(
    hub: &mut HubController,
    text: &str,
    sound: controller::MeetingSound,
    now_epoch_secs: i64,
) -> Option<String> {
    hub.join_meeting_link_with(text, sound, now_epoch_secs)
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

/// The cockpit «Zustimmen» pressed: the user gives **RecordingConsent**.
pub(crate) fn press_recording_consent(
    hub: &mut HubController,
) -> Option<controller::RecordingConsentView> {
    let _ = hub.agree_recording_consent();
    hub.recording_consent_view()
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
                    let sound = controller::MeetingSound::Computer;
                    this.join_pasted_meeting_link(input, sound, window, cx);
                }
            },
        );
        (input, sub)
    }

    /// Join what the meeting-link field holds; a started join empties the field.
    pub(crate) fn join_pasted_meeting_link(
        &mut self,
        input: &Entity<InputState>,
        sound: controller::MeetingSound,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let text = input.read(cx).value().to_string();
        let now = Utc::now().timestamp();
        self.stage_status = submit_meeting_link(&mut self.hub, &text, sound, now);
        if self.stage_status.is_none() {
            input.update(cx, |input, cx| input.set_value("", window, cx));
        }
        cx.notify();
    }

    pub(crate) fn render_call_cockpit(
        &mut self,
        account_id: AccountId,
        cx: &mut Context<Self>,
    ) -> impl IntoElement {
        let view = self.hub.call_cockpit_view();
        let paints = self.chats_and_calls_paints();
        // A stage shorter than the cockpit only pays off when a widget below it takes the rest.
        let stage_height = if view.bottom.is_none() {
            super::StageHeight::Fill
        } else {
            self.hub
                .call_stage_view_model()
                .map_or(super::StageHeight::Fill, |vm| {
                    super::stage_height(&super::media_stage_sections(&vm))
                })
        };
        let stage_fills = stage_height == super::StageHeight::Fill;

        v_flex()
            .flex_1()
            .min_h_0()
            .gap_2()
            .child(self.render_cockpit_toolbar(&account_id, &view.pills, view.reset_label, cx))
            .when_some(self.hub.recording_consent_view(), |col, consent| {
                col.child(self.render_recording_consent_strip(consent, cx))
            })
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
                            .child(self.render_call_media_stage(
                                &account_id,
                                &paints,
                                stage_height,
                                cx,
                            ))
                            .when_some(view.bottom, |col, panel| {
                                col.child(
                                    div()
                                        // Below a compact stage the widget takes the height.
                                        .when(stage_fills, |slot| slot.h(px(260.)))
                                        .when(!stage_fills, |slot| {
                                            slot.flex_1().min_h(px(BOTTOM_WIDGET_MIN_PX))
                                        })
                                        .min_h_0()
                                        .flex()
                                        .flex_col()
                                        .child(self.render_cockpit_widget_panel(
                                            panel,
                                            WidgetBodyHeight::Slot,
                                            cx,
                                        )),
                                )
                            }),
                    )
                    .when(view.geometry.has_right_column, |row| {
                        let fills = view.geometry.right_widget_fills;
                        let body_height = if fills {
                            WidgetBodyHeight::Slot
                        } else {
                            WidgetBodyHeight::Content
                        };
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
                                                    .child(self.render_cockpit_widget_panel(
                                                        panel,
                                                        body_height,
                                                        cx,
                                                    )),
                                            )
                                        })
                                        .when_some(view.right_bottom, |col, panel| {
                                            col.child(
                                                div()
                                                    .when(fills, |slot| slot.flex_1())
                                                    .min_h_0()
                                                    .flex()
                                                    .flex_col()
                                                    .child(self.render_cockpit_widget_panel(
                                                        panel,
                                                        body_height,
                                                        cx,
                                                    )),
                                            )
                                        }),
                                ),
                        )
                    }),
            )
    }

    /// **RecordingConsent**: «Zustimmen» and a failure line, distinct from **TranscriptConsent**.
    fn render_recording_consent_strip(
        &self,
        consent: controller::RecordingConsentView,
        cx: &mut Context<Self>,
    ) -> impl IntoElement {
        let calls_surface = surface::calls_obsidian_surface();
        let champagne = surface_rgba(surface::ObsidianAccent::Champagne.color());
        let champagne_tint = surface_rgba(surface::ObsidianAccent::Tint.color());
        let champagne_border = surface_rgba(surface::ObsidianAccent::Border.color());
        h_flex()
            .id("cockpit-recording-consent")
            .flex_none()
            .items_center()
            .gap_2()
            .px_3()
            .py_2()
            .rounded_md()
            .bg(surface_rgba(calls_surface.side_panel_bg))
            .border_1()
            .border_color(surface_rgba(calls_surface.border_default))
            .when_some(consent.failure, |row, failure| {
                row.child(
                    div()
                        .id("cockpit-recording-consent-failure")
                        .flex_1()
                        .min_w_0()
                        .text_size(px(12.))
                        .text_color(champagne)
                        .child(failure),
                )
            })
            .child(
                div()
                    .spoken(
                        "cockpit-recording-consent-agree",
                        Role::Button,
                        consent.agree_label,
                    )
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
                        press_recording_consent(&mut this.hub);
                        cx.notify();
                    }))
                    .child(consent.agree_label),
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
                                .spoken(
                                    "cockpit-transcript-request-send",
                                    Role::Button,
                                    send_label.clone(),
                                )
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
                        .spoken("cockpit-transcript-ask-again", Role::Button, label.clone())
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
                                        .spoken(
                                            ("cockpit-transcript-spoken", index),
                                            Role::Button,
                                            spoken_label.clone(),
                                        )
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
        let recording_hint = self.hub.recording_hint();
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
                    .when_some(recording_hint, |row, hint| {
                        row.child(
                            div()
                                .id("call-header-recording")
                                .text_size(px(12.))
                                .text_color(champagne)
                                .child(hint),
                        )
                    })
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
                                .spoken("cockpit-transcript", Role::Button, control.label.clone())
                                .aria_toggled(control.running.into())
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
                                .spoken(
                                    "cockpit-transcript-whole-call",
                                    Role::Button,
                                    label.clone(),
                                )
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
                            .spoken("cockpit-people-toggle", Role::Button, people_tooltip)
                            .aria_expanded(people_open)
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
                            .spoken(
                                SharedString::from(format!(
                                    "cockpit-pill-{}",
                                    widget_element_tag(widget)
                                )),
                                Role::Button,
                                tooltip_label.clone(),
                            )
                            .aria_toggled(active.into())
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
                                let written = this.hub.toggle_cockpit_widget(widget);
                                this.show_write(written);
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
                            .spoken("cockpit-reset", Role::Button, reset_label)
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
            self.cockpit_ui.camera_strip_collapsed = false;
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
