//! The menus over the control dock of the **Call**: camera, microphone and speaker, share. A menu
//! with more entries than fit scrolls (hub-upstream-ui-ports ticket 02).

use std::rc::Rc;

use gpui_kit::gpui::{App, Bounds, Pixels, RenderOnce};
use xbabel_core::{DeviceChoice, ShareKind, SharePicker, ShareSource};

use super::*;
use crate::controller::{
    CallAudioPopoverState, CallCameraOption, CallShareToolbarState, CallVolumeView,
};
use crate::surface::{CallDockRoom, CallMenuPlacement};

/// The control dock at the bottom of the stage, and the open menus above it.
#[derive(IntoElement)]
pub(super) struct DockStack {
    pub(super) menus: Vec<Spoken>,
    pub(super) dock: AnyElement,
}

/// An invisible child that notes the bounds of its parent.
fn bounds_probe(
    room: &Entity<CallDockRoom>,
    note: impl Fn(&mut CallDockRoom, Bounds<Pixels>) + 'static,
) -> impl IntoElement {
    let room = room.clone();
    canvas(
        move |bounds, window, cx| {
            let mut noted = *room.read(cx);
            note(&mut noted, bounds);
            if noted == *room.read(cx) {
                return;
            }
            // A notify while the window draws is dropped, so it waits for the end.
            window.defer(cx, move |_, cx| {
                room.update(cx, |room, cx| {
                    note(room, bounds);
                    cx.notify();
                });
            });
        },
        |_, _, _, _| {},
    )
    .absolute()
    .top_0()
    .left_0()
    .size_full()
}

impl RenderOnce for DockStack {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let room = window.use_keyed_state("call-dock-room", cx, |_, _| CallDockRoom::default());
        let measured = *room.read(cx);
        let window_height = f32::from(window.viewport_size().height);
        // All zero before the first paint: a menu then has no height for one frame.
        let CallMenuPlacement {
            below_dock,
            max_height_px,
        } = surface::call_menu_placement(measured, window_height);
        let menus: Vec<_> = self
            .menus
            .into_iter()
            .map(|menu| {
                menu.flex_none()
                    .max_h(px(max_height_px))
                    .overflow_y_scroll()
            })
            .collect();
        let (above, below) = if below_dock {
            (Vec::new(), menus)
        } else {
            (menus, Vec::new())
        };
        let below_top =
            measured.stage_height_px - surface::CALL_DOCK_INSET_PX + surface::CALL_DOCK_MENU_GAP_PX;
        div()
            .absolute()
            .top_0()
            .left_0()
            .size_full()
            .child(bounds_probe(&room, |room, stage| {
                room.stage_top_px = f32::from(stage.top());
                room.stage_height_px = f32::from(stage.size.height);
            }))
            .child(
                div()
                    .id("call-floating-control-dock-anchor")
                    .absolute()
                    .bottom(px(surface::CALL_DOCK_INSET_PX))
                    .left_0()
                    .right_0()
                    .flex()
                    .flex_col()
                    .items_center()
                    .gap(px(surface::CALL_DOCK_MENU_GAP_PX))
                    .children(above)
                    .child(
                        div()
                            .relative()
                            .flex_none()
                            .child(bounds_probe(&room, |room, dock| {
                                room.dock_height_px = f32::from(dock.size.height);
                            }))
                            .child(self.dock),
                    ),
            )
            .when(!below.is_empty(), |layer| {
                // The widget below the stage paints later, so the menu waits for it.
                layer.child(deferred(
                    div()
                        .absolute()
                        .top(px(below_top))
                        .left_0()
                        .right_0()
                        .flex()
                        .flex_col()
                        .items_center()
                        .gap(px(surface::CALL_DOCK_MENU_GAP_PX))
                        .children(below),
                ))
            })
    }
}

