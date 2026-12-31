use super::*;

#[test]
fn hub_does_not_paint_the_nine_icon_rail() {
    let store = SqliteHubStore::open_in_memory().expect("open store");
    let hub = HubController::boot(HubConfig::default(), Box::new(store)).expect("boot");
    assert!(!hub.rail_painted());
}

#[test]
fn title_bar_today_target_is_visible() {
    let store = SqliteHubStore::open_in_memory().expect("open store");
    let hub = HubController::boot(HubConfig::default(), Box::new(store)).expect("boot");
    let target = hub.title_bar_today_target();
    assert_eq!(target.id, "titlebar-today");
    assert_eq!(target.label, "Heute");
    assert_eq!(target.shortcut_digit, '1');
}

#[test]
fn title_bar_today_target_opens_today() {
    let store = SqliteHubStore::open_in_memory().expect("open store");
    let mut hub = HubController::boot(HubConfig::default(), Box::new(store)).expect("boot");
    hub.set_section(HubSection::Calendar);
    hub.open_title_bar_today();
    assert_eq!(hub.section(), HubSection::Today);
}

#[test]
fn title_bar_overflow_lists_the_eight_browse_jobs() {
    let store = SqliteHubStore::open_in_memory().expect("open store");
    let hub = HubController::boot(HubConfig::default(), Box::new(store)).expect("boot");
    let sections: Vec<HubSection> = hub
        .title_bar_overflow_jobs()
        .into_iter()
        .map(|job| job.section)
        .collect();
    assert_eq!(
        sections,
        vec![
            HubSection::Calendar,
            HubSection::Chats,
            HubSection::Groups,
            HubSection::Channels,
            HubSection::Personen,
            HubSection::Calls,
            HubSection::Drafts,
            HubSection::Settings,
        ]
    );
}

#[test]
fn title_bar_overflow_opens_calendar() {
    let store = SqliteHubStore::open_in_memory().expect("open store");
    let mut hub = HubController::boot(HubConfig::default(), Box::new(store)).expect("boot");
    hub.open_title_bar_overflow_job(HubSection::Calendar);
    assert_eq!(hub.section(), HubSection::Calendar);
}

#[test]
fn title_bar_overflow_opens_each_browse_job() {
    let store = SqliteHubStore::open_in_memory().expect("open store");
    let mut hub = HubController::boot(HubConfig::default(), Box::new(store)).expect("boot");
    for section in [
        HubSection::Calendar,
        HubSection::Chats,
        HubSection::Groups,
        HubSection::Channels,
        HubSection::Personen,
        HubSection::Calls,
        HubSection::Drafts,
        HubSection::Settings,
    ] {
        hub.open_title_bar_today();
        hub.open_title_bar_overflow_job(section);
        assert_eq!(hub.section(), section);
    }
}

#[test]
fn palette_opens_calendar() {
    let store = SqliteHubStore::open_in_memory().expect("open store");
    let mut hub = HubController::boot(HubConfig::default(), Box::new(store)).expect("boot");
    let command = hub
        .search_palette("")
        .expect("palette")
        .into_iter()
        .find(|item| {
            matches!(
                item,
                PaletteItem::Command {
                    action: QuickCommand::OpenSection(HubSection::Calendar),
                    ..
                }
            )
        })
        .expect("calendar command");
    hub.execute_palette_item(&command, 1_700_000_000)
        .expect("execute calendar");
    assert_eq!(hub.section(), HubSection::Calendar);
}

#[test]
fn palette_opens_each_browse_job() {
    let store = SqliteHubStore::open_in_memory().expect("open store");
    let mut hub = HubController::boot(HubConfig::default(), Box::new(store)).expect("boot");
    for section in [
        HubSection::Calendar,
        HubSection::Chats,
        HubSection::Groups,
        HubSection::Channels,
        HubSection::Personen,
        HubSection::Calls,
        HubSection::Drafts,
        HubSection::Settings,
    ] {
        hub.open_title_bar_today();
        let command = hub
            .search_palette("")
            .expect("palette")
            .into_iter()
            .find(|item| {
                matches!(
                    item,
                    PaletteItem::Command {
                        action: QuickCommand::OpenSection(found),
                        ..
                    } if *found == section
                )
            })
            .unwrap_or_else(|| panic!("palette command for {section:?}"));
        hub.execute_palette_item(&command, 1_700_000_000)
            .expect("execute browse job");
        assert_eq!(hub.section(), section);
    }
}

