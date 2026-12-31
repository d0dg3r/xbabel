//! The due reminders above the reply list of **Today**: a click opens the message, «Erledigt»
//! completes the reminder.

use super::message_actions::stream_link;
use super::*;
use crate::controller::TodayReminderRow;

impl XbabelHubView {
    pub(super) fn render_today_reminders(
        &self,
        rows: Vec<TodayReminderRow>,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        let rows = rows.into_iter().enumerate();
        v_flex()
            .gap_2()
            .children(rows.map(|(index, row)| self.render_today_reminder(index, row, cx)))
            .into_any_element()
    }

    fn render_today_reminder(
        &self,
        index: usize,
        row: TodayReminderRow,
        cx: &mut Context<Self>,
    ) -> Spoken {
        let unread = surface::today_unread_surface();
        let row_hover_bg = surface_rgba(unread.row_hover_bg);
        let body_size = px(f32::from(self.step_size(surface::ShellStep::Body)));
        let meta_size = px(f32::from(self.step_size(surface::ShellStep::Meta)));
        let text_muted = surface_rgba(surface::ObsidianText::Muted.color());
        let mark = if row.refused {
            self.hub.today_reminder_refused()
        } else {
            self.hub.today_reminder_mark()
        };
        let line = |text: SharedString| {
            div()
                .font_family("Inter")
                .text_size(meta_size)
                .text_color(text_muted)
                .truncate()
                .child(text)
        };
        let finished = row.clone();
        let done = stream_link(
            SharedString::from(format!("today-reminder-done-{index}")),
            self.hub.today_reminder_done_label(),
        )
        .flex_none()
        .on_click(cx.listener(move |this, _, _, cx| {
            // The row around the button would open the message.
            cx.stop_propagation();
            this.hub.finish_due_reminder(&finished);
            cx.notify();
        }));
        h_flex()
            .spoken(
                ("today-reminder", index),
                Role::ListItem,
                self.hub.today_reminder_spoken(&row),
            )
            .items_center()
            .gap(px(10.))
            .p(px(10.))
            .rounded(px(7.))
            .bg(surface_rgba(unread.row_bg))
            .border_1()
            .border_color(surface_rgba(unread.row_border))
            .cursor_pointer()
            .hover(move |style| style.bg(row_hover_bg))
            .child(
                v_flex()
                    .flex_1()
                    .min_w_0()
                    .gap(px(2.))
                    .child(
                        div()
                            .font_family("Inter")
                            .text_size(body_size)
                            .font_weight(FontWeight::MEDIUM)
                            .text_color(surface_rgba(surface::ObsidianText::Primary.color()))
                            .truncate()
                            .child(row.title.clone()),
                    )
                    .child(line(
                        format!("{mark} · {}", row.provider_micro_icon.code).into(),
                    ))
                    .child(line(row.preview.clone().into())),
            )
            .child(done)
            .on_click(cx.listener(move |this, _, _, cx| {
                if let Err(err) = this.hub.open_due_reminder(&row) {
                    this.hub.note_chat_action_error(&err);
                }
                cx.notify();
            }))
    }
}