/// The frame all three menus share.
fn menu_frame(id: &'static str, name: impl Into<SharedString>) -> Spoken {
    let calls_surface = surface::calls_obsidian_surface();
    v_flex()
        .spoken(id, Role::Menu, name)
        .debug_selector(move || id.into())
        .occlude()
        .rounded_md()
        .bg(surface_rgba(calls_surface.floating_dock_bg))
        .border_1()
        .border_color(surface_rgba(calls_surface.border_default))
}

fn menu_row(
    id: impl Into<ElementId>,
    face: surface::TypeFace,
    label: impl Into<SharedString>,
    on_click: impl Fn(&mut Window, &mut App) + 'static,
) -> Spoken {
    let id = id.into();
    let selector = id.to_string();
    let label = label.into();
    div()
        .spoken(id, Role::MenuItem, label.clone())
        .debug_selector(move || selector)
        .px_2()
        .py_1()
        .rounded_sm()
        .cursor_pointer()
        .on_click(move |_, window, cx| on_click(window, cx))
        .child(XbabelHubView::shell_text(face, label))
}

/// One camera, microphone or speaker; the chosen one has a dot and stays lit.
fn device_row<P>(
    id: (&'static str, usize),
    face: surface::TypeFace,
    label: String,
    selected: bool,
    choice: DeviceChoice,
    pick: &Rc<P>,
) -> Spoken
where
    P: Fn(&DeviceChoice, &mut Window, &mut App) + 'static,
{
    let pick = Rc::clone(pick);
    let label = if selected {
        format!("• {label}")
    } else {
        label
    };
    menu_row(id, face, label, move |window, cx| pick(&choice, window, cx))
        .aria_selected(selected)
        .when(selected, |row| {
            row.bg(surface_rgba(
                surface::calls_obsidian_surface().selected_row_bg,
            ))
        })
}

pub(super) fn camera_menu(
    name: &'static str,
    options: Vec<CallCameraOption>,
    face: surface::TypeFace,
    pick: impl Fn(&DeviceChoice, &mut Window, &mut App) + 'static,
) -> Spoken {
    let pick = Rc::new(pick);
    menu_frame("call-camera-picker-menu", name)
        .min_w(px(220.))
        .gap_1()
        .p_2()
        .children(options.into_iter().enumerate().map(|(idx, opt)| {
            device_row(
                ("call-camera-option", idx),
                face,
                opt.label,
                opt.selected,
                opt.choice,
                &pick,
            )
        }))
}

/// What the audio menu shows. The noise pills and the refresh button come from the **Hub** view.
pub(super) struct AudioMenu {
    pub(super) state: CallAudioPopoverState,
    pub(super) heading_face: surface::TypeFace,
    pub(super) row_face: surface::TypeFace,
    pub(super) noise_pills: Vec<AnyElement>,
    /// Only for a **Call** whose **Provider** can change its volume.
    pub(super) volume: Option<Div>,
    pub(super) refresh: AnyElement,
}

/// One click in the volume row.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum VolumeChange {
    Quieter,
    Louder,
    ToggleSpeaker,
}

/// Volume of the **Call**: quieter, the percentage, louder, and the speaker mute.
pub(super) fn volume_row(
    view: CallVolumeView,
    heading_face: surface::TypeFace,
    row_face: surface::TypeFace,
    change: impl Fn(&VolumeChange, &mut Window, &mut App) + 'static,
) -> Div {
    let change = Rc::new(change);
    let button = |id: &'static str, label: &'static str, step: VolumeChange| {
        let change = Rc::clone(&change);
        menu_row(id, row_face, label, move |window, cx| {
            change(&step, window, cx)
        })
    };
    let mute = button(
        "call-volume-mute",
        view.mute_label,
        VolumeChange::ToggleSpeaker,
    )
    .when(view.muted, |row| {
        row.bg(surface_rgba(
            surface::calls_obsidian_surface().selected_row_bg,
        ))
    });
    v_flex()
        .gap_1()
        .child(XbabelHubView::shell_text(heading_face, view.heading))
        .child(
            h_flex()
                .items_center()
                .gap_1()
                .child(
                    button("call-volume-quieter", "−", VolumeChange::Quieter)
                        .aria_label(view.quieter_label),
                )
                .child(
                    div()
                        .spoken("call-volume", Role::Meter, view.heading)
                        .aria_value(view.percent_label.clone())
                        .aria_numeric_value(f64::from(view.percent))
                        .child(XbabelHubView::shell_text(row_face, view.percent_label)),
                )
                .child(
                    button("call-volume-louder", "+", VolumeChange::Louder)
                        .aria_label(view.louder_label),
                )
                .child(mute),
        )
}

