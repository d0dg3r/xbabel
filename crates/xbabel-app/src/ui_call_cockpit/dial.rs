use super::*;

/// Hand a pasted meeting link to the **Hub**. Returns the error line to show, if any.
pub(crate) fn submit_meeting_link(
    hub: &mut HubController,
    text: &str,
    now_epoch_secs: i64,
) -> Option<String> {
    hub.join_meeting_link(text, now_epoch_secs)
        .err()
        .map(|err| hub.settings_shown_message(&err.to_string()))
}

impl XbabelHubView {
    /// The meeting-link field: Enter joins the pasted link.
    pub(crate) fn new_meeting_link_input(
        hub: &HubController,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> (Entity<InputState>, Subscription) {
        let input =
            cx.new(|cx| InputState::new(window, cx).placeholder(hub.meeting_link_placeholder()));
        let sub = cx.subscribe_in(
            &input,
            window,
            |this: &mut Self, input, event: &InputEvent, window, cx| {
                if let InputEvent::PressEnter { .. } = event {
                    this.join_pasted_meeting_link(input, window, cx);
                }
            },
        );
        (input, sub)
    }

    /// Join what the meeting-link field holds; a started join empties the field.
    pub(crate) fn join_pasted_meeting_link(
        &mut self,
        input: &Entity<InputState>,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let text = input.read(cx).value().to_string();
        self.stage_status = submit_meeting_link(&mut self.hub, &text, Utc::now().timestamp());
        if self.stage_status.is_none() {
            input.update(cx, |input, cx| input.set_value("", window, cx));
        }
        cx.notify();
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
                super::cockpit_workspace_row()
                    .child(
                        v_flex()
                            .flex_1()
                            .min_w_0()
                            .min_h_0()
                            .gap_2()
                            .child(self.render_call_media_stage(&account_id, &paints, cx))
                            .when_some(view.bottom, |col, panel| {
                                col.child(
                                    div()
                                        .h(px(260.))
                                        .min_h_0()
                                        .flex()
                                        .flex_col()
                                        .child(self.render_cockpit_widget_panel(panel, cx)),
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
                                                    .child(
                                                        self.render_cockpit_widget_panel(panel, cx),
                                                    ),
                                            )
                                        })
                                        .when_some(view.right_bottom, |col, panel| {
                                            col.child(
                                                div()
                                                    .when(fills, |slot| slot.flex_1())
                                                    .min_h_0()
                                                    .flex()
                                                    .flex_col()
                                                    .child(
                                                        self.render_cockpit_widget_panel(panel, cx),
                                                    ),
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

    pub(super) fn apply_call_dock_action(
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
}
