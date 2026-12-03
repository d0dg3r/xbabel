use super::*;
use controller::{CockpitWidgetPanel, CockpitWidgetPill};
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
        div()
            .px_3()
            .py_1()
            .rounded_md()
            .bg(rgb(PANEL_BG))
            .border_1()
            .border_color(rgb(GOLD))
            .text_xs()
            .text_color(rgb(TEXT_MAIN))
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

impl XbabelHubView {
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
            .child(self.render_cockpit_toolbar(&view.pills, view.reset_label, cx))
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
                                    div()
                                        .h(px(260.))
                                        .min_h_0()
                                        .flex()
                                        .flex_col()
                                        .child(self.render_cockpit_widget_panel(
                                            panel, &paints, cx,
                                        )),
                                )
                            }),
                    )
                    .when(view.geometry.has_right_column, |row| {
                        row.child(
                            v_flex()
                                .w(px(330.))
                                .min_h_0()
                                .gap_2()
                                .when_some(view.right_top, |col, panel| {
                                    col.child(self.render_cockpit_widget_panel(panel, &paints, cx))
                                })
                                .when_some(view.right_bottom, |col, panel| {
                                    col.child(self.render_cockpit_widget_panel(panel, &paints, cx))
                                }),
                        )
                    }),
            )
    }

    fn render_cockpit_toolbar(
        &self,
        pills: &[CockpitWidgetPill; 3],
        reset_label: &'static str,
        cx: &mut Context<Self>,
    ) -> impl IntoElement {
        h_flex()
            .id("call-cockpit-toolbar")
            .items_center()
            .gap_2()
            .p_2()
            .rounded_md()
            .bg(rgb(RAIL_BG))
            .border_1()
            .border_color(rgb(BORDER_HEX))
            .children(pills.iter().map(|pill| {
                let widget = pill.widget;
                Self::pill_button(
                    format!("cockpit-pill-{}", widget_element_tag(widget)),
                    pill.label.clone(),
                    pill.open,
                    move |this, _, cx| {
                        let _ = this.hub.toggle_cockpit_widget(widget);
                        cx.notify();
                    },
                    cx,
                )
            }))
            .child(Self::pill_button(
                "cockpit-reset",
                reset_label,
                false,
                |this, _, cx| {
                    let _ = this.hub.reset_cockpit_layout();
                    cx.notify();
                },
                cx,
            ))
    }

    fn render_call_media_stage(
        &self,
        account_id: &AccountId,
        paints: &[surface::ShellActionPaint],
        cx: &mut Context<Self>,
    ) -> impl IntoElement {
        let now = std::time::Instant::now();
        let stage_vm = self.hub.call_stage_view_model();
        let name = self.hub.account_display_name(account_id);
        let toggle_cam_id = account_id.clone();
        let picker_id = account_id.clone();
        let select_cam_id = account_id.clone();
        let share_toggle_id = account_id.clone();
        let share_portal_screen_id = account_id.clone();
        let share_portal_window_id = account_id.clone();
        let share_source_account_id = account_id.clone();
        let card = surface_rgba(surface::page_shell(surface::ShellPage::Calls).card);
        let body = Self::shell_face(surface::ShellPage::Calls, surface::ShellStep::Body);
        let meta = Self::shell_face(surface::ShellPage::Calls, surface::ShellStep::Meta);
        let camera_toggle_label = self.hub.call_camera_toggle_label();
        let camera_options = self.hub.call_camera_picker_options();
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

        let controls = h_flex()
            .items_center()
            .justify_between()
            .gap_2()
            .p_2()
            .rounded_md()
            .bg(rgb(PANEL_BG))
            .border_1()
            .border_color(rgb(BORDER_HEX))
            .child(Self::shell_text(
                body,
                self.hub.calls_session_window_label(&name),
            ))
            .child(
                h_flex()
                    .items_center()
                    .gap_2()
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
                                    let _ = this.hub.refresh_call_share_sources(&share_toggle_id);
                                }
                            }
                            cx.notify();
                        },
                        cx,
                    )),
            );

        let picker_menu = self.camera_picker_open.then(|| {
            v_flex()
                .gap_1()
                .p_2()
                .rounded_md()
                .bg(rgb(PANEL_BG))
                .border_1()
                .border_color(rgb(BORDER_HEX))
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
                        .when(opt.selected, |row| row.bg(rgb(BORDER_HEX)))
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
                .bg(rgb(PANEL_BG))
                .border_1()
                .border_color(rgb(BORDER_HEX));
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
                                    let _ =
                                        this.hub.start_screen_share_source(&account, source.clone());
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
            .bg(card)
            .border_1()
            .border_color(rgb(BORDER_HEX));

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
                                        .bg(rgb(PANEL_BG))
                                        .border_1()
                                        .border_color(rgb(BORDER_HEX))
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
                                                .bg(rgba(0x091024CC))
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
                                    .bg(rgb(BG_NAVY))
                                    .border_1()
                                    .border_color(rgb(BORDER_HEX))
                                    .child(div().px_2().py_1().child(Self::shell_text(meta, heading)))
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
                                        .bg(rgb(PANEL_BG))
                                        .border_1()
                                        .border_color(rgb(BORDER_HEX))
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
                                                .bg(rgba(0x091024CC))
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
                        .border_color(rgb(GOLD))
                        .bg(rgb(PANEL_BG))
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
                                .bg(rgba(0x091024CC))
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
            .child(controls)
            .when_some(picker_menu, |col, menu| col.child(menu))
            .when_some(share_picker_menu, |col, menu| col.child(menu))
            .child(stage)
    }

    fn render_cockpit_widget_panel(
        &mut self,
        panel: CockpitWidgetPanel,
        paints: &[surface::ShellActionPaint],
        cx: &mut Context<Self>,
    ) -> impl IntoElement {
        let card = surface_rgba(surface::page_shell(surface::ShellPage::Calls).card);
        let body_face = Self::shell_face(surface::ShellPage::Calls, surface::ShellStep::Body);
        let meta_face = Self::shell_face(surface::ShellPage::Calls, surface::ShellStep::Meta);
        let widget = panel.widget;
        let slot = panel.slot;
        let tag = widget_element_tag(widget);
        let slot_tag = slot_element_tag(slot);

        let body_el = match widget {
            CompanionWidget::Chat => self
                .render_cockpit_chat_body(meta_face, paints, cx)
                .into_any_element(),
            CompanionWidget::Mails => div()
                .flex_1()
                .min_h_0()
                .child(Self::shell_text(
                    meta_face,
                    match self.hub.interface_language() {
                        InterfaceLanguage::German => {
                            "Person-verknüpfte Mails werden hier angezeigt."
                        }
                        InterfaceLanguage::English => "Person-linked Mails appear here.",
                    },
                ))
                .into_any_element(),
            CompanionWidget::Kalender => div()
                .flex_1()
                .min_h_0()
                .child(Self::shell_text(
                    meta_face,
                    match self.hub.interface_language() {
                        InterfaceLanguage::German => {
                            "Gemeinsame Termine und freie Slots werden hier angezeigt."
                        }
                        InterfaceLanguage::English => {
                            "Shared events and free slots appear here."
                        }
                    },
                ))
                .into_any_element(),
        };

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
            .border_color(rgb(BORDER_HEX))
            .drag_over::<DraggedCockpitWidget>(|style, _, _, _| {
                style.border_2().border_color(rgb(GOLD))
            })
            .on_drop(cx.listener(move |this, dragged: &DraggedCockpitWidget, _, cx| {
                let _ = this.hub.move_cockpit_widget(dragged.widget, slot);
                cx.notify();
            }))
            .child(
                h_flex()
                    .id(format!("cockpit-head-{tag}"))
                    .items_center()
                    .justify_between()
                    .gap_2()
                    .pb_2()
                    .border_b_1()
                    .border_color(rgb(BORDER_HEX))
                    .cursor_grab()
                    .on_drag(
                        DraggedCockpitWidget { widget },
                        move |dragged, _, _, cx| {
                            let label = match dragged.widget {
                                CompanionWidget::Chat => "Chat",
                                CompanionWidget::Mails => "Mails",
                                CompanionWidget::Kalender => "Kalender",
                            };
                            cx.new(|_| DraggedCockpitPreview {
                                label: label.into(),
                            })
                        },
                    )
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
            .child(body_el)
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

        v_flex()
            .flex_1()
            .min_h_0()
            .gap_2()
            .children(self.hub.chat_error().map(|err| {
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
                    .overflow_y_scroll()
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
                            .when_some(transcript.line_background, |el, bg| {
                                el.bg(surface_rgba(bg))
                            })
                            .text_color(rgb(TEXT_MAIN))
                            .child(body);
                        row
                    })),
            )
            .child(if let Some(conv_id) = conv_id {
                h_flex()
                    .items_center()
                    .gap_2()
                    .child(div().flex_1().min_w_0().child(Input::new(&self.call_chat_draft)))
                    .child(Self::shell_action(
                        "cockpit-chat-send",
                        self.hub.chats_send_label(),
                        surface::ShellAction::Send,
                        paints,
                        move |this, window, cx| {
                            let text = this.call_chat_draft.read(cx).value().trim().to_string();
                            if text.is_empty() {
                                return;
                            }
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
}
