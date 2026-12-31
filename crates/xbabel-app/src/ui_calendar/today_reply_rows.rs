//! The reply-needed list of **Today**, on the page and in the companion beside a stream, and the
//! quiet heading that every **Today** section shares.
use super::*;

impl XbabelHubView {
    /// Heading of a **Today** section: small and quiet, with its buttons at the right edge.
    pub(super) fn today_kicker(
        &self,
        id: &'static str,
        label: &'static str,
        buttons: Option<AnyElement>,
    ) -> impl IntoElement + use<> {
        let meta_size = px(f32::from(self.step_size(surface::ShellStep::Meta)));
        h_flex()
            .w_full()
            .min_h(px(24.))
            .items_center()
            .justify_between()
            .gap_2()
            .child(
                div()
                    .spoken(id, Role::Heading, label)
                    .font_family("Inter")
                    .font_weight(FontWeight::BOLD)
                    .text_size(meta_size)
                    .text_color(surface_rgba(surface::ObsidianText::Muted.color()))
                    .child(label),
            )
            .children(buttons)
    }

    /// The one quiet line of a **Today** section with nothing in it.
    pub(super) fn today_empty_line(
        &self,
        id: &'static str,
        text: &'static str,
    ) -> impl IntoElement + use<> {
        div()
            .id(id)
            .px(px(4.))
            .py(px(8.))
            .font_family("Inter")
            .text_size(px(f32::from(self.step_size(surface::ShellStep::Body))))
            .text_color(surface_rgba(surface::ObsidianText::Secondary.color()))
            .child(text)
    }

    pub(super) fn render_today_unread(
        &self,
        _paints: &mut TodayPaints,
        cx: &mut Context<Self>,
    ) -> impl IntoElement + use<> {
        let reply_rows = if self.hub.today_companion_visible() {
            self.hub.today_companion_reply_rows()
        } else {
            self.hub.today_unread_column().rows
        };
        let reminders = self.hub.today_due_reminders();
        let nothing = reply_rows.is_empty() && reminders.is_empty();
        let reminders = (!reminders.is_empty()).then(|| self.render_today_reminders(reminders, cx));
        let rows = if nothing {
            self.today_empty_line("today-unread-empty", self.hub.today_nothing_unread())
                .into_any_element()
        } else {
            v_flex()
                .gap(px(2.))
                .children(
                    reply_rows
                        .into_iter()
                        .enumerate()
                        .map(|(idx, row)| self.render_today_reply_row(idx, row, cx)),
                )
                .into_any_element()
        };
        v_flex()
            .w_full()
            .gap(px(4.))
            .child(self.today_kicker("today-unread-header", self.hub.today_unread_heading(), None))
            .children(reminders)
            .child(rows)
    }

    /// One reply-needed row: title and marks, latest line, **Account**.
    fn render_today_reply_row(
        &self,
        idx: usize,
        row: controller::TodayUnreadRow,
        cx: &mut Context<Self>,
    ) -> Spoken {
        let unread = surface::today_unread_surface();
        let row_hover_bg = surface_rgba(unread.row_hover_bg);
        let text_primary = surface_rgba(surface::ObsidianText::Primary.color());
        let text_secondary = surface_rgba(surface::ObsidianText::Secondary.color());
        let text_muted = surface_rgba(surface::ObsidianText::Muted.color());
        let gold = surface_rgba(unread.count_pill_text);
        let gold_border = surface_rgba(unread.count_pill_border);
        let context_mark = surface::today_context_mark(row.context);
        let body_size = px(f32::from(self.step_size(surface::ShellStep::Body)));
        let meta_size = px(f32::from(self.step_size(surface::ShellStep::Meta)));
        let mark_size = px(f32::from(self.step_size(surface::ShellStep::Meta)) - 1.);
        let avatar_px = px(34.);
        let badge_px = px(15.);
        let account_id = row.account_id.clone();
        let conversation_id = row.conversation_id.clone();

        let pill = || {
            div()
                .flex_none()
                .px(px(6.))
                .rounded_full()
                .font_family("Inter")
                .text_size(mark_size)
                .font_weight(FontWeight::MEDIUM)
        };
        let line = |text: String, color: gpui::Rgba| {
            div()
                .font_family("Inter")
                .text_size(meta_size)
                .text_color(color)
                .truncate()
                .child(text)
        };
        let avatar = div()
            .relative()
            .w(avatar_px)
            .h(avatar_px)
            .flex_none()
            .child(obsidian_avatar(ObsidianAvatarProps {
                image: row.image.as_deref(),
                initials: row.initials.clone(),
                shape: surface::AvatarShape::Circle,
                size: avatar_px,
                text_size: meta_size,
                bg_override: Some(surface_rgba(unread.avatar_bg)),
                border_override: Some(surface_rgba(unread.avatar_border)),
                text_color_override: Some(text_primary),
            }))
            .child(
                div()
                    .absolute()
                    .bottom(px(-2.))
                    .right(px(-2.))
                    .w(badge_px)
                    .h(badge_px)
                    .rounded(px(4.))
                    .bg(surface_rgba(unread.panel_bg))
                    .flex()
                    .items_center()
                    .justify_center()
                    .text_size(px(8.5))
                    .font_weight(FontWeight::BOLD)
                    .text_color(surface_rgba(row.provider_micro_icon.accent))
                    .child(row.provider_badge),
            );
        let title = h_flex()
            .min_w_0()
            .items_center()
            .gap(px(6.))
            .child(
                div()
                    .min_w_0()
                    .font_family("Inter")
                    .text_size(body_size)
                    .font_weight(FontWeight::SEMIBOLD)
                    .text_color(text_primary)
                    .truncate()
                    .child(row.title.clone()),
            )
            .child(
                pill()
                    .border_1()
                    .border_color(gold_border)
                    .text_color(gold)
                    .child(self.hub.today_reply_needed_kind_mark(row.kind)),
            )
            .child(
                pill()
                    .bg(surface_rgba(unread.count_pill_bg))
                    .text_color(gold)
                    .child(row.unread_count.to_string()),
            );

        // The companion is 300 px wide: there the mark leaves the title line to the name.
        let narrow = self.hub.today_companion_visible();
        let context = || {
            pill()
                .mt(px(2.))
                .bg(surface_rgba(context_mark.bg))
                .text_color(surface_rgba(context_mark.text))
                .child(self.hub.today_context_label(row.context))
        };

        h_flex()
            .spoken(
                ("today-unread", idx),
                Role::ListItem,
                self.hub.today_unread_spoken(&row),
            )
            .w_full()
            .items_start()
            .gap(px(10.))
            .px(px(10.))
            .py(px(8.))
            .rounded(px(8.))
            .cursor_pointer()
            .hover(move |s| s.bg(row_hover_bg))
            .on_click(cx.listener(move |this, _, _, cx| {
                let _ = this.hub.open_today_unread(&account_id, &conversation_id);
                cx.notify();
            }))
            .child(avatar)
            .child(
                v_flex()
                    .flex_1()
                    .min_w_0()
                    .gap(px(1.))
                    .child(title)
                    .child(line(row.latest_line.clone(), text_secondary))
                    .child(
                        h_flex()
                            .min_w_0()
                            .items_center()
                            .justify_between()
                            .gap(px(6.))
                            .child(line(row.account_line(), text_muted).flex_1().min_w_0())
                            .children(narrow.then(context)),
                    ),
            )
            .children((!narrow).then(context))
    }
}
