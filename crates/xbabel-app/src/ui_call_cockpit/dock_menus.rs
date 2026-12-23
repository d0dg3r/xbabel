//! The menus over the control dock of the **Call**: camera, microphone and speaker, share.

use std::rc::Rc;

use gpui_kit::gpui::{App, RenderOnce};
use xbabel_core::{DeviceChoice, ShareKind, SharePicker, ShareSource};

use super::*;
use crate::controller::{CallAudioPopoverState, CallCameraOption, CallShareToolbarState};

/// The control dock at the bottom of the stage, and the open menus above it.
#[derive(IntoElement)]
pub(super) struct DockStack {
    pub(super) menus: Vec<Stateful<Div>>,
    pub(super) dock: AnyElement,
}

impl RenderOnce for DockStack {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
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
            .children(self.menus)
            .child(self.dock)
    }
}

/// The frame all three menus share.
fn menu_frame(id: &'static str) -> Stateful<Div> {
    let calls_surface = surface::calls_obsidian_surface();
    v_flex()
        .id(id)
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
) -> Stateful<Div> {
    div()
        .id(id)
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
) -> Stateful<Div>
where
    P: Fn(&DeviceChoice, &mut Window, &mut App) + 'static,
{
    let pick = Rc::clone(pick);
    let label = if selected {
        format!("• {label}")
    } else {
        label
    };
    menu_row(id, face, label, move |window, cx| pick(&choice, window, cx)).when(selected, |row| {
        row.bg(surface_rgba(
            surface::calls_obsidian_surface().selected_row_bg,
        ))
    })
}

pub(super) fn camera_menu(
    options: Vec<CallCameraOption>,
    face: surface::TypeFace,
    pick: impl Fn(&DeviceChoice, &mut Window, &mut App) + 'static,
) -> Stateful<Div> {
    let pick = Rc::new(pick);
    menu_frame("call-camera-picker-menu")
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
    pub(super) refresh: AnyElement,
}

pub(super) fn audio_menu(
    menu: AudioMenu,
    pick_input: impl Fn(&DeviceChoice, &mut Window, &mut App) + 'static,
    pick_output: impl Fn(&DeviceChoice, &mut Window, &mut App) + 'static,
) -> Stateful<Div> {
    let AudioMenu {
        state,
        heading_face,
        row_face,
        noise_pills,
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
    menu_frame("call-audio-popover-menu")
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
        .child(h_flex().justify_end().child(refresh))
}

/// On Wayland the desktop portal lists screens and windows itself, so the menu has two rows.
pub(super) fn share_menu(
    state: CallShareToolbarState,
    face: surface::TypeFace,
    share_portal: impl Fn(&ShareKind, &mut Window, &mut App) + 'static,
    share_source: impl Fn(&ShareSource, &mut Window, &mut App) + 'static,
) -> Stateful<Div> {
    let menu = menu_frame("call-share-picker-menu")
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
    ) -> Stateful<Div> {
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
        audio_menu(
            AudioMenu {
                state,
                heading_face: self.shell_face(surface::ShellPage::Calls, surface::ShellStep::Body),
                row_face: self.shell_face(surface::ShellPage::Calls, surface::ShellStep::Meta),
                noise_pills,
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
    ) -> Stateful<Div> {
        let account = account_id.clone();
        camera_menu(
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
    ) -> Stateful<Div> {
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
