use super::*;
use controller::{CockpitParticipantChip, CockpitWidgetPanel, CockpitWidgetPill};
use xbabel_core::{CockpitSlot, CompanionWidget};

#[derive(Clone, Copy)]
struct DraggedCockpitWidget {
    widget: CompanionWidget,
}

struct DraggedCockpitPreview {
    label: SharedString,
}

impl Render for DraggedCockpitPreview {
    fn render(&mut self, _window: &mut Window, _cx: &mut Context<Self>) -> impl IntoElement {
        let calls_surface = surface::calls_obsidian_surface();
        div()
            .px_3()
            .py_1()
            .rounded_md()
            .bg(surface_rgba(calls_surface.floating_dock_bg))
            .border_1()
            .border_color(surface_rgba(calls_surface.active_border))
            .text_xs()
            .text_color(surface_rgba(surface::ObsidianText::Primary.color()))
            .child(self.label.clone())
    }
}

fn widget_element_tag(widget: CompanionWidget) -> &'static str {
    match widget {
        CompanionWidget::Chat => "chat",
        CompanionWidget::Mails => "mails",
        CompanionWidget::Kalender => "kalender",
    }
}

fn slot_element_tag(slot: CockpitSlot) -> &'static str {
    match slot {
        CockpitSlot::Bottom => "bottom",
        CockpitSlot::RightTop => "right-top",
        CockpitSlot::RightBottom => "right-bottom",
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum MediaStageSection {
    CompactCameraStrip,
    LargeSharedScreen,
    CameraTileGrid,
    EmptyHint,
}

fn media_stage_sections(vm: &controller::CallStageViewModel) -> Vec<MediaStageSection> {
    match vm.layout {
        controller::CallStageLayout::CameraStripAboveShare => {
            let mut sections = Vec::new();
            if !vm.remote_tiles.is_empty() {
                sections.push(MediaStageSection::CompactCameraStrip);
            }
            if vm.shared_screen.is_some() {
                sections.push(MediaStageSection::LargeSharedScreen);
            }
            sections
        }
        controller::CallStageLayout::TileGrid => {
            if !vm.remote_tiles.is_empty() {
                vec![MediaStageSection::CameraTileGrid]
            } else {
                vec![MediaStageSection::EmptyHint]
            }
        }
    }
}

pub(crate) fn call_participant_monogram(display_name: &str) -> String {
    let mut parts = display_name.split_whitespace();
    let first = parts.next().and_then(|word| word.chars().next());
    let second = parts.next().and_then(|word| word.chars().next());
    match (first, second) {
        (Some(a), Some(b)) => format!("{}{}", a.to_uppercase(), b.to_uppercase()),
        (Some(a), None) => {
            let mut chars = display_name.trim().chars();
            let first = chars.next().unwrap_or(a);
            match chars.next() {
                Some(b) => format!("{}{}", first.to_uppercase(), b.to_uppercase()),
                None => first.to_uppercase().to_string(),
            }
        }
        _ => "?".to_string(),
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum CameraStripMode {
    VideoTiles,
    CompactChips,
    Collapsed,
}

pub(crate) fn camera_strip_mode(any_remote_video_live: bool, collapsed: bool) -> CameraStripMode {
    if collapsed {
        CameraStripMode::Collapsed
    } else if any_remote_video_live {
        CameraStripMode::VideoTiles
    } else {
        CameraStripMode::CompactChips
    }
}

pub(crate) fn call_health_status_role(
    level: xbabel_core::NetworkLevel,
) -> Option<surface::StatusRole> {
    match level {
        xbabel_core::NetworkLevel::Good => None,
        xbabel_core::NetworkLevel::Poor => Some(surface::StatusRole::Warning),
        xbabel_core::NetworkLevel::Bad => Some(surface::StatusRole::Error),
    }
}

fn audio_button_caption(state: &controller::CallAudioPopoverState) -> String {
    let tag = state
        .noise_options
        .iter()
        .find(|opt| opt.selected)
        .map(|opt| match opt.mode {
            xbabel_core::NoiseSuppression::Auto => "Auto",
            xbabel_core::NoiseSuppression::Low => "Low",
            xbabel_core::NoiseSuppression::Off => "Off",
        })
        .unwrap_or("Auto");
    format!("{} · {tag}", state.button_label)
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) struct CallDockButtonIcons {
    pub mic: surface::LucideIcon,
    pub mic_muted_tint: bool,
    pub audio_chevron: surface::LucideIcon,
    pub camera: surface::LucideIcon,
    pub camera_chevron: surface::LucideIcon,
    pub share: surface::LucideIcon,
    pub share_live_dot: bool,
    pub hangup: surface::LucideIcon,
}

pub(crate) fn call_dock_button_icons(
    muted: bool,
    camera_on: bool,
    sharing: bool,
) -> CallDockButtonIcons {
    CallDockButtonIcons {
        mic: if muted {
            surface::LucideIcon::MicOff
        } else {
            surface::LucideIcon::Mic
        },
        mic_muted_tint: muted,
        audio_chevron: surface::LucideIcon::ChevronUp,
        camera: if camera_on {
            surface::LucideIcon::Video
        } else {
            surface::LucideIcon::VideoOff
        },
        camera_chevron: surface::LucideIcon::ChevronUp,
        share: surface::LucideIcon::MonitorUp,
        share_live_dot: sharing,
        hangup: surface::LucideIcon::PhoneOff,
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub(crate) struct CallDockPopoverState {
    pub audio_open: bool,
    pub camera_open: bool,
    pub share_open: bool,
    pub people_open: bool,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum CallDockAction {
    ToggleMute,
    ToggleAudioPopover,
    ToggleCamera,
    ToggleCameraPicker,
    ToggleScreenShare,
    HangUp,
}

pub(crate) fn dispatch_call_dock_action(
    hub: &mut controller::HubController,
    account_id: &AccountId,
    popovers: &mut CallDockPopoverState,
    action: CallDockAction,
) -> bool {
    match action {
        CallDockAction::ToggleMute => {
            let _ = hub.toggle_mute(account_id);
            false
        }
        CallDockAction::ToggleAudioPopover => {
            popovers.audio_open = !popovers.audio_open;
            if popovers.audio_open {
                popovers.camera_open = false;
                popovers.share_open = false;
                popovers.people_open = false;
                let _ = hub.open_call_audio_menu(account_id);
            }
            false
        }
        CallDockAction::ToggleCamera => {
            let _ = hub.toggle_camera(account_id);
            true
        }
        CallDockAction::ToggleCameraPicker => {
            popovers.camera_open = !popovers.camera_open;
            if popovers.camera_open {
                popovers.share_open = false;
                popovers.audio_open = false;
                popovers.people_open = false;
                let _ = hub.refresh_call_cameras(account_id);
            }
            false
        }
        CallDockAction::ToggleScreenShare => {
            if hub.call_share_toolbar_state().sharing {
                let _ = hub.stop_screen_share(account_id);
                popovers.share_open = false;
                true
            } else {
                popovers.share_open = !popovers.share_open;
                if popovers.share_open {
                    popovers.camera_open = false;
                    popovers.audio_open = false;
                    popovers.people_open = false;
                    let _ = hub.refresh_call_share_sources(account_id);
                }
                false
            }
        }
        CallDockAction::HangUp => {
            let _ = hub.hangup_call(account_id);
            *popovers = CallDockPopoverState::default();
            true
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum CockpitWidgetHeaderAction {
    MoveToSlot(CockpitSlot),
    Close,
}

pub(crate) fn dispatch_cockpit_widget_header_action(
    hub: &mut controller::HubController,
    widget: CompanionWidget,
    action: CockpitWidgetHeaderAction,
) {
    match action {
        CockpitWidgetHeaderAction::MoveToSlot(target_slot) => {
            let _ = hub.move_cockpit_widget(widget, target_slot);
        }
        CockpitWidgetHeaderAction::Close => {
            let _ = hub.set_cockpit_widget_open(widget, false);
        }
    }
}

pub(crate) fn is_call_chat_system_event(line: &xbabel_core::ChatLine) -> bool {
    if line.deleted || !line.parts.is_empty() {
        return false;
    }
    let body = line.body.trim();
    const PREFIXES: [&str; 8] = [
        "Besprechung gestartet",
        "Besprechung beendet",
        "Anruf gestartet",
        "Anruf beendet",
        "Meeting started",
        "Meeting ended",
        "Call started",
        "Call ended",
    ];
    PREFIXES.iter().any(|prefix| body.starts_with(prefix))
}

impl XbabelHubView {
    pub(crate) fn render_dial_and_speed_dials(
        &self,
        meta: surface::TypeFace,
        paints: &[surface::ShellActionPaint],
        cx: &mut Context<Self>,
    ) -> impl IntoElement {
        let target = self.dial_input.read(cx).value().to_string();
        let offers = self.hub.dial_account_offers(&target);
        let choice = self.hub.dial_account_choice();
        let sentence = self.hub.dial_field_sentence();
        let speed_dials = self.hub.speed_dials();
        let dial_input = self.dial_input.clone();
        v_flex()
            .gap_2()
            .child(
                h_flex()
                    .gap_1()
                    .items_center()
                    .child(div().flex_1().min_w_0().child(Input::new(&self.dial_input))),
            )
            .child(Self::shell_action(
                "dial-place",
                self.hub.dial_place_label(),
                surface::ShellAction::PlaceCall,
                paints,
                move |this, _, cx| {
                    let value = dial_input.read(cx).value().to_string();
                    let _ = this.hub.place_from_dial_field(&value);
                },
                cx,
            ))
            .when_some(sentence, |col, sentence| {
                col.child(Self::shell_text(meta, sentence))
            })
            .when(!choice.is_empty(), |col| {
                col.child(
                    h_flex()
                        .gap_1()
                        .children(choice.into_iter().enumerate().map(|(idx, account_id)| {
                            let label = self.hub.account_display_name(&account_id);
                            Self::shell_action(
                                ("dial-choice", idx),
                                label,
                                surface::ShellAction::PlaceCall,
                                paints,
                                move |this, _, _cx| {
                                    let _ = this.hub.choose_dial_account(&account_id);
                                },
                                cx,
                            )
                        })),
                )
            })
            .when(!target.trim().is_empty() && !offers.is_empty(), |col| {
                let dial_input = self.dial_input.clone();
                col.child(
                    h_flex()
                        .gap_1()
                        .children(offers.into_iter().enumerate().map(|(idx, account_id)| {
                            let label = format!(
                                "{} · {}",
                                self.hub.dial_save_speed_dial_label(),
                                self.hub.account_display_name(&account_id)
                            );
                            let dial_input = dial_input.clone();
                            Self::shell_action(
                                ("dial-save", idx),
                                label,
                                surface::ShellAction::Refresh,
                                paints,
                                move |this, _, cx| {
                                    let value = dial_input.read(cx).value().to_string();
                                    let _ = this.hub.save_speed_dial(&value, &account_id);
                                },
                                cx,
                            )
                        })),
                )
            })
            .child(Self::shell_text(meta, self.hub.speed_dial_heading()))
            .child(
                v_flex()
                    .gap_1()
                    .children(speed_dials.into_iter().enumerate().map(|(idx, row)| {
                        let id = row.id.clone();
                        let label = format!("{} · {}", row.label, row.account_badge);
                        Self::shell_action(
                            ("speed-dial", idx),
                            label,
                            surface::ShellAction::PlaceCall,
                            paints,
                            move |this, _, _cx| {
                                let _ = this.hub.place_speed_dial(&id);
                            },
                            cx,
                        )
                    })),
            )
    }

    pub(crate) fn render_call_history(
        &self,
        meta: surface::TypeFace,
        cx: &mut Context<Self>,
    ) -> impl IntoElement {
        let labels = self.hub.call_history_filter_labels();
        let selected = self.hub.call_history_filter();
        let filters = [
            controller::CallHistoryFilter::All,
            controller::CallHistoryFilter::Missed,
            controller::CallHistoryFilter::Incoming,
            controller::CallHistoryFilter::Outgoing,
        ];
        let rows = self.hub.call_history();
        let empty = rows.is_empty();
        v_flex()
            .flex_1()
            .min_h_0()
            .gap_2()
            .child(
                h_flex()
                    .gap_1()
                    .children(filters.into_iter().enumerate().map(|(idx, filter)| {
                        let calls_surface = surface::calls_obsidian_surface();
                        let label = labels[idx];
                        let active = filter == selected;
                        div()
                            .id(("call-history-filter", idx))
                            .px_2()
                            .py_1()
                            .rounded_sm()
                            .cursor_pointer()
                            .border_1()
                            .border_color(surface_rgba(if active {
                                calls_surface.active_border
                            } else {
                                calls_surface.border_default
                            }))
                            .on_click(cx.listener(move |this, _, _, cx| {
                                this.hub.set_call_history_filter(filter);
                                cx.notify();
                            }))
                            .child(Self::shell_text(meta, label))
                    })),
            )
            .child(if empty {
                v_flex()
                    .flex_1()
                    .min_h_0()
                    .justify_center()
                    .child(Self::shell_text(meta, self.hub.calls_empty_label()))
                    .into_any_element()
            } else {
                let calls_surface = surface::calls_obsidian_surface();
                v_flex()
                    .id("call-history-scroll")
                    .flex_1()
                    .min_h_0()
                    .overflow_y_scroll()
                    .gap_1()
                    .children(rows.into_iter().enumerate().map(|(idx, row)| {
                        h_flex()
                            .id(("call-history-row", idx))
                            .items_center()
                            .justify_between()
                            .gap_2()
                            .p_2()
                            .rounded_sm()
                            .bg(surface_rgba(calls_surface.card_bg))
                            .border_1()
                            .border_color(surface_rgba(calls_surface.border_subtle))
                            .child(
                                v_flex()
                                    .min_w_0()
                                    .child(Self::shell_text(meta, row.counterpart.clone()))
                                    .child(Self::shell_text(
                                        meta,
                                        format!("{} · {}", row.direction_label, row.time),
                                    )),
                            )
                            .child(
                                v_flex()
                                    .items_end()
                                    .child(
                                        div()
                                            .font_family(calls_surface.timer_font_family)
                                            .child(Self::shell_text(meta, row.duration.clone())),
                                    )
                                    .child(Self::shell_text(meta, row.account_badge.clone())),
                            )
                    }))
                    .into_any_element()
            })
    }

    pub(crate) fn render_call_cockpit(
        &mut self,
        account_id: AccountId,
        cx: &mut Context<Self>,
    ) -> impl IntoElement {
        let view = self.hub.call_cockpit_view();
        let paints = self.chats_and_calls_paints();

        v_flex()
            .flex_1()
            .min_h_0()
            .gap_2()
            .child(self.render_cockpit_toolbar(&account_id, &view.pills, view.reset_label, cx))
            .child(
                h_flex()
                    .id("call-cockpit-workspace")
                    .flex_1()
                    .min_h_0()
                    .gap_2()
                    .child(
                        v_flex()
                            .flex_1()
                            .min_w_0()
                            .min_h_0()
                            .gap_2()
                            .child(self.render_call_media_stage(&account_id, &paints, cx))
                            .when_some(view.bottom, |col, panel| {
                                col.child(
                                    div().h(px(260.)).min_h_0().flex().flex_col().child(
                                        self.render_cockpit_widget_panel(panel, cx),
                                    ),
                                )
                            }),
                    )
                    .when(view.geometry.has_right_column, |row| {
                        let fills = view.geometry.right_widget_fills;
                        let side_scroll = surface::content_pane_scroll_ownership(
                            surface::ContentPaneScrollRegion::CallsSide,
                        );
                        row.child(
                            v_flex()
                                .id("calls-side-column")
                                .w(px(330.))
                                .min_h_0()
                                .h_full()
                                .gap_2()
                                .child(
                                    v_flex()
                                        .id("calls-side-scroll")
                                        .flex_1()
                                        .min_h_0()
                                        .gap_2()
                                        .when(
                                            surface::vertical_scrollbar_owned(side_scroll),
                                            |col| col.overflow_y_scroll(),
                                        )
                                        .when_some(view.right_top, |col, panel| {
                                            col.child(
                                                div()
                                                    .when(fills, |slot| slot.flex_1())
                                                    .min_h_0()
                                                    .flex()
                                                    .flex_col()
                                                    .child(self.render_cockpit_widget_panel(
                                                        panel, cx,
                                                    )),
                                            )
                                        })
                                        .when_some(view.right_bottom, |col, panel| {
                                            col.child(
                                                div()
                                                    .when(fills, |slot| slot.flex_1())
                                                    .min_h_0()
                                                    .flex()
                                                    .flex_col()
                                                    .child(self.render_cockpit_widget_panel(
                                                        panel, cx,
                                                    )),
                                            )
                                        }),
                                ),
                        )
                    }),
            )
    }

    fn render_cockpit_toolbar(
        &self,
        account_id: &AccountId,
        pills: &[CockpitWidgetPill; 3],
        reset_label: &'static str,
        cx: &mut Context<Self>,
    ) -> impl IntoElement {
        let paints = self.chats_and_calls_paints();
        let meta = self.shell_face(surface::ShellPage::Calls, surface::ShellStep::Meta);
        let calls_surface = surface::calls_obsidian_surface();
        let name = self.hub.account_display_name(account_id);
        let title = self
            .hub
            .call_banner()
            .map(|banner| self.hub.call_banner_label(banner.state, &name))
            .unwrap_or_else(|| self.hub.calls_session_window_label(&name));
        let call_health = self.hub.call_health_indicator();
        let people_tooltip = self.hub.directory_search_placeholder();
        let people_open = self.call_people_popover_open;
        let champagne = surface_rgba(surface::ObsidianAccent::Champagne.color());
        let champagne_tint = surface_rgba(surface::ObsidianAccent::Tint.color());
        let champagne_border = surface_rgba(surface::ObsidianAccent::Border.color());
        let icon_inactive = surface_rgba(surface::ObsidianText::Secondary.color());
        let hover_bg = surface_rgba(surface::ObsidianElevation::SubtleHover.color());

        h_flex()
            .id("call-cockpit-toolbar")
            .relative()
            .h(surface::shell_geometry_px(calls_surface.header_height_px))
            .flex_none()
            .items_center()
            .justify_between()
            .gap_2()
            .px_3()
            .rounded_md()
            .bg(surface_rgba(calls_surface.side_panel_bg))
            .border_1()
            .border_color(surface_rgba(calls_surface.border_default))
            .child(
                h_flex()
                    .items_center()
                    .gap_2()
                    .min_w_0()
                    .child(
                        div()
                            .id("call-header-title")
                            .text_size(px(13.))
                            .font_weight(FontWeight::SEMIBOLD)
                            .text_color(surface_rgba(surface::ObsidianText::Primary.color()))
                            .truncate()
                            .child(title),
                    )
                    .when_some(call_health, |row, health| {
                        let summary = health.summary;
                        let signal_color =
                            surface_rgba(surface::call_signal_icon_color(health.level));
                        row.child(
                            div()
                                .id("call-header-signal-icon")
                                .flex()
                                .items_center()
                                .justify_center()
                                .size(px(24.))
                                .rounded(px(6.))
                                .tooltip(move |window, cx| {
                                    gpui_kit::component::tooltip::Tooltip::new(summary.clone())
                                        .build(window, cx)
                                })
                                .child(
                                    svg()
                                        .path(surface::LucideIcon::Signal.asset_path())
                                        .size(px(15.))
                                        .text_color(signal_color),
                                ),
                        )
                    }),
            )
            .child(
                h_flex()
                    .items_center()
                    .gap_1()
                    .child(
                        div()
                            .id("cockpit-people-toggle")
                            .flex()
                            .items_center()
                            .justify_center()
                            .size(px(26.))
                            .rounded(px(6.))
                            .cursor_pointer()
                            .border_1()
                            .when(people_open, |el| {
                                el.bg(champagne_tint).border_color(champagne_border)
                            })
                            .when(!people_open, |el| {
                                el.border_color(gpui::transparent_black())
                                    .hover(move |s| s.bg(hover_bg))
                            })
                            .tooltip(move |window, cx| {
                                gpui_kit::component::tooltip::Tooltip::new(people_tooltip)
                                    .build(window, cx)
                            })
                            .on_click(cx.listener(|this, _, _, cx| {
                                this.call_people_popover_open = !this.call_people_popover_open;
                                if this.call_people_popover_open {
                                    this.camera_picker_open = false;
                                    this.share_picker_open = false;
                                    this.audio_popover_open = false;
                                } else {
                                    this.hub.close_directory_dropdown();
                                }
                                cx.notify();
                            }))
                            .child(
                                svg()
                                    .path(surface::LucideIcon::UserPlus.asset_path())
                                    .size(px(15.))
                                    .text_color(if people_open {
                                        champagne
                                    } else {
                                        icon_inactive
                                    }),
                            ),
                    )
                    .children(pills.iter().map(|pill| {
                        let widget = pill.widget;
                        let active = pill.open;
                        let tooltip_label = pill.label.clone();
                        let unread = pill.unread_count;
                        let icon = surface::call_cockpit_widget_icon(widget);
                        h_flex()
                            .id(SharedString::from(format!(
                                "cockpit-pill-{}",
                                widget_element_tag(widget)
                            )))
                            .items_center()
                            .justify_center()
                            .gap_1()
                            .h(px(26.))
                            .px(px(6.))
                            .rounded(px(6.))
                            .cursor_pointer()
                            .border_1()
                            .when(active, |el| {
                                el.bg(champagne_tint).border_color(champagne_border)
                            })
                            .when(!active, |el| {
                                el.border_color(gpui::transparent_black())
                                    .hover(move |s| s.bg(hover_bg))
                            })
                            .tooltip(move |window, cx| {
                                gpui_kit::component::tooltip::Tooltip::new(tooltip_label.clone())
                                    .build(window, cx)
                            })
                            .on_click(cx.listener(move |this, _, _, cx| {
                                let _ = this.hub.toggle_cockpit_widget(widget);
                                cx.notify();
                            }))
                            .child(
                                svg()
                                    .path(icon.asset_path())
                                    .size(px(15.))
                                    .text_color(if active { champagne } else { icon_inactive }),
                            )
                            .when(unread > 0, |el| {
                                el.child(
                                    div()
                                        .text_size(px(10.))
                                        .font_weight(FontWeight::SEMIBOLD)
                                        .text_color(champagne)
                                        .child(unread.to_string()),
                                )
                            })
                    }))
                    .child(
                        div()
                            .id("cockpit-reset")
                            .flex()
                            .items_center()
                            .justify_center()
                            .size(px(26.))
                            .rounded(px(6.))
                            .cursor_pointer()
                            .border_1()
                            .border_color(gpui::transparent_black())
                            .hover(move |s| s.bg(hover_bg))
                            .tooltip(move |window, cx| {
                                gpui_kit::component::tooltip::Tooltip::new(reset_label)
                                    .build(window, cx)
                            })
                            .on_click(cx.listener(|this, _, _, cx| {
                                let _ = this.hub.reset_cockpit_layout();
                                cx.notify();
                            }))
                            .child(
                                svg()
                                    .path(surface::LucideIcon::RotateCcw.asset_path())
                                    .size(px(15.))
                                    .text_color(icon_inactive),
                            ),
                    ),
            )
            .when(people_open, |header| {
                header.child(deferred(
                    div()
                        .id("call-cockpit-people-popover")
                        .occlude()
                        .absolute()
                        .top_full()
                        .right_0()
                        .mt_1()
                        .p_2()
                        .rounded_md()
                        .bg(surface_rgba(calls_surface.floating_dock_bg))
                        .border_1()
                        .border_color(surface_rgba(calls_surface.border_default))
                        .child(self.render_compact_directory_search(
                            "call-cockpit",
                            meta,
                            &paints,
                            cx,
                        )),
                ))
            })
    }

    fn apply_call_dock_action(
        &mut self,
        account_id: &AccountId,
        action: CallDockAction,
        cx: &mut Context<Self>,
    ) {
        let mut popovers = CallDockPopoverState {
            audio_open: self.audio_popover_open,
            camera_open: self.camera_picker_open,
            share_open: self.share_picker_open,
            people_open: self.call_people_popover_open,
        };
        let sync_pictures =
            dispatch_call_dock_action(&mut self.hub, account_id, &mut popovers, action);
        self.audio_popover_open = popovers.audio_open;
        self.camera_picker_open = popovers.camera_open;
        self.share_picker_open = popovers.share_open;
        self.call_people_popover_open = popovers.people_open;
        if action == CallDockAction::HangUp {
            self.camera_strip_collapsed = false;
        }
        if sync_pictures {
            self.sync_call_pictures(cx);
        }
        cx.notify();
    }

    fn render_call_media_stage(
        &self,
        account_id: &AccountId,
        paints: &[surface::ShellActionPaint],
        cx: &mut Context<Self>,
    ) -> impl IntoElement {
        let now = std::time::Instant::now();
        let stage_vm = self.hub.call_stage_view_model();
        let mute_id = account_id.clone();
        let toggle_cam_id = account_id.clone();
        let picker_id = account_id.clone();
        let select_cam_id = account_id.clone();
        let share_toggle_id = account_id.clone();
        let share_pill_stop_id = account_id.clone();
        let share_portal_screen_id = account_id.clone();
        let share_portal_window_id = account_id.clone();
        let share_source_account_id = account_id.clone();
        let audio_menu_id = account_id.clone();
        let audio_noise_id = account_id.clone();
        let audio_input_id = account_id.clone();
        let audio_output_id = account_id.clone();
        let audio_refresh_id = account_id.clone();
        let hangup_id = account_id.clone();
        let body = self.shell_face(surface::ShellPage::Calls, surface::ShellStep::Body);
        let meta = self.shell_face(surface::ShellPage::Calls, surface::ShellStep::Meta);
        let is_muted = self.hub.is_call_muted();
        let camera_on = self.hub.active_call_camera();
        let mute_label = self.hub.call_mute_toggle_label();
        let camera_toggle_label = self.hub.call_camera_toggle_label();
        let hangup_label = self.hub.calls_hangup_label();
        let camera_options = self.hub.call_camera_picker_options();
        let audio_popover_state = self.hub.call_audio_popover_state();
        let audio_btn_label = audio_button_caption(&audio_popover_state);
        let share_state = self.hub.call_share_toolbar_state();
        let is_sharing = share_state.sharing;
        let share_toggle_label = match (&share_state.local_share_label, is_sharing) {
            (Some(label), true) if !label.is_empty() => {
                format!("{} ({label})", share_state.toggle_label)
            }
            _ => share_state.toggle_label.to_owned(),
        };
        let selected_camera_label = camera_options
            .iter()
            .find(|opt| opt.selected)
            .map(|opt| opt.label.clone())
            .unwrap_or_else(|| self.hub.calls_default_camera_label().to_owned());

        let calls_surface = surface::calls_obsidian_surface();
        let dock_surface = surface::call_control_dock_surface();
        let icons = call_dock_button_icons(is_muted, camera_on, is_sharing);
        let dock_bg = surface_rgba(dock_surface.dock_bg);
        let dock_hover_bg = surface_rgba(dock_surface.dock_hover_bg);
        let dock_border = surface_rgba(dock_surface.dock_border);
        let dock_hover_border = surface_rgba(dock_surface.dock_hover_border);
        let border_subtle = surface_rgba(calls_surface.border_subtle);
        let button_hover_bg = surface_rgba(dock_surface.button_hover_bg);
        let muted_bg = surface_rgba(dock_surface.muted_bg);
        let muted_border = surface_rgba(dock_surface.muted_border);
        let muted_icon = surface_rgba(dock_surface.muted_icon);
        let share_active_bg = surface_rgba(dock_surface.share_active_bg);
        let share_active_border = surface_rgba(dock_surface.share_active_border);
        let share_live_dot = surface_rgba(dock_surface.share_live_dot);
        let hangup_bg = surface_rgba(dock_surface.hangup_bg);
        let hangup_hover_bg = surface_rgba(dock_surface.hangup_hover_bg);
        let hangup_icon = surface_rgba(dock_surface.hangup_icon);
        let divider_color = surface_rgba(dock_surface.divider);
        let icon_primary = surface_rgba(surface::ObsidianText::Primary.color());
        let icon_secondary = surface_rgba(surface::ObsidianText::Secondary.color());
        let champagne = surface_rgba(surface::ObsidianAccent::Champagne.color());
        let audio_open = self.audio_popover_open;
        let camera_open = self.camera_picker_open;
        let share_open = self.share_picker_open;

        let floating_dock = h_flex()
            .id("call-floating-control-dock")
            .occlude()
            .items_center()
            .gap_1p5()
            .px_2()
            .py_1p5()
            .rounded_full()
            .bg(dock_bg)
            .border_1()
            .border_color(dock_border)
            .opacity(dock_surface.idle_opacity)
            .hover(move |s| {
                s.opacity(1.0)
                    .bg(dock_hover_bg)
                    .border_color(dock_hover_border)
            })
            .child(
                h_flex()
                    .id("call-dock-mic-group")
                    .items_center()
                    .rounded_full()
                    .border_1()
                    .when(icons.mic_muted_tint, |group| {
                        group.bg(muted_bg).border_color(muted_border)
                    })
                    .when(!icons.mic_muted_tint, |group| {
                        group.border_color(border_subtle)
                    })
                    .child(
                        div()
                            .id("call-dock-mute-toggle")
                            .flex()
                            .items_center()
                            .justify_center()
                            .h(px(32.))
                            .pl_2p5()
                            .pr_2()
                            .rounded_l_full()
                            .cursor_pointer()
                            .hover(move |s| s.bg(button_hover_bg))
                            .tooltip(move |window, cx| {
                                gpui_kit::component::tooltip::Tooltip::new(mute_label)
                                    .build(window, cx)
                            })
                            .on_click(cx.listener(move |this, _, _, cx| {
                                this.apply_call_dock_action(
                                    &mute_id,
                                    CallDockAction::ToggleMute,
                                    cx,
                                );
                            }))
                            .child(svg().path(icons.mic.asset_path()).size(px(16.)).text_color(
                                if icons.mic_muted_tint {
                                    muted_icon
                                } else {
                                    icon_primary
                                },
                            )),
                    )
                    .child(
                        div()
                            .id("call-audio-popover-toggle")
                            .flex()
                            .items_center()
                            .justify_center()
                            .h(px(32.))
                            .pl_1()
                            .pr_2()
                            .rounded_r_full()
                            .cursor_pointer()
                            .border_l_1()
                            .border_color(border_subtle)
                            .hover(move |s| s.bg(button_hover_bg))
                            .tooltip(move |window, cx| {
                                gpui_kit::component::tooltip::Tooltip::new(audio_btn_label.clone())
                                    .build(window, cx)
                            })
                            .on_click(cx.listener(move |this, _, _, cx| {
                                this.apply_call_dock_action(
                                    &audio_menu_id,
                                    CallDockAction::ToggleAudioPopover,
                                    cx,
                                );
                            }))
                            .child(
                                svg()
                                    .path(icons.audio_chevron.asset_path())
                                    .size(px(12.))
                                    .text_color(if audio_open {
                                        champagne
                                    } else {
                                        icon_secondary
                                    }),
                            ),
                    ),
            )
            .child(
                h_flex()
                    .id("call-dock-camera-group")
                    .items_center()
                    .rounded_full()
                    .border_1()
                    .border_color(border_subtle)
                    .child(
                        div()
                            .id("call-camera-toggle")
                            .flex()
                            .items_center()
                            .justify_center()
                            .h(px(32.))
                            .pl_2p5()
                            .pr_2()
                            .rounded_l_full()
                            .cursor_pointer()
                            .hover(move |s| s.bg(button_hover_bg))
                            .tooltip(move |window, cx| {
                                gpui_kit::component::tooltip::Tooltip::new(camera_toggle_label)
                                    .build(window, cx)
                            })
                            .on_click(cx.listener(move |this, _, _, cx| {
                                this.apply_call_dock_action(
                                    &toggle_cam_id,
                                    CallDockAction::ToggleCamera,
                                    cx,
                                );
                            }))
                            .child(
                                svg()
                                    .path(icons.camera.asset_path())
                                    .size(px(16.))
                                    .text_color(if camera_on {
                                        icon_primary
                                    } else {
                                        icon_secondary
                                    }),
                            ),
                    )
                    .child(
                        div()
                            .id("call-camera-picker")
                            .flex()
                            .items_center()
                            .justify_center()
                            .h(px(32.))
                            .pl_1()
                            .pr_2()
                            .rounded_r_full()
                            .cursor_pointer()
                            .border_l_1()
                            .border_color(border_subtle)
                            .hover(move |s| s.bg(button_hover_bg))
                            .tooltip(move |window, cx| {
                                gpui_kit::component::tooltip::Tooltip::new(
                                    selected_camera_label.clone(),
                                )
                                .build(window, cx)
                            })
                            .on_click(cx.listener(move |this, _, _, cx| {
                                this.apply_call_dock_action(
                                    &picker_id,
                                    CallDockAction::ToggleCameraPicker,
                                    cx,
                                );
                            }))
                            .child(
                                svg()
                                    .path(icons.camera_chevron.asset_path())
                                    .size(px(12.))
                                    .text_color(if camera_open {
                                        champagne
                                    } else {
                                        icon_secondary
                                    }),
                            ),
                    ),
            )
            .child(
                div()
                    .id("call-share-toggle")
                    .relative()
                    .flex()
                    .items_center()
                    .justify_center()
                    .size(px(32.))
                    .rounded_full()
                    .cursor_pointer()
                    .border_1()
                    .when(is_sharing || share_open, |el| {
                        el.bg(share_active_bg).border_color(share_active_border)
                    })
                    .when(!(is_sharing || share_open), |el| {
                        el.border_color(border_subtle)
                            .hover(move |s| s.bg(button_hover_bg))
                    })
                    .tooltip(move |window, cx| {
                        gpui_kit::component::tooltip::Tooltip::new(share_toggle_label.clone())
                            .build(window, cx)
                    })
                    .on_click(cx.listener(move |this, _, _, cx| {
                        this.apply_call_dock_action(
                            &share_toggle_id,
                            CallDockAction::ToggleScreenShare,
                            cx,
                        );
                    }))
                    .child(
                        svg()
                            .path(icons.share.asset_path())
                            .size(px(16.))
                            .text_color(if is_sharing || share_open {
                                champagne
                            } else {
                                icon_primary
                            }),
                    )
                    .when(icons.share_live_dot, |el| {
                        el.child(
                            div()
                                .id("call-share-live-dot")
                                .absolute()
                                .top(px(5.))
                                .right(px(5.))
                                .size(px(6.))
                                .rounded_full()
                                .bg(share_live_dot),
                        )
                    }),
            )
            .child(
                div()
                    .id("call-dock-divider")
                    .w(px(1.))
                    .h(px(20.))
                    .mx_0p5()
                    .bg(divider_color),
            )
            .child(
                div()
                    .id("call-dock-hangup")
                    .flex()
                    .items_center()
                    .justify_center()
                    .h(px(32.))
                    .px_3()
                    .rounded_full()
                    .cursor_pointer()
                    .bg(hangup_bg)
                    .hover(move |s| s.bg(hangup_hover_bg))
                    .tooltip(move |window, cx| {
                        gpui_kit::component::tooltip::Tooltip::new(hangup_label).build(window, cx)
                    })
                    .on_click(cx.listener(move |this, _, _, cx| {
                        this.apply_call_dock_action(&hangup_id, CallDockAction::HangUp, cx);
                    }))
                    .child(
                        svg()
                            .path(icons.hangup.asset_path())
                            .size(px(16.))
                            .text_color(hangup_icon),
                    ),
            );

        let audio_popover_menu = self.audio_popover_open.then(|| {
            let noise_row = h_flex().items_center().flex_wrap().gap_1().children(
                audio_popover_state
                    .noise_options
                    .into_iter()
                    .enumerate()
                    .map(|(idx, opt)| {
                        let account = audio_noise_id.clone();
                        let mode = opt.mode;
                        Self::pill_button(
                            format!("call-audio-noise-{idx}"),
                            opt.label,
                            opt.selected,
                            move |this, _, cx| {
                                let _ = this.hub.set_call_noise_suppression(&account, mode);
                                cx.notify();
                            },
                            cx,
                        )
                    }),
            );
            let mic_list =
                v_flex()
                    .gap_1()
                    .children(audio_popover_state.inputs.into_iter().enumerate().map(
                        |(idx, opt)| {
                            let account = audio_input_id.clone();
                            let choice = opt.choice.clone();
                            let label = if opt.selected {
                                format!("• {}", opt.label)
                            } else {
                                opt.label
                            };
                            div()
                                .id(("call-audio-input-option", idx))
                                .px_2()
                                .py_1()
                                .rounded_sm()
                                .cursor_pointer()
                                .when(opt.selected, |row| {
                                    row.bg(surface_rgba(calls_surface.selected_row_bg))
                                })
                                .on_click(cx.listener(move |this, _, _, cx| {
                                    let _ =
                                        this.hub.select_call_audio_input(&account, choice.clone());
                                    cx.notify();
                                }))
                                .child(Self::shell_text(meta, label))
                        },
                    ));
            let speaker_list =
                v_flex()
                    .gap_1()
                    .children(audio_popover_state.outputs.into_iter().enumerate().map(
                        |(idx, opt)| {
                            let account = audio_output_id.clone();
                            let choice = opt.choice.clone();
                            let label = if opt.selected {
                                format!("• {}", opt.label)
                            } else {
                                opt.label
                            };
                            div()
                                .id(("call-audio-output-option", idx))
                                .px_2()
                                .py_1()
                                .rounded_sm()
                                .cursor_pointer()
                                .when(opt.selected, |row| {
                                    row.bg(surface_rgba(calls_surface.selected_row_bg))
                                })
                                .on_click(cx.listener(move |this, _, _, cx| {
                                    let _ =
                                        this.hub.select_call_audio_output(&account, choice.clone());
                                    cx.notify();
                                }))
                                .child(Self::shell_text(meta, label))
                        },
                    ));
            v_flex()
                .id("call-audio-popover-menu")
                .occlude()
                .min_w(px(280.))
                .max_w(px(360.))
                .gap_2()
                .p_3()
                .rounded_md()
                .bg(surface_rgba(calls_surface.floating_dock_bg))
                .border_1()
                .border_color(surface_rgba(calls_surface.border_default))
                .child(Self::shell_text(body, audio_popover_state.noise_heading))
                .child(noise_row)
                .child(Self::shell_text(
                    body,
                    audio_popover_state.microphone_heading,
                ))
                .child(mic_list)
                .child(Self::shell_text(body, audio_popover_state.speaker_heading))
                .child(speaker_list)
                .child(h_flex().justify_end().child(Self::shell_action(
                    "call-audio-refresh-devices",
                    audio_popover_state.refresh_label,
                    surface::ShellAction::Refresh,
                    paints,
                    move |this, _, cx| {
                        let _ = this.hub.refresh_call_audio_devices(&audio_refresh_id);
                        cx.notify();
                    },
                    cx,
                )))
        });

        let picker_menu = self.camera_picker_open.then(|| {
            v_flex()
                .id("call-camera-picker-menu")
                .occlude()
                .min_w(px(220.))
                .gap_1()
                .p_2()
                .rounded_md()
                .bg(surface_rgba(calls_surface.floating_dock_bg))
                .border_1()
                .border_color(surface_rgba(calls_surface.border_default))
                .children(camera_options.into_iter().enumerate().map(|(idx, opt)| {
                    let account = select_cam_id.clone();
                    let choice = opt.choice.clone();
                    let label = if opt.selected {
                        format!("• {}", opt.label)
                    } else {
                        opt.label
                    };
                    div()
                        .id(("call-camera-option", idx))
                        .px_2()
                        .py_1()
                        .rounded_sm()
                        .cursor_pointer()
                        .when(opt.selected, |row| {
                            row.bg(surface_rgba(calls_surface.selected_row_bg))
                        })
                        .on_click(cx.listener(move |this, _, _, cx| {
                            let _ = this.hub.select_call_camera(&account, choice.clone());
                            this.camera_picker_open = false;
                            cx.notify();
                        }))
                        .child(Self::shell_text(meta, label))
                }))
        });

        let share_picker_menu = (self.share_picker_open && !is_sharing).then(|| {
            let mut menu = v_flex()
                .id("call-share-picker-menu")
                .occlude()
                .min_w(px(220.))
                .gap_1()
                .p_2()
                .rounded_md()
                .bg(surface_rgba(calls_surface.floating_dock_bg))
                .border_1()
                .border_color(surface_rgba(calls_surface.border_default));
            match share_state.picker {
                xbabel_core::SharePicker::Portal => {
                    menu = menu
                        .child(
                            div()
                                .id("call-share-portal-screen")
                                .px_2()
                                .py_1()
                                .rounded_sm()
                                .cursor_pointer()
                                .on_click(cx.listener(move |this, _, _, cx| {
                                    let _ = this.hub.start_portal_screen_share(
                                        &share_portal_screen_id,
                                        xbabel_core::ShareKind::Screen,
                                    );
                                    this.share_picker_open = false;
                                    this.sync_call_pictures(cx);
                                    cx.notify();
                                }))
                                .child(Self::shell_text(meta, share_state.portal_screen_label)),
                        )
                        .child(
                            div()
                                .id("call-share-portal-window")
                                .px_2()
                                .py_1()
                                .rounded_sm()
                                .cursor_pointer()
                                .on_click(cx.listener(move |this, _, _, cx| {
                                    let _ = this.hub.start_portal_screen_share(
                                        &share_portal_window_id,
                                        xbabel_core::ShareKind::Window,
                                    );
                                    this.share_picker_open = false;
                                    this.sync_call_pictures(cx);
                                    cx.notify();
                                }))
                                .child(Self::shell_text(meta, share_state.portal_window_label)),
                        );
                }
                xbabel_core::SharePicker::List => {
                    menu = menu.children(share_state.sources.into_iter().enumerate().map(
                        |(idx, source)| {
                            let account = share_source_account_id.clone();
                            let title = source.title.clone();
                            div()
                                .id(("call-share-source", idx))
                                .px_2()
                                .py_1()
                                .rounded_sm()
                                .cursor_pointer()
                                .on_click(cx.listener(move |this, _, _, cx| {
                                    let _ = this
                                        .hub
                                        .start_screen_share_source(&account, source.clone());
                                    this.share_picker_open = false;
                                    this.sync_call_pictures(cx);
                                    cx.notify();
                                }))
                                .child(Self::shell_text(meta, title))
                        },
                    ));
                }
            }
            if share_state.computer_audio_disabled {
                // Computer-audio capture (`SetShareSound`) stays disabled on Linux in V1.
            }
            menu
        });

        let has_shared_screen = stage_vm
            .as_ref()
            .is_some_and(|vm| vm.shared_screen.is_some());
        let mut stage = v_flex()
            .id("call-media-stage")
            .relative()
            .flex_1()
            .min_h_0()
            .min_w_0()
            .when(!has_shared_screen, |s| s.p_4().gap_3())
            .rounded_lg()
            .bg(surface_rgba(calls_surface.stage_bg))
            .border_1()
            .border_color(surface_rgba(calls_surface.border_default));

        let avatar_bg = surface_rgba(surface::ObsidianElevation::Elevated.color());
        let avatar_border = surface_rgba(calls_surface.border_default);
        let live_status_dot = surface_rgba(surface::PresenceStatusRole::Online.color());
        let off_status_dot = surface_rgba(surface::PresenceStatusRole::Offline.color());
        let strip_hover_bg = surface_rgba(surface::ObsidianElevation::SubtleHover.color());

        if let Some(vm) = stage_vm {
            for section in media_stage_sections(&vm) {
                match section {
                    MediaStageSection::CompactCameraStrip => {
                        let any_remote_video_live = vm
                            .remote_tiles
                            .iter()
                            .any(|tile| self.call_pictures.live(&tile.video_key, now).is_some());
                        let strip_mode =
                            camera_strip_mode(any_remote_video_live, self.camera_strip_collapsed);
                        let collapse_label = self.hub.call_strip_collapse_label();
                        let expand_label = self.hub.call_strip_expand_label();
                        let strip_el = match strip_mode {
                            CameraStripMode::VideoTiles => h_flex()
                                .id("call-camera-strip")
                                .h(px(108.))
                                .flex_shrink_0()
                                .items_center()
                                .justify_between()
                                .gap_2()
                                .child(h_flex().flex_1().min_w_0().items_center().gap_2().children(
                                    vm.remote_tiles.iter().map(|tile| {
                                        let tile_image =
                                            self.call_pictures.live(&tile.video_key, now);
                                        let has_live_video = tile_image.is_some();
                                        let monogram = call_participant_monogram(&tile.display_name);
                                        div()
                                            .relative()
                                            .w(px(176.))
                                            .h(px(96.))
                                            .rounded_md()
                                            .overflow_hidden()
                                            .bg(surface_rgba(calls_surface.tile_bg))
                                            .border_1()
                                            .border_color(border_subtle)
                                            .child(if let Some(image) = tile_image {
                                                img(ImageSource::Render(image))
                                                    .size_full()
                                                    .object_fit(ObjectFit::Cover)
                                                    .into_any_element()
                                            } else {
                                                div()
                                                    .size_full()
                                                    .flex()
                                                    .items_center()
                                                    .justify_center()
                                                    .child(
                                                        div()
                                                            .size(px(36.))
                                                            .rounded_full()
                                                            .bg(avatar_bg)
                                                            .border_1()
                                                            .border_color(avatar_border)
                                                            .flex()
                                                            .items_center()
                                                            .justify_center()
                                                            .text_size(px(13.))
                                                            .font_weight(FontWeight::SEMIBOLD)
                                                            .text_color(icon_primary)
                                                            .child(monogram),
                                                    )
                                                    .into_any_element()
                                            })
                                            .child(
                                                h_flex()
                                                    .absolute()
                                                    .left_1()
                                                    .bottom_1()
                                                    .items_center()
                                                    .gap_1()
                                                    .px_1p5()
                                                    .py_0p5()
                                                    .rounded_full()
                                                    .bg(surface_rgba(
                                                        calls_surface.overlay_chip_bg,
                                                    ))
                                                    .border_1()
                                                    .border_color(border_subtle)
                                                    .child(
                                                        div()
                                                            .size(px(6.))
                                                            .flex_none()
                                                            .rounded_full()
                                                            .bg(if has_live_video {
                                                                live_status_dot
                                                            } else {
                                                                off_status_dot
                                                            }),
                                                    )
                                                    .child(Self::shell_text(
                                                        meta,
                                                        tile.display_name.clone(),
                                                    )),
                                            )
                                    }),
                                ))
                                .child(
                                    div()
                                        .id("call-camera-strip-toggle")
                                        .flex()
                                        .flex_none()
                                        .items_center()
                                        .justify_center()
                                        .size(px(28.))
                                        .rounded_md()
                                        .cursor_pointer()
                                        .border_1()
                                        .border_color(border_subtle)
                                        .hover(move |s| s.bg(strip_hover_bg))
                                        .tooltip(move |window, cx| {
                                            gpui_kit::component::tooltip::Tooltip::new(
                                                collapse_label,
                                            )
                                            .build(window, cx)
                                        })
                                        .on_click(cx.listener(|this, _, _, cx| {
                                            this.camera_strip_collapsed = true;
                                            cx.notify();
                                        }))
                                        .child(
                                            svg()
                                                .path(surface::LucideIcon::ChevronUp.asset_path())
                                                .size(px(14.))
                                                .text_color(icon_secondary),
                                        ),
                                )
                                .into_any_element(),
                            CameraStripMode::CompactChips => h_flex()
                                .id("call-camera-strip")
                                .h(px(36.))
                                .flex_shrink_0()
                                .items_center()
                                .justify_between()
                                .gap_2()
                                .child(
                                    h_flex().flex_1().min_w_0().items_center().gap_1p5().children(
                                        vm.remote_tiles.iter().map(|tile| {
                                            let monogram =
                                                call_participant_monogram(&tile.display_name);
                                            h_flex()
                                                .h(px(30.))
                                                .px_2()
                                                .gap_1p5()
                                                .items_center()
                                                .rounded_full()
                                                .bg(surface_rgba(calls_surface.card_bg))
                                                .border_1()
                                                .border_color(border_subtle)
                                                .child(
                                                    div()
                                                        .size(px(20.))
                                                        .flex_none()
                                                        .rounded_full()
                                                        .bg(surface_rgba(calls_surface.tile_bg))
                                                        .border_1()
                                                        .border_color(avatar_border)
                                                        .flex()
                                                        .items_center()
                                                        .justify_center()
                                                        .text_size(px(10.))
                                                        .font_weight(FontWeight::SEMIBOLD)
                                                        .text_color(icon_primary)
                                                        .child(monogram),
                                                )
                                                .child(Self::shell_text(
                                                    meta,
                                                    tile.display_name.clone(),
                                                ))
                                        }),
                                    ),
                                )
                                .child(
                                    div()
                                        .id("call-camera-strip-toggle")
                                        .flex()
                                        .flex_none()
                                        .items_center()
                                        .justify_center()
                                        .size(px(28.))
                                        .rounded_md()
                                        .cursor_pointer()
                                        .border_1()
                                        .border_color(border_subtle)
                                        .hover(move |s| s.bg(strip_hover_bg))
                                        .tooltip(move |window, cx| {
                                            gpui_kit::component::tooltip::Tooltip::new(
                                                collapse_label,
                                            )
                                            .build(window, cx)
                                        })
                                        .on_click(cx.listener(|this, _, _, cx| {
                                            this.camera_strip_collapsed = true;
                                            cx.notify();
                                        }))
                                        .child(
                                            svg()
                                                .path(surface::LucideIcon::ChevronUp.asset_path())
                                                .size(px(14.))
                                                .text_color(icon_secondary),
                                        ),
                                )
                                .into_any_element(),
                            CameraStripMode::Collapsed => h_flex()
                                .id("call-camera-strip")
                                .flex_shrink_0()
                                .items_center()
                                .justify_end()
                                .child(
                                    h_flex()
                                        .id("call-camera-strip-toggle")
                                        .h(px(26.))
                                        .px_2p5()
                                        .gap_1p5()
                                        .items_center()
                                        .rounded_full()
                                        .bg(surface_rgba(calls_surface.card_bg))
                                        .border_1()
                                        .border_color(border_subtle)
                                        .cursor_pointer()
                                        .hover(move |s| s.bg(strip_hover_bg))
                                        .tooltip(move |window, cx| {
                                            gpui_kit::component::tooltip::Tooltip::new(expand_label)
                                                .build(window, cx)
                                        })
                                        .on_click(cx.listener(|this, _, _, cx| {
                                            this.camera_strip_collapsed = false;
                                            cx.notify();
                                        }))
                                        .child(Self::shell_text(
                                            meta,
                                            self.hub
                                                .call_strip_participants_label(vm.remote_tiles.len()),
                                        ))
                                        .child(
                                            svg()
                                                .path(surface::LucideIcon::ChevronDown.asset_path())
                                                .size(px(14.))
                                                .text_color(icon_secondary),
                                        ),
                                )
                                .into_any_element(),
                        };
                        stage = stage.child(if has_shared_screen {
                            div()
                                .flex_shrink_0()
                                .px_4()
                                .pt_3()
                                .pb_2()
                                .child(strip_el)
                                .into_any_element()
                        } else {
                            strip_el
                        });
                    }
                    MediaStageSection::LargeSharedScreen => {
                        if let Some(ref share) = vm.shared_screen {
                            let screen_image = self.call_pictures.live(&share.video_key, now);
                            let heading = if share.is_local {
                                share.sharer_name.clone()
                            } else {
                                format!(
                                    "{}: {}",
                                    self.hub.calls_shared_screen_heading(),
                                    share.sharer_name
                                )
                            };
                            let stop_label = self.hub.calls_stop_share_label();
                            let stop_account_id = share_pill_stop_id.clone();
                            stage = stage.child(
                                div()
                                    .id("call-shared-screen-stage")
                                    .relative()
                                    .flex_1()
                                    .min_h(px(220.))
                                    .overflow_hidden()
                                    .bg(surface_rgba(calls_surface.stage_bg))
                                    .when_some(screen_image, |box_el, image| {
                                        box_el.child(
                                            img(ImageSource::Render(image))
                                                .size_full()
                                                .object_fit(ObjectFit::Contain),
                                        )
                                    })
                                    .child(
                                        h_flex()
                                            .id("call-share-live-pill")
                                            .occlude()
                                            .absolute()
                                            .top_3()
                                            .left_3()
                                            .items_center()
                                            .gap_2()
                                            .px_2p5()
                                            .py_1()
                                            .rounded_full()
                                            .bg(surface_rgba(calls_surface.floating_dock_bg))
                                            .border_1()
                                            .border_color(surface_rgba(
                                                calls_surface.border_default,
                                            ))
                                            .child(
                                                div()
                                                    .id("call-share-live-pill-dot")
                                                    .size(px(7.))
                                                    .flex_none()
                                                    .rounded_full()
                                                    .bg(share_live_dot),
                                            )
                                            .child(Self::shell_text(meta, heading))
                                            .when(share.is_local, |pill| {
                                                pill.child(
                                                    div()
                                                        .id("call-share-pill-stop")
                                                        .flex()
                                                        .items_center()
                                                        .justify_center()
                                                        .size(px(20.))
                                                        .rounded_full()
                                                        .cursor_pointer()
                                                        .hover(move |s| s.bg(button_hover_bg))
                                                        .tooltip(move |window, cx| {
                                                            gpui_kit::component::tooltip::Tooltip::new(
                                                                stop_label,
                                                            )
                                                            .build(window, cx)
                                                        })
                                                        .on_click(cx.listener(
                                                            move |this, _, _, cx| {
                                                                this.apply_call_dock_action(
                                                                    &stop_account_id,
                                                                    CallDockAction::ToggleScreenShare,
                                                                    cx,
                                                                );
                                                            },
                                                        ))
                                                        .child(
                                                            svg()
                                                                .path(
                                                                    surface::LucideIcon::Close
                                                                        .asset_path(),
                                                                )
                                                                .size(px(12.))
                                                                .text_color(icon_primary),
                                                        ),
                                                )
                                            }),
                                    ),
                            );
                        }
                    }
                    MediaStageSection::CameraTileGrid => {
                        stage = stage.child(
                            h_flex()
                                .id("call-tile-grid")
                                .flex_1()
                                .flex_wrap()
                                .gap_3()
                                .children(vm.remote_tiles.iter().map(|tile| {
                                    let tile_image = self.call_pictures.live(&tile.video_key, now);
                                    let has_live_video = tile_image.is_some();
                                    let monogram = call_participant_monogram(&tile.display_name);
                                    div()
                                        .relative()
                                        .flex_1()
                                        .min_w(px(240.))
                                        .min_h(px(160.))
                                        .rounded_lg()
                                        .overflow_hidden()
                                        .bg(surface_rgba(calls_surface.tile_bg))
                                        .border_1()
                                        .border_color(border_subtle)
                                        .child(if let Some(image) = tile_image {
                                            img(ImageSource::Render(image))
                                                .size_full()
                                                .object_fit(ObjectFit::Cover)
                                                .into_any_element()
                                        } else {
                                            div()
                                                .size_full()
                                                .flex()
                                                .items_center()
                                                .justify_center()
                                                .child(
                                                    div()
                                                        .size(px(64.))
                                                        .rounded_full()
                                                        .bg(avatar_bg)
                                                        .border_1()
                                                        .border_color(avatar_border)
                                                        .flex()
                                                        .items_center()
                                                        .justify_center()
                                                        .text_size(px(22.))
                                                        .font_weight(FontWeight::SEMIBOLD)
                                                        .text_color(icon_primary)
                                                        .child(monogram),
                                                )
                                                .into_any_element()
                                        })
                                        .child(
                                            h_flex()
                                                .absolute()
                                                .left_2()
                                                .bottom_2()
                                                .items_center()
                                                .gap_1p5()
                                                .px_2p5()
                                                .py_1()
                                                .rounded_full()
                                                .bg(surface_rgba(calls_surface.overlay_chip_bg))
                                                .border_1()
                                                .border_color(border_subtle)
                                                .child(
                                                    div()
                                                        .size(px(6.))
                                                        .flex_none()
                                                        .rounded_full()
                                                        .bg(if has_live_video {
                                                            live_status_dot
                                                        } else {
                                                            off_status_dot
                                                        }),
                                                )
                                                .child(Self::shell_text(
                                                    meta,
                                                    tile.display_name.clone(),
                                                )),
                                        )
                                })),
                        );
                    }
                    MediaStageSection::EmptyHint => {
                        stage = stage
                            .child(Self::shell_text(body, self.hub.calls_tiles_heading()))
                            .child(Self::shell_text(meta, self.hub.calls_hub_media_hint()));
                    }
                }
            }

            if let Some(pip) = vm.self_view_pip {
                let pip_image = self.call_pictures.live(&pip.video_key, now);
                stage = stage.child(
                    div()
                        .absolute()
                        .right_4()
                        .bottom_4()
                        .w(px(192.))
                        .h(px(108.))
                        .rounded_lg()
                        .overflow_hidden()
                        .border_1()
                        .border_color(surface_rgba(calls_surface.active_border))
                        .bg(surface_rgba(calls_surface.tile_bg))
                        .when_some(pip_image, |box_el, image| {
                            box_el.child(
                                img(ImageSource::Render(image))
                                    .size_full()
                                    .object_fit(ObjectFit::Cover),
                            )
                        })
                        .child(
                            div()
                                .absolute()
                                .left_2()
                                .bottom_2()
                                .px_2()
                                .py_0p5()
                                .rounded_sm()
                                .bg(surface_rgba(calls_surface.overlay_chip_bg))
                                .child(Self::shell_text(meta, pip.label)),
                        ),
                );
            }
        }

        stage.child(
            div()
                .id("call-floating-control-dock-anchor")
                .absolute()
                .bottom_4()
                .left_0()
                .right_0()
                .flex()
                .flex_col()
                .items_center()
                .gap_2()
                .when_some(audio_popover_menu, |col, menu| col.child(menu))
                .when_some(picker_menu, |col, menu| col.child(menu))
                .when_some(share_picker_menu, |col, menu| col.child(menu))
                .child(floating_dock),
        )
    }

    fn render_cockpit_widget_panel(
        &mut self,
        panel: CockpitWidgetPanel,
        cx: &mut Context<Self>,
    ) -> impl IntoElement {
        let card = surface_rgba(surface::page_shell(surface::ShellPage::Calls).card);
        let body_face = self.shell_face(surface::ShellPage::Calls, surface::ShellStep::Body);
        let meta_face = self.shell_face(surface::ShellPage::Calls, surface::ShellStep::Meta);
        let widget = panel.widget;
        let slot = panel.slot;
        let tag = widget_element_tag(widget);
        let slot_tag = slot_element_tag(slot);
        let widget_icon = surface::call_cockpit_widget_icon(widget);

        let body_el = match widget {
            CompanionWidget::Chat => self
                .render_cockpit_chat_body(meta_face, cx)
                .into_any_element(),
            CompanionWidget::Mails => self
                .render_cockpit_mails_body(body_face, meta_face, cx)
                .into_any_element(),
            CompanionWidget::Kalender => self
                .render_cockpit_kalender_body(body_face, meta_face, cx)
                .into_any_element(),
        };

        let calls_surface = surface::calls_obsidian_surface();
        let recessed_bg = surface_rgba(surface::ObsidianElevation::Input.color());
        let border_subtle = surface_rgba(calls_surface.border_subtle);
        let champagne = surface_rgba(surface::ObsidianAccent::Champagne.color());
        let champagne_tint = surface_rgba(surface::ObsidianAccent::Tint.color());
        let champagne_border = surface_rgba(surface::ObsidianAccent::Border.color());
        let icon_primary = surface_rgba(surface::ObsidianText::Primary.color());
        let icon_secondary = surface_rgba(surface::ObsidianText::Secondary.color());
        let icon_muted = surface_rgba(surface::ObsidianText::Muted.color());
        let hover_bg = surface_rgba(surface::ObsidianElevation::SubtleHover.color());
        let close_tooltip = panel.collapse_label;
        let header_group: SharedString = format!("cockpit-head-group-{tag}").into();

        v_flex()
            .id(format!("cockpit-slot-{slot_tag}"))
            .flex_1()
            .min_h_0()
            .min_w_0()
            .p_3()
            .gap_2()
            .rounded_lg()
            .bg(card)
            .border_1()
            .border_color(surface_rgba(calls_surface.border_default))
            .drag_over::<DraggedCockpitWidget>(move |style, _, _, _| {
                style
                    .border_2()
                    .border_color(surface_rgba(calls_surface.active_border))
            })
            .on_drop(
                cx.listener(move |this, dragged: &DraggedCockpitWidget, _, cx| {
                    dispatch_cockpit_widget_header_action(
                        &mut this.hub,
                        dragged.widget,
                        CockpitWidgetHeaderAction::MoveToSlot(slot),
                    );
                    cx.notify();
                }),
            )
            .child(
                h_flex()
                    .id(format!("cockpit-head-{tag}"))
                    .group(header_group.clone())
                    .items_center()
                    .justify_between()
                    .gap_2()
                    .pb_2()
                    .border_b_1()
                    .border_color(border_subtle)
                    .cursor_grab()
                    .on_drag(DraggedCockpitWidget { widget }, move |dragged, _, _, cx| {
                        let label = match dragged.widget {
                            CompanionWidget::Chat => "Chat",
                            CompanionWidget::Mails => "Mails",
                            CompanionWidget::Kalender => "Kalender",
                        };
                        cx.new(|_| DraggedCockpitPreview {
                            label: label.into(),
                        })
                    })
                    .child(
                        h_flex()
                            .items_center()
                            .gap_1p5()
                            .min_w_0()
                            .child(
                                div()
                                    .flex()
                                    .flex_none()
                                    .items_center()
                                    .justify_center()
                                    .opacity(0.0)
                                    .group_hover(header_group, |s| s.opacity(0.85))
                                    .child(
                                        svg()
                                            .path(surface::LucideIcon::GripVertical.asset_path())
                                            .size(px(13.))
                                            .text_color(icon_muted),
                                    ),
                            )
                            .child(
                                svg()
                                    .path(widget_icon.asset_path())
                                    .size(px(14.))
                                    .flex_none()
                                    .text_color(icon_secondary),
                            )
                            .child(
                                div()
                                    .text_size(px(12.5))
                                    .font_weight(FontWeight::SEMIBOLD)
                                    .text_color(icon_primary)
                                    .truncate()
                                    .child(panel.title),
                            ),
                    )
                    .child(
                        h_flex()
                            .items_center()
                            .flex_none()
                            .gap_1()
                            .child(
                                h_flex()
                                    .id(format!("cockpit-slot-segment-{tag}"))
                                    .items_center()
                                    .gap(px(2.))
                                    .p(px(2.))
                                    .rounded(px(6.))
                                    .bg(recessed_bg)
                                    .border_1()
                                    .border_color(border_subtle)
                                    .children(panel.slot_buttons.into_iter().map(|btn| {
                                        let target_slot = btn.slot;
                                        let active = btn.active;
                                        let tooltip_label = btn.label;
                                        let slot_icon = surface::call_cockpit_slot_icon(target_slot);
                                        div()
                                            .id(SharedString::from(format!(
                                                "cockpit-move-{}-{}",
                                                tag,
                                                slot_element_tag(target_slot)
                                            )))
                                            .flex()
                                            .items_center()
                                            .justify_center()
                                            .size(px(20.))
                                            .rounded(px(4.))
                                            .cursor_pointer()
                                            .border_1()
                                            .when(active, |el| {
                                                el.bg(champagne_tint)
                                                    .border_color(champagne_border)
                                            })
                                            .when(!active, |el| {
                                                el.border_color(gpui::transparent_black())
                                                    .hover(move |s| s.bg(hover_bg))
                                            })
                                            .tooltip(move |window, cx| {
                                                gpui_kit::component::tooltip::Tooltip::new(
                                                    tooltip_label,
                                                )
                                                .build(window, cx)
                                            })
                                            .on_click(cx.listener(move |this, _, _, cx| {
                                                dispatch_cockpit_widget_header_action(
                                                    &mut this.hub,
                                                    widget,
                                                    CockpitWidgetHeaderAction::MoveToSlot(
                                                        target_slot,
                                                    ),
                                                );
                                                cx.notify();
                                            }))
                                            .child(
                                                svg()
                                                    .path(slot_icon.asset_path())
                                                    .size(px(13.))
                                                    .text_color(if active {
                                                        champagne
                                                    } else {
                                                        icon_muted
                                                    }),
                                            )
                                    })),
                            )
                            .child(
                                div()
                                    .id(SharedString::from(format!("cockpit-collapse-{tag}")))
                                    .flex()
                                    .items_center()
                                    .justify_center()
                                    .size(px(22.))
                                    .rounded(px(5.))
                                    .cursor_pointer()
                                    .hover(move |s| s.bg(hover_bg))
                                    .tooltip(move |window, cx| {
                                        gpui_kit::component::tooltip::Tooltip::new(close_tooltip)
                                            .build(window, cx)
                                    })
                                    .on_click(cx.listener(move |this, _, _, cx| {
                                        dispatch_cockpit_widget_header_action(
                                            &mut this.hub,
                                            widget,
                                            CockpitWidgetHeaderAction::Close,
                                        );
                                        cx.notify();
                                    }))
                                    .child(
                                        svg()
                                            .path(surface::LucideIcon::Close.asset_path())
                                            .size(px(13.))
                                            .text_color(icon_secondary),
                                    ),
                            ),
                    ),
            )
            .child(
                div()
                    .id(format!("cockpit-body-{tag}"))
                    .flex_1()
                    .min_h_0()
                    .min_w_0()
                    .child(body_el),
            )
    }

    fn render_cockpit_chat_body(
        &mut self,
        meta: surface::TypeFace,
        cx: &mut Context<Self>,
    ) -> impl IntoElement {
        let conv_id = self
            .hub
            .active_call_conversation_id()
            .map(ToOwned::to_owned);
        let lines = self.hub.call_chat_lines();
        let typing = conv_id
            .as_deref()
            .and_then(|id| self.hub.open_typing_hints(id).ok())
            .unwrap_or_default();
        let error = surface::status(surface::StatusRole::Error);
        let companion_scroll = surface::content_pane_scroll_ownership(
            surface::ContentPaneScrollRegion::CallsCompanion,
        );
        let border_subtle = surface_rgba(surface::ObsidianBorder::Subtle.color());
        let border_default = surface_rgba(surface::ObsidianBorder::Default.color());
        let muted_text = surface_rgba(surface::ObsidianText::Muted.color());
        let input_bg = surface_rgba(surface::ObsidianElevation::Input.color());
        let champagne = surface_rgba(surface::ObsidianAccent::Champagne.color());
        let champagne_hover = surface_rgba(surface::ObsidianAccent::ChampagneHover.color());
        let on_champagne = surface_rgba(surface::ObsidianAccent::OnChampagne.color());
        let send_tooltip = self.hub.chats_send_label();

        v_flex()
            .flex_1()
            .min_h_0()
            .gap_2()
            .children(self.hub.shown_status_error().map(|err| {
                div()
                    .text_xs()
                    .text_color(surface_rgba(error.color))
                    .child(self.hub.settings_shown_message(err))
            }))
            .when(!typing.is_empty(), |col| {
                col.child(Self::shell_text(
                    meta,
                    match self.hub.interface_language() {
                        InterfaceLanguage::German => format!("{} tippt…", typing[0].display_name),
                        InterfaceLanguage::English => {
                            format!("{} is typing…", typing[0].display_name)
                        }
                    },
                ))
            })
            .child(
                v_flex()
                    .id("cockpit-chat-lines")
                    .flex_1()
                    .min_h_0()
                    .gap_1()
                    .when(surface::vertical_scrollbar_owned(companion_scroll), |col| {
                        col.overflow_y_scroll()
                    })
                    .children(lines.into_iter().map(|line| {
                        if is_call_chat_system_event(&line) {
                            return h_flex()
                                .items_center()
                                .gap_2()
                                .py_1()
                                .child(div().flex_1().h(px(1.)).bg(border_subtle))
                                .child(
                                    div()
                                        .text_size(px(11.))
                                        .text_color(muted_text)
                                        .child(line.body),
                                )
                                .child(div().flex_1().h(px(1.)).bg(border_subtle))
                                .into_any_element();
                        }

                        let side = if line.from_self {
                            surface::MessageSide::Own
                        } else {
                            surface::MessageSide::Other
                        };
                        let row_paint = surface::pro_stream_message(side);
                        let body = if line.deleted {
                            format!("(gelöscht) {}", line.body)
                        } else if line.edited {
                            format!("{} (bearbeitet)", line.body)
                        } else {
                            line.body
                        };

                        div()
                            .px_2()
                            .py_1()
                            .rounded_sm()
                            .text_sm()
                            .when_some(row_paint.background, |el, bg| el.bg(surface_rgba(bg)))
                            .when_some(row_paint.accent_bar_color, |el, bar| {
                                el.border_l(px(f32::from(row_paint.accent_bar_width_px)))
                                    .border_color(surface_rgba(bar))
                            })
                            .text_color(if line.deleted {
                                muted_text
                            } else {
                                surface_rgba(row_paint.body_color)
                            })
                            .when(line.deleted, |el| el.italic())
                            .child(body)
                            .into_any_element()
                    })),
            )
            .child(if let Some(conv_id) = conv_id {
                h_flex()
                    .id("cockpit-chat-composer")
                    .items_center()
                    .gap_1p5()
                    .px_2()
                    .py_1()
                    .rounded_md()
                    .bg(input_bg)
                    .border_1()
                    .border_color(border_default)
                    .child(
                        div()
                            .flex_1()
                            .min_w_0()
                            .child(Textarea::new(&self.call_chat_draft).appearance(false)),
                    )
                    .child(
                        div()
                            .id("cockpit-chat-send")
                            .flex()
                            .flex_none()
                            .items_center()
                            .justify_center()
                            .size(px(26.))
                            .rounded(px(6.))
                            .bg(champagne)
                            .cursor_pointer()
                            .hover(move |s| s.bg(champagne_hover))
                            .tooltip(move |window, cx| {
                                gpui_kit::component::tooltip::Tooltip::new(send_tooltip)
                                    .build(window, cx)
                            })
                            .on_click(cx.listener(move |this, _, window, cx| {
                                let Some(text) = composer_text_on_enter(
                                    false,
                                    &this.call_chat_draft.read(cx).value(),
                                ) else {
                                    return;
                                };
                                if this.hub.send_call_chat_text(&text).is_ok() {
                                    this.call_chat_draft.update(cx, |input, cx| {
                                        input.set_value("", window, cx);
                                    });
                                }
                                let _ = this.hub.set_open_typing(&conv_id, false);
                                cx.notify();
                            }))
                            .child(
                                svg()
                                    .path(surface::LucideIcon::Send.asset_path())
                                    .size(px(13.))
                                    .text_color(on_champagne),
                            ),
                    )
                    .into_any_element()
            } else {
                Self::shell_text(
                    meta,
                    match self.hub.interface_language() {
                        InterfaceLanguage::German => "Keine Chat-Conversation für diesen Call.",
                        InterfaceLanguage::English => "No chat Conversation for this Call.",
                    },
                )
            })
    }

    fn render_cockpit_participant_chips(
        &self,
        prefix: &'static str,
        meta: surface::TypeFace,
        chips: &[CockpitParticipantChip],
        cx: &mut Context<Self>,
    ) -> impl IntoElement {
        h_flex()
            .flex_wrap()
            .items_center()
            .gap_1()
            .child(Self::shell_text(meta, "Participant:"))
            .children(chips.iter().enumerate().map(|(idx, chip)| {
                let participant_id = chip.id.clone();
                Self::pill_button(
                    format!("{prefix}-{idx}"),
                    chip.display_name.clone(),
                    chip.selected,
                    move |this, _, cx| {
                        this.hub.select_cockpit_participant(&participant_id);
                        cx.notify();
                    },
                    cx,
                )
            }))
    }

    fn render_cockpit_mails_body(
        &self,
        body: surface::TypeFace,
        meta: surface::TypeFace,
        cx: &mut Context<Self>,
    ) -> impl IntoElement {
        let vm = self.hub.call_cockpit_mails(Local::now().timestamp());
        let attachments_label = self.hub.call_cockpit_attachments_label();
        let companion_scroll = surface::content_pane_scroll_ownership(
            surface::ContentPaneScrollRegion::CallsCompanion,
        );
        let calls_surface = surface::calls_obsidian_surface();
        let show_switcher = vm.participant_chips.len() > 1;
        let muted_text = surface_rgba(surface::ObsidianText::Muted.color());
        let badge_bg = surface_rgba(surface::ObsidianElevation::Elevated.color());
        let border_subtle = surface_rgba(calls_surface.border_subtle);
        let border_default = surface_rgba(calls_surface.border_default);

        v_flex()
            .id("cockpit-mails-body")
            .flex_1()
            .min_h_0()
            .gap_2()
            .when(surface::vertical_scrollbar_owned(companion_scroll), |col| {
                col.overflow_y_scroll()
            })
            .when(show_switcher, |col| {
                col.child(self.render_cockpit_participant_chips(
                    "cockpit-mails-participant",
                    meta,
                    &vm.participant_chips,
                    cx,
                ))
            })
            .when_some(vm.email.as_deref(), |col, email| {
                let label = if show_switcher {
                    match vm.active_participant.as_ref() {
                        Some(participant) => format!("{} ({email})", participant.display_name),
                        None => email.to_string(),
                    }
                } else {
                    email.to_string()
                };
                col.child(Self::shell_text(meta, label))
            })
            .when_some(vm.missing_identity_notice, |col, notice| {
                col.child(
                    v_flex()
                        .id("cockpit-mails-empty-identity")
                        .flex_1()
                        .items_center()
                        .justify_center()
                        .gap_2()
                        .p_4()
                        .rounded_md()
                        .bg(surface_rgba(calls_surface.side_panel_bg))
                        .border_1()
                        .border_color(border_subtle)
                        .child(
                            div()
                                .size(px(36.))
                                .rounded_full()
                                .bg(badge_bg)
                                .border_1()
                                .border_color(border_default)
                                .flex()
                                .items_center()
                                .justify_center()
                                .child(
                                    svg()
                                        .path(surface::LucideIcon::Mail.asset_path())
                                        .size(px(16.))
                                        .text_color(muted_text),
                                ),
                        )
                        .child(
                            div()
                                .text_xs()
                                .text_color(muted_text)
                                .text_center()
                                .child(notice),
                        ),
                )
            })
            .when_some(vm.empty_notice, |col, notice| {
                col.child(Self::shell_text(meta, notice))
            })
            .children(vm.items.into_iter().map(|item| {
                let message_id = item.message.id.clone();
                let ctx_tag = match item.message.context {
                    ContextKind::Work => "Work",
                    ContextKind::Personal => "Personal",
                };
                let attachment_line = if item.attachments.is_empty() {
                    None
                } else {
                    Some(
                        item.attachments
                            .iter()
                            .map(|a| {
                                format!("{} ({} B · {})", a.name, a.size_bytes, a.content_type)
                            })
                            .collect::<Vec<_>>()
                            .join(", "),
                    )
                };
                v_flex()
                    .id(SharedString::from(format!("cockpit-mail-{message_id}")))
                    .p_2()
                    .gap_1()
                    .rounded_md()
                    .bg(surface_rgba(calls_surface.side_panel_bg))
                    .border_1()
                    .border_color(surface_rgba(if item.expanded {
                        calls_surface.active_border
                    } else {
                        calls_surface.border_subtle
                    }))
                    .cursor_pointer()
                    .on_click(cx.listener(move |this, _, _, cx| {
                        this.hub.toggle_cockpit_mail_open(&message_id);
                        cx.notify();
                    }))
                    .child(
                        h_flex()
                            .items_center()
                            .justify_between()
                            .gap_2()
                            .child(Self::shell_text(body, item.display_subject))
                            .child(Self::shell_text(meta, ctx_tag)),
                    )
                    .child(Self::shell_text(meta, item.message.snippet))
                    .when(item.expanded, |row| {
                        row.when_some(item.body, |row, text| {
                            row.child(
                                div()
                                    .pt_1()
                                    .text_xs()
                                    .text_color(surface_rgba(
                                        surface::ObsidianText::Primary.color(),
                                    ))
                                    .child(text),
                            )
                        })
                        .when_some(attachment_line, |row, line| {
                            row.child(Self::shell_text(
                                meta,
                                format!("{attachments_label}: {line}"),
                            ))
                        })
                    })
            }))
    }

    fn render_cockpit_kalender_body(
        &self,
        body: surface::TypeFace,
        meta: surface::TypeFace,
        cx: &mut Context<Self>,
    ) -> impl IntoElement {
        let now = Local::now();
        let vm = self.hub.call_cockpit_kalender(now);
        let create_label = self.hub.call_cockpit_create_event_with_person_label();
        let pick_label = self.hub.call_cockpit_pick_slot_label();
        let free_heading = self.hub.call_cockpit_free_slots_heading();
        let companion_scroll = surface::content_pane_scroll_ownership(
            surface::ContentPaneScrollRegion::CallsCompanion,
        );
        let calls_surface = surface::calls_obsidian_surface();
        let show_switcher = vm.participant_chips.len() > 1;
        let champagne = surface_rgba(surface::ObsidianAccent::Champagne.color());
        let champagne_tint = surface_rgba(surface::ObsidianAccent::Tint.color());
        let champagne_border = surface_rgba(surface::ObsidianAccent::Border.color());
        let primary_text = surface_rgba(surface::ObsidianText::Primary.color());
        let muted_text = surface_rgba(surface::ObsidianText::Muted.color());
        let elevated_bg = surface_rgba(surface::ObsidianElevation::Elevated.color());
        let hover_bg = surface_rgba(surface::ObsidianElevation::Hover.color());
        let border_subtle = surface_rgba(calls_surface.border_subtle);

        v_flex()
            .id("cockpit-kalender-body")
            .flex_1()
            .min_h_0()
            .gap_2()
            .when(surface::vertical_scrollbar_owned(companion_scroll), |col| {
                col.overflow_y_scroll()
            })
            .when(show_switcher, |col| {
                col.child(self.render_cockpit_participant_chips(
                    "cockpit-kalender-participant",
                    meta,
                    &vm.participant_chips,
                    cx,
                ))
            })
            .child(
                h_flex()
                    .items_center()
                    .justify_between()
                    .gap_2()
                    .when(show_switcher, |row| {
                        row.child(Self::shell_text(
                            meta,
                            vm.active_participant
                                .as_ref()
                                .map(|p| p.display_name.clone())
                                .unwrap_or_default(),
                        ))
                    })
                    .child(
                        h_flex()
                            .id("cockpit-kalender-create")
                            .items_center()
                            .gap_1p5()
                            .px_2p5()
                            .py_1()
                            .rounded_md()
                            .bg(champagne_tint)
                            .border_1()
                            .border_color(champagne_border)
                            .cursor_pointer()
                            .hover(move |s| s.bg(hover_bg))
                            .on_click(cx.listener(|this, _, window, cx| {
                                if this
                                    .hub
                                    .schedule_event_with_cockpit_participant(None, Local::now())
                                    .is_ok()
                                    && let Some(prefill) = this.hub.take_event_editor_prefill()
                                {
                                    this.open_prefilled_event_editor(prefill, window, cx);
                                }
                                cx.notify();
                            }))
                            .child(
                                svg()
                                    .path(surface::LucideIcon::CalendarPlus.asset_path())
                                    .size(px(13.))
                                    .flex_none()
                                    .text_color(champagne),
                            )
                            .child(
                                div()
                                    .text_xs()
                                    .font_weight(FontWeight::MEDIUM)
                                    .text_color(primary_text)
                                    .child(create_label),
                            ),
                    ),
            )
            .when(vm.shared_events.is_empty(), |col| {
                col.child(Self::shell_text(
                    meta,
                    self.hub.call_cockpit_no_shared_events_label(),
                ))
            })
            .children(vm.shared_events.into_iter().map(|ev| {
                let start = DateTime::from_timestamp(ev.start_epoch_secs, 0)
                    .map(|dt| {
                        dt.with_timezone(&Local)
                            .format("%Y-%m-%d %H:%M")
                            .to_string()
                    })
                    .unwrap_or_default();
                v_flex()
                    .p_2()
                    .gap_0p5()
                    .rounded_md()
                    .bg(surface_rgba(calls_surface.side_panel_bg))
                    .border_1()
                    .border_color(border_subtle)
                    .child(Self::shell_text(body, ev.title))
                    .child(
                        div()
                            .font_family(calls_surface.timer_font_family)
                            .child(Self::shell_text(meta, start)),
                    )
            }))
            .child(Self::shell_text(meta, free_heading))
            .children(vm.free_slots.into_iter().enumerate().map(|(idx, slot)| {
                let label = slot.label.clone();
                h_flex()
                    .items_center()
                    .justify_between()
                    .gap_2()
                    .px_2()
                    .py_1p5()
                    .rounded_md()
                    .bg(surface_rgba(calls_surface.side_panel_bg))
                    .border_1()
                    .border_color(border_subtle)
                    .child(
                        h_flex()
                            .items_center()
                            .gap_1p5()
                            .min_w_0()
                            .child(
                                svg()
                                    .path(surface::LucideIcon::Clock.asset_path())
                                    .size(px(13.))
                                    .flex_none()
                                    .text_color(muted_text),
                            )
                            .child(
                                div()
                                    .font_family(calls_surface.timer_font_family)
                                    .truncate()
                                    .child(Self::shell_text(meta, label)),
                            ),
                    )
                    .child(
                        div()
                            .id(SharedString::from(format!("cockpit-pick-slot-{idx}")))
                            .flex()
                            .flex_none()
                            .items_center()
                            .justify_center()
                            .size(px(24.))
                            .rounded(px(5.))
                            .bg(elevated_bg)
                            .border_1()
                            .border_color(border_subtle)
                            .cursor_pointer()
                            .hover(move |s| s.bg(champagne_tint).border_color(champagne_border))
                            .tooltip(move |window, cx| {
                                gpui_kit::component::tooltip::Tooltip::new(pick_label)
                                    .build(window, cx)
                            })
                            .on_click(cx.listener(move |this, _, window, cx| {
                                if this
                                    .hub
                                    .schedule_event_with_cockpit_participant(
                                        Some(slot.clone()),
                                        Local::now(),
                                    )
                                    .is_ok()
                                    && let Some(prefill) = this.hub.take_event_editor_prefill()
                                {
                                    this.open_prefilled_event_editor(prefill, window, cx);
                                }
                                cx.notify();
                            }))
                            .child(
                                svg()
                                    .path(surface::LucideIcon::CalendarPlus.asset_path())
                                    .size(px(13.))
                                    .text_color(champagne),
                            ),
                    )
            }))
    }
}

#[cfg(test)]
mod tests {
    use super::{MediaStageSection, media_stage_sections};
    use crate::controller;
    use xbabel_core::{AccountId, VideoKey};

    #[test]
    fn media_stage_places_compact_camera_strip_above_shared_screen() {
        let tile = controller::CallRemoteTile {
            participant_id: "8:orgid:ada".into(),
            display_name: "Ada Lovelace".into(),
            video_key: VideoKey::Participant("8:orgid:ada".into()),
            has_video: true,
        };
        let sharing_vm = controller::CallStageViewModel {
            account_id: AccountId("teams-org".into()),
            layout: controller::CallStageLayout::CameraStripAboveShare,
            remote_tiles: vec![tile.clone()],
            shared_screen: Some(controller::CallSharedScreenStage {
                video_key: VideoKey::Screen,
                sharer_name: "Ada Lovelace".into(),
                is_local: false,
            }),
            self_view_pip: None,
        };
        assert_eq!(
            media_stage_sections(&sharing_vm),
            vec![
                MediaStageSection::CompactCameraStrip,
                MediaStageSection::LargeSharedScreen,
            ]
        );

        let idle_vm = controller::CallStageViewModel {
            account_id: AccountId("teams-org".into()),
            layout: controller::CallStageLayout::TileGrid,
            remote_tiles: vec![tile],
            shared_screen: None,
            self_view_pip: None,
        };
        assert_eq!(
            media_stage_sections(&idle_vm),
            vec![MediaStageSection::CameraTileGrid]
        );
    }

    #[test]
    fn call_health_status_role_maps_network_level_and_audio_button_caption_tracks_mode() {
        use super::{audio_button_caption, call_health_status_role};
        use crate::surface::StatusRole;
        use xbabel_core::{NetworkLevel, NoiseSuppression};

        assert_eq!(call_health_status_role(NetworkLevel::Good), None);
        assert_eq!(
            call_health_status_role(NetworkLevel::Poor),
            Some(StatusRole::Warning)
        );
        assert_eq!(
            call_health_status_role(NetworkLevel::Bad),
            Some(StatusRole::Error)
        );

        let popover = |selected: NoiseSuppression| controller::CallAudioPopoverState {
            button_label: "Audio",
            noise_heading: "Rauschunterdrückung",
            noise_options: [
                controller::CallNoiseOption {
                    mode: NoiseSuppression::Auto,
                    label: "Auto (DeepFilterNet3)",
                    selected: selected == NoiseSuppression::Auto,
                },
                controller::CallNoiseOption {
                    mode: NoiseSuppression::Low,
                    label: "Low (WebRTC NS)",
                    selected: selected == NoiseSuppression::Low,
                },
                controller::CallNoiseOption {
                    mode: NoiseSuppression::Off,
                    label: "Off (Musikmodus)",
                    selected: selected == NoiseSuppression::Off,
                },
            ],
            microphone_heading: "Mikrofon",
            inputs: Vec::new(),
            speaker_heading: "Lautsprecher",
            outputs: Vec::new(),
            refresh_label: "Geräte aktualisieren",
        };
        assert_eq!(
            audio_button_caption(&popover(NoiseSuppression::Auto)),
            "Audio · Auto"
        );
        assert_eq!(
            audio_button_caption(&popover(NoiseSuppression::Low)),
            "Audio · Low"
        );
        assert_eq!(
            audio_button_caption(&popover(NoiseSuppression::Off)),
            "Audio · Off"
        );
    }

    #[test]
    fn call_dock_button_icons_reflect_mute_camera_and_share_states() {
        use super::call_dock_button_icons;
        use crate::surface::LucideIcon;

        let unmuted_cam_on_idle = call_dock_button_icons(false, true, false);
        assert_eq!(unmuted_cam_on_idle.mic, LucideIcon::Mic);
        assert!(!unmuted_cam_on_idle.mic_muted_tint);
        assert_eq!(unmuted_cam_on_idle.audio_chevron, LucideIcon::ChevronUp);
        assert_eq!(unmuted_cam_on_idle.camera, LucideIcon::Video);
        assert_eq!(unmuted_cam_on_idle.camera_chevron, LucideIcon::ChevronUp);
        assert_eq!(unmuted_cam_on_idle.share, LucideIcon::MonitorUp);
        assert!(!unmuted_cam_on_idle.share_live_dot);
        assert_eq!(unmuted_cam_on_idle.hangup, LucideIcon::PhoneOff);

        let muted_cam_off_sharing = call_dock_button_icons(true, false, true);
        assert_eq!(muted_cam_off_sharing.mic, LucideIcon::MicOff);
        assert!(muted_cam_off_sharing.mic_muted_tint);
        assert_eq!(muted_cam_off_sharing.camera, LucideIcon::VideoOff);
        assert!(muted_cam_off_sharing.share_live_dot);
    }

    fn active_org_call_hub() -> (controller::HubController, AccountId) {
        use std::cell::RefCell;
        use std::rc::Rc;
        use xbabel_core::{
            ContextKind, ConversationKind, ConversationSummary, ProviderKind, SharePicker,
        };
        use xbabel_store::{AccountConfig, HubConfig, SqliteHubStore};
        use xbabel_teams::org_call::{FakeOrgCallTransport, TeamsOrgLibraryCall};
        use xbabel_teams::org_chat::TeamsOrgLibraryChat;

        let org = AccountId("teams-org".into());
        let config = HubConfig {
            accounts: vec![AccountConfig {
                id: org.clone(),
                display_name: "Arbeit".into(),
                provider: ProviderKind::TeamsOrg,
                context: ContextKind::Work,
            }],
            ..HubConfig::default()
        };
        let store = SqliteHubStore::open_in_memory().expect("store");
        let mut hub = controller::HubController::boot(config, Box::new(store)).expect("boot");
        hub.attach_org_library_chat(TeamsOrgLibraryChat::connected(
            org.clone(),
            vec![ConversationSummary {
                id: "19:ada_me@unq.gbl.spaces".into(),
                account_id: org.clone(),
                context: ContextKind::Work,
                kind: ConversationKind::Direct,
                title: "Ada".into(),
                unread_count: 0,
                latest_line: "hi".into(),
                latest_from_self: false,
                presence: None,
                direct_participant_email: None,
                direct_participant_id: None,
            }],
        ));
        let log = Rc::new(RefCell::new(Vec::new()));
        hub.attach_org_library_call(
            TeamsOrgLibraryCall::connected(org.clone(), FakeOrgCallTransport::recording(log))
                .with_share_picker(SharePicker::Portal),
        );
        hub.refresh_live_inbox();
        hub.place_call("19:ada_me@unq.gbl.spaces").expect("call");
        (hub, org)
    }

    #[test]
    fn call_dock_toggle_mute_flips_hub_call_mute_state() {
        use super::{CallDockAction, CallDockPopoverState, dispatch_call_dock_action};

        let (mut hub, org) = active_org_call_hub();
        let mut popovers = CallDockPopoverState::default();
        assert!(!hub.is_call_muted());

        dispatch_call_dock_action(&mut hub, &org, &mut popovers, CallDockAction::ToggleMute);
        assert!(hub.is_call_muted());

        dispatch_call_dock_action(&mut hub, &org, &mut popovers, CallDockAction::ToggleMute);
        assert!(!hub.is_call_muted());
    }

    #[test]
    fn call_dock_audio_popover_opens_audio_menu_and_closes_sibling_popovers() {
        use super::{CallDockAction, CallDockPopoverState, dispatch_call_dock_action};

        let (mut hub, org) = active_org_call_hub();
        let mut popovers = CallDockPopoverState {
            audio_open: false,
            camera_open: true,
            share_open: true,
            people_open: true,
        };

        dispatch_call_dock_action(
            &mut hub,
            &org,
            &mut popovers,
            CallDockAction::ToggleAudioPopover,
        );
        assert!(popovers.audio_open);
        assert!(!popovers.camera_open);
        assert!(!popovers.share_open);
        assert!(!popovers.people_open);
        assert!(!hub.call_audio_popover_state().noise_options.is_empty());

        dispatch_call_dock_action(
            &mut hub,
            &org,
            &mut popovers,
            CallDockAction::ToggleAudioPopover,
        );
        assert!(!popovers.audio_open);
    }

    #[test]
    fn call_dock_camera_toggle_updates_hub_camera_state() {
        use super::{CallDockAction, CallDockPopoverState, dispatch_call_dock_action};

        let (mut hub, org) = active_org_call_hub();
        let mut popovers = CallDockPopoverState::default();
        assert!(!hub.active_call_camera());

        let sync =
            dispatch_call_dock_action(&mut hub, &org, &mut popovers, CallDockAction::ToggleCamera);
        assert!(sync);
        assert!(hub.active_call_camera());

        let sync =
            dispatch_call_dock_action(&mut hub, &org, &mut popovers, CallDockAction::ToggleCamera);
        assert!(sync);
        assert!(!hub.active_call_camera());
    }

    #[test]
    fn call_dock_camera_picker_opens_and_closes_sibling_popovers() {
        use super::{CallDockAction, CallDockPopoverState, dispatch_call_dock_action};

        let (mut hub, org) = active_org_call_hub();
        let mut popovers = CallDockPopoverState {
            audio_open: true,
            camera_open: false,
            share_open: true,
            people_open: true,
        };

        dispatch_call_dock_action(
            &mut hub,
            &org,
            &mut popovers,
            CallDockAction::ToggleCameraPicker,
        );
        assert!(popovers.camera_open);
        assert!(!popovers.audio_open);
        assert!(!popovers.share_open);
        assert!(!popovers.people_open);
        assert!(!hub.call_camera_picker_options().is_empty());

        dispatch_call_dock_action(
            &mut hub,
            &org,
            &mut popovers,
            CallDockAction::ToggleCameraPicker,
        );
        assert!(!popovers.camera_open);
    }

    #[test]
    fn call_dock_screen_share_toggles_picker_when_idle_and_stops_when_sharing() {
        use super::{CallDockAction, CallDockPopoverState, dispatch_call_dock_action};
        use xbabel_core::ShareKind;

        let (mut hub, org) = active_org_call_hub();
        let mut popovers = CallDockPopoverState {
            audio_open: true,
            camera_open: true,
            share_open: false,
            people_open: true,
        };

        let sync = dispatch_call_dock_action(
            &mut hub,
            &org,
            &mut popovers,
            CallDockAction::ToggleScreenShare,
        );
        assert!(!sync);
        assert!(popovers.share_open);
        assert!(!popovers.audio_open);
        assert!(!popovers.camera_open);
        assert!(!popovers.people_open);

        hub.start_portal_screen_share(&org, ShareKind::Screen)
            .expect("start portal share");
        assert!(hub.call_share_toolbar_state().sharing);

        let sync = dispatch_call_dock_action(
            &mut hub,
            &org,
            &mut popovers,
            CallDockAction::ToggleScreenShare,
        );
        assert!(sync);
        assert!(!popovers.share_open);
        assert!(!hub.call_share_toolbar_state().sharing);
    }

    #[test]
    fn call_dock_hangup_ends_active_call_and_closes_popovers() {
        use super::{CallDockAction, CallDockPopoverState, dispatch_call_dock_action};

        let (mut hub, org) = active_org_call_hub();
        let mut popovers = CallDockPopoverState {
            audio_open: true,
            camera_open: true,
            share_open: true,
            people_open: true,
        };
        assert!(hub.call_banner().is_some());

        let sync = dispatch_call_dock_action(&mut hub, &org, &mut popovers, CallDockAction::HangUp);
        assert!(sync);
        assert!(!popovers.audio_open);
        assert!(!popovers.camera_open);
        assert!(!popovers.share_open);
        assert!(!popovers.people_open);
        assert!(hub.call_banner().is_none());
    }

    #[test]
    fn call_participant_monogram_extracts_initials_with_fallback() {
        use super::call_participant_monogram;

        assert_eq!(call_participant_monogram("Jo Example"), "JM");
        assert_eq!(call_participant_monogram("  Ada   Lovelace Byron "), "AL");
        assert_eq!(call_participant_monogram("Ada"), "AD");
        assert_eq!(call_participant_monogram("a"), "A");
        assert_eq!(call_participant_monogram("   "), "?");
        assert_eq!(call_participant_monogram(""), "?");
    }

    #[test]
    fn camera_strip_mode_selects_video_tiles_compact_chips_or_collapsed() {
        use super::{CameraStripMode, camera_strip_mode};

        assert_eq!(camera_strip_mode(true, false), CameraStripMode::VideoTiles);
        assert_eq!(
            camera_strip_mode(false, false),
            CameraStripMode::CompactChips
        );
        assert_eq!(camera_strip_mode(true, true), CameraStripMode::Collapsed);
        assert_eq!(camera_strip_mode(false, true), CameraStripMode::Collapsed);
    }

    #[test]
    fn cockpit_widget_header_slot_icon_and_close_actions_move_swap_and_close_widgets() {
        use super::{CockpitWidgetHeaderAction, dispatch_cockpit_widget_header_action};
        use xbabel_core::{CockpitSlot, CompanionWidget};

        let (mut hub, _org) = active_org_call_hub();
        dispatch_cockpit_widget_header_action(
            &mut hub,
            CompanionWidget::Chat,
            CockpitWidgetHeaderAction::MoveToSlot(CockpitSlot::RightTop),
        );
        let swapped = hub.call_cockpit_view();
        assert_eq!(
            swapped.right_top.as_ref().map(|p| p.widget),
            Some(CompanionWidget::Chat)
        );
        assert_eq!(
            swapped.bottom.as_ref().map(|p| p.widget),
            Some(CompanionWidget::Mails)
        );

        dispatch_cockpit_widget_header_action(
            &mut hub,
            CompanionWidget::Chat,
            CockpitWidgetHeaderAction::Close,
        );
        let closed = hub.call_cockpit_view();
        assert!(closed.right_top.is_none());
    }

    #[test]
    fn call_chat_system_event_classifier_detects_lifecycle_lines_only() {
        use super::is_call_chat_system_event;
        use xbabel_core::ChatLine;

        for body in [
            "Besprechung gestartet",
            "Besprechung beendet (5 Min. 12 Sek.)",
            "Anruf gestartet",
            "Anruf beendet",
            "Meeting started",
            "Meeting ended (10m)",
            "Call started",
            "Call ended",
        ] {
            assert!(
                is_call_chat_system_event(&ChatLine::plain("sys", body)),
                "expected system event for `{body}`"
            );
        }

        assert!(!is_call_chat_system_event(&ChatLine::plain(
            "msg",
            "Kannst du meinen Bildschirm sehen?"
        )));
        let mut deleted = ChatLine::plain("del", "Besprechung gestartet");
        deleted.deleted = true;
        assert!(!is_call_chat_system_event(&deleted));
    }
}
