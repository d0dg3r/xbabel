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
            .children(self.hub.shown_status_error().map(|err| {
                div()
                    .px(px(20.))
                    .pt(px(10.))
                    .text_xs()
                    .text_color(surface_rgba(error.color))
                    .child(self.hub.settings_shown_message(err))
            }))
            .child(if let Some(prompt) = self.hub.jitsi_join_prompt() {
                // A native Jitsi join waits for its password or its host.
                self.render_jitsi_join_wait(prompt, cx).into_any_element()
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
                            .child(self.render_compact_directory_search(
                                "call-idle",
                                meta,
                                &paints,
                                cx,
                            ))
                            .child(self.render_dial_and_speed_dials(meta, &paints, cx))
                            .child(self.render_call_history(meta, cx)),
                    )
                    .into_any_element()
            })
    }
}
