use super::*;

impl XbabelHubView {
    pub(super) fn render_today_slot(
        &self,
        paints: &mut TodayPaints,
        cx: &mut Context<Self>,
    ) -> impl IntoElement + use<> {
        let today_surface = surface::today_obsidian_surface();
        let hero_surface = surface::today_hero_slot_surface();
        let panel_bg = surface_rgba(today_surface.card_bg);
        let elevated_bg = surface_rgba(today_surface.elevated_bg);
        let hover_bg = surface_rgba(surface::ObsidianElevation::Hover.color());
        let border_subtle = surface_rgba(surface::ObsidianBorder::Subtle.color());
        let border_default = surface_rgba(surface::ObsidianBorder::Default.color());
        let text_primary = surface_rgba(surface::ObsidianText::Primary.color());
        let text_secondary = surface_rgba(surface::ObsidianText::Secondary.color());
        let champagne_hover = surface_rgba(surface::ObsidianAccent::ChampagneHover.color());
        let live_bg = surface_rgba(hero_surface.live_bg);
        let live_border = surface_rgba(hero_surface.live_border);
        let live_dot = surface_rgba(hero_surface.live_dot);
        let muted_bg = surface_rgba(hero_surface.muted_bg);
        let danger_bg = surface_rgba(hero_surface.danger_bg);
        let danger_text = surface_rgba(hero_surface.danger_text);
        let body_size = px(f32::from(self.step_size(surface::ShellStep::Body)));
        let meta_size = px(f32::from(self.step_size(surface::ShellStep::Meta)));

        match self.hub.today_slot(paints.now) {
            controller::TodaySlot::Empty => h_flex()
                .id("today-slot")
                .w_full()
                .h(px(f32::from(hero_surface.empty_height_px)))
                .px(px(14.))
                .items_center()
                .gap(px(10.))
                .rounded_lg()
                .bg(surface_rgba(hero_surface.empty_bg))
                .border_1()
                .border_color(surface_rgba(hero_surface.empty_border))
                .child(
                    svg()
                        .path(surface::LucideIcon::Check.asset_path())
                        .size(px(15.))
                        .text_color(surface_rgba(hero_surface.empty_check_color)),
                )
                .child(
                    div()
                        .font_family("Inter")
                        .text_size(body_size)
                        .text_color(text_secondary)
                        .child(self.hub.today_nothing_to_join()),
                )
                .into_any_element(),
            controller::TodaySlot::Call {
                account_id,
                label,
                actions,
                stage_line,
                ..
            } => {
                let incoming = self.hub.incoming_call_banner();
                let is_muted = self.hub.is_call_muted();
                let answer_audio_id = account_id.clone();
                let answer_video_id = account_id.clone();
                let reject_id = account_id.clone();
                let mute_id = account_id.clone();
                let hangup_id = account_id.clone();
                let slot_label = incoming
                    .as_ref()
                    .map(|offer| offer.title.clone())
                    .unwrap_or(label);
                let answer_audio_label = incoming
                    .as_ref()
                    .map(|offer| offer.accept_audio_label)
                    .unwrap_or_else(|| self.hub.calls_accept_audio_label())
                    .to_string();
                let answer_video_label = incoming
                    .as_ref()
                    .map(|offer| offer.accept_video_label)
                    .unwrap_or_else(|| self.hub.calls_accept_video_label())
                    .to_string();
                let reject_label = self.hub.calls_reject_label().to_string();
                let mute_label = self.hub.call_mute_toggle_label().to_string();
                let hangup_label = self.hub.calls_hangup_label().to_string();
                let mut action_row = h_flex().items_center().gap(px(8.));
                if actions.answer {
                    let paint = paints.take();
                    let answer_audio_id = answer_audio_id.clone();
                    let fill = paint.fill.map(surface_rgba).unwrap_or(elevated_bg);
                    let ink = surface_rgba(paint.text);
                    action_row = action_row.child(
                        h_flex()
                            .spoken(
                                "today-call-answer-audio",
                                Role::Button,
                                answer_audio_label.clone(),
                            )
                            .items_center()
                            .gap(px(6.))
                            .px(px(12.))
                            .py(px(6.))
                            .rounded_md()
                            .bg(fill)
                            .text_color(ink)
                            .text_size(meta_size)
                            .font_weight(FontWeight::MEDIUM)
                            .cursor_pointer()
                            .hover(move |s| s.bg(hover_bg))
                            .on_click(cx.listener(move |this, _, _, cx| {
                                cx.stop_propagation();
                                let _ = this.hub.answer_call_with_media(
                                    &answer_audio_id,
                                    xbabel_core::CallStartMedia::Audio,
                                );
                                cx.notify();
                            }))
                            .child(
                                svg()
                                    .path(surface::LucideIcon::Phone.asset_path())
                                    .size(px(13.))
                                    .text_color(ink),
                            )
                            .child(div().child(answer_audio_label)),
                    );
                    let _video_paint = paints.take();
                    let answer_video_id = answer_video_id.clone();
                    action_row = action_row.child(
                        h_flex()
                            .spoken(
                                "today-call-answer-video",
                                Role::Button,
                                answer_video_label.clone(),
                            )
                            .items_center()
                            .gap(px(6.))
                            .px(px(10.))
                            .py(px(6.))
                            .rounded_md()
                            .bg(elevated_bg)
                            .border_1()
                            .border_color(border_default)
                            .text_color(text_primary)
                            .text_size(meta_size)
                            .font_weight(FontWeight::MEDIUM)
                            .cursor_pointer()
                            .hover(move |s| s.bg(hover_bg))
                            .on_click(cx.listener(move |this, _, _, cx| {
                                cx.stop_propagation();
                                let _ = this.hub.answer_call_with_media(
                                    &answer_video_id,
                                    xbabel_core::CallStartMedia::Video,
                                );
                                cx.notify();
                            }))
                            .child(
                                svg()
                                    .path(surface::LucideIcon::Video.asset_path())
                                    .size(px(13.))
                                    .text_color(text_primary),
                            )
                            .child(div().child(answer_video_label)),
                    );
                }
                if actions.reject {
                    let _paint = paints.take();
                    let reject_id = reject_id.clone();
                    action_row = action_row.child(
                        h_flex()
                            .spoken("today-call-reject", Role::Button, reject_label.clone())
                            .items_center()
                            .gap(px(6.))
                            .px(px(10.))
                            .py(px(6.))
                            .rounded_md()
                            .bg(danger_bg)
                            .text_color(danger_text)
                            .text_size(meta_size)
                            .font_weight(FontWeight::MEDIUM)
                            .cursor_pointer()
                            .hover(move |s| s.bg(hover_bg))
                            .on_click(cx.listener(move |this, _, _, cx| {
                                cx.stop_propagation();
                                let _ = this.hub.reject_call(&reject_id);
                                cx.notify();
                            }))
                            .child(
                                svg()
                                    .path(surface::LucideIcon::PhoneOff.asset_path())
                                    .size(px(13.))
                                    .text_color(danger_text),
                            )
                            .child(div().child(reject_label)),
                    );
                }
                if actions.mute {
                    let _paint = paints.take();
                    let mute_id = mute_id.clone();
                    let mic_icon = if is_muted {
                        surface::LucideIcon::MicOff
                    } else {
                        surface::LucideIcon::Mic
                    };
                    let mute_btn_bg = if is_muted { muted_bg } else { elevated_bg };
                    let mute_btn_text = if is_muted { danger_text } else { text_primary };
                    action_row = action_row.child(
                        h_flex()
                            .spoken("today-call-mute", Role::Button, mute_label.clone())
                            .items_center()
                            .gap(px(6.))
                            .px(px(10.))
                            .py(px(6.))
                            .rounded_md()
                            .bg(mute_btn_bg)
                            .border_1()
                            .border_color(border_default)
                            .text_color(mute_btn_text)
                            .text_size(meta_size)
                            .font_weight(FontWeight::MEDIUM)
                            .cursor_pointer()
                            .hover(move |s| s.bg(hover_bg))
                            .on_click(cx.listener(move |this, _, _, cx| {
                                cx.stop_propagation();
                                let _ = this.hub.toggle_mute(&mute_id);
                                cx.notify();
                            }))
                            .child(
                                svg()
                                    .path(mic_icon.asset_path())
                                    .size(px(13.))
                                    .text_color(mute_btn_text),
                            )
                            .child(div().child(mute_label)),
                    );
                }
                if let Some(bar) = self.hub.compact_active_call_bar() {
                    let _paint = paints.take();
                    action_row = action_row.child(
                        h_flex()
                            .spoken(
                                "today-call-back-to-call",
                                Role::Button,
                                bar.back_to_call_label,
                            )
                            .items_center()
                            .gap(px(6.))
                            .px(px(10.))
                            .py(px(6.))
                            .rounded_md()
                            .bg(elevated_bg)
                            .border_1()
                            .border_color(border_default)
                            .text_color(text_primary)
                            .text_size(meta_size)
                            .font_weight(FontWeight::MEDIUM)
                            .cursor_pointer()
                            .hover(move |s| s.bg(hover_bg))
                            .on_click(cx.listener(|this, _, _, cx| {
                                cx.stop_propagation();
                                this.hub.return_to_active_call();
                                cx.notify();
                            }))
                            .child(
                                svg()
                                    .path(surface::LucideIcon::Phone.asset_path())
                                    .size(px(13.))
                                    .text_color(live_dot),
                            )
                            .child(div().child(bar.back_to_call_label)),
                    );
                }
                if actions.hangup {
                    let _paint = paints.take();
                    let hangup_id = hangup_id.clone();
                    action_row = action_row.child(
                        h_flex()
                            .spoken("today-call-hangup", Role::Button, hangup_label.clone())
                            .items_center()
                            .gap(px(6.))
                            .px(px(10.))
                            .py(px(6.))
                            .rounded_md()
                            .bg(danger_bg)
                            .text_color(danger_text)
                            .text_size(meta_size)
                            .font_weight(FontWeight::MEDIUM)
                            .cursor_pointer()
                            .hover(move |s| s.bg(hover_bg))
                            .on_click(cx.listener(move |this, _, _, cx| {
                                cx.stop_propagation();
                                let _ = this.hub.hangup_call(&hangup_id);
                                this.camera_picker_open = false;
                                this.share_picker_open = false;
                                this.audio_popover_open = false;
                                this.call_people_popover_open = false;
                                this.sync_call_pictures(cx);
                                cx.notify();
                            }))
                            .child(
                                svg()
                                    .path(surface::LucideIcon::PhoneOff.asset_path())
                                    .size(px(13.))
                                    .text_color(danger_text),
                            )
                            .child(div().child(hangup_label)),
                    );
                }
                let _leave_paint = stage_line.is_some().then(|| paints.take());
                v_flex()
                    .id("today-slot")
                    .w_full()
                    .px(px(16.))
                    .py(px(12.))
                    .rounded_lg()
                    .bg(live_bg)
                    .border_1()
                    .border_color(live_border)
                    .gap(px(10.))
                    .child(
                        h_flex()
                            .items_center()
                            .justify_between()
                            .gap_3()
                            .child(
                                h_flex()
                                    .items_center()
                                    .gap(px(5.))
                                    .px(px(8.))
                                    .py(px(2.))
                                    .rounded_full()
                                    .bg(live_bg)
                                    .border_1()
                                    .border_color(live_border)
                                    .min_w_0()
                                    .child(
                                        div().size(px(6.)).rounded_full().bg(live_dot).flex_none(),
                                    )
                                    .child(
                                        div()
                                            .font_family("Inter")
                                            .font_weight(FontWeight::SEMIBOLD)
                                            .text_size(body_size)
                                            .text_color(live_dot)
                                            .child(slot_label),
                                    ),
                            )
                            .child(action_row),
                    )
                    .when_some(stage_line, |slot, line: controller::TodayStageLine| {
                        slot.child(
                            h_flex()
                                .pt(px(8.))
                                .border_t_1()
                                .border_color(border_subtle)
                                .items_center()
                                .justify_between()
                                .gap_3()
                                .child(
                                    h_flex()
                                        .items_center()
                                        .gap(px(8.))
                                        .min_w_0()
                                        .child(
                                            h_flex()
                                                .items_center()
                                                .gap(px(4.))
                                                .px(px(7.))
                                                .py(px(2.))
                                                .rounded_full()
                                                .bg(panel_bg)
                                                .border_1()
                                                .border_color(border_subtle)
                                                .child(
                                                    svg()
                                                        .path(
                                                            surface::LucideIcon::Video.asset_path(),
                                                        )
                                                        .size(px(11.))
                                                        .text_color(text_secondary),
                                                )
                                                .child(
                                                    div()
                                                        .text_size(meta_size)
                                                        .text_color(text_secondary)
                                                        .child(line.platform_label),
                                                ),
                                        )
                                        .child(inter_line(
                                            surface::TypeStep::Meta,
                                            self.step_size(surface::ShellStep::Meta),
                                            format!("{} · {}", line.title, line.running),
                                        )),
                                )
                                .child(
                                    h_flex()
                                        .spoken(
                                            "today-slot-stage-leave",
                                            Role::Button,
                                            line.leave_label.clone(),
                                        )
                                        .items_center()
                                        .gap(px(6.))
                                        .px(px(10.))
                                        .py(px(5.))
                                        .rounded_md()
                                        .bg(danger_bg)
                                        .text_color(danger_text)
                                        .text_size(meta_size)
                                        .font_weight(FontWeight::MEDIUM)
                                        .cursor_pointer()
                                        .on_click(cx.listener(|this, _, _, cx| {
                                            cx.stop_propagation();
                                            this.leave_stage(cx);
                                            cx.notify();
                                        }))
                                        .child(
                                            svg()
                                                .path(surface::LucideIcon::PhoneOff.asset_path())
                                                .size(px(12.))
                                                .text_color(danger_text),
                                        )
                                        .child(div().child(line.leave_label)),
                                ),
                        )
                    })
                    .into_any_element()
            }
            controller::TodaySlot::Stage(line) => {
                let _leave_paint = paints.take();
                h_flex()
                    .id("today-slot")
                    .w_full()
                    .px(px(16.))
                    .py(px(14.))
                    .rounded_lg()
                    .bg(live_bg)
                    .border_1()
                    .border_color(live_border)
                    .items_center()
                    .justify_between()
                    .gap_3()
                    .child(
                        v_flex()
                            .gap(px(6.))
                            .min_w_0()
                            .child(
                                h_flex()
                                    .items_center()
                                    .gap(px(8.))
                                    .child(
                                        h_flex()
                                            .items_center()
                                            .gap(px(5.))
                                            .px(px(8.))
                                            .py(px(2.))
                                            .rounded_full()
                                            .bg(live_bg)
                                            .border_1()
                                            .border_color(live_border)
                                            .child(
                                                div()
                                                    .size(px(6.))
                                                    .rounded_full()
                                                    .bg(live_dot)
                                                    .flex_none(),
                                            )
                                            .child(
                                                div()
                                                    .text_size(meta_size)
                                                    .font_weight(FontWeight::MEDIUM)
                                                    .text_color(live_dot)
                                                    .child(line.running),
                                            ),
                                    )
                                    .child(
                                        h_flex()
                                            .items_center()
                                            .gap(px(4.))
                                            .px(px(8.))
                                            .py(px(2.))
                                            .rounded_full()
                                            .bg(panel_bg)
                                            .border_1()
                                            .border_color(border_subtle)
                                            .child(
                                                svg()
                                                    .path(surface::LucideIcon::Video.asset_path())
                                                    .size(px(11.))
                                                    .text_color(text_secondary),
                                            )
                                            .child(
                                                div()
                                                    .text_size(meta_size)
                                                    .text_color(text_secondary)
                                                    .child(line.platform_label),
                                            ),
                                    ),
                            )
                            .child(
                                div()
                                    .font_family("Inter")
                                    .font_weight(FontWeight::SEMIBOLD)
                                    .text_size(body_size)
                                    .text_color(text_primary)
                                    .child(line.title),
                            ),
                    )
                    .child(
                        h_flex()
                            .spoken("today-stage-leave", Role::Button, line.leave_label.clone())
                            .items_center()
                            .gap(px(6.))
                            .px(px(12.))
                            .py(px(7.))
                            .rounded_md()
                            .bg(danger_bg)
                            .text_color(danger_text)
                            .text_size(meta_size)
                            .font_weight(FontWeight::MEDIUM)
                            .cursor_pointer()
                            .on_click(cx.listener(|this, _, _, cx| {
                                cx.stop_propagation();
                                this.leave_stage(cx);
                                cx.notify();
                            }))
                            .child(
                                svg()
                                    .path(surface::LucideIcon::PhoneOff.asset_path())
                                    .size(px(13.))
                                    .text_color(danger_text),
                            )
                            .child(div().child(line.leave_label)),
                    )
                    .into_any_element()
            }
            controller::TodaySlot::Event {
                title,
                time_label,
                relative_time_label,
                is_running,
                platform_label,
                ..
            } => {
                let join_paint = paints.take();
                let join_bg = join_paint.fill.map(surface_rgba).unwrap_or(elevated_bg);
                let join_text = surface_rgba(join_paint.text);
                let join_is_filled = join_paint.fill.is_some();
                let badge_bg = surface_rgba(hero_surface.event_badge_bg);
                let badge_text = surface_rgba(hero_surface.event_badge_text);
                let event_border = surface_rgba(hero_surface.event_border);
                let slot_spoken = [
                    self.hub.calendar_join_now(),
                    title.as_str(),
                    time_label.as_str(),
                    relative_time_label.as_str(),
                ]
                .join(", ");
                h_flex()
                    .spoken("today-slot", Role::Button, slot_spoken)
                    .w_full()
                    .px(px(16.))
                    .py(px(14.))
                    .rounded_lg()
                    .bg(surface_rgba(hero_surface.event_bg))
                    .border_1()
                    .border_color(event_border)
                    .items_center()
                    .justify_between()
                    .gap_3()
                    .cursor_pointer()
                    .hover(move |s| s.bg(hover_bg))
                    .on_click(cx.listener(|this, _, _, cx| {
                        match this.hub.join_today_slot(Local::now()) {
                            Ok(()) => this.stage_status = None,
                            Err(err) => {
                                this.stage_status =
                                    Some(this.hub.settings_shown_message(&err.to_string()))
                            }
                        }
                        cx.notify();
                    }))
                    .child(
                        v_flex()
                            .gap(px(6.))
                            .min_w_0()
                            .child(
                                h_flex()
                                    .items_center()
                                    .gap(px(8.))
                                    .flex_wrap()
                                    .child(
                                        h_flex()
                                            .items_center()
                                            .gap(px(5.))
                                            .px(px(8.))
                                            .py(px(2.))
                                            .rounded_full()
                                            .bg(badge_bg)
                                            .border_1()
                                            .border_color(event_border)
                                            .when(is_running, |pill| {
                                                pill.child(
                                                    div()
                                                        .size(px(6.))
                                                        .rounded_full()
                                                        .bg(live_dot)
                                                        .flex_none(),
                                                )
                                            })
                                            .child(
                                                svg()
                                                    .path(surface::LucideIcon::Clock.asset_path())
                                                    .size(px(11.))
                                                    .text_color(badge_text),
                                            )
                                            .child(
                                                div()
                                                    .text_size(meta_size)
                                                    .font_weight(FontWeight::MEDIUM)
                                                    .text_color(badge_text)
                                                    .child(relative_time_label),
                                            ),
                                    )
                                    .child(
                                        div()
                                            .font_family(today_surface.time_font_family)
                                            .text_size(meta_size)
                                            .text_color(text_secondary)
                                            .child(time_label),
                                    )
                                    .when_some(platform_label, |row, platform| {
                                        row.child(
                                            h_flex()
                                                .items_center()
                                                .gap(px(4.))
                                                .px(px(8.))
                                                .py(px(2.))
                                                .rounded_full()
                                                .bg(panel_bg)
                                                .border_1()
                                                .border_color(border_subtle)
                                                .child(
                                                    svg()
                                                        .path(
                                                            surface::LucideIcon::Video.asset_path(),
                                                        )
                                                        .size(px(11.))
                                                        .text_color(text_secondary),
                                                )
                                                .child(
                                                    div()
                                                        .text_size(meta_size)
                                                        .text_color(text_secondary)
                                                        .child(platform),
                                                ),
                                        )
                                    }),
                            )
                            .child(
                                div()
                                    .font_family("Inter")
                                    .font_weight(FontWeight::SEMIBOLD)
                                    .text_size(body_size)
                                    .text_color(text_primary)
                                    .child(title),
                            ),
                    )
                    .child(
                        h_flex()
                            .spoken(
                                "today-slot-join",
                                Role::Button,
                                self.hub.calendar_join_now(),
                            )
                            .items_center()
                            .gap(px(6.))
                            .px(px(14.))
                            .py(px(8.))
                            .rounded_md()
                            .bg(join_bg)
                            .text_color(join_text)
                            .text_size(body_size)
                            .font_weight(FontWeight::SEMIBOLD)
                            .cursor_pointer()
                            .when(join_is_filled, |btn| {
                                btn.hover(move |s| s.bg(champagne_hover))
                            })
                            .on_click(cx.listener(|this, _, _, cx| {
                                cx.stop_propagation();
                                match this.hub.join_today_slot(Local::now()) {
                                    Ok(()) => this.stage_status = None,
                                    Err(err) => {
                                        this.stage_status =
                                            Some(this.hub.settings_shown_message(&err.to_string()))
                                    }
                                }
                                cx.notify();
                            }))
                            .child(
                                svg()
                                    .path(surface::LucideIcon::Video.asset_path())
                                    .size(px(14.))
                                    .text_color(join_text),
                            )
                            .child(div().child(self.hub.calendar_join_now())),
                    )
                    .into_any_element()
            }
        }
    }
    /// Local-day agenda under the slot.
    fn render_today_agenda(
        &self,
        paints: &mut TodayPaints,
        cx: &mut Context<Self>,
    ) -> impl IntoElement + use<> {
        let today_surface = surface::today_obsidian_surface();
        let agenda_surface = surface::today_agenda_surface();
        let agenda = self.hub.today_agenda(paints.now);
        if self.hub.selected_event().is_some() {
            return self.render_today_inspector(paints, cx).into_any_element();
        }
        let panel_bg = surface_rgba(agenda_surface.panel_bg);
        let panel_border = surface_rgba(agenda_surface.panel_border);
        let row_bg = surface_rgba(agenda_surface.row_bg);
        let row_hover_bg = surface_rgba(agenda_surface.row_hover_bg);
        let row_border = surface_rgba(agenda_surface.row_border);
        let now_bg = surface_rgba(agenda_surface.now_bg);
        let now_border = surface_rgba(agenda_surface.now_border);
        let now_badge_bg = surface_rgba(agenda_surface.now_badge_bg);
        let now_badge_text = surface_rgba(agenda_surface.now_badge_text);
        let text_primary = surface_rgba(surface::ObsidianText::Primary.color());
        let text_secondary = surface_rgba(surface::ObsidianText::Secondary.color());
        let text_muted = surface_rgba(surface::ObsidianText::Muted.color());
        let past_opacity = f32::from(agenda_surface.past_opacity_percent) / 100.0;
        let past_hover_opacity = f32::from(agenda_surface.past_hover_opacity_percent) / 100.0;
        let count_label = self.hub.today_agenda_count_label(agenda.len());
        let body_size = px(f32::from(self.step_size(surface::ShellStep::Body)));
        let meta_size = px(f32::from(self.step_size(surface::ShellStep::Meta)));

        let header = h_flex()
            .items_center()
            .justify_between()
            .gap_2()
            .child(
                h_flex()
                    .items_center()
                    .gap_2()
                    .child(
                        svg()
                            .path(surface::LucideIcon::Calendar.asset_path())
                            .size(px(14.))
                            .text_color(text_secondary),
                    )
                    .child(
                        div()
                            .font_family("Inter")
                            .font_weight(FontWeight::SEMIBOLD)
                            .text_size(body_size)
                            .text_color(text_primary)
                            .child(self.hub.today_agenda_heading()),
                    ),
            )
            .child(
                div()
                    .px(px(8.))
                    .py(px(2.))
                    .rounded_full()
                    .bg(row_bg)
                    .border_1()
                    .border_color(row_border)
                    .text_size(meta_size)
                    .text_color(text_secondary)
                    .child(count_label),
            );

        let body = if agenda.is_empty() {
            v_flex()
                .id("today-agenda-empty")
                .flex_1()
                .items_center()
                .justify_center()
                .gap_3()
                .py_8()
                .child(
                    div()
                        .size(px(44.))
                        .rounded_full()
                        .bg(row_bg)
                        .border_1()
                        .border_color(row_border)
                        .flex()
                        .items_center()
                        .justify_center()
                        .child(
                            svg()
                                .path(surface::LucideIcon::Calendar.asset_path())
                                .size(px(20.))
                                .text_color(text_muted),
                        ),
                )
                .child(inter_line(
                    surface::TypeStep::Meta,
                    self.step_size(surface::ShellStep::Meta),
                    self.hub.today_day_is_free(),
                ))
                .into_any_element()
        } else {
            let now_badge_label = self.hub.today_now_badge();
            h_flex()
                .id("today-agenda-film")
                .w_full()
                .gap_2()
                .overflow_x_scroll()
                .children(agenda.into_iter().enumerate().map(|(idx, row)| {
                    let event_id = row.event_id.clone();
                    let is_past = row.timing == controller::TodayEventTiming::Past;
                    let is_now = row.timing == controller::TodayEventTiming::Now;
                    let bg = if is_now { now_bg } else { row_bg };
                    let border = if is_now { now_border } else { row_border };
                    let bar = (!row.source_color_hex.is_empty()).then(|| {
                        surface::calendar_source_color(parse_hex_color(&row.source_color_hex))
                    });
                    v_flex()
                        .spoken(
                            ("today-agenda-row", idx),
                            Role::ListItem,
                            self.hub.today_agenda_spoken(&row),
                        )
                        .flex_none()
                        .w(px(180.))
                        .gap_2()
                        .p_3()
                        .rounded_md()
                        .bg(bg)
                        .border_1()
                        .border_color(border)
                        .cursor_pointer()
                        .when(is_past, |el| el.opacity(past_opacity))
                        .hover(move |s| {
                            let s = s.bg(row_hover_bg);
                            if is_past {
                                s.opacity(past_hover_opacity)
                            } else {
                                s
                            }
                        })
                        .on_click(cx.listener(move |this, _, _, cx| {
                            this.hub.select_event(&event_id);
                            cx.notify();
                        }))
                        .when_some(bar, |el, color| {
                            el.child(
                                div()
                                    .w_full()
                                    .h(px(f32::from(today_surface.agenda_bar_width_px)))
                                    .rounded_full()
                                    .bg(surface_rgba(color)),
                            )
                        })
                        .child(
                            div()
                                .font_family(today_surface.time_font_family)
                                .child(inter_line(
                                    surface::TypeStep::Meta,
                                    self.step_size(surface::ShellStep::Meta),
                                    row.time_label,
                                )),
                        )
                        .child(div().min_w_0().child(inter_line(
                            surface::TypeStep::Body,
                            self.step_size(surface::ShellStep::Body),
                            row.title,
                        )))
                        .when(is_now || row.platform_label.is_some(), |el| {
                            el.child(
                                h_flex()
                                    .items_center()
                                    .gap_2()
                                    .when(is_now, |pills| {
                                        pills.child(
                                            div()
                                                .px(px(8.))
                                                .py(px(2.))
                                                .rounded_full()
                                                .bg(now_badge_bg)
                                                .border_1()
                                                .border_color(now_border)
                                                .text_size(meta_size)
                                                .font_weight(FontWeight::SEMIBOLD)
                                                .text_color(now_badge_text)
                                                .child(now_badge_label),
                                        )
                                    })
                                    .when_some(row.platform_label, |pills, platform| {
                                        pills.child(
                                            h_flex()
                                                .items_center()
                                                .gap(px(4.))
                                                .px(px(8.))
                                                .py(px(2.))
                                                .rounded_full()
                                                .bg(panel_bg)
                                                .border_1()
                                                .border_color(row_border)
                                                .child(
                                                    svg()
                                                        .path(
                                                            surface::LucideIcon::Video.asset_path(),
                                                        )
                                                        .size(px(11.))
                                                        .text_color(text_secondary),
                                                )
                                                .child(
                                                    div()
                                                        .text_size(meta_size)
                                                        .text_color(text_secondary)
                                                        .child(platform),
                                                ),
                                        )
                                    }),
                            )
                        })
                }))
                .into_any_element()
        };

        v_flex()
            .flex_1()
            .min_h_0()
            .p_4()
            .gap_3()
            .rounded_lg()
            .bg(panel_bg)
            .border_1()
            .border_color(panel_border)
            .child(header)
            .child(body)
            .into_any_element()
    }

