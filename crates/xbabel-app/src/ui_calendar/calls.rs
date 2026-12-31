use super::*;

impl XbabelHubView {
    pub(crate) fn render_call_banner(&self, cx: &mut Context<Self>) -> impl IntoElement {
        let banner = self.hub.call_banner().cloned();
        let incoming = self.hub.incoming_call_banner();
        let compact_bar = self.hub.compact_active_call_bar();
        let actions = self.hub.call_actions();
        if let Some(banner) = banner {
            let account_id = banner.account_id.clone();
            let answer_audio_id = account_id.clone();
            let answer_video_id = account_id.clone();
            let reject_id = account_id.clone();
            let mute_id = account_id.clone();
            let hangup_id = account_id.clone();
            let name = self.hub.account_display_name(&account_id);
            let title = incoming
                .as_ref()
                .map(|offer| offer.title.clone())
                .unwrap_or_else(|| self.hub.call_banner_label(banner.state, &name));
            let accept_audio_label = incoming
                .as_ref()
                .map(|offer| offer.accept_audio_label)
                .unwrap_or_else(|| self.hub.calls_accept_audio_label());
            let accept_video_label = incoming
                .as_ref()
                .map(|offer| offer.accept_video_label)
                .unwrap_or_else(|| self.hub.calls_accept_video_label());
            let reject_label = self.hub.calls_reject_label();
            let mute_label = self.hub.call_mute_toggle_label();
            let hangup_label = self.hub.calls_hangup_label();
            let call_health = self.hub.call_health_indicator();
            let warning = surface::status(surface::StatusRole::Warning);
            let warn_banner = surface::status_banner_paint(surface::StatusRole::Warning);
            let paints = self.chats_and_calls_paints();
            let body = self.shell_face(surface::ShellPage::Calls, surface::ShellStep::Body);
            let meta = self.shell_face(surface::ShellPage::Calls, surface::ShellStep::Meta);
            h_flex()
                .spoken("call-banner", Role::Status, title.clone())
                .p_3()
                .rounded_md()
                .bg(surface_rgba(warn_banner.background))
                .border_1()
                .border_color(surface_rgba(warn_banner.border))
                .when_some(warning.button_background, |row, background| {
                    row.bg(surface_rgba(background))
                })
                .items_center()
                .justify_between()
                .gap_3()
                .child(
                    h_flex()
                        .items_center()
                        .gap_2()
                        .child(Self::shell_text(body, title))
                        .when_some(incoming.as_ref(), |row, offer| {
                            row.child(Self::shell_text(
                                meta,
                                format!("[{}]", offer.media_indicator_label),
                            ))
                        })
                        .when_some(call_health, |row, health| {
                            let color = ui_call_cockpit::call_health_status_role(health.level)
                                .map(|role| surface_rgba(surface::status(role).color));
                            row.child(
                                div()
                                    .id("call-banner-health-badge")
                                    .px_2()
                                    .py_0p5()
                                    .rounded_sm()
                                    .bg(surface_rgba(surface::ObsidianElevation::Panel.color()))
                                    .border_1()
                                    .border_color(color.unwrap_or_else(|| {
                                        surface_rgba(surface::ObsidianBorder::Default.color())
                                    }))
                                    .text_xs()
                                    .text_color(color.unwrap_or_else(|| {
                                        surface_rgba(surface::ObsidianText::Primary.color())
                                    }))
                                    .child(health.summary),
                            )
                        }),
                )
                .child(
                    h_flex()
                        .gap_2()
                        .when_some(compact_bar.as_ref(), |row, bar| {
                            row.child(Self::shell_action(
                                "call-back-to-call",
                                bar.back_to_call_label,
                                surface::ShellAction::Back,
                                &paints,
                                |this, _, cx| {
                                    this.hub.return_to_active_call();
                                    cx.notify();
                                },
                                cx,
                            ))
                        })
                        .when(actions.answer, |row| {
                            row.child(Self::shell_action(
                                "call-answer-audio",
                                accept_audio_label,
                                surface::ShellAction::Answer,
                                &paints,
                                move |this, _, cx| {
                                    let _ = this.hub.answer_call_with_media(
                                        &answer_audio_id,
                                        xbabel_core::CallStartMedia::Audio,
                                    );
                                    cx.notify();
                                },
                                cx,
                            ))
                            .child(Self::shell_action(
                                "call-answer-video",
                                accept_video_label,
                                surface::ShellAction::PlaceCall,
                                &paints,
                                move |this, _, cx| {
                                    let _ = this.hub.answer_call_with_media(
                                        &answer_video_id,
                                        xbabel_core::CallStartMedia::Video,
                                    );
                                    cx.notify();
                                },
                                cx,
                            ))
                        })
                        .when(actions.reject, |row| {
                            row.child(Self::shell_action(
                                "call-reject",
                                reject_label,
                                surface::ShellAction::Reject,
                                &paints,
                                move |this, _, cx| {
                                    let _ = this.hub.reject_call(&reject_id);
                                    cx.notify();
                                },
                                cx,
                            ))
                        })
                        .when(actions.mute, |row| {
                            row.child(Self::shell_action(
                                "call-mute",
                                mute_label,
                                surface::ShellAction::Mute,
                                &paints,
                                move |this, _, cx| {
                                    let _ = this.hub.toggle_mute(&mute_id);
                                    cx.notify();
                                },
                                cx,
                            ))
                        })
                        .when(actions.hangup, |row| {
                            row.child(Self::shell_action(
                                "call-hangup",
                                hangup_label,
                                surface::ShellAction::Hangup,
                                &paints,
                                move |this, _, cx| {
                                    let _ = this.hub.hangup_call(&hangup_id);
                                    this.camera_picker_open = false;
                                    this.share_picker_open = false;
                                    this.audio_popover_open = false;
                                    this.call_people_popover_open = false;
                                    this.sync_call_pictures(cx);
                                    cx.notify();
                                },
                                cx,
                            ))
                        }),
                )
                .into_any_element()
        } else {
            div().into_any_element()
        }
    }

