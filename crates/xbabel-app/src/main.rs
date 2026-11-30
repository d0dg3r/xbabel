//! Desktop Hub entrypoint (GPUI 3-zone shell backed by `HubController`).

mod controller;

use chrono::{DateTime, Local, Utc};
use controller::{CalendarView, HubController, HubSection};
use gpui_kit::component::{
    StyledExt as _, h_flex,
    input::{Input, InputState},
    v_flex,
};
use gpui_kit::prelude::FluentBuilder as _;
use gpui_kit::*;
use std::path::PathBuf;
use std::time::Duration;
use xbabel_calendar::caldav::{CalDavPreset, discover_caldav_sources};
use xbabel_calendar::sync::{SYNC_INTERVAL_SECS, fetch_all_enabled_sources};
use xbabel_core::{ContextFilter, ContextKind, MeetingPlatform, UnifiedEvent};
use xbabel_store::{
    CalendarSourceConfig, HubConfig, OsKeyringSecretStore, SecretStore, SqliteHubStore, XdgPaths,
    load_config,
};

const BG_NAVY: u32 = 0x0B132B;
const RAIL_BG: u32 = 0x091024;
const PANEL_BG: u32 = 0x111C3D;
const CARD_BG: u32 = 0x16244C;
const BORDER_HEX: u32 = 0x24366B;
const GOLD: u32 = 0xF5C542;
const TEAL: u32 = 0x2DD4BF;
const DANGER_BG: u32 = 0x7F1D1D;
const TEXT_MAIN: u32 = 0xF8FAFC;
const TEXT_MUTED: u32 = 0x94A3B8;

const COLOR_SWATCHES: [&str; 4] = ["#F5C542", "#2DD4BF", "#FB923C", "#60A5FA"];

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum OnboardingMode {
    AppleIcloud,
    Nextcloud,
    CustomCaldav,
    IcsFeed,
}

struct XbabelHubView {
    hub: HubController,
    paths: XdgPaths,
    logo_path: PathBuf,
    onboarding_mode: OnboardingMode,
    onboarding_context: ContextKind,
    onboarding_color: &'static str,
    onboarding_status: Option<String>,
    name_input: Entity<InputState>,
    url_input: Entity<InputState>,
    username_input: Entity<InputState>,
    password_input: Entity<InputState>,
    sync_in_flight: bool,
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

        let mut view = Self {
            hub,
            paths,
            logo_path,
            onboarding_mode: OnboardingMode::AppleIcloud,
            onboarding_context: ContextKind::Personal,
            onboarding_color: COLOR_SWATCHES[0],
            onboarding_status: None,
            name_input,
            url_input,
            username_input,
            password_input,
            sync_in_flight: false,
        };

