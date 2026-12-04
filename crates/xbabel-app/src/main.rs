//! Desktop Hub entrypoint (GPUI 3-zone shell backed by `HubController`).

mod babelfish;
mod call_pictures;
mod controller;
mod linux_dbus;
mod linux_hotkeys;
mod linux_tray;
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
    SettingsField, SettingsPageShape, SettingsStudioCard, SettingsStudioPaneMode,
    local_day_changed,
};
use gpui_kit::component::{
    StyledExt as _, h_flex,
    input::{Input, InputEvent, InputState},
    v_flex,
};
use gpui_kit::prelude::FluentBuilder as _;
use gpui_kit::*;
use std::cell::Cell;
use std::path::PathBuf;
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

const BG_NAVY: u32 = 0x0B132B;
const RAIL_BG: u32 = 0x091024;
const PANEL_BG: u32 = 0x111C3D;
const BORDER_HEX: u32 = 0x24366B;
const GOLD: u32 = 0xF5C542;
const AMBER_WARN_BG: u32 = 0x451A03;
const AMBER_WARN_TEXT: u32 = 0xFBBF24;
const TEXT_MAIN: u32 = 0xF8FAFC;
const TEXT_MUTED: u32 = 0x94A3B8;

const COLOR_SWATCHES: [&str; 4] = ["#F5C542", "#2DD4BF", "#FB923C", "#60A5FA"];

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
        .text_color(rgb(TEXT_MUTED))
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
    _tokio_runtime: std::sync::Arc<tokio::runtime::Runtime>,
    paths: XdgPaths,
    logo_path: PathBuf,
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
    chat_draft: Entity<InputState>,
    call_chat_draft: Entity<InputState>,
    directory_search_input: Entity<InputState>,
    _directory_search_sub: Subscription,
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
        let logo_path =
            PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../assets/icons/xbabel-mark-128.png");
        let focus_handle = cx.focus_handle();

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
        let chat_draft =
            cx.new(|cx| InputState::new(window, cx).placeholder(hub.chats_draft_placeholder()));
        let call_chat_draft =
            cx.new(|cx| InputState::new(window, cx).placeholder(hub.chats_draft_placeholder()));
        let directory_search_input = cx
            .new(|cx| InputState::new(window, cx).placeholder(hub.directory_search_placeholder()));
        let dial_input =
            cx.new(|cx| InputState::new(window, cx).placeholder(hub.dial_field_placeholder()));
        let _directory_search_sub = cx.subscribe(
            &directory_search_input,
            |this: &mut Self, input, event: &InputEvent, cx| match event {
                InputEvent::Focus => {
                    this.hub.open_directory_dropdown();
                    cx.notify();
                }
                InputEvent::Change | InputEvent::PressEnter { .. } => {
                    let query = input.read(cx).value().to_string();
                    let _ = this.hub.search_directory_in_context(&query);
                    cx.notify();
                }
                InputEvent::Blur => {}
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
        let mut view = Self {
            hub,
            _tokio_runtime: tokio_runtime,
            paths,
            logo_path,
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
            call_chat_draft,
            directory_search_input,
            _directory_search_sub,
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
                        cx.notify();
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
                        if view.hub.active_stage().is_some()
                            || view.hub.call_video_account().is_some()
                            || day_changed
                        {
                            cx.notify();
                        }
                        if ticks.is_multiple_of(15) {
                            view.poll_and_notify_reminders(cx);
                        }
                        let raise_hub =
                            linux_tray::take_status_notifier_actions()
                                .into_iter()
                                .any(|action| {
                                    let focus = action == xbabel_core::TrayAction::FocusHub;
                                    let _ = view.hub.dispatch_tray_action(action);
                                    focus
                                });
                        for id in linux_hotkeys::take_portal_shortcut_presses() {
                            let _ = view.hub.dispatch_hotkey(id);
                        }
                        linux_hotkeys::apply_portal_grant(&mut view.hub);
                        view.hub.sync_tray();
                        if raise_hub {
                            cx.activate(true);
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
        if (self.hub.section() == HubSection::Chats && self.hub.open_thread().is_some())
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
        if self.hub.section() == HubSection::Chats {
            actions.extend([
                surface::ShellAction::Refresh,
                surface::ShellAction::PlaceCall,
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
                text: surface::SurfaceColor::Opaque(0xF8_FA_FC),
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
        let paint = surface::settings_choice(if active {
            surface::NavigationState::Active
        } else {
            surface::NavigationState::Inactive
        });
        let mut copy = surface::settings_body();
        copy.size_px = self.step_size(surface::ShellStep::Body);
        div()
            .id(id)
            .px_2()
            .py_1()
            .font_family(copy.family)
            .font_weight(FontWeight(f32::from(copy.weight)))
            .text_size(px(f32::from(copy.size_px)))
            .text_color(Self::settings_rgba(paint.text))
            .cursor_pointer()
            .when_some(paint.background, |row, background| {
                row.rounded_md().bg(Self::settings_rgba(background))
            })
            .on_click(cx.listener(move |this, _, window, cx| {
                on_click(this, window, cx);
                cx.notify();
            }))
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

    fn render_titlebar(&self, cx: &mut Context<Self>) -> impl IntoElement {
        let filter = self.hub.context_filter();
        h_flex()
            .w_full()
            .h(px(46.))
            .flex_none()
            .items_center()
            .px_4()
            .gap_4()
            .bg(rgb(RAIL_BG))
            .border_b_1()
            .border_color(rgb(BORDER_HEX))
            .child(
                h_flex()
                    .flex_none()
                    .items_center()
                    .gap_2()
                    .when_some(
                        surface::title_bar_leading_cluster().forced_width_px,
                        |cluster, width| cluster.w(surface::shell_geometry_px(width)),
                    )
                    .child(img(self.logo_path.clone()).w(px(28.)).h(px(28.)))
                    .child(
                        v_flex()
                            .gap_0()
                            .child(
                                h_flex()
                                    .items_baseline()
                                    .text_size(px(16.))
                                    .line_height(px(18.))
                                    .font_bold()
                                    .child(
                                        div()
                                            .text_color(surface_rgba(
                                                surface::ChromeRole::FilledGold.color(),
                                            ))
                                            .child("x"),
                                    )
                                    .child(div().text_color(rgb(TEXT_MAIN)).child("Babel")),
                            )
                            .child(
                                div()
                                    .text_size(px(8.5))
                                    .line_height(px(10.))
                                    .text_color(rgb(TEXT_MUTED))
                                    .child("MEET · CHAT · CAL"),
                            ),
                    ),
            )
            .child(
                h_flex().flex_1().justify_center().child(
                    div()
                        .id("titlebar-palette")
                        .w(px(420.))
                        .px_3()
                        .py_1p5()
                        .rounded_md()
                        .bg(rgb(PANEL_BG))
                        .border_1()
                        .border_color(rgb(BORDER_HEX))
                        .text_color(rgb(TEXT_MUTED))
                        .cursor_pointer()
                        .on_click(cx.listener(|this, _, window, cx| {
                            if this.palette_open {
                                this.close_palette(window, cx);
                            } else {
                                this.open_palette(window, cx);
                            }
                            cx.notify();
                        }))
                        .child(self.hub.palette_rail_label()),
                ),
            )
            .child({
                let mut filters = h_flex()
                    .items_center()
                    .gap_2()
                    .child(rail_label(self.hub.context_heading()));
                for choice in self.hub.title_bar_context_filters() {
                    let id = match choice {
                        ContextFilter::All => "ctx-all",
                        ContextFilter::Work => "ctx-work",
                        ContextFilter::Personal => "ctx-pers",
                    };
                    filters = filters.child(Self::navigation_control(
                        id,
                        self.hub.context_filter_label(choice),
                        filter == choice,
                        move |this, _, _| this.hub.set_context_filter(choice),
                        cx,
                    ));
                }
                filters
            })
    }

    fn icon_rail_control(
        entry_id: &'static str,
        icon: RailIcon,
        hover_name: String,
        unread_count: Option<u32>,
        active: bool,
        on_click: impl Fn(&mut Self, &mut Window, &mut Context<Self>) + 'static,
        cx: &mut Context<Self>,
    ) -> impl IntoElement {
        let paint = surface::icon_rail_icon(if active {
            surface::NavigationState::Active
        } else {
            surface::NavigationState::Inactive
        });
        div()
            .id(entry_id)
            .relative()
            .flex()
            .items_center()
            .justify_center()
            .size(px(40.))
            .rounded_md()
            .cursor_pointer()
            .text_color(surface_rgba(surface::ChromeRole::Text.color()))
            .when_some(paint.tint, |row, tint| row.bg(surface_rgba(tint)))
            .when_some(paint.card, |row, card| row.bg(surface_rgba(card)))
            .tooltip({
                let hover_name = hover_name.clone();
                move |window, cx| {
                    gpui_kit::component::tooltip::Tooltip::new(hover_name.clone()).build(window, cx)
                }
            })
            .on_click(cx.listener(move |this, _, window, cx| {
                on_click(this, window, cx);
                cx.notify();
            }))
            .child(rail_glyph(icon))
            .when_some(unread_count, |row, count| {
                row.child(
                    div()
                        .absolute()
                        .top(px(0.))
                        .right(px(0.))
                        .px(px(4.))
                        .rounded_full()
                        .text_size(px(10.))
                        .bg(surface_rgba(surface::ChromeRole::QuietGoldTint.color()))
                        .text_color(surface_rgba(surface::ChromeRole::Text.color()))
                        .child(count.to_string()),
                )
            })
    }

    fn render_rail(&self, cx: &mut Context<Self>) -> impl IntoElement {
        let section = self.hub.section();
        let rail_w = surface::shell_geometry_px(surface::icon_rail_width_px());

        v_flex()
            .w(rail_w)
            .flex_none()
            .h_full()
            .bg(surface_rgba(surface::ChromeRole::Navy.color()))
            .border_r_1()
            .border_color(rgb(BORDER_HEX))
            .py_2()
            .items_center()
            .child({
                let mut areas = v_flex().gap_1().items_center();
                for entry in self.hub.area_rail() {
                    let target = entry.section;
                    let paints_label = entry.paints_text_label;
                    let hover_name = entry.hover_name.clone();
                    areas = areas.child(Self::icon_rail_control(
                        entry.id,
                        entry.icon,
                        hover_name.clone(),
                        entry.unread_count,
                        section == target,
                        move |this, _, _| this.hub.set_section(target),
                        cx,
                    ));
                    if paints_label {
                        areas = areas.child(rail_label(hover_name));
                    }
                }
                areas
            })
    }
}

fn rail_glyph(icon: RailIcon) -> gpui_kit::assets::IconName {
    use gpui_kit::assets::IconName;
    match icon {
        RailIcon::Today => IconName::Sun,
        RailIcon::Calendar => IconName::Calendar,
        RailIcon::Chats => IconName::MessageSquare,
        RailIcon::Calls => IconName::Phone,
        RailIcon::Drafts => IconName::FileText,
        RailIcon::Settings => IconName::Settings,
    }
}

/// Lucide bundle the Hub registers so rail glyphs such as Phone and MessageSquare resolve.
fn hub_assets() -> gpui_kit::assets::AllAssets {
    gpui_kit::assets::AllAssets
}

impl Render for XbabelHubView {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        self.schedule_account_label_sync(window, cx);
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
            .on_key_down(cx.listener(|this, event: &KeyDownEvent, _, cx| {
                if this.palette_open
                    || this.editor_open
                    || this.hub.section() != HubSection::Calendar
                {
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
            .child(self.render_titlebar(cx))
            .child(
                h_flex()
                    .flex_1()
                    .min_h_0()
                    .w_full()
                    .child(self.render_rail(cx))
                    .child(self.render_center(cx))
                    .when(self.hub.calendar_inspector_visible(), |el| {
                        el.child(self.render_inspector(cx))
                    }),
            )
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
    u32::from_str_radix(trimmed, 16).unwrap_or(GOLD)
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

/// Which process command is running after the diagnostic stream is installed.
#[derive(Clone, Copy)]
enum ProcessCommand {
    Check,
    Mcp,
    Hub,
}

/// Install the diagnostic file, stderr mirror, panic hook, and Teams log bridge,
/// then start Providers. The directory is the one that contains `hub.sqlite`.
/// A `--check` or `--mcp` failure is an error **DiagnosticEvent** without the foreign text.
fn start_process(
    data_dir: &std::path::Path,
    command: ProcessCommand,
    start_providers: impl FnOnce() -> Result<(), String>,
) -> Result<(), String> {
    xbabel_core::diagnostics::install_in(data_dir);
    xbabel_core::diagnostics::install_panic_hook();
    xbabel_core::diagnostics::install_teams_log();
    let result = start_providers();
    if result.is_err() {
        record_command_failure(command);
    }
    result
}

fn command_event(command: ProcessCommand) -> Option<(&'static str, &'static str)> {
    match command {
        ProcessCommand::Check => Some(("check failed", "check")),
        ProcessCommand::Mcp => Some(("mcp failed", "mcp")),
        ProcessCommand::Hub => None,
    }
}

fn record_command_failure(command: ProcessCommand) {
    let Some((message, code)) = command_event(command) else {
        return;
    };
    xbabel_core::diagnostics::record(xbabel_core::diagnostics::DiagnosticEvent {
        level: xbabel_core::diagnostics::DiagnosticLevel::Error,
        subsystem: "xbabel_app",
        message: message.to_string(),
        provider: None,
        account: None,
        host: None,
        code: Some(code.to_string()),
    });
}

/// Resolve paths and run `--check` or `--mcp`. A resolve failure is still an error
/// **DiagnosticEvent** whose message and code are ours. The foreign error is not printed.
fn run_process_command(
    resolved: Result<XdgPaths, xbabel_store::StoreError>,
    command: ProcessCommand,
    start_providers: impl FnOnce() -> Result<(), String>,
) -> Result<(), String> {
    let paths = match resolved {
        Ok(paths) => paths,
        Err(_) => {
            record_command_failure(command);
            let message = command_event(command)
                .map(|(message, _)| message)
                .unwrap_or("start failed");
            return Err(message.to_string());
        }
    };
    let data_dir = paths
        .sqlite_db
        .parent()
        .expect("local data directory")
        .to_path_buf();
    start_process(&data_dir, command, start_providers)
}

fn exit_unless(result: Result<(), String>) {
    if result.is_err() {
        std::process::exit(1);
    }
}

fn run_check() -> Result<(), String> {
    let paths = XdgPaths::resolve().map_err(|e| e.to_string())?;
    let config = load_config(&paths.config_file).map_err(|e| e.to_string())?;
    let store = SqliteHubStore::open_in_memory().map_err(|e| e.to_string())?;
    let mut hub = HubController::boot_with_secrets(
        config,
        None,
        Box::new(store),
        Box::new(OsKeyringSecretStore),
    )
    .map_err(|e| e.to_string())?;
    hub.resolve_interface_language(&system_language_code());
    hub.open_hub(HubOpenMode::Check);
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

fn run_mcp() -> Result<(), String> {
    let paths = XdgPaths::resolve().map_err(|e| e.to_string())?;
    let config = load_config(&paths.config_file).map_err(|e| e.to_string())?;
    if !config.babelfish.enabled {
        return Err("Babelfish ist deaktiviert (Settings). MCP startet nicht.".into());
    }
    if let Some(parent) = paths.sqlite_db.parent() {
        std::fs::create_dir_all(parent).map_err(|e| e.to_string())?;
    }
    let store = SqliteHubStore::open(&paths.sqlite_db).map_err(|e| e.to_string())?;
    // Mirror Hub boot defaults for the active Context (filter is not persisted yet).
    let mut hub = HubController::boot(
        config.clone(),
        Box::new(SqliteHubStore::open_in_memory().map_err(|e| e.to_string())?),
    )
    .map_err(|e| e.to_string())?;
    hub.open_hub(HubOpenMode::Mcp);
    let selected = babelfish::mcp_selected_context(hub.context_filter());
    xbabel_babelfish::mcp::run_stdio_mcp(config, store, selected).map_err(|e| e.to_string())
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
                    .add_fonts(vec![
                        std::borrow::Cow::Borrowed(surface::inter_regular()),
                        std::borrow::Cow::Borrowed(surface::inter_semibold()),
                    ])
                    .expect("load bundled Inter");
                gpui_kit::component::Theme::change(gpui_kit::component::ThemeMode::Dark, None, cx);
                let mut hub_opt = Some(hub);
                let tokio_runtime = tokio_runtime.clone();
                let paths_clone = paths.clone();
                let profile_lock = profile_lock.clone();
                let min = surface::min_window_size();
                gpui_kit::open_window(
                    WindowOptions {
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

#[cfg(test)]
mod process_start_tests {
    use super::{ProcessCommand, run_process_command, start_process};
    use std::sync::Mutex;
    use xbabel_core::diagnostics::test_stderr::CapturedStderr;
    use xbabel_store::XdgPaths;

    static START_LOCK: Mutex<()> = Mutex::new(());

    #[test]
    fn process_start_installs_the_stream_before_a_provider_starts() {
        let _lock = START_LOCK.lock().expect("start lock");
        let _log = RustLogGuard::clear();
        let dir = tempfile::tempdir().expect("temp dir");
        let mut stderr = CapturedStderr::terminal();
        start_process(dir.path(), ProcessCommand::Hub, || {
            log::warn!(target: "calling", "teams ice agent warned");
            let panicked = std::panic::catch_unwind(|| panic!("provider-start-panic"));
            assert!(panicked.is_err(), "panic was swallowed");
            Ok(())
        })
        .expect("hub start");
        let file = std::fs::read_to_string(dir.path().join("diagnostics.log")).expect("log");
        assert!(
            file.contains("warn calling \"teams ice agent warned\""),
            "{file}"
        );
        assert!(
            file.contains("error panic \"provider-start-panic\""),
            "{file}"
        );
        let mirrored = stderr.contents().replace('\r', "");
        assert!(
            mirrored.contains("warn calling \"teams ice agent warned\""),
            "{mirrored}"
        );
        assert!(
            mirrored.contains("error panic \"provider-start-panic\""),
            "{mirrored}"
        );
    }

    #[test]
    fn check_records_a_fixed_error_when_xdg_resolve_fails() {
        let _lock = START_LOCK.lock().expect("start lock");
        let _log = RustLogGuard::clear();
        xbabel_core::diagnostics::clear_installed_for_test();
        let mut stderr = CapturedStderr::terminal();
        let err = run_process_command(
            Err(xbabel_store::StoreError::new(
                "unable to resolve XDG project directories /home/s3cret",
            )),
            ProcessCommand::Check,
            || panic!("providers started after resolve failed"),
        );
        assert_eq!(err.expect_err("check should fail"), "check failed");
        let mirrored = stderr.contents().replace('\r', "");
        assert!(
            mirrored.contains("error xbabel_app \"check failed\" code=check"),
            "{mirrored}"
        );
        assert!(!mirrored.contains("s3cret"), "{mirrored}");
        assert!(!mirrored.contains("unable to resolve"), "{mirrored}");
    }

    #[test]
    fn mcp_records_a_fixed_error_when_xdg_resolve_fails() {
        let _lock = START_LOCK.lock().expect("start lock");
        let _log = RustLogGuard::clear();
        xbabel_core::diagnostics::clear_installed_for_test();
        let mut stderr = CapturedStderr::terminal();
        let err = run_process_command(
            Err(xbabel_store::StoreError::new(
                "unable to resolve XDG project directories /home/s3cret",
            )),
            ProcessCommand::Mcp,
            || panic!("providers started after resolve failed"),
        );
        assert_eq!(err.expect_err("mcp should fail"), "mcp failed");
        let mirrored = stderr.contents().replace('\r', "");
        assert!(
            mirrored.contains("error xbabel_app \"mcp failed\" code=mcp"),
            "{mirrored}"
        );
        assert!(!mirrored.contains("s3cret"), "{mirrored}");
        assert!(!mirrored.contains("unable to resolve"), "{mirrored}");
    }

    #[test]
    fn check_failure_keeps_the_foreign_error_off_stderr() {
        let _lock = START_LOCK.lock().expect("start lock");
        let _log = RustLogGuard::clear();
        let dir = tempfile::tempdir().expect("temp dir");
        let paths = XdgPaths {
            config_file: dir.path().join("config.toml"),
            sqlite_db: dir.path().join("hub.sqlite"),
            profiles_dir: dir.path().join("profiles"),
        };
        let mut stderr = CapturedStderr::terminal();
        let err = run_process_command(Ok(paths), ProcessCommand::Check, || {
            Err("https://user:s3cret@calendar.example/config".into())
        });
        assert!(err.is_err(), "check failure was swallowed");
        let mirrored = stderr.contents().replace('\r', "");
        assert!(
            mirrored.contains("error xbabel_app \"check failed\" code=check"),
            "{mirrored}"
        );
        assert!(!mirrored.contains("s3cret"), "{mirrored}");
    }

    #[test]
    fn check_command_failure_is_an_error_diagnostic_event() {
        let _lock = START_LOCK.lock().expect("start lock");
        let _log = RustLogGuard::clear();
        let dir = tempfile::tempdir().expect("temp dir");
        let err = start_process(dir.path(), ProcessCommand::Check, || {
            Err("https://user:s3cret@calendar.example/config".into())
        });
        assert!(err.is_err(), "check failure was swallowed");
        let file = std::fs::read_to_string(dir.path().join("diagnostics.log")).expect("log");
        let rest = file
            .lines()
            .next()
            .expect("line")
            .split_once(' ')
            .expect("timestamp")
            .1;
        assert_eq!(rest, "error xbabel_app \"check failed\" code=check");
        assert!(!file.contains("s3cret"), "{file}");
    }

    #[test]
    fn mcp_command_failure_is_an_error_diagnostic_event() {
        let _lock = START_LOCK.lock().expect("start lock");
        let _log = RustLogGuard::clear();
        let dir = tempfile::tempdir().expect("temp dir");
        let err = start_process(dir.path(), ProcessCommand::Mcp, || {
            Err("https://user:s3cret@calendar.example/mcp".into())
        });
        assert!(err.is_err(), "mcp failure was swallowed");
        let file = std::fs::read_to_string(dir.path().join("diagnostics.log")).expect("log");
        let rest = file
            .lines()
            .next()
            .expect("line")
            .split_once(' ')
            .expect("timestamp")
            .1;
        assert_eq!(rest, "error xbabel_app \"mcp failed\" code=mcp");
        assert!(!file.contains("s3cret"), "{file}");
    }

    #[test]
    fn mcp_listening_banner_stays_the_stdio_line() {
        let _lock = START_LOCK.lock().expect("start lock");
        let _log = RustLogGuard::clear();
        let dir = tempfile::tempdir().expect("temp dir");
        let started = start_process(dir.path(), ProcessCommand::Mcp, || Ok(()));
        assert!(started.is_ok(), "mcp start failed");
        let file = std::fs::read_to_string(dir.path().join("diagnostics.log")).unwrap_or_default();
        assert!(
            !file.contains("listening"),
            "banner was recorded as a DiagnosticEvent: {file}"
        );
        assert_eq!(
            xbabel_babelfish::mcp::listening_banner(),
            "xbabel --mcp: listening on stdio (Content-Length, draft-only)"
        );
    }

    #[test]
    fn process_start_adds_no_diagnostic_field_or_catalog_string() {
        let _lock = START_LOCK.lock().expect("start lock");
        let dir = tempfile::tempdir().expect("temp dir");
        let saved = dir.path().join("config.toml");
        xbabel_store::save_config(&saved, &xbabel_store::HubConfig::default()).expect("save");
        let saved_text = std::fs::read_to_string(&saved).expect("read config");
        assert!(
            !saved_text.to_ascii_lowercase().contains("diagnos"),
            "{saved_text}"
        );
        start_process(dir.path(), ProcessCommand::Hub, || Ok(())).expect("start");
        for source in [
            include_str!("controller/interface_language.rs"),
            include_str!("controller/settings_areas.rs"),
            include_str!("ui_settings.rs"),
        ] {
            assert!(
                !source.to_ascii_lowercase().contains("diagnos"),
                "diagnostic copy in Settings or the InterfaceLanguage catalog"
            );
        }
    }

    struct RustLogGuard {
        previous: Option<String>,
    }

    impl RustLogGuard {
        fn clear() -> Self {
            let previous = std::env::var("RUST_LOG").ok();
            // SAFETY: this test holds `START_LOCK` for the whole install.
            unsafe { std::env::remove_var("RUST_LOG") };
            Self { previous }
        }
    }

    impl Drop for RustLogGuard {
        fn drop(&mut self) {
            // SAFETY: this test holds `START_LOCK` until the guard drops.
            unsafe {
                match self.previous.take() {
                    Some(value) => std::env::set_var("RUST_LOG", value),
                    None => std::env::remove_var("RUST_LOG"),
                }
            }
        }
    }
}