    fn render_today_header(&self, cx: &mut Context<Self>) -> impl IntoElement + use<> {
        let header = self.hub.today_header(Local::now());
        let mut page_header = surface::today_page_header();
        page_header.size_px = self.step_size(surface::ShellStep::Title);
        let body_size = px(f32::from(self.step_size(surface::ShellStep::Body)));
        let meta_size = px(f32::from(self.step_size(surface::ShellStep::Meta)));
        let panel_bg = surface_rgba(surface::ObsidianElevation::Panel.color());
        let border_subtle = surface_rgba(surface::ObsidianBorder::Subtle.color());
        let text_primary = surface_rgba(surface::ObsidianText::Primary.color());
        let text_secondary = surface_rgba(surface::ObsidianText::Secondary.color());
        let accent = surface_rgba(surface::ObsidianAccent::Champagne.color());
        let accent_tint = surface_rgba(surface::ObsidianAccent::Tint.color());
        let accent_border = surface_rgba(surface::ObsidianAccent::Border.color());
        let agenda_icon_color = if header.agenda_count > 0 {
            accent
        } else {
            text_secondary
        };
        let unread_icon_color = if header.unread_total > 0 {
            accent
        } else {
            text_secondary
        };
        let unread_text_color = if header.unread_total > 0 {
            text_primary
        } else {
            text_secondary
        };

        h_flex()
            .id("today-executive-header")
            .w_full()
            .items_center()
            .justify_between()
            .gap_4()
            .pb(px(16.))
            .border_b_1()
            .border_color(border_subtle)
            .child(
                v_flex()
                    .gap(px(2.))
                    .child(
                        div()
                            .font_family(page_header.family)
                            .font_weight(FontWeight(f32::from(page_header.weight)))
                            .text_size(px(f32::from(page_header.size_px)))
                            .text_color(surface_rgba(page_header.color))
                            .child(header.title),
                    )
                    .child(
                        div()
                            .font_family(page_header.family)
                            .text_size(body_size)
                            .text_color(text_secondary)
                            .child(header.date_label),
                    ),
            )
            .child(
                h_flex()
                    .items_center()
                    .gap(px(8.))
                    .child(
                        h_flex()
                            .items_center()
                            .gap(px(6.))
                            .px(px(10.))
                            .py(px(5.))
                            .rounded_full()
                            .bg(panel_bg)
                            .border_1()
                            .border_color(border_subtle)
                            .child(
                                svg()
                                    .path(surface::LucideIcon::Calendar.asset_path())
                                    .size(px(13.))
                                    .text_color(agenda_icon_color),
                            )
                            .child(
                                div()
                                    .text_size(meta_size)
                                    .text_color(text_secondary)
                                    .child(header.agenda_summary),
                            ),
                    )
                    .child(
                        h_flex()
                            .items_center()
                            .gap(px(6.))
                            .px(px(10.))
                            .py(px(5.))
                            .rounded_full()
                            .bg(panel_bg)
                            .border_1()
                            .border_color(border_subtle)
                            .child(
                                svg()
                                    .path(surface::LucideIcon::MessageSquare.asset_path())
                                    .size(px(13.))
                                    .text_color(unread_icon_color),
                            )
                            .child(
                                div()
                                    .text_size(meta_size)
                                    .text_color(unread_text_color)
                                    .child(header.unread_summary),
                            ),
                    )
                    .child(
                        div()
                            .spoken(
                                "today-header-new-event",
                                Role::Button,
                                header.new_event_label,
                            )
                            .flex()
                            .items_center()
                            .gap(px(6.))
                            .px(px(12.))
                            .py(px(6.))
                            .rounded_md()
                            .bg(accent_tint)
                            .border_1()
                            .border_color(accent_border)
                            .text_color(accent)
                            .text_size(meta_size)
                            .font_weight(FontWeight::MEDIUM)
                            .cursor_pointer()
                            .hover(move |s| s.bg(accent_border))
                            .on_click(cx.listener(|this, _, window, cx| {
                                this.hub.set_section(HubSection::Calendar);
                                this.open_new_event_editor(window, cx);
                                cx.notify();
                            }))
                            .child(
                                svg()
                                    .path(surface::LucideIcon::CalendarPlus.asset_path())
                                    .size(px(13.))
                                    .text_color(accent),
                            )
                            .child(div().child(header.new_event_label)),
                    ),
            )
    }