pub(super) fn audio_menu(
    menu: AudioMenu,
    pick_input: impl Fn(&DeviceChoice, &mut Window, &mut App) + 'static,
    pick_output: impl Fn(&DeviceChoice, &mut Window, &mut App) + 'static,
) -> Spoken {
    let AudioMenu {
        state,
        heading_face,
        row_face,
        noise_pills,
        volume,
        refresh,
    } = menu;
    let (pick_input, pick_output) = (Rc::new(pick_input), Rc::new(pick_output));
    let inputs = state.inputs.into_iter().enumerate().map(|(idx, opt)| {
        device_row(
            ("call-audio-input-option", idx),
            row_face,
            opt.label,
            opt.selected,
            opt.choice,
            &pick_input,
        )
    });
    let outputs = state.outputs.into_iter().enumerate().map(|(idx, opt)| {
        device_row(
            ("call-audio-output-option", idx),
            row_face,
            opt.label,
            opt.selected,
            opt.choice,
            &pick_output,
        )
    });
    let heading = |text| XbabelHubView::shell_text(heading_face, text);
    menu_frame("call-audio-popover-menu", state.button_label)
        .min_w(px(280.))
        .max_w(px(360.))
        .gap_2()
        .p_3()
        .child(heading(state.noise_heading))
        .child(
            h_flex()
                .items_center()
                .flex_wrap()
                .gap_1()
                .children(noise_pills),
        )
        .child(heading(state.microphone_heading))
        .child(v_flex().gap_1().children(inputs))
        .child(heading(state.speaker_heading))
        .child(v_flex().gap_1().children(outputs))
        .children(volume)
        .child(h_flex().justify_end().child(refresh))
}

/// On Wayland the desktop portal lists screens and windows itself, so the menu has two rows.
pub(super) fn share_menu(
    state: CallShareToolbarState,
    face: surface::TypeFace,
    share_portal: impl Fn(&ShareKind, &mut Window, &mut App) + 'static,
    share_source: impl Fn(&ShareSource, &mut Window, &mut App) + 'static,
) -> Spoken {
    let menu = menu_frame("call-share-picker-menu", state.toggle_label)
        .min_w(px(220.))
        .gap_1()
        .p_2();
    match state.picker {
        SharePicker::Portal => {
            let share_screen = Rc::new(share_portal);
            let share_window = Rc::clone(&share_screen);
            menu.child(menu_row(
                "call-share-portal-screen",
                face,
                state.portal_screen_label,
                move |window, cx| share_screen(&ShareKind::Screen, window, cx),
            ))
            .child(menu_row(
                "call-share-portal-window",
                face,
                state.portal_window_label,
                move |window, cx| share_window(&ShareKind::Window, window, cx),
            ))
        }
        SharePicker::List => {
            let share_source = Rc::new(share_source);
            menu.children(state.sources.into_iter().enumerate().map(|(idx, source)| {
                let share_source = Rc::clone(&share_source);
                menu_row(
                    ("call-share-source", idx),
                    face,
                    source.title.clone(),
                    move |window, cx| share_source(&source, window, cx),
                )
            }))
        }
    }
}

