use super::*;

pub(crate) fn apply_status_notifier_clicks(
    view: &mut XbabelHubView,
) -> Vec<xbabel_core::TrayPointerDecision> {
    let mut decisions = Vec::new();
    for click in linux_tray::take_status_notifier_clicks() {
        let focused = view.hub.hub_window_visible() && view.window_focused;
        let pointer = match click {
            linux_tray::StatusNotifierClick::Left => xbabel_core::TrayPointer::Left { focused },
            linux_tray::StatusNotifierClick::Middle => xbabel_core::TrayPointer::Middle,
            linux_tray::StatusNotifierClick::Right => xbabel_core::TrayPointer::Right,
        };
        let decision = xbabel_core::tray_pointer_decision(pointer);
        view.hub.apply_window_visibility(decision);
        match decision {
            xbabel_core::TrayPointerDecision::Show => view.window_focused = true,
            xbabel_core::TrayPointerDecision::Hide => view.window_focused = false,
            xbabel_core::TrayPointerDecision::Menu | xbabel_core::TrayPointerDecision::None => {}
        }
        decisions.push(decision);
    }
    decisions
}

pub(crate) fn apply_hub_window_on_shell(
    window: &mut Window,
    _cx: &mut App,
    decision: xbabel_core::TrayPointerDecision,
) {
    match (decision, shell_surface(window)) {
        (xbabel_core::TrayPointerDecision::Show, ShellSurface::X11) => {
            map_hub_window(window);
            raise_hub_window(window);
        }
        (xbabel_core::TrayPointerDecision::Hide, ShellSurface::X11) => {
            withdraw_hub_window(window);
        }
        (xbabel_core::TrayPointerDecision::Show, ShellSurface::Wayland) => {
            show_wayland_hub_window();
            raise_hub_window(window);
        }
        (xbabel_core::TrayPointerDecision::Hide, ShellSurface::Wayland) => {
            hide_wayland_hub_window(window);
        }
        (xbabel_core::TrayPointerDecision::Menu | xbabel_core::TrayPointerDecision::None, _) => {}
    }
}

fn raise_hub_window(window: &mut Window) {
    window.activate_window();
    // refresh marks the window dirty. request_animation_frame reads the
    // current view and panics unless GPUI is inside prepaint or paint.
    window.refresh();
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum ShellSurface {
    X11,
    Wayland,
}

fn shell_surface(window: &Window) -> ShellSurface {
    match HasWindowHandle::window_handle(window)
        .ok()
        .as_ref()
        .map(|handle| handle.as_raw())
    {
        Some(RawWindowHandle::Wayland(_)) => ShellSurface::Wayland,
        _ => ShellSurface::X11,
    }
}

/// Grok leaves the current workspace by a silent move onto `special:special`.
/// Following that move opens the scratchpad, which is what Super+U shows.
fn hide_wayland_hub_window(_window: &Window) {
    if hyprland_is_running() {
        run_hyprctl(hyprland_hide_command(std::process::id()));
    }
}

fn show_wayland_hub_window() {
    if hyprland_is_running() {
        run_hyprctl(hyprland_show_command(std::process::id()));
    }
}

fn run_hyprctl(command: [String; 2]) {
    let _ = std::process::Command::new("hyprctl")
        .args(command)
        .stdout(std::process::Stdio::null())
        .stderr(std::process::Stdio::null())
        .status();
}

fn hyprland_is_running() -> bool {
    std::env::var_os("HYPRLAND_INSTANCE_SIGNATURE").is_some()
}

/// Focus warps the pointer to the window centre unless `cursor.no_warps` is
/// on. Turn it on for this show, then put the user's setting back.
fn hyprland_show_command(pid: u32) -> [String; 2] {
    [
        "eval".to_string(),
        format!(
            "local warps = hl.get_config(\"cursor.no_warps\"); \
             hl.config({{[\"cursor.no_warps\"] = true}}); \
             local ok, err = pcall(function() \
                 hl.dispatch(hl.dsp.window.move({{ workspace = \"+0\", window = \"pid:{pid}\", follow = false }})); \
                 hl.dispatch(hl.dsp.focus({{ window = \"pid:{pid}\" }})); \
             end); \
             hl.config({{[\"cursor.no_warps\"] = warps}}); \
             if not ok then error(err) end"
        ),
    ]
}

fn hyprland_hide_command(pid: u32) -> [String; 2] {
    [
        "eval".to_string(),
        format!(
            "hl.dispatch(hl.dsp.window.move({{ workspace = \"special:special\", window = \"pid:{pid}\", follow = false }}))"
        ),
    ]
}

fn x11_hub_window(window: &Window) -> Option<(*mut std::ffi::c_void, u32)> {
    let window_handle = HasWindowHandle::window_handle(window).ok()?;
    let display_handle = HasDisplayHandle::display_handle(window).ok()?;
    match (window_handle.as_raw(), display_handle.as_raw()) {
        (RawWindowHandle::Xcb(win), RawDisplayHandle::Xcb(display)) => {
            Some((display.connection?.as_ptr(), win.window.get()))
        }
        _ => None,
    }
}

/// Withdraws the mapped X11 window so the taskbar drops its button.
/// Minimize is the wrong gesture there: the button would stay.
pub(crate) fn withdraw_hub_window(window: &Window) {
    let Some((connection, window_id)) = x11_hub_window(window) else {
        return;
    };
    unsafe {
        xcb_unmap_window(connection, window_id);
        xcb_flush(connection);
    }
}

fn map_hub_window(window: &Window) {
    let Some((connection, window_id)) = x11_hub_window(window) else {
        return;
    };
    unsafe {
        xcb_map_window(connection, window_id);
        xcb_flush(connection);
    }
}

#[repr(C)]
struct XcbVoidCookie {
    _sequence: u32,
}

#[link(name = "xcb")]
unsafe extern "C" {
    fn xcb_unmap_window(connection: *mut std::ffi::c_void, window: u32) -> XcbVoidCookie;
    fn xcb_map_window(connection: *mut std::ffi::c_void, window: u32) -> XcbVoidCookie;
    fn xcb_flush(connection: *mut std::ffi::c_void) -> i32;
}

#[cfg(test)]
mod tray_shell_tests {
    use super::{hyprland_hide_command, hyprland_show_command};

    #[test]
    fn wayland_hide_parks_the_hub_without_opening_the_scratchpad() {
        let command = hyprland_hide_command(42);
        assert_eq!(command[0], "eval");
        let script = &command[1];
        assert!(script.contains(
            "hl.dispatch(hl.dsp.window.move({ workspace = \"special:special\", window = \"pid:42\", follow = false }))"
        ));
        assert!(!script.contains("toggle_special"));
    }

    #[test]
    fn wayland_show_focuses_the_hub_without_warping_the_pointer() {
        let command = hyprland_show_command(42);
        assert_eq!(command[0], "eval");
        let script = &command[1];
        assert!(script.contains(
            "hl.dispatch(hl.dsp.window.move({ workspace = \"+0\", window = \"pid:42\", follow = false }))"
        ));
        assert!(script.contains("hl.dispatch(hl.dsp.focus({ window = \"pid:42\" }))"));
        assert!(script.contains("hl.config({[\"cursor.no_warps\"] = true})"));
        assert!(script.contains("hl.config({[\"cursor.no_warps\"] = warps})"));
        let restore = script
            .rfind("hl.config({[\"cursor.no_warps\"] = warps})")
            .unwrap_or(0);
        let focus = script
            .find("hl.dispatch(hl.dsp.focus({ window = \"pid:42\" }))")
            .unwrap_or(usize::MAX);
        assert!(focus < restore);
    }
}
