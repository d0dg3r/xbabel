//! Time grid geometry for the day and week views.
//! Pure functions: the Hub's time zone, its «now» and the text size factor come in as input.

use super::calendar_span::{event_days, first_fit_slot_rows, local_wall};
use chrono::{DateTime, Duration, NaiveDate, Utc};
use chrono_tz::Tz;
use xbabel_calendar::layout::layout_day_events;
use xbabel_core::{HubTextSize, UnifiedEvent};

/// One hour of the time grid at text size factor 1.0.
pub const TIME_GRID_HOUR_PX: f32 = 48.0;
/// The shortest event still gets this many minutes of height.
pub const TIME_GRID_MIN_EVENT_MINUTES: u32 = 15;
/// Event card text at text size factor 1.0. The week card draws with these,
/// and the one-line decision is measured from them.
pub const TIME_GRID_CARD_TITLE_PX: f32 = 12.0;
pub const TIME_GRID_CARD_TITLE_LINE_PX: f32 = 16.0;
pub const TIME_GRID_CARD_TIME_PX: f32 = 10.5;
pub const TIME_GRID_CARD_TIME_LINE_PX: f32 = 14.0;
/// Title size when time and title share one line.
pub const TIME_GRID_CARD_ONE_LINE_TITLE_PX: f32 = 11.5;
/// Card padding above and below the two lines, and its border; they do not scale.
pub const TIME_GRID_CARD_PAD_Y_PX: f32 = 4.0;
pub const TIME_GRID_CARD_BORDER_PX: f32 = 1.0;
/// The grid opens here when nothing earlier asks for attention.
pub const TIME_GRID_OPENING_MINUTE: u32 = 7 * 60;
/// An earlier event in view opens the grid this many minutes before it.
pub const TIME_GRID_EARLY_LEAD_MINUTES: u32 = 30;
/// The all-day row shows at most this many rows of bars; the rest count as «+N» per day.
pub const TIME_GRID_ALL_DAY_MAX_ROWS: usize = 3;
const MINUTES_PER_DAY: u32 = 24 * 60;
/// A timed event this long or longer is an all-day bar, not a card in the grid.
const ALL_DAY_BAR_FROM_SECS: i64 = 24 * 60 * 60;

/// What the time grid lays out: the days in view, the **UnifiedEvent**s, the Hub's zone and clock.
pub struct TimeGridInput<'a> {
    pub days: &'a [NaiveDate],
    pub events: &'a [&'a UnifiedEvent],
    pub zone: Tz,
    pub now: DateTime<Utc>,
    /// Visible height of the scrolling grid, for the opening offset.
    pub viewport_px: f32,
    pub text_factor: f32,
}

/// One day column's piece of a timed **UnifiedEvent**.
#[derive(Debug, Clone, PartialEq)]
pub struct TimeGridPart {
    pub event_id: String,
    pub day_column: usize,
    pub top_px: f32,
    pub height_px: f32,
    /// Side-by-side column among the parts that overlap it on the wall clock.
    pub overlap_column: usize,
    pub overlap_count: usize,
    /// The part is lower than `time_grid_two_line_min_px`: time and title share one line.
    pub one_line: bool,
}

/// The now line: today's day column and the current wall-clock minute as y.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct TimeGridNowLine {
    pub day_column: usize,
    pub y_px: f32,
}

#[derive(Debug, Clone, PartialEq)]
pub struct TimeGrid {
    /// Wall-clock hour labels: always 00 to 23, also on daylight-saving days.
    pub hour_rows: Vec<u32>,
    pub parts: Vec<TimeGridPart>,
    /// Vertical scroll offset the grid opens at.
    pub opening_offset_px: f32,
    /// Present only when today is one of the days in view.
    pub now_line: Option<TimeGridNowLine>,
    /// All-day events as bars above the scrolling grid.
    pub all_day: AllDayRow,
}

/// One all-day bar: the day columns it covers (both ends included) and its slot row.
#[derive(Debug, Clone, PartialEq)]
pub struct AllDayBar {
    pub event_id: String,
    pub first_column: usize,
    pub last_column: usize,
    pub slot_row: usize,
}

/// The all-day row above the time grid.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct AllDayRow {
    pub bars: Vec<AllDayBar>,
    /// Bars beyond the shown rows, per day column: the «+N» marker.
    pub more_per_day: Vec<usize>,
}

/// Factor the time grid scales its hour by for the active **HubTextSize**.
pub fn time_grid_text_factor(size: HubTextSize) -> f32 {
    match size {
        HubTextSize::Standard => 1.0,
        HubTextSize::Larger => 1.25,
    }
}

/// Height of one hour at the Hub text size factor.
pub fn time_grid_hour_px(text_factor: f32) -> f32 {
    TIME_GRID_HOUR_PX * text_factor
}