impl XbabelHubView {
    pub(super) fn render_call_audio_menu(
        &self,
        account_id: &AccountId,
        paints: &[surface::ShellActionPaint],
        cx: &mut Context<Self>,
    ) -> Spoken {
        let state = self.hub.call_audio_popover_state();
        let noise_pills = state
            .noise_options
            .iter()
            .enumerate()
            .map(|(idx, opt)| {
                let account = account_id.clone();
                let mode = opt.mode;
                Self::pill_button(
                    format!("call-audio-noise-{idx}"),
                    opt.label,
                    opt.selected,
                    move |this, _, cx| {
                        let written = this.hub.set_call_noise_suppression(&account, mode);
                        this.show_write(written);
                        cx.notify();
                    },
                    cx,
                )
                .into_any_element()
            })
            .collect();
        let refresh_id = account_id.clone();
        let refresh = Self::shell_action(
            "call-audio-refresh-devices",
            state.refresh_label,
            surface::ShellAction::Refresh,
            paints,
            move |this, _, cx| {
                let _ = this.hub.refresh_call_audio_devices(&refresh_id);
                cx.notify();
            },
            cx,
        )
        .into_any_element();
        let (input_id, output_id) = (account_id.clone(), account_id.clone());
        let heading_face = self.shell_face(surface::ShellPage::Calls, surface::ShellStep::Body);
        let row_face = self.shell_face(surface::ShellPage::Calls, surface::ShellStep::Meta);
        let volume_id = account_id.clone();
        let volume = self.hub.call_volume_view().map(|view| {
            volume_row(
                view,
                heading_face,
                row_face,
                cx.listener(move |this, change: &VolumeChange, _, cx| {
                    let _ = match change {
                        VolumeChange::Quieter => this.hub.step_call_volume(&volume_id, false),
                        VolumeChange::Louder => this.hub.step_call_volume(&volume_id, true),
                        VolumeChange::ToggleSpeaker => this.hub.toggle_call_speaker(&volume_id),
                    };
                    cx.notify();
                }),
            )
        });
        audio_menu(
            AudioMenu {
                state,
                heading_face,
                row_face,
                noise_pills,
                volume,
                refresh,
            },
            cx.listener(move |this, choice: &DeviceChoice, _, cx| {
                let _ = this.hub.select_call_audio_input(&input_id, choice.clone());
                cx.notify();
            }),
            cx.listener(move |this, choice: &DeviceChoice, _, cx| {
                let _ = this
                    .hub
                    .select_call_audio_output(&output_id, choice.clone());
                cx.notify();
            }),
        )
    }

    pub(super) fn render_call_camera_menu(
        &self,
        account_id: &AccountId,
        cx: &mut Context<Self>,
    ) -> Spoken {
        let account = account_id.clone();
        camera_menu(
            self.hub.call_camera_menu_name(),
            self.hub.call_camera_picker_options(),
            self.shell_face(surface::ShellPage::Calls, surface::ShellStep::Meta),
            cx.listener(move |this, choice: &DeviceChoice, _, cx| {
                let _ = this.hub.select_call_camera(&account, choice.clone());
                this.camera_picker_open = false;
                cx.notify();
            }),
        )
    }

    pub(super) fn render_call_share_menu(
        &self,
        account_id: &AccountId,
        cx: &mut Context<Self>,
    ) -> Spoken {
        let (portal_id, source_id) = (account_id.clone(), account_id.clone());
        share_menu(
            self.hub.call_share_toolbar_state(),
            self.shell_face(surface::ShellPage::Calls, surface::ShellStep::Meta),
            cx.listener(move |this, kind: &ShareKind, _, cx| {
                let _ = this.hub.start_portal_screen_share(&portal_id, *kind);
                this.share_picker_open = false;
                this.sync_call_pictures(cx);
                cx.notify();
            }),
            cx.listener(move |this, source: &ShareSource, _, cx| {
                let _ = this
                    .hub
                    .start_screen_share_source(&source_id, source.clone());
                this.share_picker_open = false;
                this.sync_call_pictures(cx);
                cx.notify();
            }),
        )
    }
}