    pub(crate) fn render_calls(&mut self, cx: &mut Context<Self>) -> impl IntoElement {
        let active_call = self.hub.active_call_account().cloned();
        let arrangement = surface::calls_idle_arrangement();
        let calls_surface = surface::calls_obsidian_surface();
        let paints = self.chats_and_calls_paints();
        let meta = self.shell_face(surface::ShellPage::Calls, surface::ShellStep::Meta);
        let error = surface::status(surface::StatusRole::Error);
        let text_primary = surface_rgba(surface::ObsidianText::Primary.color());
        let text_muted = surface_rgba(surface::ObsidianText::Muted.color());
        let border_subtle = surface_rgba(calls_surface.border_subtle);
        let border_default = surface_rgba(calls_surface.border_default);

        v_flex()
            .flex_1()
            .h_full()
            .min_h_0()
            .min_w_0()
            .children(self.hub.shown_status_error().map(|sentence| {
                div()
                    .px(px(20.))
                    .pt(px(10.))
                    .text_xs()
                    .text_color(surface_rgba(error.color))
                    .child(sentence)
            }))
            .child(if let Some(prompt) = self.hub.jitsi_join_prompt() {
                // A native Jitsi join waits for its password or its host.
                self.render_jitsi_join_wait(prompt, cx).into_any_element()
            } else if let Some(wait) = self.render_org_lobby_wait(cx) {
                // This **Account** waits in a Teams Org **Lobby**.
                wait.into_any_element()
            } else if let Some(account_id) = active_call {
                self.render_call_cockpit(account_id, cx).into_any_element()
            } else {
                let stage_box = v_flex()
                    .flex_1()
                    .w_full()
                    .min_h(px(320.))
                    .rounded(px(10.))
                    .bg(surface_rgba(calls_surface.stage_bg))
                    .border_1()
                    .border_color(border_default)
                    .items_center()
                    .justify_center()
                    .gap(px(14.))
                    .child(
                        div()
                            .size(px(56.))
                            .rounded_full()
                            .bg(surface_rgba(calls_surface.card_bg))
                            .border_1()
                            .border_color(border_default)
                            .flex()
                            .items_center()
                            .justify_center()
                            .child(
                                svg()
                                    .path(surface::LucideIcon::Phone.asset_path())
                                    .size(px(22.))
                                    .text_color(surface_rgba(
                                        surface::ObsidianAccent::Champagne.color(),
                                    )),
                            ),
                    )
                    .child(
                        div()
                            .text_size(px(15.))
                            .font_weight(FontWeight::SEMIBOLD)
                            .text_color(text_primary)
                            .child(self.hub.calls_empty_label()),
                    )
                    .child(
                        h_flex()
                            .mt(px(8.))
                            .px(px(12.))
                            .py(px(6.))
                            .gap(px(10.))
                            .rounded_full()
                            .bg(surface_rgba(calls_surface.floating_dock_bg))
                            .border_1()
                            .border_color(border_default)
                            .items_center()
                            .child(
                                svg()
                                    .path(surface::LucideIcon::Mic.asset_path())
                                    .size(px(15.))
                                    .text_color(text_muted),
                            )
                            .child(
                                svg()
                                    .path(surface::LucideIcon::Video.asset_path())
                                    .size(px(15.))
                                    .text_color(text_muted),
                            ),
                    );

                h_flex()
                    .flex_1()
                    .h_full()
                    .min_h_0()
                    .w_full()
                    .items_stretch()
                    .child(
                        v_flex()
                            .flex_1()
                            .h_full()
                            .min_h_0()
                            .min_w_0()
                            .p(px(24.))
                            .gap(px(16.))
                            .child(
                                h_flex().items_center().justify_between().child(
                                    div()
                                        .text_size(px(15.))
                                        .font_weight(FontWeight::SEMIBOLD)
                                        .text_color(text_primary)
                                        .child(self.hub.section_heading()),
                                ),
                            )
                            .child(stage_box),
                    )
                    .child(
                        v_flex()
                            .id("calls-right-panel")
                            .w(surface::shell_geometry_px(arrangement.side_width_px))
                            .flex_none()
                            .h_full()
                            .min_h_0()
                            .overflow_y_scroll()
                            .p(px(16.))
                            .gap(px(16.))
                            .bg(surface_rgba(calls_surface.side_panel_bg))
                            .border_l_1()
                            .border_color(border_subtle)
                            .child(self.render_session_starts("call-session", cx))
                            .children(self.render_call_report_card(cx))
                            .child(self.render_call_card(meta, &paints, cx))
                            .child(self.render_join_meeting_card(cx))
                            .children(self.render_speed_dial_card(meta, &paints, cx))
                            .child(self.render_call_history(meta, cx)),
                    )
                    .into_any_element()
            })
    }

