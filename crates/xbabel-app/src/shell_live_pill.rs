//! The live pill of the title bar: the next meeting, or the running **Call**.

use super::*;

impl XbabelHubView {
    pub(crate) fn render_topbar_live_pill(&self, cx: &mut Context<Self>) -> Option<AnyElement> {
        let pill = self.hub.topbar_live_pill(Local::now())?;
        let text_primary = surface_rgba(surface::ObsidianText::Primary.color());
        let text_secondary = surface_rgba(surface::ObsidianText::Secondary.color());
        let panel_bg = surface_rgba(surface::ObsidianElevation::Panel.color());
        let border_default = surface_rgba(surface::ObsidianBorder::Default.color());
        let accent = surface_rgba(surface::ObsidianAccent::Champagne.color());
        let accent_tint = surface_rgba(surface::ObsidianAccent::Tint.color());
        let accent_border = surface_rgba(surface::ObsidianAccent::Border.color());
        let on_accent = surface_rgba(surface::ObsidianAccent::OnChampagne.color());
        let online = surface_rgba(surface::PresenceStatusRole::Online.color());
        let busy = surface_rgba(surface::PresenceStatusRole::Busy.color());
        let live_style = surface::topbar_live_pill_surface();
        let active_bg = surface_rgba(live_style.active_bg);
        let active_border = surface_rgba(live_style.active_border);
        let muted_bg = surface_rgba(live_style.muted_bg);
        let danger_bg = surface_rgba(live_style.danger_bg);
        let danger_text = surface_rgba(live_style.danger_text);
        let hover_wash = surface_rgba(live_style.hover_wash);

        let render_active_pill = |title: String,
                                  elapsed_label: String,
                                  muted: bool,
                                  mute_id: &'static str,
                                  mute_label: &'static str,
                                  leave_id: &'static str,
                                  leave_label: &'static str,
                                  jump: Option<(&'static str, &'static str)>,
                                  on_mute: Box<dyn Fn(&mut controller::HubController)>,
                                  on_leave: Box<dyn Fn(&mut controller::HubController)>,
                                  cx: &mut Context<Self>| {
            let label_block = h_flex()
                .gap(px(6.))
                .items_center()
                .child(
                    div()
                        .max_w(px(140.))
                        .overflow_hidden()
                        .whitespace_nowrap()
                        .text_size(px(12.))
                        .font_weight(FontWeight::MEDIUM)
                        .text_color(text_primary)
                        .child(title),
                )
                .child(
                    div()
                        .font_family("JetBrains Mono")
                        .text_size(px(11.5))
                        .text_color(online)
                        .child(elapsed_label),
                );
            let title_el = if let Some((jump_id, jump_label)) = jump {
                label_block
                    .spoken(jump_id, Role::Button, jump_label)
                    .cursor_pointer()
                    .tooltip(move |window, cx| {
                        gpui_kit::component::tooltip::Tooltip::new(jump_label).build(window, cx)
                    })
                    .on_click(cx.listener(|this, _, _, cx| {
                        this.hub.return_to_active_call();
                        cx.notify();
                    }))
                    .into_any_element()
            } else {
                label_block.into_any_element()
            };

            h_flex()
                .id("topbar-live-pill")
                .h(px(30.))
                .pl(px(10.))
                .pr(px(4.))
                .gap(px(6.))
                .items_center()
                .rounded_full()
                .bg(active_bg)
                .border_1()
                .border_color(active_border)
                .child(div().size(px(7.)).rounded_full().bg(online).flex_none())
                .child(title_el)
                .child(
                    div()
                        .spoken(mute_id, Role::Button, mute_label)
                        .aria_toggled((!muted).into())
                        .size(px(24.))
                        .rounded_full()
                        .flex()
                        .items_center()
                        .justify_center()
                        .cursor_pointer()
                        .when(muted, |el| el.bg(muted_bg).text_color(busy))
                        .when(!muted, |el| {
                            el.text_color(text_secondary)
                                .hover(move |s| s.bg(hover_wash).text_color(text_primary))
                        })
                        .tooltip(move |window, cx| {
                            gpui_kit::component::tooltip::Tooltip::new(mute_label).build(window, cx)
                        })
                        .on_click(cx.listener(move |this, _, _, cx| {
                            on_mute(&mut this.hub);
                            cx.notify();
                        }))
                        .child(
                            svg()
                                .path(surface::LucideIcon::Mic.asset_path())
                                .size(px(13.)),
                        ),
                )
                .child(
                    div()
                        .spoken(leave_id, Role::Button, leave_label)
                        .h(px(22.))
                        .px(px(8.))
                        .rounded_full()
                        .flex()
                        .items_center()
                        .bg(danger_bg)
                        .text_color(danger_text)
                        .text_size(px(11.))
                        .font_weight(FontWeight::MEDIUM)
                        .hover(move |s| s.bg(busy).text_color(text_primary))
                        .cursor_pointer()
                        .on_click(cx.listener(move |this, _, _, cx| {
                            on_leave(&mut this.hub);
                            cx.notify();
                        }))
                        .child(leave_label),
                )
                .into_any_element()
        };

        let el = match pill {
            TopbarLivePill::UpcomingMeeting {
                event_id,
                title,
                countdown_label,
                join_label,
            } => h_flex()
                .id("topbar-live-pill")
                .h(px(30.))
                .pl(px(10.))
                .pr(px(4.))
                .gap(px(8.))
                .items_center()
                .rounded_full()
                .bg(panel_bg)
                .border_1()
                .border_color(border_default)
                .child(div().size(px(7.)).rounded_full().bg(accent).flex_none())
                .child(
                    div()
                        .max_w(px(160.))
                        .overflow_hidden()
                        .whitespace_nowrap()
                        .text_size(px(12.))
                        .font_weight(FontWeight::MEDIUM)
                        .text_color(text_primary)
                        .child(title),
                )
                .child(
                    div()
                        .font_family("JetBrains Mono")
                        .text_size(px(11.5))
                        .text_color(text_secondary)
                        .child(countdown_label),
                )
                .child(
                    div()
                        .spoken("topbar-pill-join", Role::Button, join_label)
                        .h(px(22.))
                        .px(px(9.))
                        .rounded_full()
                        .flex()
                        .items_center()
                        .bg(accent_tint)
                        .border_1()
                        .border_color(accent_border)
                        .text_size(px(11.5))
                        .font_weight(FontWeight::MEDIUM)
                        .text_color(accent)
                        .hover(move |s| s.bg(accent).text_color(on_accent))
                        .cursor_pointer()
                        .on_click(cx.listener(move |this, _, _, cx| {
                            this.join_topbar_meeting(&event_id, cx)
                        }))
                        .child(join_label),
                )
                .into_any_element(),
            TopbarLivePill::ActiveCall {
                account_id,
                title,
                elapsed_label,
                muted,
                mute_label,
                hangup_label,
                jump_label,
            } => {
                let mute_account = account_id.clone();
                let hangup_account = account_id;
                render_active_pill(
                    title,
                    elapsed_label,
                    muted,
                    "topbar-pill-mute",
                    mute_label,
                    "topbar-pill-hangup",
                    hangup_label,
                    Some(("topbar-pill-jump-calls", jump_label)),
                    Box::new(move |hub| {
                        let _ = hub.toggle_mute(&mute_account);
                    }),
                    Box::new(move |hub| {
                        let _ = hub.hangup_call(&hangup_account);
                    }),
                    cx,
                )
            }
            TopbarLivePill::ActiveStage {
                title,
                elapsed_label,
                muted,
                mute_label,
                leave_label,
            } => render_active_pill(
                title,
                elapsed_label,
                muted,
                "topbar-pill-stage-mute",
                mute_label,
                "topbar-pill-stage-leave",
                leave_label,
                None,
                Box::new(|hub| {
                    let _ = hub.toggle_stage_mute();
                }),
                Box::new(|hub| {
                    let _ = hub.leave_stage();
                }),
                cx,
            ),
        };
        Some(el)
    }
}
