//! Desktop Hub entrypoint (GPUI 3-zone shell backed by `HubController`).

mod babelfish;
mod call_pictures;
mod computer_call_devices;
mod controller;
mod linux_dbus;
mod linux_hotkeys;
mod linux_tray;
mod process_cmd;
mod shell_window;
mod surface;
mod ui_calendar;
mod ui_call_cockpit;
mod ui_drafts;
mod ui_palette;
mod ui_people;
mod ui_settings;
mod ui_stage;

use chrono::{
    DateTime, Datelike, Duration, Local, NaiveDate, NaiveDateTime, NaiveTime, TimeZone, Timelike,
    Utc, Weekday,
};
use controller::{
    CalendarView, CdpGraphProbe, EventDraft, HubController, HubOpenMode, HubSection, HubTextSize,
    InterfaceLanguage, MeetingLinkChoice, OnboardingProviderKind, PaletteItem, PaletteOutcome,
    RailIcon, SettingsAccountAction, SettingsAccountStatus, SettingsArea, SettingsAreaEntry,
    SettingsField, SettingsPageShape, SettingsStudioCard, SettingsStudioPaneMode, TopbarLivePill,
    composer_text_on_enter, format_reaction_emoji, insert_code_fence, is_image_filename,
    local_day_changed, summarize_adaptive_card,
};
use gpui_kit::component::{
    StyledExt as _, h_flex,
    input::{Input, InputEvent, InputState, Position, Textarea, TextareaState},
    v_flex,
};
use gpui_kit::prelude::FluentBuilder as _;
use gpui_kit::*;
use process_cmd::{
    ProcessCommand, exit_unless, run_check, run_mcp, run_process_command, start_process,
};
use raw_window_handle::{HasDisplayHandle, HasWindowHandle, RawDisplayHandle, RawWindowHandle};
use shell_window::{apply_hub_window_on_shell, apply_status_notifier_clicks, withdraw_hub_window};
use std::cell::Cell;
use std::time::Duration as StdDuration;
use xbabel_calendar::caldav::{CalDavPreset, discover_caldav_sources};
use xbabel_calendar::google::{
    GOOGLE_CALENDAR_API_BASE, GOOGLE_TOKEN_URL, GoogleOAuthSecret, OAuthLoopbackListener,
    PkceSession, discover_google_calendars, exchange_pkce_code, resolve_google_client_credentials,
};
use xbabel_calendar::layout::{SimpleRepeat, layout_day_events};
use xbabel_calendar::sync::fetch_all_enabled_sources;
use xbabel_core::{
    AccountId, ChromiumProfileLock, ContextFilter, ContextKind, MeetingPlatform, RsvpStatus,
    UnifiedEvent, UrlOpener, XdgUrlOpener,
};
use xbabel_slack::{SlackOauthPkce, exchange_slack_oauth_code};
use xbabel_stage::chromium::ChromiumStageController;
use xbabel_store::{
    HubConfig, OsKeyringSecretStore, SecretStore, SqliteHubStore, XdgPaths, load_config,
};
use xbabel_teams::session::{TeamsLaunchMode, TeamsSessionManager, install_runtime_graph_token};
use xbabel_teams::{TeamsAccountKind, TeamsSessionSpec};

const COLOR_SWATCHES: [&str; 4] = ["#D4A84B", "#3FB97C", "#E09F3E", "#5B8DEF"];

fn surface_rgba(color: surface::SurfaceColor) -> Rgba {
    match color {
        surface::SurfaceColor::Opaque(hex) => rgb(hex),
        surface::SurfaceColor::Wash(hex) => rgba(hex),
    }
}

