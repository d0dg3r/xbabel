//! The **MeetingTimer** on the media stage: the time left for everybody, and the minutes to
//! choose from or «Timer abbrechen» for those who may change it. The text comes from the **Hub**.

use super::*;

/// Unix time in milliseconds.
fn now_ms() -> i64 {
    chrono::Utc::now().timestamp_millis()
}

impl XbabelHubView {
    /// The dock button that opens and closes the choice of minutes.
    pub(super) fn render_call_timer_button(&self, cx: &mut Context<Self>) -> Option<AnyElement> {
        let timer = self.hub.call_timer_view(now_ms())?;
        if timer.choices.is_empty() {
            return None;
        }
        let dock_surface = surface::call_control_dock_surface();
        let hover_bg = surface_rgba(dock_surface.button_hover_bg);
        let open = self.cockpit_ui.timer_choices_open;
        Some(
            div()
                .spoken("call-dock-timer", Role::Button, timer.heading)
                .aria_expanded(open)
                .flex()
                .items_center()
                .justify_center()
                .size(px(32.))
                .rounded_full()
                .cursor_pointer()
                .hover(move |s| s.bg(hover_bg))
                .when(open, |button| button.bg(hover_bg))
                .tooltip(move |window, cx| {
                    gpui_kit::component::tooltip::Tooltip::new(timer.heading).build(window, cx)
                })
                .on_click(cx.listener(|this, _, _, cx| {
                    this.cockpit_ui.timer_choices_open = !this.cockpit_ui.timer_choices_open;
                    cx.notify();
                }))
                .child(
                    svg()
                        .path(surface::LucideIcon::Clock.asset_path())
                        .size(px(16.))
                        .text_color(surface_rgba(surface::ObsidianText::Primary.color())),
                )
                .into_any_element(),
        )
    }

    pub(super) fn render_call_timer_bar(
        &self,
        paints: &[surface::ShellActionPaint],
        cx: &mut Context<Self>,
    ) -> Option<AnyElement> {
        let timer = self.hub.call_timer_view(now_ms())?;
        if timer.time.is_none() && !self.cockpit_ui.timer_choices_open && timer.failure.is_none() {
            return None;
        }
        let body = self.shell_face(surface::ShellPage::Calls, surface::ShellStep::Body);
        let meta = self.shell_face(surface::ShellPage::Calls, surface::ShellStep::Meta);
        let calls_surface = surface::calls_obsidian_surface();
        let time_color = surface_rgba(if timer.over {
            surface::call_control_dock_surface().share_live_dot
        } else {
            surface::ObsidianText::Primary.color()
        });
        let choices = timer
            .choices
            .into_iter()
            .filter(|_| self.cockpit_ui.timer_choices_open)
            .map(|(minutes, label)| {
                Self::pill_button(
                    ("call-timer-start", minutes),
                    label,
                    false,
                    move |this, _, cx| {
                        this.cockpit_ui.timer_choices_open = false;
                        let started = this.hub.start_call_timer(minutes);
                        this.show_write(started);
                        cx.notify();
                    },
                    cx,
                )
                .into_any_element()
            })
            .collect::<Vec<_>>();
        let cancel = timer.cancel_label.map(|label| {
            Self::shell_action(
                "call-timer-cancel",
                label,
                surface::ShellAction::Back,
                paints,
                |this, _, cx| {
                    let cancelled = this.hub.cancel_call_timer();
                    this.show_write(cancelled);
                    cx.notify();
                },
                cx,
            )
        });
        let spoken = [
            Some(timer.heading.to_string()),
            timer.time.as_ref().map(ToString::to_string),
            timer.paused.as_ref().map(ToString::to_string),
            timer.failure.as_ref().map(ToString::to_string),
        ]
        .into_iter()
        .flatten()
        .collect::<Vec<_>>()
        .join(", ");
        Some(
            h_flex()
                .spoken("call-timer-bar", Role::Status, spoken)
                .flex_none()
                .flex_wrap()
                .items_center()
                .gap_2()
                .px_3()
                .py_2()
                .rounded_md()
                .bg(surface_rgba(calls_surface.card_bg))
                .border_1()
                .border_color(surface_rgba(calls_surface.border_default))
                .child(Self::shell_text(meta, timer.heading))
                .children(timer.time.map(|time| {
                    div()
                        .text_color(time_color)
                        .child(Self::shell_text(body, time))
                }))
                .children(timer.paused.map(|paused| Self::shell_text(meta, paused)))
                .children(choices)
                .children(cancel)
                .children(timer.failure.map(|failure| Self::shell_text(meta, failure)))
                .into_any_element(),
        )
    }
}