/// Vertical offset of a minute of the day (0..=1440).
pub fn time_grid_minute_y(minute: u32, text_factor: f32) -> f32 {
    minute as f32 / 60.0 * time_grid_hour_px(text_factor)
}

/// Lowest card that holds title and time on two lines at the text size factor:
/// both line heights scale, padding and border do not.
pub fn time_grid_two_line_min_px(text_factor: f32) -> f32 {
    (TIME_GRID_CARD_TITLE_LINE_PX + TIME_GRID_CARD_TIME_LINE_PX) * text_factor
        + 2.0 * (TIME_GRID_CARD_PAD_Y_PX + TIME_GRID_CARD_BORDER_PX)
}

/// Lays the timed events of `input.days` into the 24-hour grid.
pub fn time_grid(input: &TimeGridInput) -> TimeGrid {
    let mut parts = Vec::new();
    let mut opening_minute = TIME_GRID_OPENING_MINUTE;
    for (day_column, day) in input.days.iter().enumerate() {
        let pieces: Vec<(&UnifiedEvent, u32, u32)> = input
            .events
            .iter()
            .filter(|ev| !is_all_day_bar(ev))
            .filter_map(|ev| {
                let (start, end) = minutes_on_day(ev, *day, input.zone)?;
                let top = start.min(MINUTES_PER_DAY - TIME_GRID_MIN_EVENT_MINUTES);
                Some((*ev, top, end - start))
            })
            .collect();
        for (event, top, lasts, overlap_column, overlap_count) in overlap_columns(&pieces) {
            let shown = lasts.max(TIME_GRID_MIN_EVENT_MINUTES);
            // A continuation part sits at 00:00 only because the event began the day before.
            let starts_here = local_wall(event.start_epoch_secs, input.zone)
                .is_some_and(|start| start.date() == *day);
            if starts_here {
                opening_minute =
                    opening_minute.min(top.saturating_sub(TIME_GRID_EARLY_LEAD_MINUTES));
            }
            let height_px = time_grid_minute_y(shown, input.text_factor);
            parts.push(TimeGridPart {
                event_id: event.id.clone(),
                day_column,
                top_px: time_grid_minute_y(top, input.text_factor),
                height_px,
                overlap_column,
                overlap_count,
                one_line: height_px < time_grid_two_line_min_px(input.text_factor),
            });
        }
    }
    let now_line = now_minute_in_view(input).map(|(day_column, minute)| TimeGridNowLine {
        day_column,
        y_px: time_grid_minute_y(minute, input.text_factor),
    });
    let opening_offset_px = match now_line {
        Some(TimeGridNowLine { y_px: now_y, .. }) => {
            let room = (time_grid_minute_y(MINUTES_PER_DAY, input.text_factor) - input.viewport_px)
                .max(0.0);
            (now_y - input.viewport_px / 4.0).clamp(0.0, room)
        }
        None => time_grid_minute_y(opening_minute, input.text_factor),
    };
    TimeGrid {
        hour_rows: (0..24).collect(),
        parts,
        opening_offset_px,
        now_line,
        all_day: all_day_row(input),
    }
}

/// Where the time grid's scroll last went to its opening offset, and for which opening and
/// viewport height.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct TimeGridOpened {
    pub opening: u64,
    pub viewport_px: f32,
    pub offset_px: f32,
}

/// What the shell knows about the time grid's scroll in this frame.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct TimeGridScrollFrame {
    /// The Hub's time grid opening (`HubController::time_grid_opening`).
    pub opening: u64,
    /// Height of the scrolling grid at the last layout; 0 before the first one.
    pub viewport_px: f32,
    /// `TimeGrid::opening_offset_px` for this viewport.
    pub opening_offset_px: f32,
    /// Current scroll offset, positive downwards.
    pub scrolled_px: f32,
    /// Largest scroll offset of the last layout; the toolkit clamps to it.
    pub max_scroll_px: f32,
}

/// Whether the scroll goes to the opening offset this frame: once per new opening, and again
/// while the viewport is still settling (first frames, window resize) and nobody has scrolled.
/// `Some` is the new record; the shell scrolls to its `offset_px`.
pub fn time_grid_scroll_to(
    opened: Option<TimeGridOpened>,
    frame: &TimeGridScrollFrame,
) -> Option<TimeGridOpened> {
    if frame.viewport_px <= 0.0 {
        return None;
    }
    let next = TimeGridOpened {
        opening: frame.opening,
        viewport_px: frame.viewport_px,
        offset_px: frame.opening_offset_px,
    };
    let Some(last) = opened.filter(|last| last.opening == frame.opening) else {
        return Some(next);
    };
    if last.viewport_px == frame.viewport_px {
        return None;
    }
    // The toolkit clamps the offset it was given to the last layout's room.
    let untouched = last.offset_px.min(frame.max_scroll_px.max(0.0));
    ((frame.scrolled_px - untouched).abs() < 0.5).then_some(next)
}

