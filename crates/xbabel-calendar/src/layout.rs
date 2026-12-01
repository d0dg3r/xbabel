//! Day/week overlap column layout, conflict detection, Jitsi room generator, and repeat rules.

use xbabel_core::UnifiedEvent;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PositionedEvent<'a> {
    pub event: &'a UnifiedEvent,
    pub column: usize,
    pub column_count: usize,
}

/// Assigns non-overlapping side-by-side columns to timed events on a day/timeline.
/// All-day events (`all_day_date.is_some()`) are excluded from timed columns.
pub fn layout_day_events<'a>(events: &[&'a UnifiedEvent]) -> Vec<PositionedEvent<'a>> {
    let mut timed: Vec<&'a UnifiedEvent> = events
        .iter()
        .copied()
        .filter(|ev| ev.all_day_date.is_none())
        .collect();
    timed.sort_by_key(|ev| (ev.start_epoch_secs, ev.end_epoch_secs, ev.id.clone()));

    let mut out = Vec::with_capacity(timed.len());
    let mut idx = 0;

    while idx < timed.len() {
        let mut cluster_end = timed[idx]
            .end_epoch_secs
            .max(timed[idx].start_epoch_secs + 1);
        let cluster_start_idx = idx;
        idx += 1;

        while idx < timed.len() && timed[idx].start_epoch_secs < cluster_end {
            let ev_end = timed[idx]
                .end_epoch_secs
                .max(timed[idx].start_epoch_secs + 1);
            if ev_end > cluster_end {
                cluster_end = ev_end;
            }
            idx += 1;
        }

        let cluster = &timed[cluster_start_idx..idx];
        let mut col_ends: Vec<i64> = Vec::new();
        let mut assigned_cols = Vec::with_capacity(cluster.len());

        for ev in cluster {
            let ev_end = ev.end_epoch_secs.max(ev.start_epoch_secs + 1);
            if let Some(col) = col_ends.iter().position(|&end| end <= ev.start_epoch_secs) {
                col_ends[col] = ev_end;
                assigned_cols.push(col);
            } else {
                let col = col_ends.len();
                col_ends.push(ev_end);
                assigned_cols.push(col);
            }
        }

        let column_count = col_ends.len().max(1);
        for (ev, column) in cluster.iter().copied().zip(assigned_cols) {
            out.push(PositionedEvent {
                event: ev,
                column,
                column_count,
            });
        }
    }

    out
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SimpleRepeat {
    None,
    Daily,
    Weekly,
    Monthly,
}

impl SimpleRepeat {
    pub fn to_rrule(self) -> Option<&'static str> {
        match self {
            Self::None => None,
            Self::Daily => Some("FREQ=DAILY"),
            Self::Weekly => Some("FREQ=WEEKLY"),
            Self::Monthly => Some("FREQ=MONTHLY"),
        }
    }

    pub fn label(self) -> &'static str {
        match self {
            Self::None => "Keine",
            Self::Daily => "Täglich",
            Self::Weekly => "Wöchentlich",
            Self::Monthly => "Monatlich",
        }
    }
}

pub fn generate_jitsi_room_url(base_url: &str, title: &str, salt: u64) -> String {
    let base = base_url.trim().trim_end_matches('/');
    let base = if base.is_empty() {
        "https://meet.jit.si"
    } else {
        base
    };

    let mut slug = String::new();
    let mut prev_dash = false;
    for ch in title.chars() {
        if ch.is_ascii_alphanumeric() {
            slug.push(ch.to_ascii_lowercase());
            prev_dash = false;
        } else if !slug.is_empty() && !prev_dash {
            slug.push('-');
            prev_dash = true;
        }
        if slug.len() >= 24 {
            break;
        }
    }
    let slug = slug.trim_matches('-');
    let suffix = salt % 100_000;
    if slug.is_empty() {
        format!("{base}/xbabel-meeting-{suffix}")
    } else {
        format!("{base}/xbabel-{slug}-{suffix}")
    }
}

/// Returns all timed events in `candidates` that overlap `target` (excluding `target` itself and all-day events).
pub fn conflicting_events<'a>(
    target: &UnifiedEvent,
    candidates: &[&'a UnifiedEvent],
) -> Vec<&'a UnifiedEvent> {
    if target.all_day_date.is_some() {
        return Vec::new();
    }

    candidates
        .iter()
        .copied()
        .filter(|ev| {
            ev.id != target.id
                && ev.all_day_date.is_none()
                && ev.start_epoch_secs < target.end_epoch_secs
                && target.start_epoch_secs < ev.end_epoch_secs
        })
        .collect()
}