#[cfg(test)]
mod tests {
    use std::cell::RefCell;
    use std::rc::Rc;

    use gpui::{
        AnyElement, Bounds, Context, InteractiveElement, IntoElement, Modifiers, ParentElement,
        Pixels, Render, ScrollDelta, ScrollWheelEvent, StatefulInteractiveElement, Styled,
        TestAppContext, VisualTestContext, Window, div, point, px, size,
    };
    use xbabel_core::{DeviceChoice, NoiseSuppression, ShareKind, SharePicker, ShareSource};

    use super::{
        AudioMenu, DockStack, VolumeChange, audio_menu, camera_menu, share_menu, volume_row,
    };
    use crate::controller::{
        CallAudioDeviceOption, CallAudioPopoverState, CallCameraOption, CallNoiseOption,
        CallShareToolbarState, CallVolumeView,
    };
    use crate::surface;

    const DOCK: &str = "test-dock";
    const NOISE: &str = "test-noise";
    const REFRESH: &str = "test-refresh";
    const CAMERA_MENU: &str = "call-camera-picker-menu";
    const AUDIO_MENU: &str = "call-audio-popover-menu";
    const SHARE_MENU: &str = "call-share-picker-menu";

    #[derive(Clone, Copy)]
    enum Menu {
        Cameras(usize),
        Audio(usize),
        Windows(usize),
        Portal,
    }

    /// The media stage in the smallest **Hub** window: under the title bar, the header of the
    /// **Call** and the cockpit toolbar.
    struct Stage {
        height: f32,
        menu: Menu,
        picked: Rc<RefCell<Vec<String>>>,
    }

    const STAGE_TOP: f32 = 90.;
    /// The stage takes the height left.
    const TALL: f32 = 480.;
    /// An audio-only **Call** with the chat below: one row of chips and room for the dock.
    const COMPACT: f32 = 128.;

    fn face() -> surface::TypeFace {
        surface::shell_type_px(surface::ShellStep::Meta, 13)
    }

    fn marker(selector: &'static str, height: f32) -> AnyElement {
        div()
            .debug_selector(move || selector.into())
            .w(px(60.))
            .h(px(height))
            .flex_none()
            .into_any_element()
    }

    fn devices(kind: &str, count: usize) -> Vec<CallAudioDeviceOption> {
        (0..count)
            .map(|index| CallAudioDeviceOption {
                choice: DeviceChoice::Device(format!("{kind}-{index}")),
                label: format!("{kind} {index}"),
                selected: index == 0,
            })
            .collect()
    }

    fn volume_view() -> CallVolumeView {
        CallVolumeView {
            quieter_label: "Quieter",
            louder_label: "Louder",
            percent: 40,
            muted: false,
            heading: "Volume",
            percent_label: "40 %".into(),
            mute_label: "Mute speaker",
        }
    }

    fn share_state(picker: SharePicker, windows: usize) -> CallShareToolbarState {
        CallShareToolbarState {
            sharing: false,
            picker,
            toggle_label: "share",
            portal_screen_label: "screen",
            portal_window_label: "window",
            sources: (0..windows)
                .map(|index| ShareSource {
                    id: index as u64,
                    kind: ShareKind::Window,
                    title: format!("Window {index}"),
                })
                .collect(),
            local_share_label: None,
            computer_audio_disabled: true,
        }
    }

