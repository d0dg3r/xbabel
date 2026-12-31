use super::*;

#[test]
fn interrupt_follows_the_local_date_after_midnight() {
    let store = SqliteHubStore::open_in_memory().expect("open store");
    let mut hub = HubController::boot(HubConfig::default(), Box::new(store)).expect("boot");
    let mut monday = timed_on("montag", "Montag", 2026, 6, 15, 10, 0);
    monday.meeting_links = vec![join_link("https://meet.jit.si/montag")];
    let mut tuesday = timed_on("dienstag", "Dienstag", 2026, 6, 16, 9, 0);
    tuesday.meeting_links = vec![join_link("https://meet.jit.si/dienstag")];
    hub.cached_events.push(monday);
    hub.cached_events.push(tuesday);

    let monday_evening = Local
        .with_ymd_and_hms(2026, 6, 15, 18, 0, 0)
        .single()
        .expect("monday evening");
    let after_midnight = Local
        .with_ymd_and_hms(2026, 6, 16, 0, 30, 0)
        .single()
        .expect("after midnight");

    assert_eq!(hub.today_slot(monday_evening), super::TodaySlot::Empty);
    assert_eq!(
        hub.today_slot(after_midnight),
        super::TodaySlot::Event {
            event_id: "dienstag".into(),
            title: "Dienstag".into(),
            time_label: "09:00–10:00".into(),
            relative_time_label: "in 8 Std. 30 Min.".into(),
            is_running: false,
            platform_label: Some("Jitsi"),
        }
    );
}
