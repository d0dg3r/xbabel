//! Desktop Hub entrypoint (GPUI 3-zone shell backed by `HubController`).

mod controller;

use controller::{CalendarView, HubController, HubSection};
use gpui_kit::component::{StyledExt as _, h_flex, v_flex};
use gpui_kit::*;
use std::path::PathBuf;
use xbabel_core::{ContextFilter, ContextKind, MeetingPlatform};
use xbabel_store::{SqliteHubStore, XdgPaths, load_config};

const BG_NAVY: u32 = 0x0B132B;
const RAIL_BG: u32 = 0x091024;
const PANEL_BG: u32 = 0x111C3D;
const CARD_BG: u32 = 0x16244C;
const BORDER_HEX: u32 = 0x24366B;
const GOLD: u32 = 0xF5C542;
const TEAL: u32 = 0x2DD4BF;
const TEXT_MAIN: u32 = 0xF8FAFC;
const TEXT_MUTED: u32 = 0x94A3B8;

struct XbabelHubView {
    hub: HubController,
    paths: XdgPaths,
    logo_path: PathBuf,
}

impl XbabelHubView {
    fn new(hub: HubController, paths: XdgPaths) -> Self {
        let logo_path = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
            .join("../../assets/icons/xbabel-128.png");
        Self {
            hub,
            paths,
            logo_path,
        }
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
                    .child(
                        div()
                            .text_xs()
                            .text_color(rgb(TEXT_MUTED))
                            .child(format!("Accounts: {}", self.hub.config().accounts.len())),
                    ),
            )
    }

    fn render_center(&self, cx: &mut Context<Self>) -> impl IntoElement {
        let view = self.hub.calendar_view();
        let events = self.hub.visible_events();
        let selected_id = self.hub.selected_event().map(|ev| ev.id.clone());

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
                    .gap_1()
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
                        .gap_2()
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
                                .child("CalDAV/iCloud, Google Calendar und Outlook/Teams folgen in den nächsten Vertical Slices."),
                        )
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
                                            "{}..{} | Quellen: {}",
                                            ev.start_epoch_secs,
                                            ev.end_epoch_secs,
                                            ev.source_accounts.len()
                                        )),
                                )
                        }))
                        .into_any_element()
                }
            }
            HubSection::Settings => v_flex()
                .flex_1()
                .p_4()
                .rounded_lg()
                .bg(rgb(PANEL_BG))
                .border_1()
                .border_color(rgb(BORDER_HEX))
                .gap_2()
                .child(
                    div()
                        .text_sm()
                        .font_semibold()
                        .text_color(rgb(GOLD))
                        .child("Lokale XDG-Pfade & Konfiguration"),
                )
                .child(div().text_xs().child(format!("Config: {}", self.paths.config_file.display())))
                .child(div().text_xs().child(format!("SQLite: {}", self.paths.sqlite_db.display())))
                .child(div().text_xs().child(format!(
                    "Jitsi-Basis: {}",
                    self.hub.config().default_jitsi_base_url
                )))
                .child(div().text_xs().child(format!(
                    "Arbeit-Ruhezeiten: {:02}:00–{:02}:00 (aktiv={})",
                    self.hub.config().work_quiet_hours.active_start_hour,
                    self.hub.config().work_quiet_hours.active_end_hour,
                    self.hub.config().work_quiet_hours.enabled
                )))
                .into_any_element(),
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
                    .child(div().text_xs().text_color(rgb(TEXT_MUTED)).child(format!(
                        "Zeitraum (UTC epoch): {} – {}",
                        ev.start_epoch_secs, ev.end_epoch_secs
                    )))
                    .child(div().text_xs().child(format!("Quellen: {sources}")))
                    .child(div().text_xs().child(format!(
                        "iCal UID: {}",
                        ev.ical_uid.as_deref().unwrap_or("—")
                    )))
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
    let hub = HubController::boot(config, Box::new(store)).map_err(|e| e.to_string())?;
    println!(
        "xbabel --check OK | config={} | db={} | accounts={} | cached_events={}",
        paths.config_file.display(),
        paths.sqlite_db.display(),
        hub.config().accounts.len(),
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
    let hub = HubController::boot(config, Box::new(store)).expect("boot hub controller");

    gpui_kit::application()
        .with_assets(gpui_kit::assets::Assets)
        .run(move |cx| {
            gpui_kit::init(cx);
            let mut hub_opt = Some(hub);
            let paths_clone = paths.clone();
            gpui_kit::open_window(WindowOptions::default(), cx, move |_, cx| {
                let hub = hub_opt.take().expect("hub initialized once");
                let paths = paths_clone.clone();
                cx.new(|_| XbabelHubView::new(hub, paths))
            })
            .expect("failed to open xbabel window");
            cx.activate(true);
        });
}