fn rail_label(label: impl Into<SharedString>) -> impl IntoElement {
    let copy = surface::rail_and_filter_copy();
    div()
        .font_family(copy.family)
        .font_weight(FontWeight(f32::from(copy.weight)))
        .text_size(px(f32::from(copy.size_px)))
        .line_height(px(f32::from(copy.line_px)))
        .text_color(surface_rgba(surface::ObsidianText::Secondary.color()))
        .child(label.into())
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum OnboardingMode {
    AppleIcloud,
    Nextcloud,
    CustomCaldav,
    GoogleCalendar,
    TeamsOrg,
    TeamsPersonal,
    IcsFeed,
    ImapMail,
    CardDavContacts,
    MatrixChat,
    SlackChat,
    TalkChat,
    ChatPlugin,
    SipAccount,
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
    /// The operating system reports this Hub window as focused.
    window_focused: bool,
    _window_activation: Subscription,
    _tokio_runtime: std::sync::Arc<tokio::runtime::Runtime>,
    paths: XdgPaths,
    focus_handle: FocusHandle,
    onboarding_mode: OnboardingMode,
    onboarding_context: ContextKind,
    onboarding_color: &'static str,
    onboarding_status: Option<OnboardingNotice>,
    name_input: Entity<InputState>,
    url_input: Entity<InputState>,
    username_input: Entity<InputState>,
    password_input: Entity<InputState>,
    jitsi_base_input: Entity<InputState>,
    babelfish_ollama_input: Entity<InputState>,
    babelfish_model_input: Entity<InputState>,
    babelfish_translate_input: Entity<InputState>,
    settings_search_input: Entity<InputState>,
    sync_time_zone_input: Entity<InputState>,
    _sync_time_zone_sub: Subscription,
    news_feeds_ui: ui_settings::NewsFeedsUiState,
    hub_backup_name_input: Entity<InputState>,
    hub_backup_passphrase_input: Entity<InputState>,
    hub_backup_passphrase_again_input: Entity<InputState>,
    hub_backup_path_input: Entity<InputState>,
    hub_backup_import_passphrase_input: Entity<InputState>,
    account_label_input: Entity<InputState>,
    reauth_secret_input: Entity<InputState>,
    account_label_bound: Option<AccountId>,
    _account_label_sub: Subscription,
    _settings_search_sub: Subscription,
    sync_in_flight: bool,
    stage_status: Option<String>,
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
    ed_attendee_input: Entity<InputState>,
    ed_custom_link_input: Entity<InputState>,
    chat_draft: Entity<TextareaState>,
    chat_filter_input: Entity<InputState>,
    list_filter_bound: Option<HubSection>,
    chat_list: ListState,
    chat_list_revealed: Option<usize>,
    _chat_filter_sub: Subscription,
    _chat_draft_sub: Subscription,
    call_chat_draft: Entity<TextareaState>,
    _call_chat_draft_sub: Subscription,
    directory_search_input: Entity<InputState>,
    _directory_search_sub: Subscription,
    personen_search_input: Entity<InputState>,
    _personen_search_sub: Subscription,
    personen_write_name: Entity<InputState>,
    personen_write_email: Entity<InputState>,
    personen_write_phone: Entity<InputState>,
    personen_new_open: bool,
    personen_new_source: Option<String>,
    personen_edit_source: Option<String>,
    personen_reconcile_selected: Vec<String>,
    neuer_chat_input: Entity<InputState>,
    _neuer_chat_sub: Subscription,
    dial_input: Entity<InputState>,
    _dial_sub: Subscription,
    ed_repeat: SimpleRepeat,
    ed_link_mode: EditorLinkMode,
    ed_extra_sources: Vec<String>,
    editor_status: Option<String>,
    noted_local_day: NaiveDate,
    call_pictures: call_pictures::CallPictures,
    camera_picker_open: bool,
    share_picker_open: bool,
    audio_popover_open: bool,
    call_people_popover_open: bool,
    camera_strip_collapsed: bool,
    copied_code_block_id: Option<String>,
    chat_media: std::collections::HashMap<String, ChatMediaItem>,
    quick_link_form_open: bool,
    quick_link_label_input: Entity<InputState>,
    quick_link_url_input: Entity<InputState>,
    today_news_form: Option<ui_calendar::TodayNewsFormState>,
}
#[derive(Clone)]
pub(crate) enum ChatMediaItem {
    Ready(std::sync::Arc<Image>),
    Failed,
}
fn detect_image_format(bytes: &[u8]) -> Option<ImageFormat> {
    if bytes.starts_with(b"\x89PNG\r\n\x1a\n") {
        Some(ImageFormat::Png)
    } else if bytes.starts_with(&[0xFF, 0xD8, 0xFF]) {
        Some(ImageFormat::Jpeg)
    } else if bytes.starts_with(b"GIF87a") || bytes.starts_with(b"GIF89a") {
        Some(ImageFormat::Gif)
    } else if bytes.len() >= 12 && &bytes[0..4] == b"RIFF" && &bytes[8..12] == b"WEBP" {
        Some(ImageFormat::Webp)
    } else if bytes.starts_with(b"BM") {
        Some(ImageFormat::Bmp)
    } else {
        None
    }
}

impl XbabelHubView {
    fn new(
        mut hub: HubController,
        tokio_runtime: std::sync::Arc<tokio::runtime::Runtime>,
        paths: XdgPaths,
        profile_lock: std::sync::Arc<std::sync::Mutex<ChromiumProfileLock>>,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Self {
        let focus_handle = cx.focus_handle();
        window.focus(&focus_handle, cx);
        let name_input =
            cx.new(|cx| InputState::new(window, cx).placeholder(hub.settings_name_placeholder()));
        let url_input = cx.new(|cx| {
            InputState::new(window, cx)
                .default_value(CalDavPreset::AppleIcloud.default_url())
                .placeholder("https://caldav.icloud.com")
        });
        let username_input = cx
            .new(|cx| InputState::new(window, cx).placeholder(hub.settings_username_placeholder()));
        let password_input = cx
            .new(|cx| InputState::new(window, cx).placeholder(hub.settings_password_placeholder()));
        password_input.update(cx, |input, cx| input.toggle_masked(window, cx));
        let today_str = Local::now().date_naive().format("%Y-%m-%d").to_string();
        let ed_title_input =
            cx.new(|cx| InputState::new(window, cx).placeholder(hub.calendar_title_placeholder()));
        let ed_date_input = cx.new(|cx| InputState::new(window, cx).default_value(today_str));
        let ed_start_input = cx.new(|cx| InputState::new(window, cx).default_value("10:00"));
        let ed_end_input = cx.new(|cx| InputState::new(window, cx).default_value("11:00"));
        let ed_location_input = cx
            .new(|cx| InputState::new(window, cx).placeholder(hub.calendar_location_placeholder()));
        let ed_attendee_input = cx
            .new(|cx| InputState::new(window, cx).placeholder(hub.calendar_attendee_placeholder()));
        let ed_custom_link_input =
            cx.new(|cx| InputState::new(window, cx).placeholder("https://zoom.us/j/..."));
        let chat_draft = cx.new(|cx| {
            TextareaState::new(window, cx)
                .auto_grow(1, 8)
                .submit_on_enter(true)
                .placeholder(hub.chats_draft_placeholder())
        });
        let chat_filter_input =
            cx.new(|cx| InputState::new(window, cx).placeholder(hub.chats_filter_placeholder()));
        let _chat_filter_sub = cx.subscribe(
            &chat_filter_input,
            |this: &mut Self, input, event: &InputEvent, cx| {
                if matches!(event, InputEvent::Change) {
                    let query = input.read(cx).value().to_string();
                    this.hub.set_chat_filter_query(&query);
                    cx.notify();
                }
            },
        );
        let call_chat_draft = cx.new(|cx| {
            TextareaState::new(window, cx)
                .auto_grow(1, 8)
                .submit_on_enter(true)
                .placeholder(hub.chats_draft_placeholder())
        });
        let _chat_draft_sub = cx.subscribe_in(
            &chat_draft,
            window,
            |this: &mut Self, input, event: &InputEvent, window, cx| {
                let InputEvent::PressEnter { shift, .. } = *event else {
                    return;
                };
                let Some(text) = composer_text_on_enter(shift, &input.read(cx).value()) else {
                    return;
                };
                let Some(conversation_id) = this
                    .hub
                    .open_thread()
                    .map(|thread| thread.conversation_id.clone())
                else {
                    return;
                };
                let sent = this.hub.send_open_text(&conversation_id, &text);
                if sent.is_ok() {
                    input.update(cx, |input, cx| input.set_value("", window, cx));
                }
                let _ = this.hub.set_open_typing(&conversation_id, false);
                cx.notify();
            },
        );
        let _call_chat_draft_sub = cx.subscribe_in(
            &call_chat_draft,
            window,
            |this: &mut Self, input, event: &InputEvent, window, cx| {
                let InputEvent::PressEnter { shift, .. } = *event else {
                    return;
                };
                let Some(text) = composer_text_on_enter(shift, &input.read(cx).value()) else {
                    return;
                };
                if this.hub.send_call_chat_text(&text).is_ok() {
                    input.update(cx, |input, cx| input.set_value("", window, cx));
                }
                cx.notify();
            },
        );
        let directory_search_input = cx
            .new(|cx| InputState::new(window, cx).placeholder(hub.directory_search_placeholder()));
        let dial_input =
            cx.new(|cx| InputState::new(window, cx).placeholder(hub.dial_field_placeholder()));
        let quick_link_label_input = cx.new(|cx| {
            InputState::new(window, cx).placeholder(hub.today_quick_links_label_placeholder())
        });
        let quick_link_url_input = cx.new(|cx| {
            InputState::new(window, cx).placeholder(hub.today_quick_links_url_placeholder())
        });
        let _directory_search_sub = cx.subscribe(
            &directory_search_input,
            |this: &mut Self, input, event: &InputEvent, cx| match event {
                InputEvent::Focus => {
                    this.hub.open_directory_dropdown();
                    this.hub.focus_shared();
                    cx.notify();
                }
                InputEvent::Change | InputEvent::PressEnter { .. } => {
                    let query = input.read(cx).value().to_string();
                    this.hub.set_calls_people_search_text(&query);
                    cx.notify();
                }
                InputEvent::Blur => {}
            },
        );
        let personen_search_input =
            cx.new(|cx| InputState::new(window, cx).placeholder(hub.personen_search_placeholder()));
        let personen_write_name =
            cx.new(|cx| InputState::new(window, cx).placeholder(hub.personen_name_placeholder()));
        let personen_write_email =
            cx.new(|cx| InputState::new(window, cx).placeholder(hub.personen_email_placeholder()));
        let personen_write_phone =
            cx.new(|cx| InputState::new(window, cx).placeholder(hub.personen_phone_placeholder()));
        let neuer_chat_input =
            cx.new(|cx| InputState::new(window, cx).placeholder(hub.neuer_chat_placeholder()));
        let _neuer_chat_sub = cx.subscribe(
            &neuer_chat_input,
            |this: &mut Self, input, event: &InputEvent, cx| {
                if matches!(event, InputEvent::Change) {
                    let query = input.read(cx).value().to_string();
                    this.hub.set_neuer_chat_text(&query);
                    cx.notify();
                }
            },
        );
        let _personen_search_sub = cx.subscribe(
            &personen_search_input,
            |this: &mut Self, input, event: &InputEvent, cx| {
                if matches!(event, InputEvent::Change) {
                    let query = input.read(cx).value().to_string();
                    this.hub.set_personen_search_text(&query);
                    cx.notify();
                }
            },
        );
        let _dial_sub = cx.subscribe(
            &dial_input,
            |this: &mut Self, input, event: &InputEvent, cx| {
                if let InputEvent::PressEnter { .. } = event {
                    let query = input.read(cx).value().to_string();
                    let _ = this.hub.place_from_dial_field(&query);
                    cx.notify();
                }
            },
        );
        let palette_input =
            cx.new(|cx| InputState::new(window, cx).placeholder(hub.palette_placeholder()));
        let _palette_sub = cx.subscribe(
            &palette_input,
            |this: &mut Self, _, event: &InputEvent, cx| {
                if matches!(event, InputEvent::Change) {
                    this.palette_selected_idx = 0;
                    cx.notify();
                }
            },
        );

        let teams_sessions = TeamsSessionManager::with_runtime(
            paths.profiles_dir.clone(),
            profile_lock,
            Box::new(xbabel_core::OsProcessSpawner),
            std::time::Duration::from_secs(5),
        );
        hub.attach_teams_runtime(teams_sessions);
        let (live_tx, mut live_rx) =
            tokio::sync::mpsc::unbounded_channel::<controller::LiveTeamsEvent>();
        let live_bridge =
            controller::TokioLiveTeamsBridge::new(tokio_runtime.handle().clone(), live_tx);
        hub.set_live_teams_bridge(Box::new(live_bridge));
        hub.set_teams_graph_probe(Box::new(CdpGraphProbe));
        hub.open_hub(HubOpenMode::Interactive);
        linux_tray::install_from_session_environment(&mut hub);
        linux_hotkeys::install_from_session_environment(&mut hub);
        computer_call_devices::install_at_hub_start(
            &mut hub,
            Box::new(computer_call_devices::PipeWireComputerCallDevices::new()),
        );
        let jitsi_default = hub.config().default_jitsi_base_url.clone();
        let jitsi_base_input = cx.new(|cx| {
            InputState::new(window, cx)
                .default_value(jitsi_default)
                .placeholder("https://meet.jit.si")
        });
        let babelfish_cfg = hub.config().babelfish.clone();
        let babelfish_ollama_input = cx.new(|cx| {
            InputState::new(window, cx)
                .default_value(babelfish_cfg.ollama_base_url.clone())
                .placeholder("http://127.0.0.1:11434")
        });
        let babelfish_model_input = cx.new(|cx| {
            InputState::new(window, cx)
                .default_value(babelfish_cfg.model.clone())
                .placeholder("llama3.2")
        });
        let babelfish_translate_input = cx.new(|cx| {
            InputState::new(window, cx)
                .default_value(babelfish_cfg.translate_default.clone())
                .placeholder("de-CH")
        });
        let settings_search_input =
            cx.new(|cx| InputState::new(window, cx).placeholder(hub.settings_search_placeholder()));
        let sync_time_zone_input = cx.new(|cx| {
            InputState::new(window, cx)
                .default_value(hub.hub_time_zone())
                .placeholder(hub.settings_field_label(SettingsField::TimeZone))
        });
        let _sync_time_zone_sub = cx.subscribe_in(
            &sync_time_zone_input,
            window,
            |this: &mut Self, input, event: &InputEvent, window, cx| {
                if matches!(event, InputEvent::PressEnter { .. } | InputEvent::Blur) {
                    let typed = input.read(cx).value().to_string();
                    let _ = this.hub.set_hub_time_zone(&typed);
                    let resolved = this.hub.hub_time_zone();
                    if input.read(cx).value() != resolved {
                        input.update(cx, |input, cx| input.set_value(resolved, window, cx));
                    }
                    cx.notify();
                }
            },
        );
        let hub_backup_name_input = cx.new(|cx| InputState::new(window, cx));
        let hub_backup_passphrase_input = cx.new(|cx| InputState::new(window, cx));
        hub_backup_passphrase_input.update(cx, |input, cx| input.toggle_masked(window, cx));
        let hub_backup_passphrase_again_input = cx.new(|cx| InputState::new(window, cx));
        hub_backup_passphrase_again_input.update(cx, |input, cx| input.toggle_masked(window, cx));
        let hub_backup_path_input = cx.new(|cx| InputState::new(window, cx));
        let hub_backup_import_passphrase_input = cx.new(|cx| InputState::new(window, cx));
        hub_backup_import_passphrase_input.update(cx, |input, cx| input.toggle_masked(window, cx));
        let _settings_search_sub = cx.subscribe(
            &settings_search_input,
            |this: &mut Self, input, event: &InputEvent, cx| {
                if matches!(event, InputEvent::Change) {
                    let query = input.read(cx).value().to_string();
                    this.hub.set_settings_search_query(&query);
                    cx.notify();
                }
            },
        );
        let account_label_input =
            cx.new(|cx| InputState::new(window, cx).placeholder(hub.settings_name_placeholder()));
        let reauth_secret_input = cx
            .new(|cx| InputState::new(window, cx).placeholder(hub.settings_password_placeholder()));
        let _account_label_sub = cx.subscribe_in(
            &account_label_input,
            window,
            |this: &mut Self, _, event: &InputEvent, window, cx| {
                if matches!(event, InputEvent::PressEnter { .. } | InputEvent::Blur) {
                    this.commit_account_label_field(window, cx);
                }
            },
        );
        let window_focused = window.is_window_active();
        let window_activation = cx.observe_window_activation(window, |view, window, _cx| {
            view.window_focused = window.is_window_active();
        });
        let hub_view = cx.entity();
        window.on_window_should_close(cx, move |window, cx| {
            hub_view.update(cx, |view, _cx| {
                let decision = xbabel_core::tray_pointer_decision(xbabel_core::TrayPointer::Close);
                view.hub.apply_window_visibility(decision);
                view.window_focused = false;
            });
            withdraw_hub_window(window);
            false
        });
        let news_feeds_ui = ui_settings::NewsFeedsUiState::new(window, cx, &hub);
        let mut view = Self {
            hub,
            window_focused,
            _window_activation: window_activation,
            _tokio_runtime: tokio_runtime,
            paths,
            focus_handle,
            onboarding_mode: OnboardingMode::TeamsOrg,
            onboarding_context: ContextKind::Personal,
            onboarding_color: COLOR_SWATCHES[0],
            onboarding_status: None,
            name_input,
            url_input,
            username_input,
            password_input,
            jitsi_base_input,
            babelfish_ollama_input,
            babelfish_model_input,
            babelfish_translate_input,
            settings_search_input,
            sync_time_zone_input,
            _sync_time_zone_sub,
            news_feeds_ui,
            hub_backup_name_input,
            hub_backup_passphrase_input,
            hub_backup_passphrase_again_input,
            hub_backup_path_input,
            hub_backup_import_passphrase_input,
            account_label_input,
            reauth_secret_input,
            account_label_bound: None,
            _account_label_sub,
            _settings_search_sub,
            sync_in_flight: false,
            stage_status: None,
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
            ed_attendee_input,
            ed_custom_link_input,
            chat_draft,
            chat_filter_input,
            list_filter_bound: None,
            chat_list: ListState::new(0, ListAlignment::Top, px(80.)).measure_all(),
            chat_list_revealed: None,
            _chat_filter_sub,
            _chat_draft_sub,
            call_chat_draft,
            _call_chat_draft_sub,
            directory_search_input,
            _directory_search_sub,
            personen_search_input,
            _personen_search_sub,
            personen_write_name,
            personen_write_email,
            personen_write_phone,
            personen_new_open: false,
            personen_new_source: None,
            personen_edit_source: None,
            personen_reconcile_selected: Vec::new(),
            neuer_chat_input,
            _neuer_chat_sub,
            dial_input,
            _dial_sub,
            ed_repeat: SimpleRepeat::None,
            ed_link_mode: EditorLinkMode::None,
            ed_extra_sources: Vec::new(),
            editor_status: None,
            noted_local_day: Local::now().date_naive(),
            call_pictures: call_pictures::CallPictures::default(),
            camera_picker_open: false,
            share_picker_open: false,
            audio_popover_open: false,
            call_people_popover_open: false,
            camera_strip_collapsed: false,
            copied_code_block_id: None,
            chat_media: std::collections::HashMap::new(),
            quick_link_form_open: false,
            quick_link_label_input,
            quick_link_url_input,
            today_news_form: None,
        };
        if view.hub.sync_clock_has_calendar_or_mail() {
            view.trigger_sync(cx);
        }
        cx.spawn(async move |this, cx| {
            while let Some(first) = live_rx.recv().await {
                let keep_going = this
                    .update(cx, |view, cx| {
                        view.hub.apply_live_teams_event(first);
                        while let Ok(next) = live_rx.try_recv() {
                            view.hub.apply_live_teams_event(next);
                        }
                        view.sync_call_pictures(cx);
                        if view.hub.hub_window_visible() {
                            cx.notify();
                        }
                    })
                    .is_ok();
                if !keep_going {
                    break;
                }
            }
        })
        .detach();
        view.poll_and_notify_reminders(cx);
        cx.spawn(async move |this, cx| {
            loop {
                let wait_secs = this
                    .update(cx, |view, _cx| {
                        u64::from(view.hub.hub_sync_interval_minutes()) * 60
                    })
                    .unwrap_or(15 * 60);
                cx.background_executor()
                    .timer(StdDuration::from_secs(wait_secs))
                    .await;
                let keep_going = this
                    .update(cx, |view, cx| {
                        if view.hub.sync_clock_has_calendar_or_mail() {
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
                        let now = Local::now();
                        let day_changed = local_day_changed(view.noted_local_day, now);
                        if day_changed {
                            view.noted_local_day = now.date_naive();
                        }
                        let mut repaint_hub_window = false;
                        if view.hub.ask_conversation_list() {
                            repaint_hub_window = true;
                        }
                        let inbox_changed = view.hub.refresh_stream(now.hour() as u8);
                        let directory_changed = view.hub.refresh_search();
                        if HubController::personal_listing_poll_due(ticks) {
                            view.hub.refresh_personal_conversations();
                        }
                        view.hub.request_missing_direct_presence();
                        let presence_changed = view.hub.apply_background_direct_presence();
                        view.hub.request_open_thread_media();
                        let media_changed = view.apply_background_chat_media();
                        if inbox_changed || directory_changed || presence_changed || media_changed {
                            cx.notify();
                        }
                        if view.hub.active_stage().is_some()
                            || view.hub.call_video_account().is_some()
                            || view.hub.call_banner().is_some()
                            || ticks.is_multiple_of(30)
                            || day_changed
                        {
                            repaint_hub_window = true;
                        }
                        if ticks.is_multiple_of(15) {
                            view.poll_and_notify_reminders(cx);
                        }
                        let shell_decisions = apply_status_notifier_clicks(view);
                        let mut menu_show = false;
                        let mut end_process = false;
                        for row in linux_tray::take_status_notifier_rows() {
                            if matches!(row, xbabel_core::TrayMenuRow::PresenceChoice { .. }) {
                                repaint_hub_window = true;
                            }
                            match view.hub.choose_tray_row(&row) {
                                Ok(Some(xbabel_core::TrayShellRequest::Show)) => menu_show = true,
                                Ok(Some(xbabel_core::TrayShellRequest::EndProcess)) => {
                                    end_process = true;
                                }
                                Ok(None) | Err(_) => {}
                            }
                        }
                        if menu_show {
                            view.hub
                                .apply_window_visibility(xbabel_core::TrayPointerDecision::Show);
                            view.window_focused = true;
                        }
                        for id in linux_hotkeys::take_portal_shortcut_presses() {
                            let _ = view.hub.dispatch_hotkey(id);
                        }
                        linux_hotkeys::apply_portal_grant(&mut view.hub);
                        view.hub.sync_tray();
                        let showed_hub_window = menu_show
                            || shell_decisions.iter().any(|decision| {
                                matches!(decision, xbabel_core::TrayPointerDecision::Show)
                            });
                        let entity_id = cx.entity_id();
                        let _ = cx.with_window(entity_id, |window, cx| {
                            if menu_show {
                                apply_hub_window_on_shell(
                                    window,
                                    cx,
                                    xbabel_core::TrayPointerDecision::Show,
                                );
                            }
                            for decision in shell_decisions {
                                apply_hub_window_on_shell(window, cx, decision);
                            }
                        });
                        if end_process {
                            cx.quit();
                        }
                        if view.hub.hub_window_visible()
                            && (repaint_hub_window || showed_hub_window)
                        {
                            cx.notify();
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

    fn apply_background_chat_media(&mut self) -> bool {
        let fetched = self.hub.take_loaded_chat_media();
        if fetched.is_empty() {
            return false;
        }
        let mut changed = false;
        for (url, result) in fetched {
            let item = match result {
                Ok(bytes) => match detect_image_format(&bytes) {
                    Some(format) => {
                        ChatMediaItem::Ready(std::sync::Arc::new(Image::from_bytes(format, bytes)))
                    }
                    None => ChatMediaItem::Failed,
                },
                Err(_) => ChatMediaItem::Failed,
            };
            self.chat_media.insert(url, item);
            changed = true;
        }
        changed
    }

    pub(crate) fn sync_call_pictures(&mut self, cx: &mut Context<Self>) {
        let mut drop_hook = call_pictures::GpuiAppImageDrop(cx);
        self.hub.flush_call_pictures(
            &mut self.call_pictures,
            std::time::Instant::now(),
            &mut drop_hook,
        );
    }

    fn step_size(&self, step: surface::ShellStep) -> u16 {
        let scale = self.hub.hub_text_scale();
        match step {
            surface::ShellStep::Title => scale.title_px,
            surface::ShellStep::Body => scale.body_px,
            surface::ShellStep::Meta => scale.meta_px,
        }
    }

    fn shell_face(&self, page: surface::ShellPage, step: surface::ShellStep) -> surface::TypeFace {
        let shell = surface::page_shell(page);
        let listed = shell.steps.into_iter().any(|candidate| candidate == step);
        if shell.header_count == 1 && step == surface::ShellStep::Title && listed {
            let mut face = shell.header;
            face.size_px = self.step_size(step);
            face
        } else {
            surface::shell_type_px(step, self.step_size(step))
        }
    }

    fn shell_text(face: surface::TypeFace, label: impl Into<SharedString>) -> AnyElement {
        div()
            .font_family(face.family)
            .font_weight(FontWeight(f32::from(face.weight)))
            .text_size(px(f32::from(face.size_px)))
            .text_color(surface_rgba(face.color))
            .when(face.muted, |text| text)
            .child(label.into())
            .into_any_element()
    }

    fn chats_and_calls_paints(&self) -> Vec<surface::ShellActionPaint> {
        let mut actions = Vec::new();
        let calls = self.hub.call_actions();
        if calls.answer {
            actions.push(surface::ShellAction::Answer);
        }
        let message_list = matches!(
            self.hub.section(),
            HubSection::Chats | HubSection::Groups | HubSection::Channels
        );
        if (message_list && self.hub.open_thread().is_some())
            || (self.hub.section() == HubSection::Calls
                && self.hub.active_call_conversation_id().is_some()
                && self.hub.is_call_chat_open())
        {
            actions.push(surface::ShellAction::Send);
        }
        if self.hub.person_sheet().is_some() {
            actions.push(surface::ShellAction::ClosePerson);
        }
        if calls.reject {
            actions.push(surface::ShellAction::Reject);
        }
        if calls.mute {
            actions.push(surface::ShellAction::Mute);
        }
        if calls.hangup {
            actions.push(surface::ShellAction::Hangup);
        }
        if self.hub.compact_active_call_bar().is_some() {
            actions.push(surface::ShellAction::Back);
        }
        if message_list {
            actions.push(surface::ShellAction::Refresh);
            if self.hub.section() == HubSection::Chats {
                actions.push(surface::ShellAction::PlaceCall);
            }
            actions.extend([
                surface::ShellAction::Summarize,
                surface::ShellAction::Translate,
                surface::ShellAction::OpenPerson,
                surface::ShellAction::Back,
            ]);
        }
        surface::paint_actions(&actions)
            .into_iter()
            .map(|mut paint| {
                let (background, text) =
                    surface::section_button(self.front_surface(), paint.background, paint.text);
                paint.background = background;
                paint.text = text;
                paint
            })
            .collect()
    }

    fn front_surface(&self) -> surface::FrontSurface {
        if self.palette_open {
            surface::FrontSurface::Cover(surface::FrontCover::CommandPalette)
        } else if self.editor_open {
            surface::FrontSurface::Cover(surface::FrontCover::Editor)
        } else if self.hub.person_sheet().is_some() {
            surface::FrontSurface::Cover(surface::FrontCover::Sheet)
        } else {
            surface::FrontSurface::Section
        }
    }

    fn shell_action<
        T: Into<ElementId>,
        U: Into<SharedString>,
        V: Fn(&mut Self, &mut Window, &mut Context<Self>) + 'static,
    >(
        id: T,
        label: U,
        action: surface::ShellAction,
        paints: &[surface::ShellActionPaint],
        on_click: V,
        cx: &mut Context<Self>,
    ) -> impl IntoElement + use<T, U, V> {
        let paint = paints
            .iter()
            .copied()
            .find(|item| item.action == action)
            .unwrap_or(surface::ShellActionPaint {
                action,
                background: None,
                text: surface::ObsidianText::Primary.color(),
                hover: Some(surface::ObsidianElevation::Hover.color()),
            });
        div()
            .id(id)
            .px_3()
            .py_2()
            .rounded_md()
            .text_color(surface_rgba(paint.text))
            .when_some(paint.background, |button, background| {
                button.bg(surface_rgba(background))
            })
            .text_xs()
            .font_semibold()
            .cursor_pointer()
            .when_some(paint.hover.map(surface_rgba), |button, hover| {
                button.hover(move |style| style.bg(hover))
            })
            .on_click(cx.listener(move |this, _, window, cx| {
                on_click(this, window, cx);
                cx.notify();
            }))
            .child(label.into())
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
        let paint = surface::navigation(if active {
            surface::NavigationState::Active
        } else {
            surface::NavigationState::Inactive
        });
        div()
            .id(id)
            .px_3()
            .py_2()
            .rounded_md()
            .text_color(surface_rgba(paint.text))
            .when_some(paint.background, |button, background| {
                button.bg(surface_rgba(background))
            })
            .text_xs()
            .font_semibold()
            .cursor_pointer()
            .on_click(cx.listener(move |this, _, window, cx| {
                on_click(this, window, cx);
                cx.notify();
            }))
            .child(label.into())
    }

    fn settings_rgba(color: surface::SurfaceColor) -> Rgba {
        assert!(
            surface::settings_chrome().contains(&color),
            "settings paint is outside the surface system"
        );
        surface_rgba(color)
    }

    fn settings_type_div(role: surface::TypeRole) -> Div {
        div()
            .font_family(role.family)
            .font_weight(FontWeight(f32::from(role.weight)))
            .text_size(px(f32::from(role.size_px)))
            .text_color(Self::settings_rgba(role.color))
    }

    fn settings_meta_text(&self) -> Div {
        let mut meta = surface::settings_meta();
        meta.size_px = self.step_size(surface::ShellStep::Meta);
        Self::settings_type_div(meta)
    }

    fn tint_identified(el: Div) -> Div {
        let tint = surface::settings_choice(surface::NavigationState::Active)
            .background
            .expect("active settings choice");
        el.bg(Self::settings_rgba(tint)).rounded_sm().px_1()
    }

    fn settings_page_header(&self, label: impl Into<SharedString>) -> Div {
        let mut header = surface::settings_page_headers()[0];
        header.size_px = self.step_size(surface::ShellStep::Title);
        Self::settings_type_div(header).child(label.into())
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
struct OnboardingNotice {
    message: String,
    status: Option<surface::SettingsStatus>,
}

fn onboarding_notice(message: impl Into<String>, failure: bool) -> OnboardingNotice {
    OnboardingNotice {
        message: message.into(),
        status: failure.then_some(surface::SettingsStatus::Error),
    }
}

impl XbabelHubView {
    fn settings_status_line(
        &self,
        message: impl Into<SharedString>,
        status: surface::SettingsStatus,
    ) -> Div {
        let mut meta = surface::settings_meta();
        meta.size_px = self.step_size(surface::ShellStep::Meta);
        div()
            .font_family(meta.family)
            .font_weight(FontWeight(f32::from(meta.weight)))
            .text_size(px(f32::from(meta.size_px)))
            .text_color(Self::settings_rgba(surface::settings_status(status)))
            .child(message.into())
    }

    fn settings_notice(&self, notice: OnboardingNotice) -> Div {
        match notice.status {
            Some(status) => self.settings_status_line(notice.message, status),
            None => self.settings_meta_text().child(notice.message),
        }
    }

    fn press_device_check(&mut self) {
        if self.hub.device_check().running {
            self.hub.stop_device_check();
        } else {
            self.hub.start_device_check();
        }
    }

    fn settings_choice_button<
        T: Into<ElementId>,
        U: Into<SharedString>,
        V: Fn(&mut Self, &mut Window, &mut Context<Self>) + 'static,
    >(
        &self,
        id: T,
        label: U,
        active: bool,
        on_click: V,
        cx: &mut Context<Self>,
    ) -> impl IntoElement + use<T, U, V> {
        let obsidian = surface::settings_obsidian_surface();
        let switch = surface::settings_switch_paint(active);
        let paint = surface::settings_choice(if active {
            surface::NavigationState::Active
        } else {
            surface::NavigationState::Inactive
        });
        let mut copy = surface::settings_body();
        copy.size_px = self.step_size(surface::ShellStep::Body);
        h_flex()
            .id(id)
            .items_center()
            .gap_2()
            .px_2()
            .py_1()
            .rounded_md()
            .border_1()
            .border_color(Self::settings_rgba(if active {
                obsidian.active_border
            } else {
                obsidian.border_subtle
            }))
            .font_family(copy.family)
            .font_weight(FontWeight(f32::from(copy.weight)))
            .text_size(px(f32::from(copy.size_px)))
            .text_color(Self::settings_rgba(paint.text))
            .cursor_pointer()
            .when_some(paint.background, |row, background| {
                row.bg(Self::settings_rgba(background))
            })
            .on_click(cx.listener(move |this, _, window, cx| {
                on_click(this, window, cx);
                cx.notify();
            }))
            .child(
                div()
                    .w(px(14.))
                    .h(px(8.))
                    .rounded_full()
                    .bg(Self::settings_rgba(switch.track_bg))
                    .border_1()
                    .border_color(Self::settings_rgba(switch.border))
                    .flex()
                    .items_center()
                    .when(active, |el| el.justify_end())
                    .px(px(1.))
                    .child(
                        div()
                            .w(px(5.))
                            .h(px(5.))
                            .rounded_full()
                            .bg(Self::settings_rgba(switch.thumb_bg)),
                    ),
            )
            .child(label.into())
    }

    /// **Context** default choice: calendar name with the **Account** **Hub** label under it.
    fn settings_labeled_choice_button<
        T: Into<ElementId>,
        U: Into<SharedString>,
        S: Into<SharedString>,
        V: Fn(&mut Self, &mut Window, &mut Context<Self>) + 'static,
    >(
        &self,
        id: T,
        label: U,
        account_label: S,
        active: bool,
        on_click: V,
        cx: &mut Context<Self>,
    ) -> impl IntoElement + use<T, U, S, V> {
        let paint = surface::settings_choice(if active {
            surface::NavigationState::Active
        } else {
            surface::NavigationState::Inactive
        });
        let mut copy = surface::settings_body();
        copy.size_px = self.step_size(surface::ShellStep::Body);
        let mut meta = surface::settings_meta();
        meta.size_px = self.step_size(surface::ShellStep::Meta);
        div()
            .id(id)
            .px_2()
            .py_1()
            .cursor_pointer()
            .when_some(paint.background, |row, background| {
                row.rounded_md().bg(Self::settings_rgba(background))
            })
            .on_click(cx.listener(move |this, _, window, cx| {
                on_click(this, window, cx);
                cx.notify();
            }))
            .child(
                v_flex()
                    .gap_0()
                    .child(
                        div()
                            .font_family(copy.family)
                            .font_weight(FontWeight(f32::from(copy.weight)))
                            .text_size(px(f32::from(copy.size_px)))
                            .text_color(Self::settings_rgba(paint.text))
                            .child(label.into()),
                    )
                    .child(
                        div()
                            .font_family(meta.family)
                            .font_weight(FontWeight(f32::from(meta.weight)))
                            .text_size(px(f32::from(meta.size_px)))
                            .text_color(Self::settings_rgba(meta.color))
                            .child(account_label.into()),
                    ),
            )
    }

    fn settings_action_button<
        T: Into<ElementId>,
        U: Into<SharedString>,
        V: Fn(&mut Self, &mut Window, &mut Context<Self>) + 'static,
    >(
        &self,
        id: T,
        label: U,
        commit: bool,
        filled: &Cell<bool>,
        on_click: V,
        cx: &mut Context<Self>,
    ) -> impl IntoElement + use<T, U, V> {
        let intent = if commit {
            surface::SettingsAction::CommitOrEnter
        } else {
            surface::SettingsAction::Other
        };
        let prior = if filled.get() {
            vec![surface::SettingsAction::CommitOrEnter, intent]
        } else {
            vec![intent]
        };
        let paints = surface::settings_front_actions(&prior);
        let paint = paints[paints.len() - 1];
        let (background, text) =
            surface::section_button(self.front_surface(), paint.background, paint.text);
        if background.is_some() {
            filled.set(true);
        }
        let mut copy = surface::settings_body();
        copy.size_px = self.step_size(surface::ShellStep::Body);
        div()
            .id(id)
            .px_3()
            .py_2()
            .font_family(copy.family)
            .font_weight(FontWeight(f32::from(copy.weight)))
            .text_size(px(f32::from(copy.size_px)))
            .text_color(Self::settings_rgba(text))
            .cursor_pointer()
            .when_some(background, |row, background| {
                row.rounded_md().bg(Self::settings_rgba(background))
            })
            .on_click(cx.listener(move |this, _, window, cx| {
                on_click(this, window, cx);
                cx.notify();
            }))
            .child(label.into())
    }

    fn navigation_control<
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
        let paint = surface::navigation(if active {
            surface::NavigationState::Active
        } else {
            surface::NavigationState::Inactive
        });
        let copy = surface::rail_and_filter_copy();
        div()
            .id(id)
            .px(px(f32::from(copy.pad_x_px)))
            .py(px(f32::from(copy.pad_y_px)))
            .text_size(px(f32::from(copy.size_px)))
            .line_height(px(f32::from(copy.line_px)))
            .font_family(copy.family)
            .font_weight(FontWeight(f32::from(copy.weight)))
            .text_color(surface_rgba(paint.text))
            .cursor_pointer()
            .when_some(paint.background, |row, background| {
                row.bg(surface_rgba(background))
            })
            .on_click(cx.listener(move |this, _, window, cx| {
                on_click(this, window, cx);
                cx.notify();
            }))
            .child(label.into())
    }

    fn calendar_view_control<
        T: Into<ElementId>,
        U: Into<SharedString>,
        V: Fn(&mut Self, &mut Window, &mut Context<Self>) + 'static,
    >(
        &self,
        id: T,
        label: U,
        active: bool,
        on_click: V,
        cx: &mut Context<Self>,
    ) -> impl IntoElement + use<T, U, V> {
        let paint = surface::calendar_view(if active {
            surface::NavigationState::Active
        } else {
            surface::NavigationState::Inactive
        });
        let mut copy = surface::calendar_body();
        copy.size_px = self.step_size(surface::ShellStep::Body);
        div()
            .id(id)
            .px_2()
            .py_1()
            .font_family(copy.family)
            .font_weight(FontWeight(f32::from(copy.weight)))
            .text_size(px(f32::from(copy.size_px)))
            .text_color(surface_rgba(paint.text))
            .cursor_pointer()
            .when_some(paint.background, |row, background| {
                row.bg(surface_rgba(background))
            })
            .on_click(cx.listener(move |this, _, window, cx| {
                on_click(this, window, cx);
                cx.notify();
            }))
            .child(label.into())
    }

    fn calendar_action_control<
        T: Into<ElementId>,
        U: Into<SharedString>,
        V: Fn(&mut Self, &mut Window, &mut Context<Self>) + 'static,
    >(
        &self,
        id: T,
        label: U,
        paint: surface::ActionPaint,
        on_click: V,
        cx: &mut Context<Self>,
    ) -> impl IntoElement + use<T, U, V> {
        let mut copy = surface::calendar_body();
        copy.size_px = self.step_size(surface::ShellStep::Body);
        div()
            .id(id)
            .px_3()
            .py_2()
            .rounded_md()
            .font_family(copy.family)
            .font_weight(FontWeight(f32::from(copy.weight)))
            .text_size(px(f32::from(copy.size_px)))
            .text_color(surface_rgba(paint.text))
            .cursor_pointer()
            .when_some(paint.fill, |row, fill| row.bg(surface_rgba(fill)))
            .on_click(cx.listener(move |this, _, window, cx| {
                on_click(this, window, cx);
                cx.notify();
            }))
            .child(label.into())
    }

    fn any_text_input_focused(&self, window: &Window, cx: &App) -> bool {
        [
            &self.name_input,
            &self.url_input,
            &self.username_input,
            &self.password_input,
            &self.jitsi_base_input,
            &self.babelfish_ollama_input,
            &self.babelfish_model_input,
            &self.babelfish_translate_input,
            &self.settings_search_input,
            &self.sync_time_zone_input,
            &self.hub_backup_name_input,
            &self.hub_backup_passphrase_input,
            &self.hub_backup_passphrase_again_input,
            &self.hub_backup_path_input,
            &self.hub_backup_import_passphrase_input,
            &self.account_label_input,
            &self.reauth_secret_input,
            &self.palette_input,
            &self.ed_title_input,
            &self.ed_date_input,
            &self.ed_start_input,
            &self.ed_end_input,
            &self.ed_location_input,
            &self.ed_attendee_input,
            &self.ed_custom_link_input,
            &self.chat_filter_input,
            &self.directory_search_input,
            &self.personen_search_input,
            &self.personen_write_name,
            &self.personen_write_email,
            &self.personen_write_phone,
            &self.dial_input,
        ]
        .into_iter()
        .any(|input| input.read(cx).focus_handle(cx).is_focused(window))
            || self.chat_draft.read(cx).focus_handle(cx).is_focused(window)
            || self
                .call_chat_draft
                .read(cx)
                .focus_handle(cx)
                .is_focused(window)
    }

    fn render_topbar_live_pill(&self, cx: &mut Context<Self>) -> Option<AnyElement> {
        let pill = self.hub.topbar_live_pill(Local::now())?;
        let text_primary = surface_rgba(surface::ObsidianText::Primary.color());
        let text_secondary = surface_rgba(surface::ObsidianText::Secondary.color());
        let panel_bg = surface_rgba(surface::ObsidianElevation::Panel.color());
        let border_default = surface_rgba(surface::ObsidianBorder::Default.color());
        let accent = surface_rgba(surface::ObsidianAccent::Champagne.color());
        let accent_tint = surface_rgba(surface::ObsidianAccent::Tint.color());
        let accent_border = surface_rgba(surface::ObsidianAccent::Border.color());
        let on_accent = surface_rgba(surface::ObsidianAccent::OnChampagne.color());
        let online = surface_rgba(surface::PresenceStatusRole::Online.color());
        let busy = surface_rgba(surface::PresenceStatusRole::Busy.color());
        let live_style = surface::topbar_live_pill_surface();
        let active_bg = surface_rgba(live_style.active_bg);
        let active_border = surface_rgba(live_style.active_border);
        let muted_bg = surface_rgba(live_style.muted_bg);
        let danger_bg = surface_rgba(live_style.danger_bg);
        let danger_text = surface_rgba(live_style.danger_text);
        let hover_wash = surface_rgba(live_style.hover_wash);

        let render_active_pill = |title: String,
                                  elapsed_label: String,
                                  muted: bool,
                                  mute_id: &'static str,
                                  mute_label: &'static str,
                                  leave_id: &'static str,
                                  leave_label: &'static str,
                                  jump: Option<(&'static str, &'static str)>,
                                  on_mute: Box<dyn Fn(&mut controller::HubController)>,
                                  on_leave: Box<dyn Fn(&mut controller::HubController)>,
                                  cx: &mut Context<Self>| {
            let label_block = h_flex()
                .gap(px(6.))
                .items_center()
                .child(
                    div()
                        .max_w(px(140.))
                        .overflow_hidden()
                        .whitespace_nowrap()
                        .text_size(px(12.))
                        .font_weight(FontWeight::MEDIUM)
                        .text_color(text_primary)
                        .child(title),
                )
                .child(
                    div()
                        .font_family("JetBrains Mono")
                        .text_size(px(11.5))
                        .text_color(online)
                        .child(elapsed_label),
                );
            let title_el = if let Some((jump_id, jump_label)) = jump {
                label_block
                    .id(jump_id)
                    .cursor_pointer()
                    .tooltip(move |window, cx| {
                        gpui_kit::component::tooltip::Tooltip::new(jump_label).build(window, cx)
                    })
                    .on_click(cx.listener(|this, _, _, cx| {
                        this.hub.return_to_active_call();
                        cx.notify();
                    }))
                    .into_any_element()
            } else {
                label_block.into_any_element()
            };

            h_flex()
                .id("topbar-live-pill")
                .h(px(30.))
                .pl(px(10.))
                .pr(px(4.))
                .gap(px(6.))
                .items_center()
                .rounded_full()
                .bg(active_bg)
                .border_1()
                .border_color(active_border)
                .child(div().size(px(7.)).rounded_full().bg(online).flex_none())
                .child(title_el)
                .child(
                    div()
                        .id(mute_id)
                        .size(px(24.))
                        .rounded_full()
                        .flex()
                        .items_center()
                        .justify_center()
                        .cursor_pointer()
                        .when(muted, |el| el.bg(muted_bg).text_color(busy))
                        .when(!muted, |el| {
                            el.text_color(text_secondary)
                                .hover(move |s| s.bg(hover_wash).text_color(text_primary))
                        })
                        .tooltip(move |window, cx| {
                            gpui_kit::component::tooltip::Tooltip::new(mute_label).build(window, cx)
                        })
                        .on_click(cx.listener(move |this, _, _, cx| {
                            on_mute(&mut this.hub);
                            cx.notify();
                        }))
                        .child(
                            svg()
                                .path(surface::LucideIcon::Mic.asset_path())
                                .size(px(13.)),
                        ),
                )
                .child(
                    div()
                        .id(leave_id)
                        .h(px(22.))
                        .px(px(8.))
                        .rounded_full()
                        .flex()
                        .items_center()
                        .bg(danger_bg)
                        .text_color(danger_text)
                        .text_size(px(11.))
                        .font_weight(FontWeight::MEDIUM)
                        .hover(move |s| s.bg(busy).text_color(text_primary))
                        .cursor_pointer()
                        .on_click(cx.listener(move |this, _, _, cx| {
                            on_leave(&mut this.hub);
                            cx.notify();
                        }))
                        .child(leave_label),
                )
                .into_any_element()
        };

        let el = match pill {
            TopbarLivePill::UpcomingMeeting {
                event_id,
                title,
                countdown_label,
                join_label,
            } => h_flex()
                .id("topbar-live-pill")
                .h(px(30.))
                .pl(px(10.))
                .pr(px(4.))
                .gap(px(8.))
                .items_center()
                .rounded_full()
                .bg(panel_bg)
                .border_1()
                .border_color(border_default)
                .child(div().size(px(7.)).rounded_full().bg(accent).flex_none())
                .child(
                    div()
                        .max_w(px(160.))
                        .overflow_hidden()
                        .whitespace_nowrap()
                        .text_size(px(12.))
                        .font_weight(FontWeight::MEDIUM)
                        .text_color(text_primary)
                        .child(title),
                )
                .child(
                    div()
                        .font_family("JetBrains Mono")
                        .text_size(px(11.5))
                        .text_color(text_secondary)
                        .child(countdown_label),
                )
                .child(
                    div()
                        .id("topbar-pill-join")
                        .h(px(22.))
                        .px(px(9.))
                        .rounded_full()
                        .flex()
                        .items_center()
                        .bg(accent_tint)
                        .border_1()
                        .border_color(accent_border)
                        .text_size(px(11.5))
                        .font_weight(FontWeight::MEDIUM)
                        .text_color(accent)
                        .hover(move |s| s.bg(accent).text_color(on_accent))
                        .cursor_pointer()
                        .on_click(cx.listener(move |this, _, _, cx| {
                            if let Err(err) = this
                                .hub
                                .join_event_meeting(&event_id, Utc::now().timestamp())
                            {
                                this.stage_status =
                                    Some(this.hub.settings_shown_message(&err.to_string()));
                            } else {
                                this.stage_status = None;
                            }
                            cx.notify();
                        }))
                        .child(join_label),
                )
                .into_any_element(),
            TopbarLivePill::ActiveCall {
                account_id,
                title,
                elapsed_label,
                muted,
                mute_label,
                hangup_label,
                jump_label,
            } => {
                let mute_account = account_id.clone();
                let hangup_account = account_id;
                render_active_pill(
                    title,
                    elapsed_label,
                    muted,
                    "topbar-pill-mute",
                    mute_label,
                    "topbar-pill-hangup",
                    hangup_label,
                    Some(("topbar-pill-jump-calls", jump_label)),
                    Box::new(move |hub| {
                        let _ = hub.toggle_mute(&mute_account);
                    }),
                    Box::new(move |hub| {
                        let _ = hub.hangup_call(&hangup_account);
                    }),
                    cx,
                )
            }
            TopbarLivePill::ActiveStage {
                title,
                elapsed_label,
                muted,
                mute_label,
                leave_label,
            } => render_active_pill(
                title,
                elapsed_label,
                muted,
                "topbar-pill-stage-mute",
                mute_label,
                "topbar-pill-stage-leave",
                leave_label,
                None,
                Box::new(|hub| {
                    let _ = hub.toggle_stage_mute();
                }),
                Box::new(|hub| {
                    let _ = hub.leave_stage();
                }),
                cx,
            ),
        };
        Some(el)
    }

    fn render_titlebar(&self, cx: &mut Context<Self>) -> impl IntoElement {
        let filter = self.hub.context_filter();
        let inset = surface::inset_workspace_geometry();
        let shell_bg = surface_rgba(surface::ObsidianElevation::ShellCanvas.color());
        let panel_bg = surface_rgba(surface::ObsidianElevation::Panel.color());
        let elevated_bg = surface_rgba(surface::ObsidianElevation::Elevated.color());
        let border_subtle = surface_rgba(surface::ObsidianBorder::Subtle.color());
        let border_default = surface_rgba(surface::ObsidianBorder::Default.color());
        let border_strong = surface_rgba(surface::ObsidianBorder::Strong.color());
        let text_primary = surface_rgba(surface::ObsidianText::Primary.color());
        let text_secondary = surface_rgba(surface::ObsidianText::Secondary.color());
        let text_muted = surface_rgba(surface::ObsidianText::Muted.color());
        let accent = surface_rgba(surface::ObsidianAccent::Champagne.color());

        let self_badge = self.hub.topbar_self_badge();
        let presence_color = surface_rgba(surface::presence_status_color(self_badge.presence));
        let subtle_hover = surface_rgba(surface::ObsidianElevation::SubtleHover.color());

        let mut context_seg = h_flex()
            .items_center()
            .p(px(2.))
            .rounded(px(7.))
            .bg(rgba(0xFFFF_FF09))
            .border_1()
            .border_color(border_subtle);
        for choice in self.hub.title_bar_context_filters() {
            let id = match choice {
                ContextFilter::All => "ctx-all",
                ContextFilter::Work => "ctx-work",
                ContextFilter::Personal => "ctx-pers",
            };
            let is_active = filter == choice;
            context_seg = context_seg.child(
                div()
                    .id(id)
                    .px(px(9.))
                    .py(px(3.))
                    .rounded(px(5.))
                    .text_size(px(12.))
                    .font_weight(FontWeight::MEDIUM)
                    .cursor_pointer()
                    .when(is_active, |btn| {
                        btn.bg(elevated_bg).text_color(text_primary)
                    })
                    .when(!is_active, |btn| {
                        btn.text_color(text_secondary)
                            .hover(move |s| s.text_color(text_primary))
                    })
                    .on_click(cx.listener(move |this, _, _, cx| {
                        this.hub.set_context_filter(choice);
                        cx.notify();
                    }))
                    .child(self.hub.context_filter_label(choice)),
            );
        }

        h_flex()
            .w_full()
            .h(surface::shell_geometry_px(inset.topbar_height_px))
            .flex_none()
            .items_center()
            .pl(px(14.))
            .pr(px(12.))
            .gap(px(12.))
            .bg(shell_bg)
            .child(
                h_flex()
                    .flex_1()
                    .min_w_0()
                    .items_center()
                    .gap(px(14.))
                    .when_some(
                        surface::title_bar_leading_cluster().forced_width_px,
                        |cluster, width| cluster.w(surface::shell_geometry_px(width)),
                    )
                    .child(
                        h_flex()
                            .items_center()
                            .gap(px(8.))
                            .child(
                                svg()
                                    .path("icons/xbabel-mark.svg")
                                    .size(px(28.))
                                    .text_color(accent),
                            )
                            .child(
                                h_flex()
                                    .items_baseline()
                                    .text_size(px(15.))
                                    .line_height(px(17.))
                                    .font_weight(FontWeight::BOLD)
                                    .child(div().text_color(accent).child("x"))
                                    .child(div().text_color(text_primary).child("Babel")),
                            ),
                    )
                    .child(context_seg),
            )
            .child(
                h_flex()
                    .id("titlebar-palette")
                    .w(px(400.))
                    .h(px(30.))
                    .flex_none()
                    .px(px(10.))
                    .rounded(px(7.))
                    .bg(panel_bg)
                    .border_1()
                    .border_color(border_default)
                    .items_center()
                    .justify_between()
                    .text_size(px(12.5))
                    .text_color(text_muted)
                    .hover(move |s| {
                        s.bg(elevated_bg)
                            .border_color(border_strong)
                            .text_color(text_secondary)
                    })
                    .cursor_pointer()
                    .on_click(cx.listener(|this, _, window, cx| {
                        if this.palette_open {
                            this.close_palette(window, cx);
                        } else {
                            this.open_palette(window, cx);
                        }
                        cx.notify();
                    }))
                    .child(
                        h_flex()
                            .items_center()
                            .gap(px(8.))
                            .overflow_hidden()
                            .child(
                                svg()
                                    .path(surface::LucideIcon::Search.asset_path())
                                    .size(px(14.))
                                    .text_color(text_muted),
                            )
                            .child(self.hub.palette_rail_label()),
                    )
                    .child(
                        div()
                            .px(px(5.))
                            .py(px(1.))
                            .rounded(px(4.))
                            .bg(subtle_hover)
                            .border_1()
                            .border_color(border_default)
                            .font_family("JetBrains Mono")
                            .text_size(px(10.5))
                            .text_color(text_muted)
                            .child("Ctrl+K"),
                    ),
            )
            .child(
                h_flex()
                    .flex_1()
                    .min_w_0()
                    .items_center()
                    .justify_end()
                    .gap(px(10.))
                    .children(self.render_topbar_live_pill(cx))
                    .child(
                        div()
                            .id("topbar-self-avatar")
                            .relative()
                            .size(px(28.))
                            .flex_none()
                            .rounded_full()
                            .bg(elevated_bg)
                            .border_1()
                            .border_color(border_default)
                            .flex()
                            .items_center()
                            .justify_center()
                            .text_size(px(11.))
                            .font_weight(FontWeight::SEMIBOLD)
                            .text_color(text_primary)
                            .cursor_pointer()
                            .on_click(cx.listener(|this, _, _, cx| {
                                this.hub.set_section(HubSection::Settings);
                                cx.notify();
                            }))
                            .child(self_badge.initials)
                            .child(
                                div()
                                    .absolute()
                                    .bottom(px(-1.))
                                    .right(px(-1.))
                                    .size(px(9.))
                                    .rounded_full()
                                    .bg(presence_color)
                                    .border_2()
                                    .border_color(shell_bg),
                            ),
                    ),
            )
    }

    fn icon_rail_control(
        entry: &controller::RailEntry,
        active: bool,
        on_click: impl Fn(&mut Self, &mut Window, &mut Context<Self>) + 'static,
        cx: &mut Context<Self>,
    ) -> impl IntoElement {
        let inset = surface::inset_workspace_geometry();
        let paint = surface::icon_rail_icon(if active {
            surface::NavigationState::Active
        } else {
            surface::NavigationState::Inactive
        });
        let accent = surface_rgba(surface::ObsidianAccent::Champagne.color());
        let on_accent = surface_rgba(surface::ObsidianAccent::OnChampagne.color());
        let text_primary = surface_rgba(surface::ObsidianText::Primary.color());
        let text_muted = surface_rgba(surface::ObsidianText::Muted.color());
        let shell_bg = surface_rgba(surface::ObsidianElevation::ShellCanvas.color());
        let tooltip_label = format!("{}  {}", entry.hover_name, entry.shortcut_digit);

        div()
            .relative()
            .w_full()
            .flex()
            .items_center()
            .justify_center()
            .when(active, |wrapper| {
                wrapper.child(
                    div()
                        .absolute()
                        .left_0()
                        .top(px(8.))
                        .bottom(px(8.))
                        .w(surface::shell_geometry_px(
                            inset.active_rail_indicator_width_px,
                        ))
                        .rounded_r(px(3.))
                        .bg(accent),
                )
            })
            .child(
                div()
                    .id(entry.id)
                    .relative()
                    .flex()
                    .items_center()
                    .justify_center()
                    .size(px(36.))
                    .rounded(px(8.))
                    .cursor_pointer()
                    .when(active, |btn| btn.text_color(accent))
                    .when(!active, |btn| {
                        let hover_bg =
                            surface_rgba(surface::ObsidianElevation::SubtleHover.color());
                        btn.text_color(text_muted)
                            .hover(move |s| s.bg(hover_bg).text_color(text_primary))
                    })
                    .when_some(paint.tint, |row, tint| row.bg(surface_rgba(tint)))
                    .when_some(paint.card, |row, card| row.bg(surface_rgba(card)))
                    .tooltip(move |window, cx| {
                        gpui_kit::component::tooltip::Tooltip::new(tooltip_label.clone())
                            .build(window, cx)
                    })
                    .on_click(cx.listener(move |this, _, window, cx| {
                        on_click(this, window, cx);
                        cx.notify();
                    }))
                    .child(
                        svg()
                            .path(rail_lucide_icon(entry.icon).asset_path())
                            .size(px(18.))
                            .text_color(if active { accent } else { text_muted }),
                    )
                    .when_some(entry.unread_count, |row, count| {
                        row.child(
                            div()
                                .absolute()
                                .top(px(2.))
                                .right(px(2.))
                                .min_w(px(15.))
                                .h(px(15.))
                                .px(px(4.))
                                .rounded_full()
                                .flex()
                                .items_center()
                                .justify_center()
                                .text_size(px(9.5))
                                .font_weight(FontWeight::SEMIBOLD)
                                .bg(accent)
                                .text_color(on_accent)
                                .border_1()
                                .border_color(shell_bg)
                                .child(count.to_string()),
                        )
                    }),
            )
    }

    fn render_rail(&self, cx: &mut Context<Self>) -> impl IntoElement {
        let section = self.hub.section();
        let rail_w = surface::shell_geometry_px(surface::icon_rail_width_px());
        let shell_bg = surface_rgba(surface::ObsidianElevation::ShellCanvas.color());

        let mut primary = v_flex().gap(px(4.)).w_full().items_center();
        let mut footer = v_flex().gap(px(4.)).w_full().items_center();
        for entry in self.hub.area_rail() {
            let target = entry.section;
            let paints_label = entry.paints_text_label;
            let hover_name = entry.hover_name.clone();
            let control = Self::icon_rail_control(
                &entry,
                section == target,
                move |this, _, _| {
                    if target == HubSection::Personen {
                        this.hub.open_personen();
                    } else {
                        this.hub.set_section(target);
                    }
                },
                cx,
            );
            if target == HubSection::Settings {
                footer = footer.child(control);
                if paints_label {
                    footer = footer.child(rail_label(hover_name));
                }
            } else {
                primary = primary.child(control);
                if paints_label {
                    primary = primary.child(rail_label(hover_name));
                }
            }
        }

        v_flex()
            .w(rail_w)
            .flex_none()
            .h_full()
            .bg(shell_bg)
            .pt(px(6.))
            .pb(px(4.))
            .items_center()
            .justify_between()
            .child(primary)
            .child(footer)
    }
}

fn rail_lucide_icon(icon: RailIcon) -> surface::LucideIcon {
    match icon {
        RailIcon::Today => surface::LucideIcon::Sun,
        RailIcon::Calendar => surface::LucideIcon::Calendar,
        RailIcon::Chats => surface::LucideIcon::MessageSquare,
        RailIcon::Groups => surface::LucideIcon::Users,
        RailIcon::Channels => surface::LucideIcon::Hash,
        RailIcon::Personen => surface::LucideIcon::Users,
        RailIcon::Calls => surface::LucideIcon::Phone,
        RailIcon::Drafts => surface::LucideIcon::FileText,
        RailIcon::Settings => surface::LucideIcon::Settings,
    }
}

/// Combined asset source: bundled Obsidian Craft Lucide SVGs + `gpui_kit::assets::AllAssets`.
struct HubAssets;

impl AssetSource for HubAssets {
    fn load(&self, path: &str) -> Result<Option<std::borrow::Cow<'static, [u8]>>> {
        if path == "icons/xbabel-mark.svg" {
            return Ok(Some(std::borrow::Cow::Borrowed(include_bytes!(
                "../../../assets/icons/xbabel-mark.svg"
            ))));
        }
        if let Some(icon) = surface::LucideIcon::all()
            .into_iter()
            .find(|icon| icon.asset_path() == path)
        {
            return Ok(Some(std::borrow::Cow::Borrowed(icon.svg_bytes())));
        }
        gpui_kit::assets::AllAssets.load(path)
    }

    fn list(&self, path: &str) -> Result<Vec<SharedString>> {
        let mut entries = gpui_kit::assets::AllAssets.list(path)?;
        for icon in surface::LucideIcon::all() {
            let asset_path = icon.asset_path();
            if asset_path.starts_with(path) {
                entries.push(SharedString::from(asset_path));
            }
        }
        Ok(entries)
    }
}

/// Lucide bundle the Hub registers so rail glyphs and bundled Obsidian Craft Lucide SVGs resolve.
fn hub_assets() -> HubAssets {
    HubAssets
}

impl Render for XbabelHubView {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        self.schedule_account_label_sync(window, cx);
        self.schedule_list_filter_sync(window, cx);
        v_flex()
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
                if !this.palette_open
                    && this.hub.handle_context_inspector_shortcut(
                        event.keystroke.modifiers.control,
                        event.keystroke.key.as_str(),
                    )
                {
                    cx.notify();
                    cx.stop_propagation();
                    return;
                }
                if !this.palette_open {
                    if event.keystroke.key.as_str() == "escape"
                        && this.hub.section() == HubSection::Today
                    {
                        this.hub.on_today_escape(false);
                        cx.notify();
                        cx.stop_propagation();
                    }
                    return;
                }
                match event.keystroke.key.as_str() {
                    "escape" => {
                        this.hub.on_today_escape(true);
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
            .on_key_down(cx.listener(|this, event: &KeyDownEvent, window, cx| {
                if this.palette_open
                    || this.editor_open
                    || event.keystroke.modifiers.control
                    || event.keystroke.modifiers.alt
                    || event.keystroke.modifiers.platform
                {
                    return;
                }
                let input_focused = this.any_text_input_focused(window, cx);
                if this
                    .hub
                    .switch_section_by_shortcut(event.keystroke.key.as_str(), input_focused)
                    || this
                        .hub
                        .step_chat_selection_by_key(event.keystroke.key.as_str(), input_focused)
                {
                    cx.notify();
                }
            }))
            .size_full()
            .font_family("Inter")
            .bg(surface_rgba(
                surface::ObsidianElevation::ShellCanvas.color(),
            ))
            .text_color(surface_rgba(surface::ObsidianText::Primary.color()))
            .child(self.render_titlebar(cx))
            .child({
                let inset = surface::inset_workspace_geometry();
                h_flex()
                    .flex_1()
                    .min_h_0()
                    .w_full()
                    .items_stretch()
                    .pr(surface::shell_geometry_px(inset.workspace_inset_right_px))
                    .pb(surface::shell_geometry_px(inset.workspace_inset_bottom_px))
                    .child(self.render_rail(cx))
                    .child(
                        h_flex()
                            .flex_1()
                            .h_full()
                            .min_w_0()
                            .min_h_0()
                            .items_stretch()
                            .bg(surface_rgba(surface::ObsidianElevation::Workspace.color()))
                            .border_1()
                            .border_color(surface_rgba(surface::ObsidianBorder::Default.color()))
                            .rounded(surface::shell_geometry_px(inset.workspace_radius_px))
                            .overflow_hidden()
                            .child(self.render_center(cx))
                            .when(
                                self.hub.calendar_inspector_visible()
                                    && self.hub.selected_event().is_some(),
                                |el| el.child(self.render_inspector(cx)),
                            ),
                    )
            })
            .when(self.palette_open, |el| {
                el.child(self.render_command_palette(cx))
            })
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

fn parse_hex_color(hex: &str) -> u32 {
    let trimmed = hex.trim().trim_start_matches('#');
    u32::from_str_radix(trimmed, 16).unwrap_or(0xD4_A8_4B)
}

/// Split `host` or `host:port` for IMAP onboarding (default port stays unset → 993).
fn parse_imap_host_port(raw: &str) -> (String, Option<u16>) {
    let raw = raw.trim();
    if let Some((host, port)) = raw.rsplit_once(':')
        && !host.is_empty()
        && !host.contains(']')
        && let Ok(port) = port.parse::<u16>()
    {
        return (host.to_string(), Some(port));
    }
    (raw.to_string(), None)
}

fn system_language_code() -> String {
    ["LC_ALL", "LC_MESSAGES", "LANG"]
        .into_iter()
        .find_map(|key| std::env::var(key).ok())
        .filter(|value| !value.is_empty())
        .unwrap_or_default()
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

fn main() {
    if std::env::args().any(|arg| arg == "--check") {
        exit_unless(run_process_command(
            XdgPaths::resolve(),
            ProcessCommand::Check,
            run_check,
        ));
        return;
    }

    if std::env::args().any(|arg| arg == "--mcp") {
        exit_unless(run_process_command(
            XdgPaths::resolve(),
            ProcessCommand::Mcp,
            run_mcp,
        ));
        return;
    }

    let paths = XdgPaths::resolve().expect("resolve XDG paths");
    let data_dir = paths
        .sqlite_db
        .parent()
        .expect("local data directory")
        .to_path_buf();
    start_process(&data_dir, ProcessCommand::Hub, || {
        let config = load_config(&paths.config_file).expect("load hub config");
        let store = SqliteHubStore::open(&paths.sqlite_db).expect("open sqlite store");
        let profile_lock =
            std::sync::Arc::new(std::sync::Mutex::new(ChromiumProfileLock::default()));
        let mut hub = HubController::boot_with_stage(
            config,
            Some(paths.config_file.clone()),
            Box::new(store),
            Box::new(OsKeyringSecretStore),
            Box::new(ChromiumStageController::with_runtime(
                paths.profiles_dir.clone(),
                profile_lock.clone(),
                Box::new(xbabel_core::OsProcessSpawner),
            )),
        )
        .expect("boot hub controller");
        hub.resolve_interface_language(&system_language_code());

        let tokio_runtime = std::sync::Arc::new(
            tokio::runtime::Builder::new_multi_thread()
                .enable_all()
                .thread_name("xbabel-tokio")
                .build()
                .expect("build tokio runtime"),
        );

        gpui_kit::application()
            .with_assets(hub_assets())
            .run(move |cx| {
                gpui_kit::init(cx);
                cx.text_system()
                    .add_fonts(
                        surface::bundled_fonts()
                            .into_iter()
                            .map(std::borrow::Cow::Borrowed)
                            .collect(),
                    )
                    .expect("load bundled Obsidian Craft fonts");
                gpui_kit::component::Theme::change(gpui_kit::component::ThemeMode::Dark, None, cx);
                let mut hub_opt = Some(hub);
                let tokio_runtime = tokio_runtime.clone();
                let paths_clone = paths.clone();
                let profile_lock = profile_lock.clone();
                let min = surface::min_window_size();
                gpui_kit::open_window(
                    WindowOptions {
                        app_id: Some("xbabel".to_string()),
                        window_min_size: Some(size(
                            surface::shell_geometry_px(min.width_px),
                            surface::shell_geometry_px(min.height_px),
                        )),
                        ..Default::default()
                    },
                    cx,
                    move |window, cx| {
                        let hub = hub_opt.take().expect("hub initialized once");
                        let tokio_runtime = tokio_runtime.clone();
                        let paths = paths_clone.clone();
                        let profile_lock = profile_lock.clone();
                        cx.new(|cx| {
                            XbabelHubView::new(hub, tokio_runtime, paths, profile_lock, window, cx)
                        })
                    },
                )
                .expect("failed to open xbabel window");
                cx.activate(true);
            });
        Ok(())
    })
    .expect("start hub");
}

#[cfg(test)]
mod hub_assets_tests {
    use gpui_kit::AssetSource;

    use super::hub_assets;

    #[test]
    fn hub_assets_include_rail_phone_and_message_square() {
        let assets = hub_assets();
        assert!(
            assets
                .load("icons/phone.svg")
                .ok()
                .flatten()
                .is_some_and(|bytes| !bytes.is_empty()),
            "icons/phone.svg missing from Hub assets"
        );
        assert!(
            assets
                .load("icons/message-square.svg")
                .ok()
                .flatten()
                .is_some_and(|bytes| !bytes.is_empty()),
            "icons/message-square.svg missing from Hub assets"
        );
    }

    #[test]
    fn hub_assets_resolve_bundled_lucide_svg_icons() {
        let assets = hub_assets();
        for icon in crate::surface::LucideIcon::all() {
            let bytes = assets
                .load(icon.asset_path())
                .ok()
                .flatten()
                .unwrap_or_else(|| panic!("{} missing from Hub assets", icon.asset_path()));
            assert_eq!(bytes.as_ref(), icon.svg_bytes());
        }
    }
}

#[cfg(test)]
mod notice_tests {
    use super::onboarding_notice;

    #[test]
    fn a_notice_that_is_not_a_visible_failure_stays_meta_text() {
        let notice = onboarding_notice("Delete failed: busy", false);
        assert_eq!(notice.message, "Delete failed: busy");
        assert_eq!(notice.status, None);
    }

    #[test]
    fn a_visible_failure_is_an_error_without_reading_the_words() {
        let notice = onboarding_notice("saved", true);
        assert_eq!(notice.message, "saved");
        assert_eq!(notice.status, Some(crate::surface::SettingsStatus::Error));
    }
}