/// Packs the all-day events of `input.days` into bars, lowest free slot row first.
fn all_day_row(input: &TimeGridInput) -> AllDayRow {
    let mut spans: Vec<(&UnifiedEvent, usize, usize)> = input
        .events
        .iter()
        .filter_map(|ev| {
            let (first, end) = all_day_span(ev, input.zone)?;
            let covered: Vec<usize> = input
                .days
                .iter()
                .enumerate()
                .filter(|(_, d)| **d >= first && **d < end)
                .map(|(column, _)| column)
                .collect();
            Some((*ev, *covered.first()?, *covered.last()?))
        })
        .collect();
    spans.sort_by(|a, b| (a.1, b.2 - b.1, &a.0.id).cmp(&(b.1, a.2 - a.1, &b.0.id)));
    let columns: Vec<(usize, usize)> = spans.iter().map(|(_, from, to)| (*from, *to)).collect();
    let mut bars = Vec::new();
    let mut more_per_day = vec![0; input.days.len()];
    for ((event, first_column, last_column), slot_row) in
        spans.into_iter().zip(first_fit_slot_rows(&columns))
    {
        if slot_row >= TIME_GRID_ALL_DAY_MAX_ROWS {
            for more in &mut more_per_day[first_column..=last_column] {
                *more += 1;
            }
            continue;
        }
        bars.push(AllDayBar {
            event_id: event.id.clone(),
            first_column,
            last_column,
            slot_row,
        });
    }
    AllDayRow { bars, more_per_day }
}

/// An event flagged all-day, or one lasting 24 hours or more.
fn is_all_day_bar(event: &UnifiedEvent) -> bool {
    event.all_day_date.is_some()
        || event.end_epoch_secs - event.start_epoch_secs >= ALL_DAY_BAR_FROM_SECS
}

/// First day and the day after the last day of an all-day bar.
fn all_day_span(event: &UnifiedEvent, zone: Tz) -> Option<(NaiveDate, NaiveDate)> {
    if !is_all_day_bar(event) {
        return None;
    }
    event_days(event, zone)
}

/// Overlap columns from `xbabel-calendar`, fed with wall-clock minutes of one day column,
/// so events in the repeated autumn hour sit side by side.
fn overlap_columns<'a>(
    pieces: &[(&'a UnifiedEvent, u32, u32)],
) -> Vec<(&'a UnifiedEvent, u32, u32, usize, usize)> {
    let on_wall_clock: Vec<UnifiedEvent> = pieces
        .iter()
        .enumerate()
        .map(|(index, (_, top, lasts))| UnifiedEvent {
            id: format!("{index:08}"),
            start_epoch_secs: i64::from(*top) * 60,
            end_epoch_secs: i64::from(top + (*lasts).max(TIME_GRID_MIN_EVENT_MINUTES)) * 60,
            ..UnifiedEvent::default()
        })
        .collect();
    let refs: Vec<&UnifiedEvent> = on_wall_clock.iter().collect();
    layout_day_events(&refs)
        .into_iter()
        .filter_map(|placed| {
            let (event, top, lasts) = *pieces.get(placed.event.id.parse::<usize>().ok()?)?;
            Some((event, top, lasts, placed.column, placed.column_count))
        })
        .collect()
}

/// Today's day column and the wall-clock minute of the Hub's «now», when today is in view.
fn now_minute_in_view(input: &TimeGridInput) -> Option<(usize, u32)> {
    let now = input.now.with_timezone(&input.zone).naive_local();
    let column = input.days.iter().position(|d| *d == now.date())?;
    let minute = (now - now.date().and_hms_opt(0, 0, 0)?).num_minutes() as u32;
    Some((column, minute))
}

/// Wall-clock minutes of `event` on `day`, cut at local midnight.
fn minutes_on_day(event: &UnifiedEvent, day: NaiveDate, zone: Tz) -> Option<(u32, u32)> {
    let start = local_wall(event.start_epoch_secs, zone)?;
    let end = local_wall(event.end_epoch_secs.max(event.start_epoch_secs), zone)?.max(start);
    let day_start = day.and_hms_opt(0, 0, 0)?;
    let day_end = day_start + Duration::days(1);
    let touches = start < day_end && (end > day_start || start >= day_start);
    if !touches {
        return None;
    }
    let from = (start.max(day_start) - day_start).num_minutes() as u32;
    let to = (end.min(day_end) - day_start).num_minutes() as u32;
    Some((from, to.max(from)))
}