#[test]
fn context_filter_stays_on_the_title_bar_on_every_surface() {
    let store = SqliteHubStore::open_in_memory().expect("open store");
    let mut hub = HubController::boot(HubConfig::default(), Box::new(store)).expect("boot");
    for section in [
        HubSection::Today,
        HubSection::Calendar,
        HubSection::Chats,
        HubSection::Groups,
        HubSection::Channels,
        HubSection::Personen,
        HubSection::Calls,
        HubSection::Drafts,
        HubSection::Settings,
    ] {
        hub.set_section(section);
        assert_eq!(
            hub.title_bar_context_filters(),
            [
                ContextFilter::All,
                ContextFilter::Work,
                ContextFilter::Personal,
            ]
        );
    }
}

#[test]
fn shortcut_1_opens_today_when_the_rail_is_gone() {
    let store = SqliteHubStore::open_in_memory().expect("open store");
    let mut hub = HubController::boot(HubConfig::default(), Box::new(store)).expect("boot");
    hub.set_section(HubSection::Calendar);
    assert!(hub.switch_section_by_shortcut("1", false));
    assert_eq!(hub.section(), HubSection::Today);
}

#[test]
fn shortcuts_2_through_9_open_the_browse_jobs_when_the_rail_is_gone() {
    let store = SqliteHubStore::open_in_memory().expect("open store");
    let mut hub = HubController::boot(HubConfig::default(), Box::new(store)).expect("boot");
    for (digit, section) in [
        ("2", HubSection::Calendar),
        ("3", HubSection::Chats),
        ("4", HubSection::Groups),
        ("5", HubSection::Channels),
        ("6", HubSection::Personen),
        ("7", HubSection::Calls),
        ("8", HubSection::Drafts),
        ("9", HubSection::Settings),
    ] {
        hub.open_title_bar_today();
        assert!(hub.switch_section_by_shortcut(digit, false));
        assert_eq!(hub.section(), section);
    }
}

#[test]
fn shortcut_digits_are_ignored_while_a_text_input_is_focused() {
    let store = SqliteHubStore::open_in_memory().expect("open store");
    let mut hub = HubController::boot(HubConfig::default(), Box::new(store)).expect("boot");
    assert!(!hub.switch_section_by_shortcut("3", true));
    assert_eq!(hub.section(), HubSection::Today);
}

#[test]
fn palette_today_command_opens_today() {
    let store = SqliteHubStore::open_in_memory().expect("open store");
    let mut hub = HubController::boot(HubConfig::default(), Box::new(store)).expect("boot");
    hub.set_section(HubSection::Calendar);
    let command = hub
        .search_palette("")
        .expect("palette")
        .into_iter()
        .find(|item| {
            matches!(
                item,
                PaletteItem::Command {
                    action: QuickCommand::JumpToday,
                    ..
                }
            )
        })
        .expect("today command");
    hub.execute_palette_item(&command, 1_700_000_000)
        .expect("execute today");
    assert_eq!(hub.section(), HubSection::Today);
}

#[test]
fn area_rail_membership_stays_the_nine_jobs() {
    let store = SqliteHubStore::open_in_memory().expect("open store");
    let hub = HubController::boot(HubConfig::default(), Box::new(store)).expect("boot");
    let sections: Vec<HubSection> = hub.area_rail().iter().map(|entry| entry.section).collect();
    assert_eq!(
        sections,
        vec![
            HubSection::Today,
            HubSection::Calendar,
            HubSection::Chats,
            HubSection::Groups,
            HubSection::Channels,
            HubSection::Personen,
            HubSection::Calls,
            HubSection::Drafts,
            HubSection::Settings,
        ]
    );
}
