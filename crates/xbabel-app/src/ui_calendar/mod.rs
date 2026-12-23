mod avatar;
mod call_transcripts;
mod calls;
mod center;
mod chat_list_column;
mod chat_media;
mod chat_thread;
mod chats;
mod editor;
mod empty_state;
mod grids;
mod icon_button;
mod inspector;
mod left_column;
mod message_actions;
mod row_card;
mod segmented;
mod stream_link_text;
mod switch;
mod time_grid_scroll;
mod today;
mod today_news;
mod today_slot;
pub(crate) mod transcript;
mod week;

pub(crate) use avatar::{ObsidianAvatarProps, obsidian_avatar};
pub(crate) use chat_media::ChatMediaItem;
pub(crate) use row_card::{RowCard, RowCardMarks, row_card_element};
pub(crate) use segmented::Segment;
pub(crate) use time_grid_scroll::TimeGridScrolls;
pub(crate) use today::today_actions_for;
pub(crate) use today_news::TodayNewsFormState;

use super::*;

/// The paints of the Today actions in the order they render, and the one time the frame reads.
/// Slot, agenda and the paints come from the same `now`, so a slot that ends mid-frame cannot
/// leave the list one paint short or long.
pub(crate) struct TodayPaints {
    next: std::vec::IntoIter<surface::ActionPaint>,
    front: surface::FrontSurface,
    /// The time of this frame: every Today read in the frame uses it.
    pub(crate) now: chrono::DateTime<Local>,
}

impl TodayPaints {
    fn from_actions(
        actions: &[surface::TodayAction],
        front: surface::FrontSurface,
        now: chrono::DateTime<Local>,
    ) -> Self {
        Self {
            next: surface::today_action_paints(actions)
                .into_iter()
                .map(|paint| Self::on_front(front, paint))
                .collect::<Vec<_>>()
                .into_iter(),
            front,
            now,
        }
    }

    fn on_front(front: surface::FrontSurface, paint: surface::ActionPaint) -> surface::ActionPaint {
        let (fill, text) = surface::section_button(front, paint.fill, paint.text);
        surface::ActionPaint { fill, text }
    }

    /// The next paint. Past the end it is the quiet paint of an `Other` action, so a count that
    /// drifted never takes the window down.
    fn take(&mut self) -> surface::ActionPaint {
        self.next.next().unwrap_or_else(|| {
            let quiet = surface::today_action_paints(&[surface::TodayAction::Other])[0];
            Self::on_front(self.front, quiet)
        })
    }

    /// Ends the frame. Paints left over are dropped: a drifted count never takes the window
    /// down.
    fn finish(self) {}
}

fn inter_line(
    step: surface::TypeStep,
    size_px: u16,
    label: impl Into<SharedString>,
) -> impl IntoElement {
    let mut paint = surface::type_step(step);
    paint.size_px = size_px;
    div()
        .font_family(paint.family)
        .font_weight(FontWeight(f32::from(paint.weight)))
        .text_size(px(f32::from(paint.size_px)))
        .text_color(surface_rgba(paint.color))
        .child(label.into())
}

struct CodeBlockCardProps<'a> {
    source: &'a str,
    language: Option<&'a str>,
    fallback_language: &'a str,
    copy_label: &'a str,
    copied_label: &'a str,
    copied: bool,
    copy_key: String,
    clipboard_text: String,
}

