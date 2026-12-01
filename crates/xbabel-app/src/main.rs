//! Desktop Hub entrypoint (GPUI 3-zone shell backed by `HubController`).

mod controller;

use chrono::{
    DateTime, Datelike, Duration, Local, NaiveDate, NaiveDateTime, NaiveTime, TimeZone, Timelike,
    Utc, Weekday,
};
use controller::{
    CalendarView, EventDraft, HubController, HubSection, MeetingLinkChoice, PaletteItem,
    PaletteOutcome,
};
use gpui_kit::component::{
    StyledExt as _, h_flex,
    input::{Input, InputEvent, InputState},
    v_flex,
};
use gpui_kit::prelude::FluentBuilder as _;
use gpui_kit::*;
use std::path::PathBuf;
use std::time::Duration as StdDuration;
use xbabel_calendar::caldav::{CalDavPreset, discover_caldav_sources};
use xbabel_calendar::google::{
    GOOGLE_CALENDAR_API_BASE, GOOGLE_TOKEN_URL, GoogleOAuthSecret, OAuthLoopbackListener,
    PkceSession, discover_google_calendars, exchange_pkce_code, resolve_google_client_credentials,
};
use xbabel_calendar::layout::{SimpleRepeat, layout_day_events};
use xbabel_calendar::sync::{SYNC_INTERVAL_SECS, fetch_all_enabled_sources};
use xbabel_core::{
    ContextFilter, ContextKind, MeetingPlatform, ProviderKind, RsvpStatus, UnifiedEvent,
};
use xbabel_stage::chromium::{ChromiumStageController, stage_partition_name};
use xbabel_store::{
    CalendarSourceConfig, HubConfig, OsKeyringSecretStore, SecretStore, SqliteHubStore, XdgPaths,
    load_config,
};
use xbabel_teams::session::{TeamsLaunchMode, TeamsSessionManager};
use xbabel_teams::{TeamsAccountKind, TeamsSessionSpec};

const BG_NAVY: u32 = 0x0B132B;
const RAIL_BG: u32 = 0x091024;
const PANEL_BG: u32 = 0x111C3D;
const CARD_BG: u32 = 0x16244C;
const BORDER_HEX: u32 = 0x24366B;
const GOLD: u32 = 0xF5C542;
const TEAL: u32 = 0x2DD4BF;
const AMBER_WARN_BG: u32 = 0x451A03;
const AMBER_WARN_TEXT: u32 = 0xFBBF24;
const DANGER_BG: u32 = 0x7F1D1D;
const TEXT_MAIN: u32 = 0xF8FAFC;
const TEXT_MUTED: u32 = 0x94A3B8;

