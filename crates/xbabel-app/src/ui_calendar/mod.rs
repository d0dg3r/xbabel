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
mod row_card;
mod segmented;
mod switch;
mod today;
mod today_news;
mod today_slot;
pub(crate) mod transcript;
mod week;

pub(crate) use avatar::{ObsidianAvatarProps, obsidian_avatar};
pub(crate) use chat_media::ChatMediaItem;
pub(crate) use row_card::{RowCard, RowCardMarks, row_card_element};
pub(crate) use segmented::Segment;
pub(crate) use today_news::TodayNewsFormState;

use super::*;

pub(crate) struct TodayPaints {
    next: std::vec::IntoIter<surface::ActionPaint>,
}

impl TodayPaints {
    fn from_actions(actions: &[surface::TodayAction], front: surface::FrontSurface) -> Self {
        Self {
            next: surface::today_action_paints(actions)
                .into_iter()
                .map(|paint| {
                    let (fill, text) = surface::section_button(front, paint.fill, paint.text);
                    surface::ActionPaint { fill, text }
                })
                .collect::<Vec<_>>()
                .into_iter(),
        }
    }

    fn take(&mut self) -> surface::ActionPaint {
        self.next.next().expect("Today action paint")
    }

    fn finish(mut self) {
        assert!(self.next.next().is_none(), "unused Today action paint");
    }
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
    let mut source_row = h_flex().flex_wrap().w_full();
    for span in surface::code_syntax_spans(source, language) {
        let color = span.color.unwrap_or(plain);
        source_row = source_row.child(div().text_color(surface_rgba(color)).child(span.text));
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
    let zone: chrono_tz::Tz = hub.hub_time_zone().parse().unwrap_or(chrono_tz::UTC);
    Utc::now().with_timezone(&zone).date_naive()
}

fn calendar_grid_column_min_w() -> gpui::Pixels {
    surface::shell_geometry_px(surface::shell_geometry().calendar_column_min_width_px)
}

fn event_falls_on_day(ev: &UnifiedEvent, day: NaiveDate) -> bool {
    if let Some(day_str) = &ev.all_day_date
        && let Ok(start_d) = NaiveDate::parse_from_str(day_str, "%Y-%m-%d")
    {
        let end_d = ev
            .all_day_end_date
            .as_deref()
            .and_then(|s| NaiveDate::parse_from_str(s, "%Y-%m-%d").ok())
            .unwrap_or_else(|| start_d + Duration::days(1));
        return day >= start_d && day < end_d;
    }

    let local_start = DateTime::from_timestamp(ev.start_epoch_secs, 0)
        .map(|dt| dt.with_timezone(&Local).date_naive());
    let local_end = DateTime::from_timestamp(ev.end_epoch_secs.max(ev.start_epoch_secs), 0)
        .map(|dt| dt.with_timezone(&Local).date_naive());
    match (local_start, local_end) {
        (Some(s), Some(e)) => day >= s && day <= e,
        _ => false,
    }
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

fn format_short_time(ev: &UnifiedEvent, all_day: &str) -> String {
    if ev.all_day_date.is_some() {
        return all_day.to_string();
    }
    DateTime::from_timestamp(ev.start_epoch_secs, 0)
        .map(|dt| dt.with_timezone(&Local).format("%H:%M").to_string())
        .unwrap_or_else(|| ev.start_epoch_secs.to_string())
}