fn code_block_card_el(
    props: CodeBlockCardProps<'_>,
    cx: &mut Context<XbabelHubView>,
) -> AnyElement {
    let CodeBlockCardProps {
        source,
        language,
        fallback_language,
        copy_label,
        copied_label,
        copied,
        copy_key,
        clipboard_text,
    } = props;
    let paint = surface::pro_stream_code_card(language);
    let plain = surface::ObsidianText::Primary.color();
    // One row per source line: a newline inside a span of a wrapping row staggers the code.
    let mut source_row = v_flex().w_full();
    for line in surface::code_syntax_lines(source, language) {
        let mut row = h_flex().flex_wrap().w_full().min_h(px(16.));
        for span in line {
            let color = span.color.unwrap_or(plain);
            row = row.child(div().text_color(surface_rgba(color)).child(span.text));
        }
        source_row = source_row.child(row);
    }
    let lang_label = language
        .filter(|value| !value.trim().is_empty())
        .unwrap_or(fallback_language)
        .to_string();
    let copy_text = if copied {
        copied_label.to_string()
    } else {
        copy_label.to_string()
    };
    let copy_color = if copied {
        paint.copied_text
    } else {
        paint.copy_text
    };
    let copy_id = copy_key.clone();
    let header = h_flex()
        .h(px(30.))
        .w_full()
        .px(px(12.))
        .items_center()
        .justify_between()
        .bg(surface_rgba(paint.header_bg))
        .border_b_1()
        .border_color(surface_rgba(paint.header_divider))
        .child(
            div()
                .font_family(paint.source_family)
                .text_size(px(11.))
                .text_color(surface_rgba(paint.language_color))
                .child(lang_label),
        )
        .child(
            div()
                .id(copy_id)
                .px(px(7.))
                .py(px(2.))
                .rounded(px(4.))
                .font_family("Inter")
                .text_size(px(11.))
                .font_weight(FontWeight::MEDIUM)
                .text_color(surface_rgba(copy_color))
                .cursor_pointer()
                .on_click(cx.listener(move |this, _, _, cx| {
                    cx.write_to_clipboard(gpui::ClipboardItem::new_string(clipboard_text.clone()));
                    this.copied_code_block_id = Some(copy_key.clone());
                    cx.notify();
                }))
                .child(copy_text),
        );
    v_flex()
        .mt(px(6.))
        .w_full()
        .rounded(px(8.))
        .bg(surface_rgba(paint.body_bg))
        .border_1()
        .border_color(surface_rgba(paint.border))
        .overflow_hidden()
        .child(header)
        .child(
            div()
                .w_full()
                .px(px(13.))
                .py(px(11.))
                .font_family(paint.source_family)
                .text_size(px(12.))
                .child(source_row),
        )
        .into_any_element()
}

fn hub_civil_today(hub: &HubController) -> NaiveDate {
    hub_clock_now(hub)
        .with_timezone(&hub_zone(hub))
        .date_naive()
}

/// The Hub's time zone; an unknown name falls back to UTC.
fn hub_zone(hub: &HubController) -> chrono_tz::Tz {
    hub.hub_time_zone().parse().unwrap_or(chrono_tz::UTC)
}

/// The one wall-clock read of the calendar views; geometry gets «now» from here. The Hub
/// may pin it (dev fixtures' `calendar-week`), so the reading goes through `calendar_clock`.
fn hub_clock_now(hub: &HubController) -> DateTime<Utc> {
    hub.calendar_clock(Utc::now())
}

fn calendar_grid_column_min_w() -> gpui::Pixels {
    surface::shell_geometry_px(surface::shell_geometry().calendar_column_min_width_px)
}

fn format_event_time(hub: &HubController, ev: &UnifiedEvent) -> String {
    if let Some(day) = &ev.all_day_date {
        return hub.calendar_all_day_dated(day);
    }
    let start = DateTime::from_timestamp(ev.start_epoch_secs, 0)
        .map(|dt| hub.visible_local_stamp(dt.with_timezone(&Local)))
        .unwrap_or_else(|| ev.start_epoch_secs.to_string());
    let end = DateTime::from_timestamp(ev.end_epoch_secs, 0)
        .map(|dt| dt.with_timezone(&Local).format("%H:%M").to_string())
        .unwrap_or_else(|| ev.end_epoch_secs.to_string());
    format!("{start}–{end}")
}

#[cfg(test)]
mod today_paints_tests {
    use super::TodayPaints;
    use crate::surface;

    #[test]
    fn taking_more_today_paints_than_were_built_and_leaving_some_do_not_panic() {
        let now = chrono::Local::now();
        let mut none = TodayPaints::from_actions(&[], surface::FrontSurface::Section, now);
        let fallback = none.take();
        assert_eq!(fallback.fill, None);
        none.finish();

        let two = [surface::TodayAction::Other, surface::TodayAction::Other];
        let mut paints = TodayPaints::from_actions(&two, surface::FrontSurface::Section, now);
        paints.take();
        paints.finish();
    }
}