        // Initial background sync + 5-minute periodic ticker.
        if !view.hub.config().calendar_sources.is_empty() {
            view.trigger_sync(cx);
        }
        cx.spawn(async move |this, cx| {
            loop {
                cx.background_executor()
                    .timer(Duration::from_secs(SYNC_INTERVAL_SECS))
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

        view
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
            OnboardingMode::IcsFeed => "https://example.com/calendar.ics",
        };
        self.url_input
            .update(cx, |input, cx| input.set_value(default_url, window, cx));
    }

    fn submit_onboarding(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let name = self.name_input.read(cx).value().trim().to_string();
        let raw_url = self.url_input.read(cx).value().trim().to_string();
        let username = self.username_input.read(cx).value().trim().to_string();
        let password = self.password_input.read(cx).value().trim().to_string();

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
            OnboardingMode::IcsFeed => return,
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
                        view.onboarding_status = Some(format!("CalDAV-Verbindung fehlgeschlagen: {err}"));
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
                cx.notify();
            });
        })
        .detach();
    }

    fn pill_button(
        id: impl Into<ElementId>,
        label: impl Into<SharedString>,
        active: bool,
        on_click: impl Fn(&mut Self, &mut Window, &mut Context<Self>) + 'static,
        cx: &mut Context<Self>,
    ) -> impl IntoElement {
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

    fn render_settings(&self, cx: &mut Context<Self>) -> impl IntoElement {
        let mode = self.onboarding_mode;
        let is_ics = mode == OnboardingMode::IcsFeed;
        let hint = match mode {
            OnboardingMode::AppleIcloud => CalDavPreset::AppleIcloud.guidance_hint(),
            OnboardingMode::Nextcloud => CalDavPreset::Nextcloud.guidance_hint(),
            OnboardingMode::CustomCaldav => CalDavPreset::Custom.guidance_hint(),
            OnboardingMode::IcsFeed => "Schreibgeschützter ICS-Kalender-Feed (.ics HTTP/HTTPS URL).",
        };

        let sources: Vec<CalendarSourceConfig> = self.hub.config().calendar_sources.clone();

        v_flex()
            .flex_1()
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
                    .child(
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
                    .when(!is_ics, |el| {
                        el.child(
                            v_flex()
                                .gap_1()
                                .child(
                                    div()
                                        .text_xs()
                                        .text_color(rgb(TEXT_MUTED))
                                        .child("Benutzername / Apple-ID"),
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
                                        .child("Passwort / App-Passwort"),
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
            .child(
                div()
                    .text_xs()
                    .text_color(rgb(TEXT_MUTED))
                    .child(format!(
                        "Config: {} | SQLite: {} | Secrets: OS-Keyring",
                        self.paths.config_file.display(),
                        self.paths.sqlite_db.display()
                    )),
            )
    }

    fn render_center(&self, cx: &mut Context<Self>) -> impl IntoElement {
        let view = self.hub.calendar_view();
        let events = self.hub.visible_events();
        let selected_id = self.hub.selected_event().map(|ev| ev.id.clone());
        let sync_errors = self.hub.last_sync_errors();

        let header = h_flex()
            .items_center()
            .justify_between()
            .pb_3()
            .border_b_1()
            .border_color(rgb(BORDER_HEX))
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
            .child(
                h_flex()
                    .gap_2()
                    .child(Self::pill_button(
                        "btn-sync-now",
                        if self.sync_in_flight {
                            "Synchronisiere…"
                        } else {
                            "Jetzt syncen"
                        },
                        false,
                        |this, _, cx| this.trigger_sync(cx),
                        cx,
                    ))
                    .child(Self::pill_button(
                        "view-day",
                        "Tag",
                        view == CalendarView::Day,
                        |this, _, _| this.hub.set_calendar_view(CalendarView::Day),
                        cx,
                    ))
                    .child(Self::pill_button(
                        "view-week",
                        "Woche",
                        view == CalendarView::Week,
                        |this, _, _| this.hub.set_calendar_view(CalendarView::Week),
                        cx,
                    ))
                    .child(Self::pill_button(
                        "view-month",
                        "Monat",
                        view == CalendarView::Month,
                        |this, _, _| this.hub.set_calendar_view(CalendarView::Month),
                        cx,
                    ))
                    .child(Self::pill_button(
                        "view-agenda",
                        "Agenda",
                        view == CalendarView::Agenda,
                        |this, _, _| this.hub.set_calendar_view(CalendarView::Agenda),
                        cx,
                    )),
            );

        let body = match self.hub.section() {
            HubSection::Calendar => {
                if events.is_empty() {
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
                    v_flex()
                        .flex_1()
                        .gap_2()
                        .children(events.into_iter().enumerate().map(|(idx, ev)| {
                            let ev_id = ev.id.clone();
                            let is_selected = selected_id.as_deref() == Some(ev.id.as_str());
                            let border = if is_selected { GOLD } else { BORDER_HEX };
                            let platform_badge = ev
                                .meeting_links
                                .first()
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
                                        .child(
                                            div()
                                                .text_sm()
                                                .font_semibold()
                                                .child(ev.title.clone()),
                                        )
                                        .child(
                                            div()
                                                .px_2()
                                                .py_1()
                                                .rounded_sm()
                                                .bg(rgb(CARD_BG))
                                                .text_xs()
                                                .text_color(rgb(TEAL))
                                                .child(platform_badge),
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
                        }))
                        .into_any_element()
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

        v_flex()
            .flex_1()
            .h_full()
            .min_w_0()
            .p_5()
            .gap_4()
            .child(header)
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

    fn render_inspector(&self) -> impl IntoElement {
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

                v_flex()
                    .gap_2()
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
                    .child(div().text_xs().child(format!("Quellen: {sources}")))
                    .child(div().text_xs().child(if ev.read_only {
                        "Status: Nur Lesen (ICS)"
                    } else {
                        "Status: Schreibbar"
                    }))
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
                .child("Termin auswählen, um Details, Quellen und Smart-Join zu sehen.")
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
}

impl Render for XbabelHubView {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        h_flex()
            .size_full()
            .bg(rgb(BG_NAVY))
            .text_color(rgb(TEXT_MAIN))
            .child(self.render_rail(cx))
            .child(self.render_center(cx))
            .child(self.render_inspector())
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
    let hub = HubController::boot_with_secrets(
        config,
        Some(paths.config_file.clone()),
        Box::new(store),
        Box::new(OsKeyringSecretStore),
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
