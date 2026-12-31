//! The player of one voice message: play or pause, a track that takes a click or a drag, and
//! the time that is left (teams-engine-upstream-wave-3 11).

use super::*;
use crate::controller::voice_message::VoiceButton;
use std::rc::Rc;

/// The width of a player in the stream.
const CARD_WIDTH: f32 = 300.;
const BUTTON: f32 = 32.;
const THUMB: f32 = 14.;
const LINE: f32 = 4.;
/// How often a recording or a player that moves is painted.
const STEP: StdDuration = StdDuration::from_millis(120);

/// Where on the track `x` is, from 0 to 1.
fn share_at(x: Pixels, bounds: Bounds<Pixels>) -> Option<f32> {
    let width = f32::from(bounds.size.width) - THUMB;
    (width > 0.).then(|| ((f32::from(x - bounds.left()) - THUMB / 2.) / width).clamp(0., 1.))
}

fn line() -> Div {
    div()
        .absolute()
        .left_0()
        .top(px((BUTTON - LINE) / 2.))
        .h(px(LINE))
        .rounded_full()
}

impl XbabelHubView {
    /// The player of the recording at `url`, in the stream.
    pub(super) fn render_voice_note(
        &self,
        url: &str,
        seconds: u32,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        let player = self.render_voice_player(url, seconds, cx);
        div()
            .w(px(CARD_WIDTH))
            .max_w_full()
            .child(player)
            .into_any_element()
    }

    /// The player as wide as what holds it.
    pub(super) fn render_voice_player(
        &self,
        url: &str,
        seconds: u32,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        let view = self.hub.voice_player(url, seconds);
        let icon = match view.button {
            VoiceButton::Play => surface::LucideIcon::Play,
            VoiceButton::Pause => surface::LucideIcon::Pause,
            VoiceButton::Retry => surface::LucideIcon::RotateCcw,
        };
        let hover = surface_rgba(surface::ObsidianElevation::Hover.color());
        let text = surface_rgba(surface::ObsidianText::Primary.color());
        let played = url.to_owned();
        let label = view.label;
        let button = div()
            .spoken(
                SharedString::from(format!("voice-play-{url}")),
                Role::Button,
                label,
            )
            .debug_selector(|| "voice-play".into())
            .size(px(BUTTON))
            .flex_none()
            .flex()
            .items_center()
            .justify_center()
            .rounded_full()
            .bg(hover)
            .when(view.loading, |button| button.opacity(0.5))
            .cursor_pointer()
            .tooltip(move |window, cx| {
                gpui_kit::component::tooltip::Tooltip::new(label).build(window, cx)
            })
            .on_click(cx.listener(move |this, _, _, cx| {
                cx.stop_propagation();
                this.hub.toggle_voice_playback(&played);
                this.follow_voice_messages(cx);
                cx.notify();
            }))
            .child(svg().path(icon.asset_path()).size(px(15.)).text_color(text));
        let card = h_flex()
            .w_full()
            .items_center()
            .gap(px(12.))
            .p(px(8.))
            .rounded(px(8.))
            .bg(surface_rgba(surface::ObsidianElevation::Elevated.color()))
            .border_1()
            .border_color(surface_rgba(surface::ObsidianBorder::Default.color()))
            .text_size(px(12.))
            .text_color(text)
            .child(button);
        match view.failure {
            Some(sentence) => card.child(
                div()
                    .debug_selector(|| "voice-failed".into())
                    .flex_1()
                    .min_w_0()
                    .child(sentence),
            ),
            None => card
                .child(self.render_voice_track(url, seconds, view.share, cx))
                .child(div().flex_none().child(view.time_left)),
        }
        .into_any_element()
    }

    fn render_voice_track(
        &self,
        url: &str,
        seconds: u32,
        share: f32,
        cx: &mut Context<Self>,
    ) -> Spoken {
        let bounds: Rc<Cell<Bounds<Pixels>>> = Rc::default();
        let seen = Rc::clone(&bounds);
        let gold = surface_rgba(surface::ObsidianAccent::Champagne.color());
        let rest = surface_rgba(surface::ObsidianText::Muted.color());
        let (pressed, dragged) = (url.to_owned(), url.to_owned());
        let drag_bounds = Rc::clone(&bounds);
        div()
            .spoken(
                SharedString::from(format!("voice-track-{url}")),
                Role::Slider,
                self.hub.voice_track_label(),
            )
            .aria_numeric_value(f64::from(share) * f64::from(seconds))
            .debug_selector(|| "voice-track".into())
            .relative()
            .flex_1()
            .min_w_0()
            .h(px(BUTTON))
            .cursor_pointer()
            .child(
                canvas(move |bounds, _, _| seen.set(bounds), |_, _, _, _| {})
                    .absolute()
                    .size_full(),
            )
            .child(line().w_full().bg(rest))
            .child(line().w(relative(share)).bg(gold))
            .child(
                div().absolute().left_0().right(px(THUMB)).h_full().child(
                    div()
                        .absolute()
                        .left(relative(share))
                        .top(px((BUTTON - THUMB) / 2.))
                        .size(px(THUMB))
                        .rounded_full()
                        .bg(gold),
                ),
            )
            .on_mouse_down(
                MouseButton::Left,
                cx.listener(move |this, event: &MouseDownEvent, window, cx| {
                    window.prevent_default();
                    cx.stop_propagation();
                    if let Some(share) = share_at(event.position.x, bounds.get()) {
                        this.hub.seek_voice_playback(&pressed, seconds, share);
                        cx.notify();
                    }
                }),
            )
            .on_mouse_move(cx.listener(move |this, event: &MouseMoveEvent, _, cx| {
                if event.pressed_button == Some(MouseButton::Left)
                    && let Some(share) = share_at(event.position.x, drag_bounds.get())
                {
                    cx.stop_propagation();
                    this.hub.seek_voice_playback(&dragged, seconds, share);
                    cx.notify();
                }
            }))
            // The message row around the track selects its message on a click.
            .on_click(|_, _, cx| cx.stop_propagation())
    }

    /// Paints the time and the levels while a recording or a player moves; one timer at a time.
    pub(super) fn follow_voice_messages(&mut self, cx: &mut Context<Self>) {
        if !self.hub.claim_voice_timer() {
            return;
        }
        cx.spawn(async move |this, cx| {
            loop {
                cx.background_executor().timer(STEP).await;
                let goes_on = this.update(cx, |view, cx| {
                    view.poll_chat_media(cx);
                    view.hub.poll_voice_messages();
                    cx.notify();
                    view.hub.keep_voice_timer()
                });
                if !goes_on.unwrap_or(false) {
                    return;
                }
            }
        })
        .detach();
    }
}

#[cfg(test)]
mod tests {
    use super::share_at;
    use gpui_kit::{Bounds, point, px, size};

    #[test]
    fn a_click_on_the_track_is_a_share_of_it() {
        let bounds = Bounds::new(point(px(100.), px(0.)), size(px(214.), px(32.)));
        assert_eq!(share_at(px(207.), bounds), Some(0.5));
        assert_eq!(share_at(px(90.), bounds), Some(0.));
        assert_eq!(share_at(px(400.), bounds), Some(1.));
        assert_eq!(share_at(px(0.), Bounds::default()), None);
    }
}