const COLOR_SWATCHES: [&str; 4] = ["#F5C542", "#2DD4BF", "#FB923C", "#60A5FA"];

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum OnboardingMode {
    AppleIcloud,
    Nextcloud,
    CustomCaldav,
    GoogleCalendar,
    TeamsOrg,
    TeamsPersonal,
    IcsFeed,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum EditorLinkMode {
    None,
    Jitsi,
    GoogleMeet,
    TeamsMeeting,
    Custom,
}

struct XbabelHubView {
    hub: HubController,
    paths: XdgPaths,
    logo_path: PathBuf,
    focus_handle: FocusHandle,
    onboarding_mode: OnboardingMode,
    onboarding_context: ContextKind,
    onboarding_color: &'static str,
    onboarding_status: Option<String>,
    name_input: Entity<InputState>,
    url_input: Entity<InputState>,
    username_input: Entity<InputState>,
    password_input: Entity<InputState>,
    jitsi_base_input: Entity<InputState>,
    sync_in_flight: bool,
    stage_status: Option<String>,
    teams_sessions: TeamsSessionManager,
    // Command Palette state
    palette_open: bool,
    palette_input: Entity<InputState>,
    palette_selected_idx: usize,
    _palette_sub: Subscription,
    // Event editor state
    editor_open: bool,
    editing_event_id: Option<String>,
    ed_title_input: Entity<InputState>,
    ed_date_input: Entity<InputState>,
    ed_start_input: Entity<InputState>,
    ed_end_input: Entity<InputState>,
    ed_location_input: Entity<InputState>,
    ed_custom_link_input: Entity<InputState>,
    ed_repeat: SimpleRepeat,
    ed_link_mode: EditorLinkMode,
    ed_extra_sources: Vec<String>,
    editor_status: Option<String>,
}

impl XbabelHubView {
    fn new(
        hub: HubController,
        paths: XdgPaths,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Self {
        let logo_path = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
            .join("../../assets/icons/xbabel-128.png");
        let focus_handle = cx.focus_handle();

        let name_input = cx.new(|cx| InputState::new(window, cx).placeholder("z. B. iCloud Privat"));
        let url_input = cx.new(|cx| {
            InputState::new(window, cx)
                .default_value(CalDavPreset::AppleIcloud.default_url())
                .placeholder("https://caldav.icloud.com")
        });
        let username_input =
            cx.new(|cx| InputState::new(window, cx).placeholder("Apple-ID / Benutzername"));
        let password_input =
            cx.new(|cx| InputState::new(window, cx).placeholder("App-spezifisches Passwort"));
        password_input.update(cx, |input, cx| input.toggle_masked(window, cx));

        let today_str = Local::now().date_naive().format("%Y-%m-%d").to_string();
        let ed_title_input = cx.new(|cx| InputState::new(window, cx).placeholder("Termin-Titel"));
        let ed_date_input = cx.new(|cx| InputState::new(window, cx).default_value(today_str));
        let ed_start_input = cx.new(|cx| InputState::new(window, cx).default_value("10:00"));
        let ed_end_input = cx.new(|cx| InputState::new(window, cx).default_value("11:00"));
        let ed_location_input =
            cx.new(|cx| InputState::new(window, cx).placeholder("Ort / Raum (optional)"));
        let ed_custom_link_input =
            cx.new(|cx| InputState::new(window, cx).placeholder("https://zoom.us/j/..."));
        let palette_input = cx.new(|cx| {
            InputState::new(window, cx).placeholder("Termine durchsuchen oder Befehl eingeben…")
        });
        let _palette_sub = cx.subscribe(&palette_input, |this: &mut Self, _, event: &InputEvent, cx| {
            if matches!(event, InputEvent::Change) {
                this.palette_selected_idx = 0;
                cx.notify();
            }
        });

        let teams_sessions = TeamsSessionManager::new(paths.profiles_dir.clone());
        let jitsi_default = hub.config().default_jitsi_base_url.clone();
        let jitsi_base_input = cx.new(|cx| {
            InputState::new(window, cx)
                .default_value(jitsi_default)
                .placeholder("https://meet.jit.si")
        });
        let mut view = Self {
            hub,
            paths,
            logo_path,
            focus_handle,
            onboarding_mode: OnboardingMode::AppleIcloud,
            onboarding_context: ContextKind::Personal,
            onboarding_color: COLOR_SWATCHES[0],
            onboarding_status: None,
            name_input,
            url_input,
            username_input,
            password_input,
            jitsi_base_input,
            sync_in_flight: false,
            stage_status: None,
            teams_sessions,
            palette_open: false,
            palette_input,
            palette_selected_idx: 0,
            _palette_sub,
            editor_open: false,
            editing_event_id: None,
            ed_title_input,
            ed_date_input,
            ed_start_input,
            ed_end_input,
            ed_location_input,
            ed_custom_link_input,
            ed_repeat: SimpleRepeat::None,
            ed_link_mode: EditorLinkMode::None,
            ed_extra_sources: Vec::new(),
            editor_status: None,
        };

        if !view.hub.config().calendar_sources.is_empty() {
            view.trigger_sync(cx);
        }
        view.poll_and_notify_reminders(cx);
        cx.spawn(async move |this, cx| {
            loop {
                cx.background_executor()
                    .timer(StdDuration::from_secs(SYNC_INTERVAL_SECS))
                    .await;
                let keep_going = this
                    .update(cx, |view, cx| {
                        if !view.hub.config().calendar_sources.is_empty() {
                            view.trigger_sync(cx);
                        }
                    })
                    .is_ok();
                if !keep_going {
                    break;
                }
            }
        })
        .detach();
        cx.spawn(async move |this, cx| {
            let mut ticks: u64 = 0;
            loop {
                cx.background_executor()
                    .timer(StdDuration::from_secs(1))
                    .await;
                ticks = ticks.wrapping_add(1);
                let keep_going = this
                    .update(cx, |view, cx| {
                        if view.hub.active_stage().is_some() {
                            cx.notify();
                        }
                        if ticks.is_multiple_of(15) {
                            view.poll_and_notify_reminders(cx);
                        }
                    })
                    .is_ok();
                if !keep_going {
                    break;
                }
            }
        })
        .detach();

        view
    }

    fn palette_results(&self, cx: &App) -> Vec<PaletteItem> {
        let query = self.palette_input.read(cx).value().to_string();
        self.hub.search_palette(&query).unwrap_or_default()
    }

    fn open_palette(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        self.palette_open = true;
        self.palette_selected_idx = 0;
        self.palette_input
            .update(cx, |input, cx| input.set_value("", window, cx));
        let input_focus = self.palette_input.read(cx).focus_handle(cx);
        window.focus(&input_focus, cx);
        cx.notify();
    }

    fn close_palette(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        self.palette_open = false;
        self.palette_selected_idx = 0;
        window.focus(&self.focus_handle, cx);
        cx.notify();
    }

    fn move_palette_selection(&mut self, delta: isize, cx: &mut Context<Self>) {
        let len = self.palette_results(cx).len();
        if len == 0 {
            self.palette_selected_idx = 0;
            return;
        }
        let cur = self.palette_selected_idx.min(len - 1) as isize;
        let next = (cur + delta).rem_euclid(len as isize) as usize;
        self.palette_selected_idx = next;
        cx.notify();
    }

    fn execute_selected_palette_item(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let results = self.palette_results(cx);
        let idx = self
            .palette_selected_idx
            .min(results.len().saturating_sub(1));
        if let Some(item) = results.get(idx).cloned() {
            self.run_palette_item(&item, window, cx);
        }
    }

    fn run_palette_item(
        &mut self,
        item: &PaletteItem,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let now_secs = Utc::now().timestamp();
        let res = self.hub.execute_palette_item(item, now_secs);
        self.close_palette(window, cx);
        match res {
            Ok(PaletteOutcome::OpenNewEventEditor) => self.open_new_event_editor(window, cx),
            Ok(PaletteOutcome::TriggerSync) => self.trigger_sync(cx),
            Ok(PaletteOutcome::JoinedMeeting(_)) => self.stage_status = None,
            Ok(PaletteOutcome::NoNextMeeting) => {
                self.stage_status = Some(String::from("Kein anstehendes Meeting mit Link gefunden"));
            }
            Ok(
                PaletteOutcome::JumpedToEvent(_)
                | PaletteOutcome::SwitchedContext(_)
                | PaletteOutcome::JumpedToday,
            ) => {}
            Err(err) => self.stage_status = Some(err.to_string()),
        }
        cx.notify();
    }

    fn open_new_event_editor(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let date_str = self.hub.anchor_date().format("%Y-%m-%d").to_string();
        self.editing_event_id = None;
        self.editor_open = true;
        self.editor_status = None;
        self.ed_repeat = SimpleRepeat::None;
        self.ed_link_mode = EditorLinkMode::None;
        self.ed_extra_sources.clear();
        self.ed_title_input
            .update(cx, |i, cx| i.set_value("", window, cx));
        self.ed_date_input
            .update(cx, |i, cx| i.set_value(date_str, window, cx));
        self.ed_start_input
            .update(cx, |i, cx| i.set_value("10:00", window, cx));
        self.ed_end_input
            .update(cx, |i, cx| i.set_value("11:00", window, cx));
        self.ed_location_input
            .update(cx, |i, cx| i.set_value("", window, cx));
        self.ed_custom_link_input
            .update(cx, |i, cx| i.set_value("", window, cx));
    }

    fn open_edit_event_editor(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let Some(ev) = self.hub.selected_event().cloned() else {
            return;
        };
        if ev.read_only {
            return;
        }
        let local_start = DateTime::from_timestamp(ev.start_epoch_secs, 0)
            .map(|dt| dt.with_timezone(&Local))
            .unwrap_or_else(Local::now);
        let local_end = DateTime::from_timestamp(ev.end_epoch_secs, 0)
            .map(|dt| dt.with_timezone(&Local))
            .unwrap_or(local_start + Duration::hours(1));

        self.editing_event_id = Some(ev.id.clone());
        self.editor_open = true;
        self.editor_status = None;
        self.ed_repeat = SimpleRepeat::None;
        self.ed_extra_sources.clear();
        self.ed_title_input
            .update(cx, |i, cx| i.set_value(ev.title, window, cx));
        self.ed_date_input.update(cx, |i, cx| {
            i.set_value(local_start.format("%Y-%m-%d").to_string(), window, cx)
        });
        self.ed_start_input.update(cx, |i, cx| {
            i.set_value(local_start.format("%H:%M").to_string(), window, cx)
        });
        self.ed_end_input.update(cx, |i, cx| {
            i.set_value(local_end.format("%H:%M").to_string(), window, cx)
        });
        self.ed_location_input.update(cx, |i, cx| {
            i.set_value(ev.location.unwrap_or_default(), window, cx)
        });
        if let Some(link) = ev.meeting_links.first() {
            if link.platform == MeetingPlatform::Jitsi {
                self.ed_link_mode = EditorLinkMode::Jitsi;
                self.ed_custom_link_input
                    .update(cx, |i, cx| i.set_value("", window, cx));
            } else if link.platform == MeetingPlatform::GoogleMeet {
                self.ed_link_mode = EditorLinkMode::GoogleMeet;
                self.ed_custom_link_input
                    .update(cx, |i, cx| i.set_value("", window, cx));
            } else if link.platform == MeetingPlatform::Teams {
                self.ed_link_mode = EditorLinkMode::TeamsMeeting;
                self.ed_custom_link_input
                    .update(cx, |i, cx| i.set_value("", window, cx));
            } else {
                self.ed_link_mode = EditorLinkMode::Custom;
                self.ed_custom_link_input
                    .update(cx, |i, cx| i.set_value(link.url.clone(), window, cx));
            }
        } else {
            self.ed_link_mode = EditorLinkMode::None;
            self.ed_custom_link_input
                .update(cx, |i, cx| i.set_value("", window, cx));
        }
    }

    fn save_event_editor(&mut self, cx: &mut Context<Self>) {
        let title = self.ed_title_input.read(cx).value().trim().to_string();
        if title.is_empty() {
            self.editor_status = Some("Bitte einen Termin-Titel eingeben.".into());
            return;
        }
        let date_str = self.ed_date_input.read(cx).value().trim().to_string();
        let start_str = self.ed_start_input.read(cx).value().trim().to_string();
        let end_str = self.ed_end_input.read(cx).value().trim().to_string();

        let Ok(date) = NaiveDate::parse_from_str(&date_str, "%Y-%m-%d") else {
            self.editor_status = Some("Datum bitte im Format YYYY-MM-DD eingeben.".into());
            return;
        };
        let Ok(start_t) = NaiveTime::parse_from_str(&start_str, "%H:%M") else {
            self.editor_status = Some("Startzeit bitte im Format HH:MM eingeben.".into());
            return;
        };
        let Ok(end_t) = NaiveTime::parse_from_str(&end_str, "%H:%M") else {
            self.editor_status = Some("Endzeit bitte im Format HH:MM eingeben.".into());
            return;
        };

        let start_utc = Local
            .from_local_datetime(&NaiveDateTime::new(date, start_t))
            .single()
            .map(|dt| dt.with_timezone(&Utc).timestamp())
            .unwrap_or(0);
        let end_utc = Local
            .from_local_datetime(&NaiveDateTime::new(date, end_t))
            .single()
            .map(|dt| dt.with_timezone(&Utc).timestamp())
            .unwrap_or(start_utc + 3600)
            .max(start_utc + 300);

        let location = {
            let loc = self.ed_location_input.read(cx).value().trim().to_string();
            (!loc.is_empty()).then_some(loc)
        };
        let meeting_link = match self.ed_link_mode {
            EditorLinkMode::None => MeetingLinkChoice::None,
            EditorLinkMode::Jitsi => MeetingLinkChoice::Jitsi,
            EditorLinkMode::GoogleMeet => MeetingLinkChoice::GoogleMeet,
            EditorLinkMode::TeamsMeeting => MeetingLinkChoice::TeamsMeeting,
            EditorLinkMode::Custom => {
                MeetingLinkChoice::Custom(self.ed_custom_link_input.read(cx).value().to_string())
            }
        };

        let draft = EventDraft {
            title,
            start_epoch_secs: start_utc,
            end_epoch_secs: end_utc,
            location,
            description: None,
            repeat: self.ed_repeat,
            meeting_link,
            extra_target_source_ids: self.ed_extra_sources.clone(),
        };

        let res = match self.editing_event_id.clone() {
            Some(id) => self.hub.update_event(&id, draft),
            None => self.hub.create_event(draft),
        };
        match res {
            Ok(_) => {
                self.editor_open = false;
                self.editing_event_id = None;
                self.editor_status = None;
            }
            Err(err) => self.editor_status = Some(format!("Speichern fehlgeschlagen: {err}")),
        }
    }

    fn select_onboarding_mode(
        &mut self,
        mode: OnboardingMode,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        self.onboarding_mode = mode;
        self.onboarding_status = None;
        let default_url = match mode {
            OnboardingMode::AppleIcloud => CalDavPreset::AppleIcloud.default_url(),
            OnboardingMode::Nextcloud => CalDavPreset::Nextcloud.default_url(),
            OnboardingMode::CustomCaldav => CalDavPreset::Custom.default_url(),
            OnboardingMode::GoogleCalendar => GOOGLE_CALENDAR_API_BASE,
            OnboardingMode::TeamsOrg => "https://teams.cloud.microsoft/",
            OnboardingMode::TeamsPersonal => "https://teams.live.com/v2/",
            OnboardingMode::IcsFeed => "https://example.com/calendar.ics",
        };
        self.url_input
            .update(cx, |input, cx| input.set_value(default_url, window, cx));
        if mode == OnboardingMode::GoogleCalendar {
            let env_id = std::env::var("XBABEL_GOOGLE_CLIENT_ID").unwrap_or_default();
            let env_secret = std::env::var("XBABEL_GOOGLE_CLIENT_SECRET").unwrap_or_default();
            self.username_input
                .update(cx, |input, cx| input.set_value(env_id, window, cx));
            self.password_input
                .update(cx, |input, cx| input.set_value(env_secret, window, cx));
        } else if mode == OnboardingMode::TeamsOrg {
            self.onboarding_context = ContextKind::Work;
        } else if mode == OnboardingMode::TeamsPersonal {
            self.onboarding_context = ContextKind::Personal;
        }
    }

    fn launch_teams_session(&mut self, spec: &TeamsSessionSpec, mode: TeamsLaunchMode) {
        match self.teams_sessions.start_session(spec, mode) {
            Ok(port) => {
                let mode_label = match mode {
                    TeamsLaunchMode::Visible => "Visible-Login",
                    TeamsLaunchMode::Headless => "Headless",
                };
                self.onboarding_status = Some(format!(
                    "Teams Session '{}' ({mode_label}, CDP :{port}) gestartet — zero tokens auf Disk.",
                    spec.partition_name
                ));
            }
            Err(err) => self.onboarding_status = Some(format!("Teams Start fehlgeschlagen: {err}")),
        }
    }

    fn probe_teams_account_session(&mut self, account_id: &xbabel_core::AccountId) {
        match self.teams_sessions.probe(account_id) {
            Ok(probe) => {
                let health = match probe.session_health() {
                    xbabel_core::SessionHealth::Connected => "Connected",
                    xbabel_core::SessionHealth::NeedsSignIn => "NeedsSignIn",
                    xbabel_core::SessionHealth::Offline => "Offline",
                };
                self.onboarding_status = Some(format!(
                    "Teams Probe ({}): {health} | MSAL Keys={} | Cookie msal.cache.encryption={}",
                    account_id.0, probe.storage.msal_keys, probe.has_msal_encryption_cookie
                ));
            }
            Err(err) => self.onboarding_status = Some(format!("Teams Probe: {err}")),
        }
    }

    fn submit_onboarding(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let name = self.name_input.read(cx).value().trim().to_string();
        let raw_url = self.url_input.read(cx).value().trim().to_string();
        let username = self.username_input.read(cx).value().trim().to_string();
        let password = self.password_input.read(cx).value().trim().to_string();

        if matches!(
            self.onboarding_mode,
            OnboardingMode::TeamsOrg | OnboardingMode::TeamsPersonal
        ) {
            let kind = if self.onboarding_mode == OnboardingMode::TeamsOrg {
                TeamsAccountKind::Org
            } else {
                TeamsAccountKind::Personal
            };
            let display = if name.is_empty() {
                match kind {
                    TeamsAccountKind::Org => String::from("Teams Org"),
                    TeamsAccountKind::Personal => String::from("Teams Privat"),
                }
            } else {
                name
            };
            match self
                .hub
                .add_teams_account(&display, kind, self.onboarding_context)
            {
                Ok(spec) => {
                    self.launch_teams_session(&spec, TeamsLaunchMode::Visible);
                }
                Err(err) => {
                    self.onboarding_status = Some(format!("Teams-Konto speichern fehlgeschlagen: {err}"));
                }
            }
            return;
        }

        if self.onboarding_mode == OnboardingMode::GoogleCalendar {
            let (client_id, client_secret) =
                match resolve_google_client_credentials(Some(&username), Some(&password)) {
                    Ok(creds) => creds,
                    Err(err) => {
                        self.onboarding_status = Some(err);
                        return;
                    }
                };
            let listener = match OAuthLoopbackListener::bind() {
                Ok(l) => l,
                Err(err) => {
                    self.onboarding_status = Some(err);
                    return;
                }
            };
            let redirect_uri = listener.redirect_uri();
            let pkce = PkceSession::generate();
            let auth_url = pkce.authorize_url(&client_id, &redirect_uri);
            let _ = std::process::Command::new("xdg-open").arg(&auth_url).spawn();

            let display = if name.is_empty() {
                String::from("Google Calendar")
            } else {
                name
            };
            let context = self.onboarding_context;
            self.onboarding_status = Some(
                "Browser geöffnet — bitte Google OAuth im Browser bestätigen (Timeout 120s)…".into(),
            );

            cx.spawn(async move |this, cx| {
                let result = cx
                    .background_executor()
                    .spawn(async move {
                        let code = listener.wait_for_code(&pkce.state, StdDuration::from_secs(120))?;
                        let tokens = exchange_pkce_code(
                            GOOGLE_TOKEN_URL,
                            &client_id,
                            client_secret.as_deref(),
                            &code,
                            &redirect_uri,
                            &pkce.verifier,
                        )?;
                        let refresh_token = tokens.refresh_token.ok_or_else(|| {
                            String::from("Google hat keinen Refresh-Token zurückgegeben")
                        })?;
                        let calendars =
                            discover_google_calendars(GOOGLE_CALENDAR_API_BASE, &tokens.access_token)?;
                        let oauth_secret = GoogleOAuthSecret {
                            client_id,
                            client_secret,
                            refresh_token,
                            token_endpoint: None,
                        };
                        Ok::<_, String>((oauth_secret, calendars))
                    })
                    .await;

                let _ = this.update(cx, |view, cx| {
                    match result {
                        Ok((oauth_secret, calendars)) => {
                            let count = calendars.len();
                            match view.hub.add_google_calendar_sources(
                                display.clone(),
                                None,
                                context,
                                &oauth_secret,
                                GOOGLE_CALENDAR_API_BASE,
                                calendars,
                            ) {
                                Ok(_) => {
                                    view.onboarding_status = Some(format!(
                                        "{count} Google-Kalender für '{display}' verbunden (Refresh-Token im SecretStore)."
                                    ));
                                    view.trigger_sync(cx);
                                }
                                Err(err) => {
                                    view.onboarding_status =
                                        Some(format!("Google-Speichern fehlgeschlagen: {err}"));
                                }
                            }
                        }
                        Err(err) => {
                            view.onboarding_status = Some(format!("Google OAuth fehlgeschlagen: {err}"));
                        }
                    }
                    cx.notify();
                });
            })
            .detach();
            return;
        }

        if raw_url.is_empty() {
            self.onboarding_status = Some("Bitte eine URL eingeben.".into());
            return;
        }

        if self.onboarding_mode == OnboardingMode::IcsFeed {
            let display = if name.is_empty() {
                "ICS-Kalender".to_string()
            } else {
                name
            };
            match self.hub.add_ics_source(
                &display,
                &raw_url,
                self.onboarding_context,
                self.onboarding_color,
            ) {
                Ok(_) => {
                    self.onboarding_status = Some(format!("ICS-Abo '{display}' hinzugefügt."));
                    self.name_input
                        .update(cx, |input, cx| input.set_value("", window, cx));
                    self.trigger_sync(cx);
                }
                Err(err) => self.onboarding_status = Some(format!("Fehler: {err}")),
            }
            return;
        }

        if username.is_empty() || password.is_empty() {
            self.onboarding_status =
                Some("Für CalDAV bitte Benutzername und Passwort eingeben.".into());
            return;
        }

        let preset = match self.onboarding_mode {
            OnboardingMode::AppleIcloud => CalDavPreset::AppleIcloud,
            OnboardingMode::Nextcloud => CalDavPreset::Nextcloud,
            OnboardingMode::CustomCaldav => CalDavPreset::Custom,
            OnboardingMode::GoogleCalendar
            | OnboardingMode::TeamsOrg
            | OnboardingMode::TeamsPersonal
            | OnboardingMode::IcsFeed => return,
        };
        let normalized_url = preset.normalize_url(&raw_url);
        let display = if name.is_empty() {
            username.clone()
        } else {
            name
        };
        let context = self.onboarding_context;
        self.onboarding_status = Some("Verbinde und suche Kalender…".into());

        cx.spawn(async move |this, cx| {
            let user_for_task = username.clone();
            let pass_for_task = password.clone();
            let result = cx
                .background_executor()
                .spawn(async move {
                    discover_caldav_sources(&normalized_url, &user_for_task, &pass_for_task)
                })
                .await;

            let _ = this.update(cx, |view, cx| {
                match result {
                    Ok(calendars) if calendars.is_empty() => {
                        view.onboarding_status =
                            Some("Verbunden, aber keine Kalender gefunden.".into());
                    }
                    Ok(calendars) => {
                        let count = calendars.len();
                        match view.hub.add_caldav_sources(
                            &display,
                            &username,
                            &password,
                            context,
                            calendars,
                        ) {
                            Ok(_) => {
                                view.onboarding_status = Some(format!(
                                    "{count} Kalender für '{display}' verbunden (Passwort im OS-Keyring)."
                                ));
                                view.trigger_sync(cx);
                            }
                            Err(err) => {
                                view.onboarding_status =
                                    Some(format!("Speichern fehlgeschlagen: {err}"));
                            }
                        }
                    }
                    Err(err) => {
                        view.onboarding_status =
                            Some(format!("CalDAV-Verbindung fehlgeschlagen: {err}"));
                    }
                }
                cx.notify();
            });
        })
        .detach();
    }

    fn trigger_sync(&mut self, cx: &mut Context<Self>) {
        if self.sync_in_flight {
            return;
        }
        self.sync_in_flight = true;
        let config_snapshot: HubConfig = self.hub.config().clone();
        let now_secs = Utc::now().timestamp();

        cx.spawn(async move |this, cx| {
            let (events, synced, errors) = cx
                .background_executor()
                .spawn(async move {
                    let secrets = OsKeyringSecretStore;
                    let _ = &secrets as &dyn SecretStore;
                    fetch_all_enabled_sources(&config_snapshot, &secrets, now_secs)
                })
                .await;

            let _ = this.update(cx, |view, cx| {
                view.sync_in_flight = false;
                let _ = view
                    .hub
                    .apply_fetched_sync(events, synced, errors, now_secs);
                view.poll_and_notify_reminders(cx);
                cx.notify();
            });
        })
        .detach();
    }

    fn join_meeting(&mut self, event_id: &str, cx: &mut Context<Self>) {
        self.hub.select_event(event_id);
        let now_secs = Utc::now().timestamp();
        match self.hub.join_event_meeting(event_id, now_secs) {
            Ok(_) => self.stage_status = None,
            Err(err) => self.stage_status = Some(err.to_string()),
        }
        cx.notify();
    }

    fn toggle_stage_mute(&mut self, cx: &mut Context<Self>) {
        match self.hub.toggle_stage_mute() {
            Ok(status) => self.stage_status = Some(format!("Mikrofon: {status}")),
            Err(err) => self.stage_status = Some(err.to_string()),
        }
        cx.notify();
    }

    fn leave_stage(&mut self, cx: &mut Context<Self>) {
        match self.hub.leave_stage() {
            Ok(()) => self.stage_status = None,
            Err(err) => self.stage_status = Some(err.to_string()),
        }
        cx.notify();
    }

    fn poll_and_notify_reminders(&mut self, cx: &mut Context<Self>) {
        let now_secs = Utc::now().timestamp();
        let local_hour = Local::now().hour() as u8;
        let due = self.hub.poll_reminders(now_secs, local_hour);
        for rem in &due {
            let mins = (rem.seconds_until_start + 59) / 60;
            let body = if let Some(link) = &rem.primary_link {
                format!("Beginnt in ~{mins} Min ({})", platform_label(link.platform))
            } else {
                format!("Beginnt in ~{mins} Min")
            };
            let _ = notify_rust::Notification::new()
                .summary(&format!("xbabel: {}", rem.title))
                .body(&body)
                .show();
        }
        if !due.is_empty() || self.hub.active_reminder().is_some() {
            cx.notify();
        }
    }

    fn pill_button<
        T: Into<ElementId>,
        U: Into<SharedString>,
        V: Fn(&mut Self, &mut Window, &mut Context<Self>) + 'static,
    >(
        id: T,
        label: U,
        active: bool,
        on_click: V,
        cx: &mut Context<Self>,
    ) -> impl IntoElement + use<T, U, V> {
        let (bg, fg) = if active {
            (GOLD, BG_NAVY)
        } else {
            (CARD_BG, TEXT_MAIN)
        };
        div()
            .id(id)
            .px_3()
            .py_2()
            .rounded_md()
            .bg(rgb(bg))
            .text_color(rgb(fg))
            .text_xs()
            .font_semibold()
            .cursor_pointer()
            .on_click(cx.listener(move |this, _, window, cx| {
                on_click(this, window, cx);
                cx.notify();
            }))
            .child(label.into())
    }

    fn render_rail(&self, cx: &mut Context<Self>) -> impl IntoElement {
        let filter = self.hub.context_filter();
        let section = self.hub.section();

        v_flex()
            .w(px(220.))
            .h_full()
            .bg(rgb(RAIL_BG))
            .border_r_1()
            .border_color(rgb(BORDER_HEX))
            .p_4()
            .justify_between()
            .child(
                v_flex()
                    .gap_4()
                    .child(
                        h_flex()
                            .items_center()
                            .gap_2()
                            .child(img(self.logo_path.clone()).w(px(32.)).h(px(32.)))
                            .child(
                                div()
                                    .text_base()
                                    .font_bold()
                                    .text_color(rgb(GOLD))
                                    .child("xbabel"),
                            ),
                    )
                    .child(Self::pill_button(
                        "rail-palette",
                        "Suche / Befehle (Ctrl+K)",
                        self.palette_open,
                        |this, window, cx| {
                            if this.palette_open {
                                this.close_palette(window, cx);
                            } else {
                                this.open_palette(window, cx);
                            }
                        },
                        cx,
                    ))
                    .child(
                        v_flex()
                            .gap_1()
                            .child(
                                div()
                                    .text_xs()
                                    .font_semibold()
                                    .text_color(rgb(TEXT_MUTED))
                                    .child("KONTEXT"),
                            )
                            .child(
                                h_flex()
                                    .gap_1()
                                    .child(Self::pill_button(
                                        "ctx-all",
                                        "Alle",
                                        filter == ContextFilter::All,
                                        |this, _, _| this.hub.set_context_filter(ContextFilter::All),
                                        cx,
                                    ))
                                    .child(Self::pill_button(
                                        "ctx-work",
                                        "Arbeit",
                                        filter == ContextFilter::Work,
                                        |this, _, _| this.hub.set_context_filter(ContextFilter::Work),
                                        cx,
                                    ))
                                    .child(Self::pill_button(
                                        "ctx-pers",
                                        "Privat",
                                        filter == ContextFilter::Personal,
                                        |this, _, _| {
                                            this.hub.set_context_filter(ContextFilter::Personal)
                                        },
                                        cx,
                                    )),
                            ),
                    )
                    .child(
                        v_flex()
                            .gap_1()
                            .child(
                                div()
                                    .text_xs()
                                    .font_semibold()
                                    .text_color(rgb(TEXT_MUTED))
                                    .child("BEREICHE"),
                            )
                            .child(Self::pill_button(
                                "nav-cal",
                                "Kalender",
                                section == HubSection::Calendar,
                                |this, _, _| this.hub.set_section(HubSection::Calendar),
                                cx,
                            ))
                            .child(Self::pill_button(
                                "nav-chats",
                                "Chats (bald)",
                                section == HubSection::Chats,
                                |this, _, _| this.hub.set_section(HubSection::Chats),
                                cx,
                            ))
                            .child(Self::pill_button(
                                "nav-calls",
                                "Calls (bald)",
                                section == HubSection::Calls,
                                |this, _, _| this.hub.set_section(HubSection::Calls),
                                cx,
                            )),
                    ),
            )
            .child(
                v_flex()
                    .gap_2()
                    .child(Self::pill_button(
                        "nav-settings",
                        "Accounts & Settings",
                        section == HubSection::Settings,
                        |this, _, _| this.hub.set_section(HubSection::Settings),
                        cx,
                    ))
                    .child(div().text_xs().text_color(rgb(TEXT_MUTED)).child(format!(
                        "Quellen: {} ({} aktiv)",
                        self.hub.config().calendar_sources.len(),
                        self.hub
                            .config()
                            .calendar_sources
                            .iter()
                            .filter(|s| s.enabled)
                            .count()
                    ))),
            )
    }

    fn render_event_editor(&self, cx: &mut Context<Self>) -> impl IntoElement {
        let writable_ids_names: Vec<(String, String)> = self
            .hub
            .writable_sources_for_active_context()
            .into_iter()
            .map(|s| (s.id.clone(), s.name.clone()))
            .collect();
        let repeats = [
            SimpleRepeat::None,
            SimpleRepeat::Daily,
            SimpleRepeat::Weekly,
            SimpleRepeat::Monthly,
        ];

        let mut repeat_buttons = Vec::with_capacity(repeats.len());
        for (idx, rep) in repeats.into_iter().enumerate() {
            repeat_buttons.push(Self::pill_button(
                ("ed-rep", idx),
                rep.label(),
                self.ed_repeat == rep,
                move |this, _, _| this.ed_repeat = rep,
                cx,
            ));
        }

        let mut extra_buttons = Vec::with_capacity(writable_ids_names.len());
        for (idx, (sid, sname)) in writable_ids_names.into_iter().enumerate() {
            let active = self.ed_extra_sources.contains(&sid);
            extra_buttons.push(Self::pill_button(
                ("ed-extra", idx),
                sname,
                active,
                move |this, _, _| {
                    if let Some(pos) = this.ed_extra_sources.iter().position(|x| x == &sid) {
                        this.ed_extra_sources.remove(pos);
                    } else {
                        this.ed_extra_sources.push(sid.clone());
                    }
                },
                cx,
            ));
        }

        v_flex()
            .p_4()
            .rounded_lg()
            .bg(rgb(PANEL_BG))
            .border_1()
            .border_color(rgb(GOLD))
            .gap_3()
            .child(
                h_flex()
                    .items_center()
                    .justify_between()
                    .child(
                        div()
                            .text_sm()
                            .font_bold()
                            .text_color(rgb(GOLD))
                            .child(if self.editing_event_id.is_some() {
                                "Termin bearbeiten"
                            } else {
                                "Neuer Termin"
                            }),
                    )
                    .child(Self::pill_button(
                        "ed-cancel",
                        "Abbrechen",
                        false,
                        |this, _, _| this.editor_open = false,
                        cx,
                    )),
            )
            .child(Input::new(&self.ed_title_input))
            .child(
                h_flex()
                    .gap_2()
                    .child(div().flex_1().child(Input::new(&self.ed_date_input)))
                    .child(div().w(px(110.)).child(Input::new(&self.ed_start_input)))
                    .child(div().w(px(110.)).child(Input::new(&self.ed_end_input))),
            )
            .child(Input::new(&self.ed_location_input))
            .child(
                h_flex()
                    .gap_2()
                    .items_center()
                    .child(div().text_xs().text_color(rgb(TEXT_MUTED)).child("Wiederholung:"))
                    .children(repeat_buttons),
            )
            .child(
                h_flex()
                    .gap_2()
                    .items_center()
                    .child(div().text_xs().text_color(rgb(TEXT_MUTED)).child("Online-Meeting:"))
                    .child(Self::pill_button(
                        "ed-link-none",
                        "Kein Link",
                        self.ed_link_mode == EditorLinkMode::None,
                        |this, _, _| this.ed_link_mode = EditorLinkMode::None,
                        cx,
                    ))
                    .child(Self::pill_button(
                        "ed-link-jitsi",
                        "Jitsi-Raum",
                        self.ed_link_mode == EditorLinkMode::Jitsi,
                        |this, _, _| this.ed_link_mode = EditorLinkMode::Jitsi,
                        cx,
                    ))
                    .child(Self::pill_button(
                        "ed-link-meet",
                        "Google Meet",
                        self.ed_link_mode == EditorLinkMode::GoogleMeet,
                        |this, _, _| this.ed_link_mode = EditorLinkMode::GoogleMeet,
                        cx,
                    ))
                    .child(Self::pill_button(
                        "ed-link-teams",
                        "Teams-Meeting",
                        self.ed_link_mode == EditorLinkMode::TeamsMeeting,
                        |this, _, _| this.ed_link_mode = EditorLinkMode::TeamsMeeting,
                        cx,
                    ))
                    .child(Self::pill_button(
                        "ed-link-custom",
                        "Eigene URL",
                        self.ed_link_mode == EditorLinkMode::Custom,
                        |this, _, _| this.ed_link_mode = EditorLinkMode::Custom,
                        cx,
                    )),
            )
            .when(self.ed_link_mode == EditorLinkMode::Custom, |el| {
                el.child(Input::new(&self.ed_custom_link_input))
            })
            .when(!extra_buttons.is_empty(), |el| {
                el.child(
                    h_flex()
                        .gap_2()
                        .items_center()
                        .child(
                            div()
                                .text_xs()
                                .text_color(rgb(TEXT_MUTED))
                                .child("Zusätzliche Zielkalender:"),
                        )
                        .children(extra_buttons),
                )
            })
            .child(
                h_flex()
                    .gap_3()
                    .items_center()
                    .child(Self::pill_button(
                        "ed-save",
                        "Termin speichern",
                        true,
                        |this, _, cx| this.save_event_editor(cx),
                        cx,
                    ))
                    .when_some(self.editor_status.clone(), |el, status| {
                        el.child(div().text_xs().text_color(rgb(AMBER_WARN_TEXT)).child(status))
                    }),
            )
    }

    fn render_day_columns(
        &self,
        events: &[&UnifiedEvent],
        selected_id: Option<&str>,
        cx: &mut Context<Self>,
    ) -> impl IntoElement {
        let all_day: Vec<&UnifiedEvent> = events
            .iter()
            .copied()
            .filter(|e| e.all_day_date.is_some())
            .collect();
        let positioned = layout_day_events(events);

        v_flex()
            .flex_1()
            .gap_3()
            .when(!all_day.is_empty(), |el| {
                el.child(
                    h_flex().gap_2().children(all_day.into_iter().enumerate().map(
                        |(idx, ev)| {
                            let ev_id = ev.id.clone();
                            let border = if selected_id == Some(ev.id.as_str()) {
                                GOLD
                            } else {
                                BORDER_HEX
                            };
                            div()
                                .id(("ad-ev", idx))
                                .px_3()
                                .py_1()
                                .rounded_md()
                                .bg(rgb(CARD_BG))
                                .border_1()
                                .border_color(rgb(border))
                                .text_xs()
                                .font_semibold()
                                .cursor_pointer()
                                .on_click(cx.listener(move |this, _, _, cx| {
                                    this.hub.select_event(&ev_id);
                                    cx.notify();
                                }))
                                .child(format!("Ganztägig: {}", ev.title))
                        },
                    )),
                )
            })
            .child(
                div()
                    .relative()
                    .w_full()
                    .h(px(520.))
                    .rounded_lg()
                    .bg(rgb(PANEL_BG))
                    .border_1()
                    .border_color(rgb(BORDER_HEX))
                    .children(positioned.into_iter().enumerate().map(|(idx, pos)| {
                        let ev = pos.event;
                        let ev_id = ev.id.clone();
                        let border = if selected_id == Some(ev.id.as_str()) {
                            GOLD
                        } else {
                            BORDER_HEX
                        };
                        let local_start = DateTime::from_timestamp(ev.start_epoch_secs, 0)
                            .map(|dt| dt.with_timezone(&Local))
                            .unwrap_or_else(Local::now);
                        let minute_of_day =
                            (local_start.format("%H").to_string().parse::<f32>().unwrap_or(9.0)
                                * 60.0)
                                + local_start.format("%M").to_string().parse::<f32>().unwrap_or(0.0);
                        let top_px = ((minute_of_day - 360.0).max(0.0) / 960.0 * 480.0).min(440.0);
                        let dur_mins =
                            ((ev.end_epoch_secs - ev.start_epoch_secs) as f32 / 60.0).max(30.0);
                        let height_px = (dur_mins / 960.0 * 480.0).clamp(44.0, 220.0);
                        let col_width = 1.0 / pos.column_count.max(1) as f32;
                        let left_frac = col_width * pos.column as f32;

                        div()
                            .id(("day-col-ev", idx))
                            .absolute()
                            .top(px(top_px + 8.0))
                            .left(relative(left_frac))
                            .w(relative(col_width))
                            .h(px(height_px))
                            .p_2()
                            .rounded_md()
                            .bg(rgb(CARD_BG))
                            .border_1()
                            .border_color(rgb(border))
                            .cursor_pointer()
                            .on_click(cx.listener(move |this, _, _, cx| {
                                this.hub.select_event(&ev_id);
                                cx.notify();
                            }))
                            .child(
                                div()
                                    .text_xs()
                                    .font_semibold()
                                    .text_color(rgb(TEXT_MAIN))
                                    .child(ev.title.clone()),
                            )
                            .child(
                                div()
                                    .text_xs()
                                    .text_color(rgb(TEXT_MUTED))
                                    .child(format_event_time(ev)),
                            )
                    })),
            )
    }

    fn render_week_grid(
        &self,
        events: &[&UnifiedEvent],
        selected_id: Option<&str>,
        cx: &mut Context<Self>,
    ) -> impl IntoElement {
        let week_start = self.hub.anchor_date().week(Weekday::Mon).first_day();
        let days: Vec<NaiveDate> = (0..7).map(|i| week_start + Duration::days(i)).collect();

        h_flex().flex_1().gap_2().children(days.into_iter().enumerate().map(
            |(day_idx, day)| {
                let day_events: Vec<&UnifiedEvent> = events
                    .iter()
                    .copied()
                    .filter(|ev| event_falls_on_day(ev, day))
                    .collect();
                let is_today = day == Local::now().date_naive();
                let header_color = if is_today { GOLD } else { TEXT_MAIN };

                v_flex()
                    .flex_1()
                    .min_w_0()
                    .h_full()
                    .p_2()
                    .rounded_md()
                    .bg(rgb(PANEL_BG))
                    .border_1()
                    .border_color(rgb(if is_today { GOLD } else { BORDER_HEX }))
                    .gap_2()
                    .child(
                        div()
                            .text_xs()
                            .font_bold()
                            .text_color(rgb(header_color))
                            .child(day.format("%a %d.%m.").to_string()),
                    )
                    .children(day_events.into_iter().enumerate().map(|(ev_idx, ev)| {
                        let ev_id = ev.id.clone();
                        let border = if selected_id == Some(ev.id.as_str()) {
                            GOLD
                        } else {
                            BORDER_HEX
                        };
                        div()
                            .id(("wk-ev", day_idx * 100 + ev_idx))
                            .p_2()
                            .rounded_sm()
                            .bg(rgb(CARD_BG))
                            .border_1()
                            .border_color(rgb(border))
                            .cursor_pointer()
                            .on_click(cx.listener(move |this, _, _, cx| {
                                this.hub.select_event(&ev_id);
                                cx.notify();
                            }))
                            .child(div().text_xs().font_semibold().child(ev.title.clone()))
                            .child(
                                div()
                                    .text_xs()
                                    .text_color(rgb(TEXT_MUTED))
                                    .child(format_short_time(ev)),
                            )
                    }))
            },
        ))
    }

    fn render_month_grid(
        &self,
        events: &[&UnifiedEvent],
        selected_id: Option<&str>,
        cx: &mut Context<Self>,
    ) -> impl IntoElement {
        let first_of_month = NaiveDate::from_ymd_opt(
            self.hub.anchor_date().year(),
            self.hub.anchor_date().month(),
            1,
        )
        .unwrap_or_else(|| self.hub.anchor_date());
        let grid_start = first_of_month.week(Weekday::Mon).first_day();

        v_flex()
            .flex_1()
            .gap_1()
            .children((0..5).map(|row| {
                h_flex().flex_1().gap_1().children((0..7).map(|col| {
                    let day = grid_start + Duration::days(row * 7 + col);
                    let in_month = day.month() == first_of_month.month();
                    let day_events: Vec<&UnifiedEvent> = events
                        .iter()
                        .copied()
                        .filter(|ev| event_falls_on_day(ev, day))
                        .collect();

                    v_flex()
                        .flex_1()
                        .min_w_0()
                        .p_2()
                        .rounded_sm()
                        .bg(rgb(if in_month { PANEL_BG } else { RAIL_BG }))
                        .border_1()
                        .border_color(rgb(BORDER_HEX))
                        .gap_1()
                        .child(
                            div()
                                .text_xs()
                                .font_semibold()
                                .text_color(rgb(if in_month { TEXT_MAIN } else { TEXT_MUTED }))
                                .child(day.format("%d").to_string()),
                        )
                        .children(day_events.into_iter().take(3).enumerate().map(
                            |(ev_idx, ev)| {
                                let ev_id = ev.id.clone();
                                let border = if selected_id == Some(ev.id.as_str()) {
                                    GOLD
                                } else {
                                    BORDER_HEX
                                };
                                div()
                                    .id(("mo-ev", (row * 7 + col) as usize * 10 + ev_idx))
                                    .px_1()
                                    .py_0p5()
                                    .rounded_sm()
                                    .bg(rgb(CARD_BG))
                                    .border_1()
                                    .border_color(rgb(border))
                                    .text_xs()
                                    .cursor_pointer()
                                    .on_click(cx.listener(move |this, _, _, cx| {
                                        this.hub.select_event(&ev_id);
                                        cx.notify();
                                    }))
                                    .child(ev.title.clone())
                            },
                        ))
                }))
            }))
    }

    fn render_agenda_list(
        &self,
        events: &[&UnifiedEvent],
        selected_id: Option<&str>,
        cx: &mut Context<Self>,
    ) -> impl IntoElement {
        v_flex().flex_1().gap_2().children(
            events
                .iter()
                .copied()
                .enumerate()
                .map(|(idx, ev)| {
                    let ev_id = ev.id.clone();
                    let join_ev_id = ev.id.clone();
                    let is_selected = selected_id == Some(ev.id.as_str());
                    let border = if is_selected { GOLD } else { BORDER_HEX };
                    let first_link = ev.meeting_links.first().cloned();
                    let platform_badge = first_link
                        .as_ref()
                        .map(|l| platform_label(l.platform))
                        .unwrap_or("Kalender");
                    let time_summary = format_event_time(ev);

                    div()
                        .id(("ev-row", idx))
                        .p_3()
                        .rounded_md()
                        .bg(rgb(PANEL_BG))
                        .border_1()
                        .border_color(rgb(border))
                        .cursor_pointer()
                        .on_click(cx.listener(move |this, _, _, cx| {
                            this.hub.select_event(&ev_id);
                            cx.notify();
                        }))
                        .child(
                            h_flex()
                                .items_center()
                                .justify_between()
                                .gap_2()
                                .child(
                                    div()
                                        .text_sm()
                                        .font_semibold()
                                        .child(ev.title.clone()),
                                )
                                .child(
                                    h_flex()
                                        .items_center()
                                        .gap_2()
                                        .child(
                                            div()
                                                .px_2()
                                                .py_1()
                                                .rounded_sm()
                                                .bg(rgb(CARD_BG))
                                                .text_xs()
                                                .text_color(rgb(TEAL))
                                                .child(platform_badge),
                                        )
                                        .when_some(first_link, |el, link| {
                                            el.child(
                                                div()
                                                    .id(("agenda-join", idx))
                                                    .px_2()
                                                    .py_1()
                                                    .rounded_sm()
                                                    .bg(rgb(GOLD))
                                                    .text_color(rgb(BG_NAVY))
                                                    .text_xs()
                                                    .font_semibold()
                                                    .cursor_pointer()
                                                    .on_click(cx.listener(move |this, _, _, cx| {
                                                        cx.stop_propagation();
                                                        this.join_meeting(&join_ev_id, cx);
                                                    }))
                                                    .child(format!(
                                                        "Beitreten ({})",
                                                        platform_label(link.platform)
                                                    )),
                                            )
                                        }),
                                ),
                        )
                        .child(
                            div()
                                .text_xs()
                                .text_color(rgb(TEXT_MUTED))
                                .child(format!(
                                    "{time_summary} | Quellen: {}",
                                    ev.source_accounts.len()
                                )),
                        )
                }),
        )
    }

    fn render_settings(&self, cx: &mut Context<Self>) -> impl IntoElement {
        let mode = self.onboarding_mode;
        let is_ics = mode == OnboardingMode::IcsFeed;
        let is_google = mode == OnboardingMode::GoogleCalendar;
        let is_teams = matches!(mode, OnboardingMode::TeamsOrg | OnboardingMode::TeamsPersonal);
        let hint = match mode {
            OnboardingMode::AppleIcloud => CalDavPreset::AppleIcloud.guidance_hint(),
            OnboardingMode::Nextcloud => CalDavPreset::Nextcloud.guidance_hint(),
            OnboardingMode::CustomCaldav => CalDavPreset::Custom.guidance_hint(),
            OnboardingMode::GoogleCalendar => {
                "OAuth 2.0 Desktop PKCE (Client-ID/Secret hier oder via XBABEL_GOOGLE_CLIENT_ID / XBABEL_GOOGLE_CLIENT_SECRET)."
            }
            OnboardingMode::TeamsOrg => {
                "Microsoft Teams Org (teams.cloud.microsoft) mit isoliertem Chromium-Profil & zero tokens auf Disk (ADR-0004)."
            }
            OnboardingMode::TeamsPersonal => {
                "Microsoft Teams Privat (teams.live.com/v2/) mit separatem Chromium-Profil & zero tokens auf Disk."
            }
            OnboardingMode::IcsFeed => "Schreibgeschützter ICS-Kalender-Feed (.ics HTTP/HTTPS URL).",
        };

        let sources: Vec<CalendarSourceConfig> = self.hub.config().calendar_sources.clone();
        let writable_sources: Vec<CalendarSourceConfig> = sources
            .iter()
            .filter(|s| s.enabled && s.writable)
            .cloned()
            .collect();
        let work_default_id = self.hub.config().work_default_calendar_id.clone();
        let pers_default_id = self.hub.config().personal_default_calendar_id.clone();
        let work_qh = self.hub.config().work_quiet_hours.clone();
        let pers_qh = self.hub.config().personal_quiet_hours.clone();
        let teams_specs: Vec<TeamsSessionSpec> = self
            .hub
            .config()
            .accounts
            .iter()
            .filter_map(|acc| {
                let kind = match acc.provider {
                    ProviderKind::TeamsOrg => TeamsAccountKind::Org,
                    ProviderKind::TeamsPersonal => TeamsAccountKind::Personal,
                    _ => return None,
                };
                Some(TeamsSessionSpec {
                    account_id: acc.id.clone(),
                    context: acc.context,
                    kind,
                    partition_name: stage_partition_name(&acc.id, acc.context),
                })
            })
            .collect();

        v_flex()
            .id("settings-scroll")
            .flex_1()
            .overflow_y_scroll()
            .gap_4()
            .child(
                v_flex()
                    .p_4()
                    .rounded_lg()
                    .bg(rgb(PANEL_BG))
                    .border_1()
                    .border_color(rgb(BORDER_HEX))
                    .gap_3()
                    .child(
                        div()
                            .text_sm()
                            .font_bold()
                            .text_color(rgb(GOLD))
                            .child("Kalender-Account verbinden"),
                    )
                    .child(
                        h_flex()
                            .gap_2()
                            .child(Self::pill_button(
                                "preset-icloud",
                                "Apple iCloud",
                                mode == OnboardingMode::AppleIcloud,
                                |this, window, cx| {
                                    this.select_onboarding_mode(
                                        OnboardingMode::AppleIcloud,
                                        window,
                                        cx,
                                    )
                                },
                                cx,
                            ))
                            .child(Self::pill_button(
                                "preset-nc",
                                "Nextcloud",
                                mode == OnboardingMode::Nextcloud,
                                |this, window, cx| {
                                    this.select_onboarding_mode(
                                        OnboardingMode::Nextcloud,
                                        window,
                                        cx,
                                    )
                                },
                                cx,
                            ))
                            .child(Self::pill_button(
                                "preset-caldav",
                                "Custom CalDAV",
                                mode == OnboardingMode::CustomCaldav,
                                |this, window, cx| {
                                    this.select_onboarding_mode(
                                        OnboardingMode::CustomCaldav,
                                        window,
                                        cx,
                                    )
                                },
                                cx,
                            ))
                            .child(Self::pill_button(
                                "preset-google",
                                "Google Calendar",
                                mode == OnboardingMode::GoogleCalendar,
                                |this, window, cx| {
                                    this.select_onboarding_mode(
                                        OnboardingMode::GoogleCalendar,
                                        window,
                                        cx,
                                    )
                                },
                                cx,
                            ))
                            .child(Self::pill_button(
                                "preset-teams-org",
                                "Teams Org",
                                mode == OnboardingMode::TeamsOrg,
                                |this, window, cx| {
                                    this.select_onboarding_mode(OnboardingMode::TeamsOrg, window, cx)
                                },
                                cx,
                            ))
                            .child(Self::pill_button(
                                "preset-teams-pers",
                                "Teams Privat",
                                mode == OnboardingMode::TeamsPersonal,
                                |this, window, cx| {
                                    this.select_onboarding_mode(
                                        OnboardingMode::TeamsPersonal,
                                        window,
                                        cx,
                                    )
                                },
                                cx,
                            ))
                            .child(Self::pill_button(
                                "preset-ics",
                                "ICS-Abo",
                                mode == OnboardingMode::IcsFeed,
                                |this, window, cx| {
                                    this.select_onboarding_mode(OnboardingMode::IcsFeed, window, cx)
                                },
                                cx,
                            )),
                    )
                    .child(div().text_xs().text_color(rgb(TEXT_MUTED)).child(hint))
                    .child(
                        v_flex()
                            .gap_1()
                            .child(div().text_xs().text_color(rgb(TEXT_MUTED)).child("Name"))
                            .child(Input::new(&self.name_input)),
                    )
                    .when(!is_google && !is_teams, |el| {
                        el.child(
                            v_flex()
                                .gap_1()
                                .child(
                                    div()
                                        .text_xs()
                                        .text_color(rgb(TEXT_MUTED))
                                        .child("Server- / Feed-URL"),
                                )
                                .child(Input::new(&self.url_input)),
                        )
                    })
                    .when(!is_ics && !is_teams, |el| {
                        el.child(
                            v_flex()
                                .gap_1()
                                .child(
                                    div()
                                        .text_xs()
                                        .text_color(rgb(TEXT_MUTED))
                                        .child(if is_google {
                                            "Google OAuth Client-ID"
                                        } else {
                                            "Benutzername / Apple-ID"
                                        }),
                                )
                                .child(Input::new(&self.username_input)),
                        )
                        .child(
                            v_flex()
                                .gap_1()
                                .child(
                                    div()
                                        .text_xs()
                                        .text_color(rgb(TEXT_MUTED))
                                        .child(if is_google {
                                            "Google Client-Secret (optional)"
                                        } else {
                                            "Passwort / App-Passwort"
                                        }),
                                )
                                .child(Input::new(&self.password_input).mask_toggle()),
                        )
                    })
                    .child(
                        h_flex()
                            .items_center()
                            .justify_between()
                            .child(
                                h_flex()
                                    .gap_2()
                                    .child(Self::pill_button(
                                        "onb-ctx-work",
                                        "Kontext: Arbeit",
                                        self.onboarding_context == ContextKind::Work,
                                        |this, _, _| this.onboarding_context = ContextKind::Work,
                                        cx,
                                    ))
                                    .child(Self::pill_button(
                                        "onb-ctx-pers",
                                        "Kontext: Privat",
                                        self.onboarding_context == ContextKind::Personal,
                                        |this, _, _| {
                                            this.onboarding_context = ContextKind::Personal
                                        },
                                        cx,
                                    )),
                            )
                            .child(
                                h_flex()
                                    .gap_2()
                                    .children(COLOR_SWATCHES.iter().enumerate().map(
                                        |(idx, hex)| {
                                            let selected = self.onboarding_color == *hex;
                                            let color_u32 = parse_hex_color(hex);
                                            div()
                                                .id(("swatch", idx))
                                                .w(px(22.))
                                                .h(px(22.))
                                                .rounded_full()
                                                .bg(rgb(color_u32))
                                                .border_2()
                                                .border_color(rgb(if selected {
                                                    TEXT_MAIN
                                                } else {
                                                    BG_NAVY
                                                }))
                                                .cursor_pointer()
                                                .on_click(cx.listener(move |this, _, _, cx| {
                                                    this.onboarding_color = hex;
                                                    cx.notify();
                                                }))
                                        },
                                    )),
                            ),
                    )
                    .child(
                        h_flex()
                            .items_center()
                            .gap_3()
                            .child(Self::pill_button(
                                "onb-submit",
                                if is_ics {
                                    "ICS-Abo hinzufügen"
                                } else if is_google {
                                    "Google OAuth starten"
                                } else if is_teams {
                                    "Teams-Login öffnen (Visible)"
                                } else {
                                    "Verbinden & Kalender entdecken"
                                },
                                true,
                                |this, window, cx| this.submit_onboarding(window, cx),
                                cx,
                            ))
                            .when_some(self.onboarding_status.clone(), |el, status| {
                                el.child(div().text_xs().text_color(rgb(TEAL)).child(status))
                            }),
                    ),
            )
            .child(
                v_flex()
                    .p_4()
                    .rounded_lg()
                    .bg(rgb(PANEL_BG))
                    .border_1()
                    .border_color(rgb(BORDER_HEX))
                    .gap_2()
                    .child(
                        div()
                            .text_sm()
                            .font_bold()
                            .text_color(rgb(GOLD))
                            .child("Verbundene Kalender-Quellen"),
                    )
                    .when(sources.is_empty(), |el| {
                        el.child(
                            div()
                                .text_xs()
                                .text_color(rgb(TEXT_MUTED))
                                .child("Noch keine Quellen konfiguriert."),
                        )
                    })
                    .children(sources.into_iter().enumerate().map(|(idx, src)| {
                        let id_toggle = src.id.clone();
                        let id_color = src.id.clone();
                        let next_enabled = !src.enabled;
                        let dot_color = parse_hex_color(&src.color_hex);
                        let next_color = next_swatch(&src.color_hex);
                        let access_badge = if src.writable {
                            "Schreibbar"
                        } else {
                            "Nur Lesen"
                        };
                        h_flex()
                            .items_center()
                            .justify_between()
                            .p_2()
                            .rounded_md()
                            .bg(rgb(CARD_BG))
                            .child(
                                h_flex()
                                    .items_center()
                                    .gap_2()
                                    .child(
                                        div()
                                            .id(("src-color", idx))
                                            .w(px(12.))
                                            .h(px(12.))
                                            .rounded_full()
                                            .bg(rgb(dot_color))
                                            .cursor_pointer()
                                            .on_click(cx.listener(move |this, _, _, cx| {
                                                let _ =
                                                    this.hub.set_source_color(&id_color, next_color);
                                                cx.notify();
                                            })),
                                    )
                                    .child(div().text_xs().font_semibold().child(src.name))
                                    .child(
                                        div()
                                            .text_xs()
                                            .text_color(rgb(TEXT_MUTED))
                                            .child(access_badge),
                                    ),
                            )
                            .child(Self::pill_button(
                                ("src-toggle", idx),
                                if src.enabled { "An" } else { "Aus" },
                                src.enabled,
                                move |this, _, _| {
                                    let _ = this.hub.toggle_calendar_source(&id_toggle, next_enabled);
                                },
                                cx,
                            ))
                    })),
            )
            .when(!teams_specs.is_empty(), |el| {
                el.child(
                    v_flex()
                        .p_4()
                        .rounded_lg()
                        .bg(rgb(PANEL_BG))
                        .border_1()
                        .border_color(rgb(BORDER_HEX))
                        .gap_2()
                        .child(
                            div()
                                .text_sm()
                                .font_bold()
                                .text_color(rgb(GOLD))
                                .child("Teams Sessions (Zero-Token)"),
                        )
                        .children(teams_specs.into_iter().enumerate().map(|(idx, spec)| {
                            let spec_vis = spec.clone();
                            let spec_head = spec.clone();
                            let probe_id = spec.account_id.clone();
                            let active_mode = self.teams_sessions.launch_mode(&spec.account_id);
                            let mode_txt = match active_mode {
                                Some(TeamsLaunchMode::Visible) => "Aktiv (Visible)",
                                Some(TeamsLaunchMode::Headless) => "Aktiv (Headless)",
                                None => "Inaktiv",
                            };
                            h_flex()
                                .items_center()
                                .justify_between()
                                .p_2()
                                .rounded_md()
                                .bg(rgb(CARD_BG))
                                .child(
                                    v_flex()
                                        .gap_1()
                                        .child(
                                            div()
                                                .text_xs()
                                                .font_semibold()
                                                .child(format!("{} · {mode_txt}", spec.account_id.0)),
                                        )
                                        .child(
                                            div()
                                                .text_xs()
                                                .text_color(rgb(TEXT_MUTED))
                                                .child(format!("Profil: {} | {}", spec.partition_name, spec.entry_url())),
                                        ),
                                )
                                .child(
                                    h_flex()
                                        .gap_2()
                                        .child(Self::pill_button(
                                            ("teams-vis", idx),
                                            "Visible Login",
                                            false,
                                            move |this, _, _| {
                                                this.launch_teams_session(&spec_vis, TeamsLaunchMode::Visible);
                                            },
                                            cx,
                                        ))
                                        .child(Self::pill_button(
                                            ("teams-head", idx),
                                            "Headless",
                                            false,
                                            move |this, _, _| {
                                                this.launch_teams_session(&spec_head, TeamsLaunchMode::Headless);
                                            },
                                            cx,
                                        ))
                                        .child(Self::pill_button(
                                            ("teams-probe", idx),
                                            "Session prüfen",
                                            false,
                                            move |this, _, _| {
                                                this.probe_teams_account_session(&probe_id);
                                            },
                                            cx,
                                        )),
                                )
                        })),
                )
            })
            .child(
                v_flex()
                    .p_4()
                    .rounded_lg()
                    .bg(rgb(PANEL_BG))
                    .border_1()
                    .border_color(rgb(BORDER_HEX))
                    .gap_3()
                    .child(
                        div()
                            .text_sm()
                            .font_bold()
                            .text_color(rgb(GOLD))
                            .child("Einstellungen (Standard-Kalender, Quiet Hours & Jitsi)"),
                    )
                    .child(
                        h_flex()
                            .items_center()
                            .gap_2()
                            .child(
                                div()
                                    .w(px(140.))
                                    .text_xs()
                                    .text_color(rgb(TEXT_MUTED))
                                    .child("Jitsi Basis-URL:"),
                            )
                            .child(div().flex_1().child(Input::new(&self.jitsi_base_input)))
                            .child(Self::pill_button(
                                "cfg-save-jitsi",
                                "Speichern",
                                false,
                                |this, _, cx| {
                                    let val = this.jitsi_base_input.read(cx).value().to_string();
                                    match this.hub.set_default_jitsi_base_url(&val) {
                                        Ok(()) => {
                                            this.onboarding_status =
                                                Some("Jitsi Basis-URL gespeichert.".into());
                                        }
                                        Err(err) => {
                                            this.onboarding_status = Some(format!("Fehler: {err}"));
                                        }
                                    }
                                },
                                cx,
                            )),
                    )
                    .child(
                        h_flex()
                            .items_center()
                            .gap_2()
                            .child(
                                div()
                                    .w(px(140.))
                                    .text_xs()
                                    .text_color(rgb(TEXT_MUTED))
                                    .child("Quiet Hours:"),
                            )
                            .child(Self::pill_button(
                                "qh-work-toggle",
                                format!(
                                    "Arbeit ({:02}-{:02}h): {}",
                                    work_qh.active_start_hour,
                                    work_qh.active_end_hour,
                                    if work_qh.enabled { "An" } else { "Aus" }
                                ),
                                work_qh.enabled,
                                move |this, _, _| {
                                    let _ = this.hub.set_quiet_hours(ContextKind::Work, !work_qh.enabled);
                                },
                                cx,
                            ))
                            .child(Self::pill_button(
                                "qh-pers-toggle",
                                format!(
                                    "Privat ({:02}-{:02}h): {}",
                                    pers_qh.active_start_hour,
                                    pers_qh.active_end_hour,
                                    if pers_qh.enabled { "An" } else { "Aus" }
                                ),
                                pers_qh.enabled,
                                move |this, _, _| {
                                    let _ = this
                                        .hub
                                        .set_quiet_hours(ContextKind::Personal, !pers_qh.enabled);
                                },
                                cx,
                            )),
                    )
                    .when(!writable_sources.is_empty(), |el| {
                        el.child(
                            h_flex()
                                .items_center()
                                .gap_2()
                                .child(
                                    div()
                                        .w(px(140.))
                                        .text_xs()
                                        .text_color(rgb(TEXT_MUTED))
                                        .child("Standard Arbeit:"),
                                )
                                .children(writable_sources.iter().enumerate().map(|(i, s)| {
                                    let sid = s.id.clone();
                                    let active = work_default_id.as_deref() == Some(sid.as_str());
                                    Self::pill_button(
                                        ("def-work", i),
                                        s.name.clone(),
                                        active,
                                        move |this, _, _| {
                                            let _ = this.hub.set_context_default_calendar(
                                                ContextKind::Work,
                                                Some(sid.clone()),
                                            );
                                        },
                                        cx,
                                    )
                                })),
                        )
                        .child(
                            h_flex()
                                .items_center()
                                .gap_2()
                                .child(
                                    div()
                                        .w(px(140.))
                                        .text_xs()
                                        .text_color(rgb(TEXT_MUTED))
                                        .child("Standard Privat:"),
                                )
                                .children(writable_sources.iter().enumerate().map(|(i, s)| {
                                    let sid = s.id.clone();
                                    let active = pers_default_id.as_deref() == Some(sid.as_str());
                                    Self::pill_button(
                                        ("def-pers", i),
                                        s.name.clone(),
                                        active,
                                        move |this, _, _| {
                                            let _ = this.hub.set_context_default_calendar(
                                                ContextKind::Personal,
                                                Some(sid.clone()),
                                            );
                                        },
                                        cx,
                                    )
                                })),
                        )
                    }),
            )
            .child(div().text_xs().text_color(rgb(TEXT_MUTED)).child(format!(
                "Config: {} | SQLite: {} | Secrets: OS-Keyring",
                self.paths.config_file.display(),
                self.paths.sqlite_db.display()
            )))
    }

    fn render_center(&self, cx: &mut Context<Self>) -> impl IntoElement {
        let view = self.hub.calendar_view();
        let events = self.hub.events_for_active_view();
        let selected_id = self.hub.selected_event().map(|ev| ev.id.clone());
        let sync_errors = self.hub.last_sync_errors();
        let period_label = self.hub.anchor_date().format("%B %Y (%d.%m.)").to_string();

        let header = h_flex()
            .items_center()
            .justify_between()
            .pb_3()
            .border_b_1()
            .border_color(rgb(BORDER_HEX))
            .child(
                h_flex()
                    .items_center()
                    .gap_2()
                    .child(
                        div()
                            .text_lg()
                            .font_bold()
                            .text_color(rgb(TEXT_MAIN))
                            .child(match self.hub.section() {
                                HubSection::Calendar => "Unified Kalender",
                                HubSection::Chats => "Chats",
                                HubSection::Calls => "Calls & Meetings",
                                HubSection::Settings => "Accounts & Settings",
                            }),
                    )
                    .when(self.hub.section() == HubSection::Calendar, |el| {
                        el.child(Self::pill_button(
                            "btn-prev-period",
                            "◀",
                            false,
                            |this, _, _| this.hub.step_period(-1),
                            cx,
                        ))
                        .child(Self::pill_button(
                            "btn-today",
                            "Heute",
                            false,
                            |this, _, _| this.hub.jump_today(),
                            cx,
                        ))
                        .child(Self::pill_button(
                            "btn-next-period",
                            "▶",
                            false,
                            |this, _, _| this.hub.step_period(1),
                            cx,
                        ))
                        .child(
                            div()
                                .text_xs()
                                .text_color(rgb(TEXT_MUTED))
                                .child(period_label),
                        )
                    }),
            )
            .child(
                h_flex()
                    .gap_2()
                    .child(Self::pill_button(
                        "btn-new-event",
                        "+ Neuer Termin",
                        true,
                        |this, window, cx| {
                            this.hub.set_section(HubSection::Calendar);
                            this.open_new_event_editor(window, cx);
                        },
                        cx,
                    ))
                    .child(Self::pill_button(
                        "btn-sync-now",
                        if self.sync_in_flight {
                            "Sync…"
                        } else {
                            "Jetzt syncen"
                        },
                        false,
                        |this, _, cx| this.trigger_sync(cx),
                        cx,
                    ))
                    .child(Self::pill_button(
                        "view-day",
                        "1 Tag",
                        view == CalendarView::Day,
                        |this, _, _| this.hub.set_calendar_view(CalendarView::Day),
                        cx,
                    ))
                    .child(Self::pill_button(
                        "view-week",
                        "2 Woche",
                        view == CalendarView::Week,
                        |this, _, _| this.hub.set_calendar_view(CalendarView::Week),
                        cx,
                    ))
                    .child(Self::pill_button(
                        "view-month",
                        "3 Monat",
                        view == CalendarView::Month,
                        |this, _, _| this.hub.set_calendar_view(CalendarView::Month),
                        cx,
                    ))
                    .child(Self::pill_button(
                        "view-agenda",
                        "4 Agenda",
                        view == CalendarView::Agenda,
                        |this, _, _| this.hub.set_calendar_view(CalendarView::Agenda),
                        cx,
                    )),
            );

        let body = match self.hub.section() {
            HubSection::Calendar => {
                if self.editor_open {
                    self.render_event_editor(cx).into_any_element()
                } else if events.is_empty() && self.hub.config().calendar_sources.is_empty() {
                    v_flex()
                        .flex_1()
                        .items_center()
                        .justify_center()
                        .gap_3()
                        .p_6()
                        .rounded_lg()
                        .bg(rgb(PANEL_BG))
                        .border_1()
                        .border_color(rgb(BORDER_HEX))
                        .child(
                            div()
                                .text_base()
                                .font_semibold()
                                .text_color(rgb(GOLD))
                                .child("Noch keine Termine im lokalen Cache"),
                        )
                        .child(
                            div()
                                .text_xs()
                                .text_color(rgb(TEXT_MUTED))
                                .child("Verbinde unter Accounts & Settings deinen Apple iCloud-, Nextcloud-, CalDAV- oder ICS-Kalender."),
                        )
                        .child(Self::pill_button(
                            "empty-go-settings",
                            "Kalender verbinden",
                            true,
                            |this, _, _| this.hub.set_section(HubSection::Settings),
                            cx,
                        ))
                        .into_any_element()
                } else {
                    match view {
                        CalendarView::Day => self
                            .render_day_columns(&events, selected_id.as_deref(), cx)
                            .into_any_element(),
                        CalendarView::Week => self
                            .render_week_grid(&events, selected_id.as_deref(), cx)
                            .into_any_element(),
                        CalendarView::Month => self
                            .render_month_grid(&events, selected_id.as_deref(), cx)
                            .into_any_element(),
                        CalendarView::Agenda => self
                            .render_agenda_list(&events, selected_id.as_deref(), cx)
                            .into_any_element(),
                    }
                }
            }
            HubSection::Settings => self.render_settings(cx).into_any_element(),
            HubSection::Chats | HubSection::Calls => v_flex()
                .flex_1()
                .items_center()
                .justify_center()
                .p_6()
                .rounded_lg()
                .bg(rgb(PANEL_BG))
                .border_1()
                .border_color(rgb(BORDER_HEX))
                .child(
                    div()
                        .text_sm()
                        .text_color(rgb(TEXT_MUTED))
                        .child("Dieser Hub-Bereich wird in Feature #2 (Teams Chat & Calls) aktiviert."),
                )
                .into_any_element(),
        };

        let active_stage = self.hub.active_stage().cloned();
        let active_reminder = self.hub.active_reminder().cloned();
        let stage_status = self.stage_status.clone();

        v_flex()
            .flex_1()
            .h_full()
            .min_w_0()
            .p_5()
            .gap_4()
            .child(header)
            .when_some(active_stage, |el, stage| {
                let elapsed = Utc::now()
                    .timestamp()
                    .saturating_sub(stage.started_epoch_secs);
                let timer_str = format!("{:02}:{:02}", elapsed / 60, elapsed % 60);
                let mute_label = if stage.muted {
                    "Unmute (CDP)"
                } else {
                    "Mute (CDP)"
                };
                let status_line = stage_status.clone();
                el.child(
                    h_flex()
                        .p_3()
                        .rounded_md()
                        .bg(rgb(PANEL_BG))
                        .border_1()
                        .border_color(rgb(TEAL))
                        .items_center()
                        .justify_between()
                        .gap_3()
                        .child(
                            h_flex()
                                .items_center()
                                .gap_2()
                                .child(
                                    div()
                                        .px_2()
                                        .py_1()
                                        .rounded_sm()
                                        .bg(rgb(CARD_BG))
                                        .text_xs()
                                        .font_bold()
                                        .text_color(rgb(TEAL))
                                        .child(format!(
                                            "LIVE · {} · {timer_str}",
                                            platform_label(stage.link.platform)
                                        )),
                                )
                                .child(
                                    div()
                                        .text_xs()
                                        .font_semibold()
                                        .child(stage.title),
                                )
                                .when_some(status_line, |el, msg| {
                                    el.child(div().text_xs().text_color(rgb(TEXT_MUTED)).child(msg))
                                }),
                        )
                        .child(
                            h_flex()
                                .gap_2()
                                .child(Self::pill_button(
                                    "stage-mute",
                                    mute_label,
                                    stage.muted,
                                    |this, _, cx| this.toggle_stage_mute(cx),
                                    cx,
                                ))
                                .child(Self::pill_button(
                                    "stage-leave",
                                    "Verlassen",
                                    false,
                                    |this, _, cx| this.leave_stage(cx),
                                    cx,
                                )),
                        ),
                )
            })
            .when_some(active_reminder, |el, rem| {
                let rem_join_id = rem.event_id.clone();
                let rem_dismiss_id = rem.event_id.clone();
                let rem_has_link = rem.primary_link.is_some();
                let mins = (rem.seconds_until_start.max(0) + 59) / 60;
                let plat_txt = rem
                    .primary_link
                    .as_ref()
                    .map(|l| format!(" ({})", platform_label(l.platform)))
                    .unwrap_or_default();
                el.child(
                    h_flex()
                        .p_3()
                        .rounded_md()
                        .bg(rgb(AMBER_WARN_BG))
                        .border_1()
                        .border_color(rgb(GOLD))
                        .items_center()
                        .justify_between()
                        .gap_3()
                        .child(
                            div()
                                .text_xs()
                                .font_semibold()
                                .text_color(rgb(AMBER_WARN_TEXT))
                                .child(format!(
                                    "Erinnerung: \"{}\" startet in {mins} Min{plat_txt}",
                                    rem.title
                                )),
                        )
                        .child(
                            h_flex()
                                .gap_2()
                                .when(rem_has_link, |el| {
                                    el.child(Self::pill_button(
                                        "rem-join",
                                        "Jetzt beitreten",
                                        true,
                                        move |this, _, cx| this.join_meeting(&rem_join_id, cx),
                                        cx,
                                    ))
                                })
                                .child(Self::pill_button(
                                    "rem-dismiss",
                                    "Ausblenden",
                                    false,
                                    move |this, _, _| this.hub.dismiss_reminder(&rem_dismiss_id),
                                    cx,
                                )),
                        ),
                )
            })
            .when_some(
                self.stage_status
                    .clone()
                    .filter(|_| self.hub.active_stage().is_none()),
                |el, err_msg| {
                    el.child(
                        div()
                            .p_2()
                            .rounded_md()
                            .bg(rgb(DANGER_BG))
                            .text_xs()
                            .child(format!("MeetingStage-Hinweis: {err_msg}")),
                    )
                },
            )
            .when(!sync_errors.is_empty(), |el| {
                let msg = sync_errors
                    .iter()
                    .map(|e| format!("{}: {}", e.source_name, e.message))
                    .collect::<Vec<_>>()
                    .join(" | ");
                el.child(
                    div()
                        .p_2()
                        .rounded_md()
                        .bg(rgb(DANGER_BG))
                        .text_xs()
                        .child(format!("Sync-Hinweis (Cache bleibt erhalten): {msg}")),
                )
            })
            .child(body)
    }

    fn render_inspector(&self, cx: &mut Context<Self>) -> impl IntoElement {
        let conflicts = self.hub.selected_event_conflicts();
        let content = match self.hub.selected_event() {
            Some(ev) => {
                let sources = ev
                    .source_accounts
                    .iter()
                    .map(|a| {
                        let ctx = self
                            .hub
                            .config()
                            .accounts
                            .iter()
                            .find(|cfg| &cfg.id == a)
                            .map(|cfg| match cfg.context {
                                ContextKind::Work => "Arbeit",
                                ContextKind::Personal => "Privat",
                            })
                            .unwrap_or("Unbekannt");
                        format!("{} ({ctx})", a.0)
                    })
                    .collect::<Vec<_>>()
                    .join(", ");

                let current_rsvp = ev.rsvp_status;
                let conflict_names = conflicts
                    .iter()
                    .map(|c| c.title.as_str())
                    .collect::<Vec<_>>()
                    .join(", ");

                let ev_join_id = ev.id.clone();
                let first_link = ev.meeting_links.first().cloned();

                v_flex()
                    .gap_3()
                    .child(
                        div()
                            .text_base()
                            .font_bold()
                            .text_color(rgb(GOLD))
                            .child(ev.title.clone()),
                    )
                    .child(
                        div()
                            .text_xs()
                            .text_color(rgb(TEXT_MUTED))
                            .child(format_event_time(ev)),
                    )
                    .when_some(first_link, |el, link| {
                        let join_id = ev_join_id.clone();
                        el.child(
                            v_flex()
                                .gap_1()
                                .child(Self::pill_button(
                                    "insp-join",
                                    format!("Beitreten ({})", platform_label(link.platform)),
                                    true,
                                    move |this, _, cx| this.join_meeting(&join_id, cx),
                                    cx,
                                ))
                                .child(
                                    div()
                                        .text_xs()
                                        .text_color(rgb(TEAL))
                                        .child(link.url),
                                ),
                        )
                    })
                    .when(!conflicts.is_empty(), |el| {
                        el.child(
                            div()
                                .p_2()
                                .rounded_md()
                                .bg(rgb(AMBER_WARN_BG))
                                .text_xs()
                                .text_color(rgb(AMBER_WARN_TEXT))
                                .child(format!("Termin-Konflikt mit: {conflict_names}")),
                        )
                    })
                    .child(div().text_xs().child(format!("Quellen: {sources}")))
                    .child(div().text_xs().child(if ev.read_only {
                        "Status: Nur Lesen (ICS)"
                    } else {
                        "Status: Schreibbar"
                    }))
                    .when(!ev.read_only, |el| {
                        el.child(
                            v_flex()
                                .gap_1()
                                .child(
                                    div()
                                        .text_xs()
                                        .text_color(rgb(TEXT_MUTED))
                                        .child("RSVP"),
                                )
                                .child(
                                    h_flex()
                                        .gap_1()
                                        .child(Self::pill_button(
                                            "rsvp-yes",
                                            "Zusagen",
                                            current_rsvp == Some(RsvpStatus::Accepted),
                                            |this, _, _| {
                                                let _ = this
                                                    .hub
                                                    .rsvp_selected_event(RsvpStatus::Accepted);
                                            },
                                            cx,
                                        ))
                                        .child(Self::pill_button(
                                            "rsvp-maybe",
                                            "Vielleicht",
                                            current_rsvp == Some(RsvpStatus::Tentative),
                                            |this, _, _| {
                                                let _ = this
                                                    .hub
                                                    .rsvp_selected_event(RsvpStatus::Tentative);
                                            },
                                            cx,
                                        ))
                                        .child(Self::pill_button(
                                            "rsvp-no",
                                            "Absagen",
                                            current_rsvp == Some(RsvpStatus::Declined),
                                            |this, _, _| {
                                                let _ = this
                                                    .hub
                                                    .rsvp_selected_event(RsvpStatus::Declined);
                                            },
                                            cx,
                                        )),
                                )
                                .child(Self::pill_button(
                                    "insp-edit",
                                    "Termin bearbeiten",
                                    false,
                                    |this, window, cx| {
                                        this.hub.set_section(HubSection::Calendar);
                                        this.open_edit_event_editor(window, cx);
                                    },
                                    cx,
                                )),
                        )
                    })
                    .child(div().text_xs().child(format!(
                        "iCal UID: {}",
                        ev.ical_uid.as_deref().unwrap_or("—")
                    )))
                    .when_some(ev.location.clone(), |el, loc| {
                        el.child(div().text_xs().child(format!("Ort: {loc}")))
                    })
                    .into_any_element()
            }
            None => div()
                .text_xs()
                .text_color(rgb(TEXT_MUTED))
                .child("Termin auswählen, um Details, Konflikte, RSVP & Smart-Join zu sehen.")
                .into_any_element(),
        };

        v_flex()
            .w(px(300.))
            .h_full()
            .bg(rgb(RAIL_BG))
            .border_l_1()
            .border_color(rgb(BORDER_HEX))
            .p_4()
            .gap_3()
            .child(
                div()
                    .text_xs()
                    .font_semibold()
                    .text_color(rgb(TEXT_MUTED))
                    .child("INSPECTOR"),
            )
            .child(content)
    }

    fn render_command_palette(&self, cx: &mut Context<Self>) -> impl IntoElement {
        let items = self.palette_results(cx);
        let selected_idx = self
            .palette_selected_idx
            .min(items.len().saturating_sub(1));

        v_flex()
            .id("palette-backdrop")
            .absolute()
            .inset_0()
            .bg(rgba(0x040712CC))
            .items_center()
            .pt(px(72.))
            .on_mouse_down(
                MouseButton::Left,
                cx.listener(|this, _, window, cx| this.close_palette(window, cx)),
            )
            .child(
                v_flex()
                    .id("palette-card")
                    .w(px(620.))
                    .max_h(px(520.))
                    .overflow_hidden()
                    .shadow_lg()
                    .p_4()
                    .gap_3()
                    .rounded_lg()
                    .bg(rgb(PANEL_BG))
                    .border_1()
                    .border_color(rgb(GOLD))
                    .on_mouse_down(
                        MouseButton::Left,
                        cx.listener(|_, _, _, cx| cx.stop_propagation()),
                    )
                    .child(
                        h_flex()
                            .flex_shrink_0()
                            .items_center()
                            .justify_between()
                            .child(
                                div()
                                    .text_xs()
                                    .font_bold()
                                    .text_color(rgb(GOLD))
                                    .child("COMMAND PALETTE & OFFLINE FTS5-SUCHE"),
                            )
                            .child(
                                div()
                                    .text_xs()
                                    .text_color(rgb(TEXT_MUTED))
                                    .child("↑/↓ navigieren · Enter ausführen · Esc schließen"),
                            ),
                    )
                    .child(Input::new(&self.palette_input))
                    .child(
                        v_flex()
                            .id("palette-results")
                            .max_h(px(360.))
                            .overflow_y_scroll()
                            .gap_1()
                            .pr_1()
                            .when(items.is_empty(), |el| {
                                el.child(
                                    div()
                                        .p_3()
                                        .text_xs()
                                        .text_color(rgb(TEXT_MUTED))
                                        .child("Keine passenden Termine oder Befehle im Offline-Cache gefunden."),
                                )
                            })
                            .children(items.into_iter().enumerate().map(|(idx, item)| {
                                let is_selected = idx == selected_idx;
                                let border = if is_selected { GOLD } else { BORDER_HEX };
                                let bg = if is_selected { CARD_BG } else { RAIL_BG };
                                let click_item = item.clone();
                                let (title, subtitle, badge, badge_color) = match &item {
                                    PaletteItem::Command { label, hint, .. } => (
                                        (*label).to_string(),
                                        (*hint).to_string(),
                                        "Befehl",
                                        GOLD,
                                    ),
                                    PaletteItem::Event {
                                        title,
                                        subtitle,
                                        has_meeting_link,
                                        ..
                                    } => (
                                        title.clone(),
                                        subtitle.clone(),
                                        if *has_meeting_link {
                                            "Meeting"
                                        } else {
                                            "Termin"
                                        },
                                        TEAL,
                                    ),
                                };

                                h_flex()
                                    .id(("pal-row", idx))
                                    .flex_shrink_0()
                                    .px_3()
                                    .py_2()
                                    .rounded_md()
                                    .bg(rgb(bg))
                                    .border_1()
                                    .border_color(rgb(border))
                                    .items_center()
                                    .justify_between()
                                    .cursor_pointer()
                                    .on_click(cx.listener(move |this, _, window, cx| {
                                        this.run_palette_item(&click_item, window, cx);
                                    }))
                                    .child(
                                        v_flex()
                                            .gap_1()
                                            .child(
                                                div()
                                                    .text_xs()
                                                    .font_semibold()
                                                    .text_color(rgb(TEXT_MAIN))
                                                    .child(title),
                                            )
                                            .child(
                                                div()
                                                    .text_xs()
                                                    .text_color(rgb(TEXT_MUTED))
                                                    .child(subtitle),
                                            ),
                                    )
                                    .child(
                                        div()
                                            .px_2()
                                            .py_1()
                                            .rounded_sm()
                                            .bg(rgb(PANEL_BG))
                                            .text_xs()
                                            .text_color(rgb(badge_color))
                                            .child(badge),
                                    )
                            })),
                    ),
            )
    }
}

impl Render for XbabelHubView {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        h_flex()
            .id("xbabel-root")
            .relative()
            .track_focus(&self.focus_handle)
            .capture_key_down(cx.listener(|this, event: &KeyDownEvent, window, cx| {
                if event.keystroke.modifiers.control
                    && event.keystroke.key.eq_ignore_ascii_case("k")
                {
                    if this.palette_open {
                        this.close_palette(window, cx);
                    } else {
                        this.open_palette(window, cx);
                    }
                    cx.stop_propagation();
                    return;
                }
                if !this.palette_open {
                    return;
                }
                match event.keystroke.key.as_str() {
                    "escape" => {
                        this.close_palette(window, cx);
                        cx.stop_propagation();
                    }
                    "down" => {
                        this.move_palette_selection(1, cx);
                        cx.stop_propagation();
                    }
                    "up" => {
                        this.move_palette_selection(-1, cx);
                        cx.stop_propagation();
                    }
                    "enter" => {
                        this.execute_selected_palette_item(window, cx);
                        cx.stop_propagation();
                    }
                    _ => {}
                }
            }))
            .on_key_down(cx.listener(|this, event: &KeyDownEvent, _, cx| {
                if this.palette_open || this.editor_open || this.hub.section() != HubSection::Calendar {
                    return;
                }
                match event.keystroke.key.as_str() {
                    "1" => this.hub.set_calendar_view(CalendarView::Day),
                    "2" => this.hub.set_calendar_view(CalendarView::Week),
                    "3" => this.hub.set_calendar_view(CalendarView::Month),
                    "4" => this.hub.set_calendar_view(CalendarView::Agenda),
                    _ => return,
                }
                cx.notify();
            }))
            .size_full()
            .bg(rgb(BG_NAVY))
            .text_color(rgb(TEXT_MAIN))
            .child(self.render_rail(cx))
            .child(self.render_center(cx))
            .child(self.render_inspector(cx))
            .when(self.palette_open, |el| el.child(self.render_command_palette(cx)))
    }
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

fn format_event_time(ev: &UnifiedEvent) -> String {
    if let Some(day) = &ev.all_day_date {
        return format!("Ganztägig ({day})");
    }
    let start = DateTime::from_timestamp(ev.start_epoch_secs, 0)
        .map(|dt| dt.with_timezone(&Local).format("%d.%m.%Y %H:%M").to_string())
        .unwrap_or_else(|| ev.start_epoch_secs.to_string());
    let end = DateTime::from_timestamp(ev.end_epoch_secs, 0)
        .map(|dt| dt.with_timezone(&Local).format("%H:%M").to_string())
        .unwrap_or_else(|| ev.end_epoch_secs.to_string());
    format!("{start}–{end}")
}

fn format_short_time(ev: &UnifiedEvent) -> String {
    if ev.all_day_date.is_some() {
        return "Ganztägig".into();
    }
    DateTime::from_timestamp(ev.start_epoch_secs, 0)
        .map(|dt| dt.with_timezone(&Local).format("%H:%M").to_string())
        .unwrap_or_else(|| ev.start_epoch_secs.to_string())
}

fn parse_hex_color(hex: &str) -> u32 {
    let trimmed = hex.trim().trim_start_matches('#');
    u32::from_str_radix(trimmed, 16).unwrap_or(GOLD)
}

fn next_swatch(current: &str) -> &'static str {
    let pos = COLOR_SWATCHES
        .iter()
        .position(|c| c.eq_ignore_ascii_case(current.trim()))
        .unwrap_or(0);
    COLOR_SWATCHES[(pos + 1) % COLOR_SWATCHES.len()]
}

fn platform_label(platform: MeetingPlatform) -> &'static str {
    match platform {
        MeetingPlatform::Teams => "Teams",
        MeetingPlatform::Jitsi => "Jitsi",
        MeetingPlatform::GoogleMeet => "Google Meet",
        MeetingPlatform::Zoom => "Zoom",
        MeetingPlatform::NextcloudTalk => "Nextcloud Talk",
        MeetingPlatform::BigBlueButton => "BigBlueButton",
        MeetingPlatform::Sip => "SIP",
    }
}