    /// Session-only **CallReport** after a Teams Org **Call** that collected samples.
    fn render_call_report_card(&self, cx: &mut Context<Self>) -> Option<impl IntoElement> {
        let view = self.hub.call_report_view()?;
        let close_label = view.close_label;
        Some(
            self.calls_side_card(
                "call-report-card",
                view.title,
                Some(
                    div()
                        .spoken("call-report-close", Role::Button, close_label)
                        .cursor_pointer()
                        .on_click(cx.listener(|this, _, _, cx| {
                            this.hub.close_call_report();
                            cx.notify();
                        }))
                        .child(close_label)
                        .into_any_element(),
                ),
            )
            .child(format!("{}: {}", view.codec_label, view.codec))
            .child(format!("{}: {}", view.bitrate_label, view.bitrate))
            .child(format!("{}: {}", view.loss_label, view.loss))
            .child(format!("{}: {}", view.dropouts_label, view.dropouts)),
        )
    }

    /// One side card of idle Calls: a title, an optional icon button, then the body.
    fn calls_side_card(
        &self,
        id: &'static str,
        title: &'static str,
        action: Option<AnyElement>,
    ) -> gpui::Stateful<gpui::Div> {
        let calls_surface = surface::calls_obsidian_surface();
        v_flex()
            .id(id)
            .p(px(12.))
            .gap(px(8.))
            .rounded(px(8.))
            .bg(surface_rgba(calls_surface.card_bg))
            .border_1()
            .border_color(surface_rgba(calls_surface.border_subtle))
            .child(
                h_flex()
                    .items_center()
                    .justify_between()
                    .gap_2()
                    .child(
                        div()
                            .text_size(px(13.))
                            .font_weight(FontWeight::SEMIBOLD)
                            .text_color(surface_rgba(surface::ObsidianText::Primary.color()))
                            .child(title),
                    )
                    .children(action),
            )
    }