    pub(crate) fn render_today(
        &mut self,
        paints: &mut TodayPaints,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        if self.hub.today_companion_visible() {
            return h_flex()
                .id("today-focused-stream")
                .flex_1()
                .w_full()
                .h_full()
                .min_h_0()
                .min_w_0()
                .items_stretch()
                .child(self.render_today_companion(paints, cx))
                .child(self.render_chats(cx))
                .into_any_element();
        }
        let day_header = self.render_today_header(cx);
        let arrangement = surface::today_arrangement();
        let mut first_glance = v_flex().w_full().gap_3();
        for region in arrangement.first_glance {
            first_glance = first_glance.child(match region {
                surface::TodayRegion::Slot => self.render_today_slot(paints, cx).into_any_element(),
                surface::TodayRegion::Agenda => {
                    self.render_today_agenda(paints, cx).into_any_element()
                }
                surface::TodayRegion::Unread => {
                    self.render_today_unread(paints, cx).into_any_element()
                }
            });
        }
        div()
            .id("today-scroll")
            .flex_1()
            .h_full()
            .w_full()
            .min_h_0()
            .overflow_y_scroll()
            .child(
                h_flex()
                    .w_full()
                    .justify_center()
                    .px(px(24.))
                    .py(px(20.))
                    .child(
                        v_flex()
                            .w_full()
                            .max_w(surface::shell_geometry_px(
                                surface::today_content_measure_px(),
                            ))
                            .gap(px(20.))
                            .child(day_header)
                            .child(first_glance)
                            .children(self.render_today_drafts_preview(cx))
                            .child(self.render_today_quick_links(cx))
                            .child(self.render_today_news(cx)),
                    ),
            )
            .into_any_element()
    }
}