fn run_check() -> Result<(), String> {
    let paths = XdgPaths::resolve().map_err(|e| e.to_string())?;
    let config = load_config(&paths.config_file).map_err(|e| e.to_string())?;
    let store = SqliteHubStore::open_in_memory().map_err(|e| e.to_string())?;
    let hub = HubController::boot_with_secrets(
        config,
        None,
        Box::new(store),
        Box::new(OsKeyringSecretStore),
    )
    .map_err(|e| e.to_string())?;
    let _ = hub.secrets();
    println!(
        "xbabel --check OK | config={} | db={} | sources={} | cached_events={}",
        paths.config_file.display(),
        paths.sqlite_db.display(),
        hub.config().calendar_sources.len(),
        hub.visible_events().len()
    );
    Ok(())
}

fn main() {
    if std::env::args().any(|arg| arg == "--check") {
        if let Err(err) = run_check() {
            eprintln!("check failed: {err}");
            std::process::exit(1);
        }
        return;
    }

    let paths = XdgPaths::resolve().expect("resolve XDG paths");
    let config = load_config(&paths.config_file).expect("load hub config");
    let store = SqliteHubStore::open(&paths.sqlite_db).expect("open sqlite store");
    let hub = HubController::boot_with_stage(
        config,
        Some(paths.config_file.clone()),
        Box::new(store),
        Box::new(OsKeyringSecretStore),
        Box::new(ChromiumStageController::new(paths.profiles_dir.clone())),
    )
    .expect("boot hub controller");

    gpui_kit::application()
        .with_assets(gpui_kit::assets::Assets)
        .run(move |cx| {
            gpui_kit::init(cx);
            gpui_kit::component::Theme::change(gpui_kit::component::ThemeMode::Dark, None, cx);
            let mut hub_opt = Some(hub);
            let paths_clone = paths.clone();
            gpui_kit::open_window(WindowOptions::default(), cx, move |window, cx| {
                let hub = hub_opt.take().expect("hub initialized once");
                let paths = paths_clone.clone();
                cx.new(|cx| XbabelHubView::new(hub, paths, window, cx))
            })
            .expect("failed to open xbabel window");
            cx.activate(true);
        });
}
