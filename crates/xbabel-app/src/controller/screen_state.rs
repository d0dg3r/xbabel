//! Named screen states for the screenshot run: `XBABEL_SCREEN=<name>` opens one at startup.

use super::*;

impl HubController {
    /// Puts the **Hub** into the named screen state through the methods a click uses.
    /// Nothing is stored: a click on the rail would write the launch section, so the
    /// config path is held back while the state opens and the config comes back as it was.
    pub fn apply_screen_state(&mut self, name: Option<&str>) {
        let config_path = self.config_path.take();
        let config = self.config.clone();
        self.open_screen_state(name);
        self.config = config;
        self.config_path = config_path;
    }

    fn open_screen_state(&mut self, name: Option<&str>) {
        let Some(name) = name else {
            return;
        };
        match name {
            "calendar-day" => self.open_calendar_view(CalendarView::Day),
            "calendar-month" => self.open_calendar_view(CalendarView::Month),
            unknown => eprintln!("xbabel-screen-state unknown {unknown}; ignored"),
        }
    }

    /// The rail's Kalender icon, then the view switch segment.
    fn open_calendar_view(&mut self, view: CalendarView) {
        self.set_section(HubSection::Calendar);
        self.set_calendar_view(view);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use xbabel_store::SqliteHubStore;

    fn fresh_hub() -> HubController {
        let store = SqliteHubStore::open_in_memory().expect("store");
        HubController::boot(HubConfig::default(), Box::new(store)).expect("boot")
    }

    #[test]
    fn screen_state_calendar_day_opens_the_calendar_day_view() {
        let mut hub = fresh_hub();
        hub.apply_screen_state(Some("calendar-day"));
        assert_eq!(
            (hub.section(), hub.calendar_view()),
            (HubSection::Calendar, CalendarView::Day)
        );
    }

    #[test]
    fn applying_a_screen_state_writes_nothing_to_the_config() {
        let dir = tempfile::tempdir().expect("tempdir");
        let path = dir.path().join("config.toml");
        xbabel_store::save_config(&path, &HubConfig::default()).expect("store config");
        let stored = std::fs::read_to_string(&path).expect("read stored configuration");
        let store = SqliteHubStore::open_in_memory().expect("store");
        let mut hub = HubController::boot_with_secrets(
            HubConfig::default(),
            Some(path.clone()),
            Box::new(store),
            Box::new(xbabel_store::InMemorySecretStore::default()),
        )
        .expect("boot");
        hub.apply_screen_state(Some("calendar-day"));
        assert_eq!(
            std::fs::read_to_string(&path).expect("read configuration again"),
            stored
        );
        assert_eq!(hub.config(), &HubConfig::default());
    }

    #[test]
    fn an_unknown_screen_state_leaves_the_hub_at_its_launch_section() {
        let store = SqliteHubStore::open_in_memory().expect("store");
        let config = HubConfig {
            launch_section: xbabel_core::HubLaunchSection::Calls,
            ..HubConfig::default()
        };
        let mut hub = HubController::boot(config, Box::new(store)).expect("boot");
        hub.apply_screen_state(Some("no-such-screen"));
        assert_eq!(hub.section(), HubSection::Calls);
    }

    #[test]
    fn screen_state_calendar_month_opens_the_calendar_month_view() {
        let mut hub = fresh_hub();
        hub.apply_screen_state(Some("calendar-month"));
        assert_eq!(
            (hub.section(), hub.calendar_view()),
            (HubSection::Calendar, CalendarView::Month)
        );
    }
}
