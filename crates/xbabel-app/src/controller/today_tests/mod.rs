use super::*;
use xbabel_store::SqliteHubStore;

fn titles_at(hub: &HubController, now: DateTime<Local>) -> Vec<String> {
    hub.today_agenda(now)
        .into_iter()
        .map(|row| row.title)
        .collect()
}

fn timed_on(
    id: &str,
    title: &str,
    year: i32,
    month: u32,
    day: u32,
    hour: u32,
    minute: u32,
) -> UnifiedEvent {
    let start = Local
        .with_ymd_and_hms(year, month, day, hour, minute, 0)
        .single()
        .expect("local start");
    UnifiedEvent {
        id: id.into(),
        title: title.into(),
        start_epoch_secs: start.timestamp(),
        end_epoch_secs: start.timestamp() + 3600,
        ..UnifiedEvent::default()
    }
}

fn source(id: &str, account: &str, context: ContextKind, color_hex: &str) -> CalendarSourceConfig {
    CalendarSourceConfig {
        id: id.into(),
        account_id: AccountId(account.into()),
        kind: CalendarSourceKind::IcsFeed,
        context,
        name: id.into(),
        color_hex: color_hex.into(),
        enabled: true,
        writable: false,
        url: String::new(),
        username: None,
    }
}

fn push_timed(
    hub: &mut HubController,
    id: &str,
    title: &str,
    at: (i32, u32, u32, u32, u32),
    account: &str,
) {
    let (year, month, day, hour, minute) = at;
    let start = Local
        .with_ymd_and_hms(year, month, day, hour, minute, 0)
        .single()
        .expect("local start");
    hub.cached_events.push(UnifiedEvent {
        id: id.into(),
        title: title.into(),
        start_epoch_secs: start.timestamp(),
        end_epoch_secs: start.timestamp() + 3600,
        source_accounts: vec![AccountId(account.into())],
        ..UnifiedEvent::default()
    });
}

fn timed_event(id: &str, title: &str, hour: u32, minute: u32) -> UnifiedEvent {
    let start = Local
        .with_ymd_and_hms(2026, 6, 15, hour, minute, 0)
        .single()
        .expect("local start");
    UnifiedEvent {
        id: id.into(),
        title: title.into(),
        start_epoch_secs: start.timestamp(),
        end_epoch_secs: start.timestamp() + 3600,
        ..UnifiedEvent::default()
    }
}

struct ReportedCall {
    account_id: AccountId,
    state: CallState,
}

impl CallProvider for ReportedCall {
    fn account_id(&self) -> &AccountId {
        &self.account_id
    }
    fn call_state(&self) -> Option<CallState> {
        Some(self.state)
    }
    fn place_call(&mut self, _conversation_id: &str) -> Result<(), ProviderError> {
        Ok(())
    }
    fn answer(&mut self) -> Result<(), ProviderError> {
        Ok(())
    }
    fn reject(&mut self) -> Result<(), ProviderError> {
        Ok(())
    }
    fn hangup(&mut self) -> Result<(), ProviderError> {
        Ok(())
    }
    fn set_muted(&mut self, _muted: bool) -> Result<(), ProviderError> {
        Ok(())
    }
}

fn direct_chat(id: &str, account: &str) -> ConversationSummary {
    ConversationSummary {
        id: id.into(),
        account_id: AccountId(account.into()),
        context: ContextKind::Work,
        kind: ConversationKind::Direct,
        title: id.into(),
        unread_count: 0,
        latest_line: String::new(),
        latest_from_self: false,
        presence: None,
        direct_participant_email: None,
        direct_participant_id: None,
    }
}

fn join_link(url: &str) -> MeetingLink {
    MeetingLink {
        platform: MeetingPlatform::Jitsi,
        url: url.into(),
    }
}

fn all_day_event(id: &str, title: &str) -> UnifiedEvent {
    UnifiedEvent {
        id: id.into(),
        title: title.into(),
        all_day_date: Some("2026-06-15".into()),
        ..UnifiedEvent::default()
    }
}

mod browse_lists;
mod call_banner;
mod desktop_notices;
mod draft_line;
mod first_glance;
mod focused_stream;
mod kept_interrupt;
mod provider_mentions;
mod reply_needed;
mod today;
mod today_2;
mod today_3;
mod today_news;