    /// «Anrufen» / «Call»: one field for a **Person**, a number, or an email, and `Phone`.
    fn render_call_card(
        &self,
        meta: surface::TypeFace,
        paints: &[surface::ShellActionPaint],
        cx: &mut Context<Self>,
    ) -> impl IntoElement {
        let [title, _, _] = self.hub.calls_side_card_titles();
        let place = self.obsidian_icon_button(
            "call-field-place",
            surface::LucideIcon::Phone,
            self.hub.dial_place_label(),
            |this, _, _| {
                let _ = this.hub.place_from_call_field();
            },
            cx,
        );
        let sentence = self.hub.dial_field_sentence();
        let choice = self.hub.dial_account_choice();
        let sip_preview = self.hub.sip_preview_note();
        self.calls_side_card("calls-call-card", title, Some(place))
            .child(self.render_compact_directory_search("call-idle", meta, paints, cx))
            .when_some(sip_preview, |card, note| {
                card.child(Self::shell_text(meta, note))
            })
            .when_some(sentence, |card, sentence| {
                card.child(Self::shell_text(meta, sentence))
            })
            .when(!choice.is_empty(), |card| {
                card.child(h_flex().gap_1().flex_wrap().children(
                    choice.into_iter().enumerate().map(|(idx, account_id)| {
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
                    }),
                ))
            })
    }

    /// «Meeting beitreten» / «Join meeting»: the link field and `LogIn`.
    fn render_join_meeting_card(&self, cx: &mut Context<Self>) -> impl IntoElement {
        let [_, title, _] = self.hub.calls_side_card_titles();
        let link_input = self.meeting_link_input.clone();
        let join = self.obsidian_icon_button(
            "meeting-link-join",
            surface::LucideIcon::LogIn,
            self.hub.meeting_link_join_label(),
            move |this, window, cx| {
                let sound = controller::MeetingSound::Computer;
                this.join_pasted_meeting_link(&link_input, sound, window, cx);
            },
            cx,
        );
        let link_input = self.meeting_link_input.clone();
        let with_room_sound = self.hub.meeting_link_offers_room_sound().then(|| {
            Self::pill_button(
                "meeting-link-room-sound",
                self.hub.call_join_with_room_sound_label(),
                false,
                move |this, window, cx| {
                    let sound = controller::MeetingSound::Room;
                    this.join_pasted_meeting_link(&link_input, sound, window, cx);
                },
                cx,
            )
        });
        self.calls_side_card("calls-join-meeting-card", title, Some(join))
            .child(Input::new(&self.meeting_link_input))
            .children(with_room_sound)
    }

    /// «Kurzwahl» / «Speed dial»: the stored entries, and saving what the call field holds.
    /// Without either the card stays away.
    fn render_speed_dial_card(
        &self,
        meta: surface::TypeFace,
        paints: &[surface::ShellActionPaint],
        cx: &mut Context<Self>,
    ) -> Option<AnyElement> {
        let [_, _, title] = self.hub.calls_side_card_titles();
        let target = self.hub.people_search().shared_text().trim().to_string();
        let offers = self.hub.dial_account_offers(&target);
        let speed_dials = self.hub.speed_dials();
        if offers.is_empty() && speed_dials.is_empty() {
            return None;
        }
        let muted = surface_rgba(surface::ObsidianText::Muted.color());
        let card = self
            .calls_side_card("calls-speed-dial-card", title, None)
            .children(speed_dials.into_iter().enumerate().map(|(idx, row)| {
                let id = row.id.clone();
                h_flex()
                    .id(("speed-dial", idx))
                    .items_center()
                    .justify_between()
                    .gap_2()
                    .child(
                        v_flex()
                            .min_w_0()
                            .child(Self::shell_text(meta, row.label))
                            .child(div().text_xs().text_color(muted).child(row.account_badge)),
                    )
                    .child(self.obsidian_icon_button(
                        ("speed-dial-place", idx),
                        surface::LucideIcon::Phone,
                        self.hub.dial_place_label(),
                        move |this, _, _| {
                            let _ = this.hub.place_speed_dial(&id);
                        },
                        cx,
                    ))
            }))
            .when(!offers.is_empty(), |card| {
                card.child(h_flex().gap_1().flex_wrap().children(
                    offers.into_iter().enumerate().map(|(idx, account_id)| {
                        let label = format!(
                            "{} · {}",
                            self.hub.dial_save_speed_dial_label(),
                            self.hub.account_display_name(&account_id)
                        );
                        let target = target.clone();
                        Self::shell_action(
                            ("dial-save", idx),
                            label,
                            surface::ShellAction::Refresh,
                            paints,
                            move |this, _, _cx| {
                                let written = this.hub.save_speed_dial(&target, &account_id);
                                this.show_write(written);
                            },
                            cx,
                        )
                    }),
                ))
            });
        Some(card.into_any_element())
    }

