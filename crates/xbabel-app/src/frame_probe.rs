//! Work the Hub view does before each frame, and the opt-in frame probe.
//!
//! With `XBABEL_FRAME_PROBE=<seconds>` the Hub shows each **HubSection** for that many seconds in
//! turn, asks for a new frame every frame, and prints one `xbabel-frame-probe` line per frame.
//! `scripts/dev/frame-budget.sh` pairs those lines with GPUI's `ZED_MEASUREMENTS` frame times.

use super::*;
use std::sync::OnceLock;
use std::time::Instant;

/// The rail order; the probe shows the sections in this order and starts over.
const PROBE_ORDER: [HubSection; 9] = [
    HubSection::Today,
    HubSection::Calendar,
    HubSection::Chats,
    HubSection::Groups,
    HubSection::Channels,
    HubSection::Personen,
    HubSection::Calls,
    HubSection::Drafts,
    HubSection::Settings,
];

/// The section the probe shows `elapsed_secs` after it started.
fn probe_section(elapsed_secs: u64, period_secs: u64) -> HubSection {
    let step = elapsed_secs / period_secs.max(1);
    PROBE_ORDER[(step % PROBE_ORDER.len() as u64) as usize]
}

/// Start time and period, when `XBABEL_FRAME_PROBE` names a whole number of seconds.
fn frame_probe() -> Option<&'static (Instant, u64)> {
    static PROBE: OnceLock<Option<(Instant, u64)>> = OnceLock::new();
    PROBE
        .get_or_init(|| {
            let period = std::env::var("XBABEL_FRAME_PROBE").ok()?.parse().ok()?;
            Some((Instant::now(), period))
        })
        .as_ref()
}

impl XbabelHubView {
    /// Runs at the start of every `render`.
    pub(crate) fn before_frame(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        self.sync_settings_form(window, cx);
        self.schedule_account_label_sync(window, cx);
        self.schedule_smtp_host_sync(window, cx);
        self.schedule_list_filter_sync(window, cx);
        self.sync_composer(window, cx);
        let Some((started, period)) = frame_probe() else {
            return;
        };
        let elapsed = started.elapsed();
        let section = probe_section(elapsed.as_secs(), *period);
        if self.hub.section() != section {
            self.hub.set_section(section);
        }
        eprintln!(
            "xbabel-frame-probe t_us={} section={section:?}",
            elapsed.as_micros()
        );
        window.request_animation_frame();
    }
}

#[cfg(test)]
mod tests {
    use super::probe_section;
    use crate::controller::HubSection;

    #[test]
    fn the_frame_probe_shows_each_section_for_its_period_in_rail_order() {
        assert_eq!(probe_section(0, 3), HubSection::Today);
        assert_eq!(probe_section(5, 3), HubSection::Calendar);
        assert_eq!(probe_section(26, 3), HubSection::Settings);
        assert_eq!(probe_section(27, 3), HubSection::Today);
    }
}
