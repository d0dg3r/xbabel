use super::dock_menus::DockStack;
use super::tile_marks::{mic_off_icon, origin_badge, reaction_badge, remote_tile_frame};
use super::*;

/// A dock button the organizer turned off looks unavailable. It still says why on a click.
fn dock_toggle_look(button: Spoken, turned_off: bool, hover_bg: Rgba) -> Spoken {
    if turned_off {
        button.opacity(0.4).cursor_not_allowed()
    } else {
        button.cursor_pointer().hover(move |s| s.bg(hover_bg))
    }
}

impl XbabelHubView {
    pub(super) fn render_call_media_stage(
        &self,
        account_id: &AccountId,
        paints: &[surface::ShellActionPaint],
        height: StageHeight,
        cx: &mut Context<Self>,
    ) -> impl IntoElement {
        let now = std::time::Instant::now();
        let stage_vm = self.hub.call_stage_view_model();
        let drawn_tiles = &self.cockpit_ui.drawn_tiles;
        drawn_tiles.start_frame();
        let mute_id = account_id.clone();
        let toggle_cam_id = account_id.clone();
        let picker_id = account_id.clone();
        let share_toggle_id = account_id.clone();
        let share_pill_stop_id = account_id.clone();
        let audio_menu_id = account_id.clone();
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
        let turned_off = self.hub.active_call_turned_off();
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
                            .spoken("call-dock-mute-toggle", Role::Button, mute_label)
                            .aria_toggled((!is_muted && !turned_off.microphone).into())
                            .flex()
                            .items_center()
                            .justify_center()
                            .h(px(32.))
                            .pl_2p5()
                            .pr_2()
                            .rounded_l_full()
                            .map(|el| dock_toggle_look(el, turned_off.microphone, button_hover_bg))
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
                            .spoken(
                                "call-audio-popover-toggle",
                                Role::Button,
                                audio_btn_label.clone(),
                            )
                            .aria_expanded(self.audio_popover_open)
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
                            .spoken("call-camera-toggle", Role::Button, camera_toggle_label)
                            .aria_toggled((camera_on && !turned_off.camera).into())
                            .flex()
                            .items_center()
                            .justify_center()
                            .h(px(32.))
                            .pl_2p5()
                            .pr_2()
                            .rounded_l_full()
                            .map(|el| dock_toggle_look(el, turned_off.camera, button_hover_bg))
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
                            .spoken(
                                "call-camera-picker",
                                Role::Button,
                                selected_camera_label.clone(),
                            )
                            .aria_expanded(self.camera_picker_open)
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
                    .spoken(
                        "call-share-toggle",
                        Role::Button,
                        share_toggle_label.clone(),
                    )
                    .aria_toggled(is_sharing.into())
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
            .children(self.render_call_hold_button(account_id, cx))
            .children(self.render_call_timer_button(cx))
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
                    .spoken("call-dock-hangup", Role::Button, hangup_label)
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

        let audio_popover_menu = self
            .audio_popover_open
            .then(|| self.render_call_audio_menu(account_id, paints, cx));
        let picker_menu = self
            .camera_picker_open
            .then(|| self.render_call_camera_menu(account_id, cx));
        let share_picker_menu = (self.share_picker_open && !is_sharing)
            .then(|| self.render_call_share_menu(account_id, cx));

        let has_shared_screen = stage_vm
            .as_ref()
            .is_some_and(|vm| vm.shared_screen.is_some());
        let mut stage = v_flex()
            .id("call-media-stage")
            .relative()
            .map(|s| match height {
                StageHeight::Fill => s.flex_1(),
                // A compact stage keeps room below the strip for the floating control dock.
                StageHeight::Strip => s.flex_none().pb(px(STAGE_DOCK_ROOM_PX)),
                // As tall as its content, the shared frame; shrinks when the cockpit is short.
                StageHeight::SharedFrame => s.flex_initial(),
            })
            .min_h_0()
            .min_w_0()
            .when(!has_shared_screen, |s| s.p_4().gap_3())
            .rounded_lg()
            .bg(surface_rgba(calls_surface.stage_bg))
            .border_1()
            .border_color(surface_rgba(calls_surface.border_default));
        if let Some(lobby_bar) = self.render_call_lobby_bar(paints, cx) {
            stage = stage.child(lobby_bar);
        }
        if let Some(held_bar) = self.render_held_call_bar(paints, cx) {
            stage = stage.child(held_bar);
        }
        if let Some(timer_bar) = self.render_call_timer_bar(paints, cx) {
            stage = stage.child(timer_bar);
        }
        if let Some(room_bar) = self.render_room_sound_bar(paints, cx) {
            stage = stage.child(room_bar);
        }
        if let Some(alone_bar) = self.render_call_alone_bar(paints, cx) {
            stage = stage.child(alone_bar);
        }
        if let Some(notice_bar) = self.render_call_notice_bar(paints, cx) {
            stage = stage.child(notice_bar);
        }
        if let Some(question_bar) = self.render_call_share_question_bar(paints, cx) {
            stage = stage.child(question_bar);
        }

        let avatar_bg = surface_rgba(surface::ObsidianElevation::Elevated.color());
        let avatar_border = surface_rgba(calls_surface.border_default);
        let live_status_dot = surface_rgba(surface::PresenceStatusRole::Online.color());
        let speaker_border = surface_rgba(calls_surface.active_border);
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
                        let strip_mode = camera_strip_mode(
                            any_remote_video_live,
                            self.cockpit_ui.camera_strip_collapsed,
                        );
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
                                        let monogram = crate::surface::monogram(&tile.display_name);
                                        let frame = remote_tile_frame(tile);
                                        div()
                                            .spoken(
                                                SharedString::from(format!(
                                                    "call-tile-{}",
                                                    tile.participant_id
                                                )),
                                                Role::Group,
                                                self.hub.call_tile_spoken(tile),
                                            )
                                            .relative()
                                            .w(px(176.))
                                            .h(px(96.))
                                            .rounded_md()
                                            .overflow_hidden()
                                            .bg(surface_rgba(calls_surface.tile_bg))
                                            .border_1()
                                            .border_color(if frame.speaker_outline {
                                                speaker_border
                                            } else {
                                                border_subtle
                                            })
                                            .child(drawn_tiles.measure(&tile.participant_id))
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
                                                    .child(crate::ui_calendar::obsidian_avatar(
                                                        crate::ui_calendar::ObsidianAvatarProps {
                                                            image: tile.image.as_deref(),
                                                            initials: monogram,
                                                            shape: surface::AvatarShape::Circle,
                                                            size: px(36.),
                                                            text_size: px(13.),
                                                            bg_override: Some(avatar_bg),
                                                            border_override: Some(avatar_border),
                                                            text_color_override: Some(icon_primary),
                                                        },
                                                    ))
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
                                                    .when(frame.mic_off, |chip| {
                                                        chip.child(mic_off_icon(icon_secondary))
                                                    })
                                                    .child(Self::shell_text(
                                                        meta,
                                                        tile.display_name.clone(),
                                                    ))
                                                    .children(tile.origin_mark.map(|mark| {
                                                        origin_badge(mark, icon_secondary)
                                                    })),
                                            )
                                            .when_some(frame.reaction, |tile_el, glyph| {
                                                tile_el.child(reaction_badge(
                                                    glyph,
                                                    surface_rgba(calls_surface.overlay_chip_bg),
                                                    border_subtle,
                                                ))
                                            })
                                    }),
                                ))
                                .child(
                                    div()
                                        .spoken(
                                            "call-camera-strip-toggle",
                                            Role::Button,
                                            collapse_label,
                                        )
                                        .aria_expanded(true)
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
                                            this.cockpit_ui.camera_strip_collapsed = true;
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
                                    h_flex()
                                        .flex_1()
                                        .min_w_0()
                                        .items_center()
                                        .gap_1p5()
                                        .children(vm.remote_tiles.iter().map(|tile| {
                                            let monogram =
                                                crate::surface::monogram(&tile.display_name);
                                            h_flex()
                                                .h(px(30.))
                                                .px_2()
                                                .gap_1p5()
                                                .items_center()
                                                .rounded_full()
                                                .bg(surface_rgba(calls_surface.card_bg))
                                                .border_1()
                                                .border_color(border_subtle)
                                                .child(crate::ui_calendar::obsidian_avatar(
                                                    crate::ui_calendar::ObsidianAvatarProps {
                                                        image: tile.image.as_deref(),
                                                        initials: monogram,
                                                        shape: surface::AvatarShape::Circle,
                                                        size: px(20.),
                                                        text_size: px(10.),
                                                        bg_override: Some(surface_rgba(
                                                            calls_surface.tile_bg,
                                                        )),
                                                        border_override: Some(avatar_border),
                                                        text_color_override: Some(icon_primary),
                                                    },
                                                ))
                                                .child(Self::shell_text(
                                                    meta,
                                                    tile.display_name.clone(),
                                                ))
                                                .children(
                                                    tile.origin_mark.map(|mark| {
                                                        origin_badge(mark, icon_secondary)
                                                    }),
                                                )
                                        })),
                                )
                                .child(
                                    div()
                                        .spoken(
                                            "call-camera-strip-toggle",
                                            Role::Button,
                                            collapse_label,
                                        )
                                        .aria_expanded(true)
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
                                            this.cockpit_ui.camera_strip_collapsed = true;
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
                                        .spoken(
                                            "call-camera-strip-toggle",
                                            Role::Button,
                                            expand_label,
                                        )
                                        .aria_expanded(false)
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
                                            this.cockpit_ui.camera_strip_collapsed = false;
                                            cx.notify();
                                        }))
                                        .child(Self::shell_text(
                                            meta,
                                            self.hub.call_strip_participants_label(
                                                vm.remote_tiles.len(),
                                            ),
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
                            let shared_frame_ratio = screen_image
                                .as_ref()
                                .filter(|image| image.frame_count() > 0)
                                .map(|image| image.size(0))
                                .filter(|size| size.height.0 > 0)
                                .map_or(SHARED_FRAME_DEFAULT_RATIO, |size| {
                                    size.width.0 as f32 / size.height.0 as f32
                                });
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
                                    .map(|share_box| match height {
                                        // The frame's shape sets the height at the stage width.
                                        StageHeight::SharedFrame => share_box
                                            .w_full()
                                            .aspect_ratio(shared_frame_ratio)
                                            .flex_shrink(1.)
                                            .min_h_0(),
                                        _ => share_box.flex_1().min_h(px(220.)),
                                    })
                                    .overflow_hidden()
                                    .bg(surface_rgba(calls_surface.stage_bg))
                                    .when_some(screen_image, |box_el, image| {
                                        box_el.child(super::share_frame::shared_screen_picture(
                                            image,
                                        ))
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
                                                        .spoken("call-share-pill-stop", Role::Button, stop_label)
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
                        stage = stage.child(camera_tile_grid().children(
                            vm.remote_tiles.iter().map(|tile| {
                                let tile_image = self.call_pictures.live(&tile.video_key, now);
                                let has_live_video = tile_image.is_some();
                                let monogram = crate::surface::monogram(&tile.display_name);
                                let frame = remote_tile_frame(tile);
                                div()
                                    .spoken(
                                        SharedString::from(format!(
                                            "call-tile-{}",
                                            tile.participant_id
                                        )),
                                        Role::Group,
                                        self.hub.call_tile_spoken(tile),
                                    )
                                    .relative()
                                    .flex_1()
                                    .min_w(px(240.))
                                    .min_h(px(160.))
                                    .rounded_lg()
                                    .overflow_hidden()
                                    .bg(surface_rgba(calls_surface.tile_bg))
                                    .border_1()
                                    .border_color(if frame.speaker_outline {
                                        speaker_border
                                    } else {
                                        border_subtle
                                    })
                                    .child(drawn_tiles.measure(&tile.participant_id))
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
                                            .child(crate::ui_calendar::obsidian_avatar(
                                                crate::ui_calendar::ObsidianAvatarProps {
                                                    image: tile.image.as_deref(),
                                                    initials: monogram,
                                                    shape: surface::AvatarShape::Circle,
                                                    size: px(64.),
                                                    text_size: px(22.),
                                                    bg_override: Some(avatar_bg),
                                                    border_override: Some(avatar_border),
                                                    text_color_override: Some(icon_primary),
                                                },
                                            ))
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
                                                div().size(px(6.)).flex_none().rounded_full().bg(
                                                    if has_live_video {
                                                        live_status_dot
                                                    } else {
                                                        off_status_dot
                                                    },
                                                ),
                                            )
                                            .when(frame.mic_off, |chip| {
                                                chip.child(mic_off_icon(icon_secondary))
                                            })
                                            .child(Self::shell_text(
                                                meta,
                                                tile.display_name.clone(),
                                            ))
                                            .children(
                                                tile.origin_mark
                                                    .map(|mark| origin_badge(mark, icon_secondary)),
                                            ),
                                    )
                                    .when_some(frame.reaction, |tile_el, glyph| {
                                        tile_el.child(reaction_badge(
                                            glyph,
                                            surface_rgba(calls_surface.overlay_chip_bg),
                                            border_subtle,
                                        ))
                                    })
                            }),
                        ));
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

        stage.child(DockStack {
            menus: [audio_popover_menu, picker_menu, share_picker_menu]
                .into_iter()
                .flatten()
                .collect(),
            dock: floating_dock.into_any_element(),
        })
    }
}

#[cfg(test)]
mod tests {
    use super::dock_toggle_look;
    use crate::spoken::Speak as _;
    use gpui::{CursorStyle, Role, Styled, div, rgb};

    #[test]
    fn a_device_the_organizer_turned_off_has_a_dimmed_button_without_a_pointer() {
        let look = |turned_off| {
            let mut button = dock_toggle_look(
                div().spoken("mute", Role::Button, "Mute"),
                turned_off,
                rgb(0),
            );
            let style = button.style().clone();
            (style.opacity, style.mouse_cursor)
        };
        assert_eq!(
            look(true),
            (Some(0.4), Some(CursorStyle::OperationNotAllowed))
        );
        assert_eq!(look(false), (None, Some(CursorStyle::PointingHand)));
    }
}
