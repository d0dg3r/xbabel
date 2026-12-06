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
                                        self.render_cockpit_widget_panel(panel, &paints, cx),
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
                                                        panel, &paints, cx,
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
                                                        panel, &paints, cx,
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

    fn render_call_media_stage(
        &self,
        account_id: &AccountId,
        paints: &[surface::ShellActionPaint],
        cx: &mut Context<Self>,
    ) -> impl IntoElement {
        let now = std::time::Instant::now();
        let stage_vm = self.hub.call_stage_view_model();
        let toggle_cam_id = account_id.clone();
        let picker_id = account_id.clone();
        let select_cam_id = account_id.clone();
        let share_toggle_id = account_id.clone();
        let share_portal_screen_id = account_id.clone();
        let share_portal_window_id = account_id.clone();
        let share_source_account_id = account_id.clone();
        let audio_menu_id = account_id.clone();
        let audio_noise_id = account_id.clone();
        let audio_input_id = account_id.clone();
        let audio_output_id = account_id.clone();
        let audio_refresh_id = account_id.clone();
        let body = self.shell_face(surface::ShellPage::Calls, surface::ShellStep::Body);
        let meta = self.shell_face(surface::ShellPage::Calls, surface::ShellStep::Meta);
        let camera_toggle_label = self.hub.call_camera_toggle_label();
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
        let controls = h_flex()
            .items_center()
            .justify_center()
            .gap_2()
            .p_2()
            .rounded_md()
            .bg(surface_rgba(calls_surface.floating_dock_bg))
            .border_1()
            .border_color(surface_rgba(calls_surface.border_default))
            .child(Self::shell_action(
                "call-audio-popover-toggle",
                audio_btn_label,
                surface::ShellAction::Refresh,
                paints,
                move |this, _, cx| {
                    this.audio_popover_open = !this.audio_popover_open;
                    if this.audio_popover_open {
                        this.camera_picker_open = false;
                        this.share_picker_open = false;
                        this.call_people_popover_open = false;
                        let _ = this.hub.open_call_audio_menu(&audio_menu_id);
                    }
                    cx.notify();
                },
                cx,
            ))
            .child(Self::shell_action(
                "call-camera-toggle",
                camera_toggle_label,
                surface::ShellAction::PlaceCall,
                paints,
                move |this, _, cx| {
                    let _ = this.hub.toggle_camera(&toggle_cam_id);
                    this.sync_call_pictures(cx);
                    cx.notify();
                },
                cx,
            ))
            .child(Self::shell_action(
                "call-camera-picker",
                selected_camera_label,
                surface::ShellAction::Refresh,
                paints,
                move |this, _, cx| {
                    this.camera_picker_open = !this.camera_picker_open;
                    if this.camera_picker_open {
                        this.share_picker_open = false;
                        this.audio_popover_open = false;
                        this.call_people_popover_open = false;
                        let _ = this.hub.refresh_call_cameras(&picker_id);
                    }
                    cx.notify();
                },
                cx,
            ))
            .child(Self::shell_action(
                "call-share-toggle",
                share_toggle_label,
                if is_sharing {
                    surface::ShellAction::Hangup
                } else {
                    surface::ShellAction::PlaceCall
                },
                paints,
                move |this, _, cx| {
                    if is_sharing {
                        let _ = this.hub.stop_screen_share(&share_toggle_id);
                        this.share_picker_open = false;
                        this.sync_call_pictures(cx);
                    } else {
                        this.share_picker_open = !this.share_picker_open;
                        if this.share_picker_open {
                            this.camera_picker_open = false;
                            this.audio_popover_open = false;
                            this.call_people_popover_open = false;
                            let _ = this.hub.refresh_call_share_sources(&share_toggle_id);
                        }
                    }
                    cx.notify();
                },
                cx,
            ));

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

        let mut stage = v_flex()
            .id("call-media-stage")
            .relative()
            .flex_1()
            .min_h_0()
            .min_w_0()
            .p_4()
            .gap_3()
            .rounded_lg()
            .bg(surface_rgba(calls_surface.stage_bg))
            .border_1()
            .border_color(surface_rgba(calls_surface.border_default));

        if let Some(vm) = stage_vm {
            for section in media_stage_sections(&vm) {
                match section {
                    MediaStageSection::CompactCameraStrip => {
                        stage = stage.child(
                            h_flex()
                                .id("call-camera-strip")
                                .h(px(108.))
                                .flex_shrink_0()
                                .gap_2()
                                .children(vm.remote_tiles.iter().map(|tile| {
                                    let tile_image = self.call_pictures.live(&tile.video_key, now);
                                    div()
                                        .relative()
                                        .w(px(176.))
                                        .h(px(96.))
                                        .rounded_md()
                                        .overflow_hidden()
                                        .bg(surface_rgba(calls_surface.tile_bg))
                                        .border_1()
                                        .border_color(surface_rgba(calls_surface.border_subtle))
                                        .when_some(tile_image, |box_el, image| {
                                            box_el.child(
                                                img(ImageSource::Render(image))
                                                    .size_full()
                                                    .object_fit(ObjectFit::Cover),
                                            )
                                        })
                                        .child(
                                            div()
                                                .absolute()
                                                .left_1()
                                                .bottom_1()
                                                .px_1p5()
                                                .py_0p5()
                                                .rounded_sm()
                                                .bg(surface_rgba(calls_surface.overlay_chip_bg))
                                                .child(Self::shell_text(
                                                    meta,
                                                    tile.display_name.clone(),
                                                )),
                                        )
                                })),
                        );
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
                            stage = stage.child(
                                v_flex()
                                    .id("call-shared-screen-stage")
                                    .flex_1()
                                    .min_h(px(220.))
                                    .rounded_md()
                                    .overflow_hidden()
                                    .bg(surface_rgba(calls_surface.stage_bg))
                                    .border_1()
                                    .border_color(surface_rgba(calls_surface.border_default))
                                    .child(
                                        div().px_2().py_1().child(Self::shell_text(meta, heading)),
                                    )
                                    .when_some(screen_image, |box_el, image| {
                                        box_el.child(
                                            img(ImageSource::Render(image))
                                                .size_full()
                                                .object_fit(ObjectFit::Contain),
                                        )
                                    }),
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
                                    div()
                                        .relative()
                                        .flex_1()
                                        .min_w(px(240.))
                                        .min_h(px(160.))
                                        .rounded_lg()
                                        .overflow_hidden()
                                        .bg(surface_rgba(calls_surface.tile_bg))
                                        .border_1()
                                        .border_color(surface_rgba(calls_surface.border_subtle))
                                        .when_some(tile_image, |box_el, image| {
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
                                                .py_1()
                                                .rounded_sm()
                                                .bg(surface_rgba(calls_surface.overlay_chip_bg))
                                                .child(Self::shell_text(
                                                    body,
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

        v_flex()
            .flex_1()
            .min_h_0()
            .min_w_0()
            .gap_2()
            .child(stage)
            .when_some(audio_popover_menu, |col, menu| col.child(menu))
            .when_some(picker_menu, |col, menu| col.child(menu))
            .when_some(share_picker_menu, |col, menu| col.child(menu))
            .child(controls)
    }

    fn render_cockpit_widget_panel(
        &mut self,
        panel: CockpitWidgetPanel,
        paints: &[surface::ShellActionPaint],
        cx: &mut Context<Self>,
    ) -> impl IntoElement {
        let card = surface_rgba(surface::page_shell(surface::ShellPage::Calls).card);
        let body_face = self.shell_face(surface::ShellPage::Calls, surface::ShellStep::Body);
        let meta_face = self.shell_face(surface::ShellPage::Calls, surface::ShellStep::Meta);
        let widget = panel.widget;
        let slot = panel.slot;
        let tag = widget_element_tag(widget);
        let slot_tag = slot_element_tag(slot);

        let body_el = match widget {
            CompanionWidget::Chat => self
                .render_cockpit_chat_body(meta_face, paints, cx)
                .into_any_element(),
            CompanionWidget::Mails => self
                .render_cockpit_mails_body(body_face, meta_face, cx)
                .into_any_element(),
            CompanionWidget::Kalender => self
                .render_cockpit_kalender_body(body_face, meta_face, cx)
                .into_any_element(),
        };

        let calls_surface = surface::calls_obsidian_surface();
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
                    let _ = this.hub.move_cockpit_widget(dragged.widget, slot);
                    cx.notify();
                }),
            )
            .child(
                h_flex()
                    .id(format!("cockpit-head-{tag}"))
                    .items_center()
                    .justify_between()
                    .gap_2()
                    .pb_2()
                    .border_b_1()
                    .border_color(surface_rgba(calls_surface.border_subtle))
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
                    .child(Self::shell_text(body_face, format!("⋮⋮ {}", panel.title)))
                    .child(
                        h_flex()
                            .items_center()
                            .gap_1()
                            .children(panel.slot_buttons.into_iter().map(|btn| {
                                let target_slot = btn.slot;
                                Self::pill_button(
                                    format!(
                                        "cockpit-move-{}-{}",
                                        tag,
                                        slot_element_tag(target_slot)
                                    ),
                                    btn.label,
                                    btn.active,
                                    move |this, _, cx| {
                                        let _ = this.hub.move_cockpit_widget(widget, target_slot);
                                        cx.notify();
                                    },
                                    cx,
                                )
                            }))
                            .child(Self::pill_button(
                                format!("cockpit-collapse-{tag}"),
                                panel.collapse_label,
                                false,
                                move |this, _, cx| {
                                    let _ = this.hub.set_cockpit_widget_open(widget, false);
                                    cx.notify();
                                },
                                cx,
                            )),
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
        paints: &[surface::ShellActionPaint],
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
        let transcript = surface::conversation_transcript();
        let companion_scroll = surface::content_pane_scroll_ownership(
            surface::ContentPaneScrollRegion::CallsCompanion,
        );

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
                        let body = if line.deleted {
                            format!("(gelöscht) {}", line.body)
                        } else if line.edited {
                            format!("{} (bearbeitet)", line.body)
                        } else {
                            line.body
                        };
                        let mut row = if transcript.stacked_lines {
                            div().text_sm()
                        } else {
                            div()
                        };
                        row = row
                            .when_some(transcript.line_background, |el, bg| el.bg(surface_rgba(bg)))
                            .text_color(surface_rgba(surface::ObsidianText::Primary.color()))
                            .child(body);
                        row
                    })),
            )
            .child(if let Some(conv_id) = conv_id {
                h_flex()
                    .items_center()
                    .gap_2()
                    .child(
                        div()
                            .flex_1()
                            .min_w_0()
                            .child(Textarea::new(&self.call_chat_draft).appearance(false)),
                    )
                    .child(Self::shell_action(
                        "cockpit-chat-send",
                        self.hub.chats_send_label(),
                        surface::ShellAction::Send,
                        paints,
                        move |this, window, cx| {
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
                        },
                        cx,
                    ))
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
        let warning = surface::status(surface::StatusRole::Warning);
        let attachments_label = self.hub.call_cockpit_attachments_label();
        let companion_scroll = surface::content_pane_scroll_ownership(
            surface::ContentPaneScrollRegion::CallsCompanion,
        );

        v_flex()
            .id("cockpit-mails-body")
            .flex_1()
            .min_h_0()
            .gap_2()
            .when(surface::vertical_scrollbar_owned(companion_scroll), |col| {
                col.overflow_y_scroll()
            })
            .when(!vm.participant_chips.is_empty(), |col| {
                col.child(self.render_cockpit_participant_chips(
                    "cockpit-mails-participant",
                    meta,
                    &vm.participant_chips,
                    cx,
                ))
            })
            .when_some(vm.active_participant.as_ref(), |col, participant| {
                let label = match vm.email.as_deref() {
                    Some(email) => format!("Person · {} ({email})", participant.display_name),
                    None => format!("Person · {}", participant.display_name),
                };
                col.child(Self::shell_text(meta, label))
            })
            .when_some(vm.missing_identity_notice, |col, notice| {
                col.child(
                    div()
                        .p_2()
                        .rounded_md()
                        .text_xs()
                        .text_color(surface_rgba(warning.color))
                        .when_some(warning.button_background, |el, bg| el.bg(surface_rgba(bg)))
                        .child(notice),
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
                let calls_surface = surface::calls_obsidian_surface();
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

        v_flex()
            .id("cockpit-kalender-body")
            .flex_1()
            .min_h_0()
            .gap_2()
            .when(surface::vertical_scrollbar_owned(companion_scroll), |col| {
                col.overflow_y_scroll()
            })
            .when(!vm.participant_chips.is_empty(), |col| {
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
                    .child(Self::shell_text(
                        meta,
                        vm.active_participant
                            .as_ref()
                            .map(|p| p.display_name.clone())
                            .unwrap_or_default(),
                    ))
                    .child(Self::pill_button(
                        "cockpit-kalender-create",
                        create_label,
                        false,
                        |this, window, cx| {
                            if this
                                .hub
                                .schedule_event_with_cockpit_participant(None, Local::now())
                                .is_ok()
                                && let Some(prefill) = this.hub.take_event_editor_prefill()
                            {
                                this.open_prefilled_event_editor(prefill, window, cx);
                            }
                            cx.notify();
                        },
                        cx,
                    )),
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
                let calls_surface = surface::calls_obsidian_surface();
                v_flex()
                    .p_2()
                    .gap_0p5()
                    .rounded_md()
                    .bg(surface_rgba(calls_surface.side_panel_bg))
                    .border_1()
                    .border_color(surface_rgba(calls_surface.border_subtle))
                    .child(Self::shell_text(body, ev.title))
                    .child(
                        div()
                            .font_family(calls_surface.timer_font_family)
                            .child(Self::shell_text(meta, start)),
                    )
            }))
            .child(Self::shell_text(meta, free_heading))
            .children(vm.free_slots.into_iter().enumerate().map(|(idx, slot)| {
                let calls_surface = surface::calls_obsidian_surface();
                let label = slot.label.clone();
                h_flex()
                    .items_center()
                    .justify_between()
                    .gap_2()
                    .p_2()
                    .rounded_md()
                    .bg(surface_rgba(calls_surface.side_panel_bg))
                    .border_1()
                    .border_color(surface_rgba(calls_surface.border_subtle))
                    .child(Self::shell_text(meta, label))
                    .child(Self::pill_button(
                        format!("cockpit-pick-slot-{idx}"),
                        pick_label,
                        false,
                        move |this, window, cx| {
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
                        },
                        cx,
                    ))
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
}