    impl Render for Stage {
        fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
            let pick = || {
                let picked = Rc::clone(&self.picked);
                move |choice: &DeviceChoice, _: &mut Window, _: &mut gpui::App| {
                    picked.borrow_mut().push(format!("{choice:?}"));
                }
            };
            let menu = match self.menu {
                Menu::Cameras(count) => camera_menu(
                    "Camera",
                    (0..count)
                        .map(|index| CallCameraOption {
                            choice: DeviceChoice::Device(format!("camera-{index}")),
                            label: format!("Camera {index}"),
                            selected: index == 0,
                        })
                        .collect(),
                    face(),
                    pick(),
                ),
                Menu::Audio(count) => audio_menu(
                    AudioMenu {
                        state: CallAudioPopoverState {
                            button_label: "audio",
                            noise_heading: "Noise",
                            noise_options: [
                                NoiseSuppression::default(),
                                NoiseSuppression::default(),
                                NoiseSuppression::default(),
                            ]
                            .map(|mode| CallNoiseOption {
                                mode,
                                label: "mode",
                                selected: false,
                            }),
                            microphone_heading: "Microphone",
                            inputs: devices("mic", count),
                            speaker_heading: "Speaker",
                            outputs: devices("speaker", count),
                            refresh_label: "refresh",
                        },
                        heading_face: face(),
                        row_face: face(),
                        noise_pills: vec![marker(NOISE, 34.)],
                        volume: Some(volume_row(volume_view(), face(), face(), {
                            let picked = Rc::clone(&self.picked);
                            move |change: &VolumeChange, _: &mut Window, _: &mut gpui::App| {
                                picked.borrow_mut().push(format!("{change:?}"));
                            }
                        })),
                        refresh: marker(REFRESH, 30.),
                    },
                    pick(),
                    pick(),
                ),
                Menu::Windows(count) => share_menu(
                    share_state(SharePicker::List, count),
                    face(),
                    |_, _, _| {},
                    {
                        let picked = Rc::clone(&self.picked);
                        move |source, _, _| picked.borrow_mut().push(source.title.clone())
                    },
                ),
                Menu::Portal => share_menu(
                    share_state(SharePicker::Portal, 30),
                    face(),
                    {
                        let picked = Rc::clone(&self.picked);
                        move |kind, _, _| picked.borrow_mut().push(format!("{kind:?}"))
                    },
                    |_, _, _| {},
                ),
            };
            // As in the **Hub**: the workspace cuts off, and a widget that takes clicks stands
            // under the stage.
            let title_bar = title_bar();
            let clicked = Rc::clone(&self.picked);
            div().size_full().pt(title_bar).pb(px(8.)).child(
                div()
                    .relative()
                    .size_full()
                    .overflow_hidden()
                    .child(
                        div()
                            .absolute()
                            .top(px(STAGE_TOP) - title_bar)
                            .left_0()
                            .w_full()
                            .h(px(self.height))
                            .child(DockStack {
                                menus: vec![menu],
                                dock: marker(DOCK, 46.),
                            }),
                    )
                    .child(
                        div()
                            .id("widget")
                            .absolute()
                            .top(px(STAGE_TOP + self.height + 8.) - title_bar)
                            .left_0()
                            .w_full()
                            .bottom_0()
                            .on_click(move |_, _, _| clicked.borrow_mut().push("widget".into())),
                    ),
            )
        }
    }

    fn title_bar() -> Pixels {
        px(f32::from(
            surface::inset_workspace_geometry().topbar_height_px,
        ))
    }

    type Picked = Rc<RefCell<Vec<String>>>;

    fn on_stage(height: f32, menu: Menu, check: impl FnOnce(Picked, &mut VisualTestContext)) {
        let mut app = TestAppContext::single();
        app.update(gpui_kit::component::init);
        let picked = Picked::default();
        let noted = Rc::clone(&picked);
        let (_, window) = app.add_window_view(|_, _| Stage {
            height,
            menu,
            picked: noted,
        });
        let smallest = surface::min_window_size();
        window.simulate_resize(size(
            px(f32::from(smallest.width_px)),
            px(f32::from(smallest.height_px)),
        ));
        window.run_until_parked();
        check(picked, window);
    }

    fn bounds(window: &mut VisualTestContext, selector: &'static str) -> Bounds<Pixels> {
        window.debug_bounds(selector).expect(selector)
    }

    /// The menu stands clear of the dock, inside the workspace.
    fn assert_inside(window: &mut VisualTestContext, menu: &'static str) {
        let (menu, dock) = (bounds(window, menu), bounds(window, DOCK));
        assert!(menu.top() >= title_bar(), "{menu:?} covers the title bar");
        assert!(menu.bottom() <= px(632.), "{menu:?} leaves the workspace");
        assert!(
            menu.bottom() <= dock.top() || menu.top() >= dock.bottom(),
            "{menu:?} covers {dock:?}"
        );
    }

    fn shows(window: &mut VisualTestContext, menu: &'static str, row: &'static str) -> bool {
        let (menu, row) = (bounds(window, menu), bounds(window, row));
        menu.top() <= row.top() && row.bottom() <= menu.bottom()
    }

    fn scroll(window: &mut VisualTestContext, menu: &'static str, by: f32) {
        let position = bounds(window, menu).center();
        window.simulate_event(ScrollWheelEvent {
            position,
            delta: ScrollDelta::Pixels(point(px(0.), px(by))),
            ..Default::default()
        });
        window.run_until_parked();
    }

    fn click(window: &mut VisualTestContext, row: &'static str) {
        let at = bounds(window, row).center();
        window.simulate_click(at, Modifiers::default());
        window.run_until_parked();
    }

    #[test]
    fn thirty_cameras_stay_inside_the_window_and_scroll_to_the_last_one() {
        for height in [TALL, COMPACT] {
            on_stage(height, Menu::Cameras(30), |picked, window| {
                assert_inside(window, CAMERA_MENU);
                assert!(shows(window, CAMERA_MENU, "call-camera-option-0"));
                assert!(!shows(window, CAMERA_MENU, "call-camera-option-29"));

                scroll(window, CAMERA_MENU, -5000.);
                assert!(shows(window, CAMERA_MENU, "call-camera-option-29"));
                click(window, "call-camera-option-29");
                assert_eq!(*picked.borrow(), [r#"Device("camera-29")"#]);
            });
        }
    }

    #[test]
    fn thirty_microphones_and_speakers_scroll_and_the_noise_options_stay_reachable() {
        for height in [TALL, COMPACT] {
            on_stage(height, Menu::Audio(30), |picked, window| {
                assert_inside(window, AUDIO_MENU);
                assert!(shows(window, AUDIO_MENU, NOISE));

                scroll(window, AUDIO_MENU, -5000.);
                assert!(shows(window, AUDIO_MENU, "call-audio-output-option-29"));
                assert!(shows(window, AUDIO_MENU, REFRESH));
                click(window, "call-audio-output-option-29");
                assert_eq!(*picked.borrow(), [r#"Device("speaker-29")"#]);

                scroll(window, AUDIO_MENU, 5000.);
                assert!(shows(window, AUDIO_MENU, NOISE));
            });
        }
    }

    #[test]
    fn the_volume_row_of_the_audio_menu_steps_and_mutes() {
        for height in [TALL, COMPACT] {
            on_stage(height, Menu::Audio(1), |picked, window| {
                for row in [
                    "call-volume-quieter",
                    "call-volume-louder",
                    "call-volume-mute",
                ] {
                    if !shows(window, AUDIO_MENU, row) {
                        scroll(window, AUDIO_MENU, -5000.);
                    }
                    assert!(shows(window, AUDIO_MENU, row), "{row}");
                    click(window, row);
                }
                assert_eq!(*picked.borrow(), ["Quieter", "Louder", "ToggleSpeaker"]);
            });
        }
    }

    #[test]
    fn the_volume_and_the_chosen_device_are_heard() {
        use crate::spoken::heard::heard;
        use gpui::Role;
        on_stage(TALL, Menu::Audio(2), |_, window| {
            let said = heard(window);
            let volume = said.iter().find(|c| c.role == Role::Meter).expect("volume");
            assert_eq!(
                (volume.name.as_str(), volume.value.as_deref()),
                ("Volume", Some("40 %"))
            );
            assert!(said.iter().any(|c| c.name == "Quieter"), "{said:#?}");
            assert!(said.iter().any(|c| c.name == "Louder"));
            assert!(
                said.iter()
                    .any(|c| c.selected == Some(true) || c.on == Some(true))
            );
        });
    }

    /// The menu of the live **Call** sends its volume row to the **Hub**.
    #[test]
    fn the_audio_menu_hands_the_volume_to_the_hub() {
        let source = include_str!("dock_menus.rs");
        let shell = source.split("mod tests").next().expect("shell");
        for call in [
            "call_volume_view()",
            "step_call_volume(",
            "toggle_call_speaker(",
        ] {
            assert!(shell.contains(call), "{call}");
        }
    }

    #[test]
    fn thirty_windows_scroll_in_the_share_menu() {
        for height in [TALL, COMPACT] {
            on_stage(height, Menu::Windows(30), |picked, window| {
                assert_inside(window, SHARE_MENU);
                scroll(window, SHARE_MENU, -5000.);
                assert!(shows(window, SHARE_MENU, "call-share-source-29"));
                click(window, "call-share-source-29");
                assert_eq!(*picked.borrow(), ["Window 29"]);
            });
        }
    }

    #[test]
    fn the_portal_menu_keeps_its_two_rows() {
        for height in [TALL, COMPACT] {
            on_stage(height, Menu::Portal, |picked, window| {
                assert_inside(window, SHARE_MENU);
                assert!(window.debug_bounds("call-share-source-0").is_none());
                for row in ["call-share-portal-screen", "call-share-portal-window"] {
                    assert!(shows(window, SHARE_MENU, row));
                    click(window, row);
                }
                assert_eq!(*picked.borrow(), ["Screen", "Window"]);
            });
        }
    }

    /// Nothing below the last entry but the padding and the border: the menu is as tall as its
    /// entries, and the wheel does not move them.
    #[test]
    fn a_menu_with_few_entries_is_as_tall_as_its_entries() {
        for (height, menu, frame, first, last, pad) in [
            (
                Menu::Cameras(3),
                CAMERA_MENU,
                "call-camera-option-0",
                "call-camera-option-2",
                9.,
            ),
            (
                Menu::Windows(3),
                SHARE_MENU,
                "call-share-source-0",
                "call-share-source-2",
                9.,
            ),
            (Menu::Audio(2), AUDIO_MENU, NOISE, REFRESH, 13.),
        ]
        .into_iter()
        .flat_map(|(menu, frame, first, last, pad)| {
            [TALL, COMPACT].map(|height| (height, menu, frame, first, last, pad))
        }) {
            on_stage(height, menu, |_, window| {
                let end = bounds(window, last).bottom() + px(pad);
                assert_eq!(bounds(window, frame).bottom(), end, "{frame}");
                let before = bounds(window, first);
                scroll(window, frame, -5000.);
                assert_eq!(bounds(window, first), before, "{frame}");
            });
        }
    }

    /// The stage paints through this stack and opens the three menus of the **Hub**.
    #[test]
    fn the_stage_hands_its_dock_and_menus_to_this_stack() {
        let stage = include_str!("media.rs");
        assert!(stage.contains("stage.child(DockStack {"));
        for (open, menu) in [
            ("audio_popover_open", "render_call_audio_menu"),
            ("camera_picker_open", "render_call_camera_menu"),
            ("share_picker_open", "render_call_share_menu"),
        ] {
            assert!(stage.contains(open) && stage.contains(menu), "{menu}");
        }
    }
}