    /// History filters, then each past **Call** as a row card: avatar, date, direction icon,
    /// duration, and the **Provider** micro-icon.
    fn render_call_history(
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
        let calls_surface = surface::calls_obsidian_surface();
        v_flex()
            .flex_1()
            .min_h_0()
            .gap_2()
            .child(
                h_flex()
                    .gap_1()
                    .children(filters.into_iter().enumerate().map(|(idx, filter)| {
                        let active = filter == selected;
                        div()
                            .spoken(("call-history-filter", idx), Role::Button, labels[idx])
                            .aria_selected(active)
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
                            .child(Self::shell_text(meta, labels[idx]))
                    })),
            )
            .child(if rows.is_empty() {
                v_flex()
                    .flex_1()
                    .min_h_0()
                    .justify_center()
                    .child(Self::shell_text(meta, self.hub.calls_empty_label()))
                    .into_any_element()
            } else {
                let mut list = v_flex()
                    .id("call-history-scroll")
                    .flex_1()
                    .min_h_0()
                    .overflow_y_scroll()
                    .gap_1();
                for (idx, row) in rows.into_iter().enumerate() {
                    let trailing = Self::call_history_trailing(
                        idx,
                        row.direction_icon,
                        row.direction_label.into(),
                        row.duration,
                        row.provider_micro_icon,
                    );
                    list = list.child(self.obsidian_row_card(
                        crate::ui_calendar::RowCard {
                            id: ("call-history-row", idx).into(),
                            image: None,
                            initials: crate::surface::monogram(&row.counterpart),
                            shape: surface::AvatarShape::Circle,
                            name: row.counterpart.into(),
                            secondary: Some(row.time.into()),
                            spoken: None,
                            place: None,
                            active: false,
                            trailing: Some(trailing),
                            on_click: None,
                        },
                        cx,
                    ));
                }
                list.into_any_element()
            })
    }

    /// Right side of a history row: direction icon (label as tooltip), duration, **Provider**.
    fn call_history_trailing(
        idx: usize,
        direction_icon: surface::LucideIcon,
        tooltip: SharedString,
        duration: String,
        micro: surface::ProviderMicroIcon,
    ) -> AnyElement {
        let calls_surface = surface::calls_obsidian_surface();
        let icon_color = if direction_icon == surface::LucideIcon::PhoneMissed {
            surface::status(surface::StatusRole::Error).color
        } else {
            surface::ObsidianText::Secondary.color()
        };
        h_flex()
            .flex_none()
            .items_center()
            .gap(px(8.))
            .child(
                div()
                    .id(("call-history-direction", idx))
                    .tooltip(move |window, cx| {
                        gpui_kit::component::tooltip::Tooltip::new(tooltip.clone())
                            .build(window, cx)
                    })
                    .child(
                        svg()
                            .path(direction_icon.asset_path())
                            .size(px(14.))
                            .text_color(surface_rgba(icon_color)),
                    ),
            )
            .child(
                div()
                    .font_family(calls_surface.timer_font_family)
                    .text_xs()
                    .text_color(surface_rgba(surface::ObsidianText::Secondary.color()))
                    .child(duration),
            )
            .child(
                div()
                    .size(surface::shell_geometry_px(micro.size_px))
                    .flex_none()
                    .rounded(px(4.))
                    .bg(surface_rgba(surface::ObsidianElevation::Panel.color()))
                    .border_1()
                    .border_color(surface_rgba(calls_surface.border_subtle))
                    .flex()
                    .items_center()
                    .justify_center()
                    .text_size(px(8.5))
                    .font_weight(FontWeight::BOLD)
                    .text_color(surface_rgba(micro.accent))
                    .child(micro.code),
            )
            .into_any_element()
    }
}
