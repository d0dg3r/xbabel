//! The composer while a voice message is recorded or waits for a click: it stands in place of
//! the text field, and a typed text stays (teams-engine-upstream-wave-3 11).

use super::message_actions::{stream_bar, stream_link};
use super::*;
use crate::controller::voice_message::{VOICE_DRAFT, VoiceComposer};

/// The height of the loudest level.
const LEVEL_HEIGHT: f32 = 24.;

/// Speech is mostly quiet: the root keeps its levels visible.
fn level_height(level: f32) -> f32 {
    (level.clamp(0., 1.).sqrt() * LEVEL_HEIGHT).max(4.)
}

/// A button of the recording; `gold` marks the one that sends.
fn voice_button(
    id: &'static str,
    label: &'static str,
    gold: bool,
    on_click: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static,
) -> Spoken {
    let (fill, ink) = if gold {
        (
            surface::ObsidianAccent::Champagne.color(),
            surface::ObsidianAccent::OnChampagne.color(),
        )
    } else {
        (
            surface::ObsidianElevation::Hover.color(),
            surface::ObsidianText::Primary.color(),
        )
    };
    div()
        .spoken(id, Role::Button, label)
        .debug_selector(|| id.into())
        .h(px(28.))
        .px(px(12.))
        .rounded(px(6.))
        .flex()
        .items_center()
        .bg(surface_rgba(fill))
        .text_size(px(12.))
        .font_weight(FontWeight::SEMIBOLD)
        .text_color(surface_rgba(ink))
        .cursor_pointer()
        .on_click(on_click)
        .child(label)
}

fn levels_strip(time: String, levels: Vec<f32>) -> Div {
    let gold = surface_rgba(surface::ObsidianAccent::Champagne.color());
    let bars = levels.into_iter().map(move |level| {
        div()
            .w(px(3.))
            .h(px(level_height(level)))
            .rounded_full()
            .bg(gold)
    });
    let red = surface_rgba(surface::status(surface::StatusRole::Error).color);
    h_flex()
        .debug_selector(|| "voice-recording".into())
        .h(px(LEVEL_HEIGHT))
        .items_center()
        .gap(px(10.))
        .text_size(px(12.5))
        .text_color(surface_rgba(surface::ObsidianText::Primary.color()))
        .child(div().size(px(8.)).flex_none().rounded_full().bg(red))
        .child(div().flex_none().child(time))
        .child(
            h_flex()
                .min_w_0()
                .overflow_hidden()
                .items_center()
                .gap(px(2.))
                .children(bars),
        )
}

impl XbabelHubView {
    /// The microphone beside the other tools of the composer.
    pub(super) fn render_voice_record_button(&self, cx: &mut Context<Self>) -> Option<AnyElement> {
        if !self.hub.offers_voice_message() {
            return None;
        }
        let label = self.hub.voice_record_label();
        let (rest, bright) = (
            surface_rgba(surface::ObsidianText::Secondary.color()),
            surface_rgba(surface::ObsidianText::Primary.color()),
        );
        let hover = surface_rgba(surface::ObsidianElevation::Hover.color());
        Some(
            div()
                .spoken("chat-record-voice", Role::Button, label)
                .debug_selector(|| "chat-record-voice".into())
                .size(px(28.))
                .rounded(px(6.))
                .flex()
                .items_center()
                .justify_center()
                .hover(move |style| style.bg(hover).text_color(bright))
                .cursor_pointer()
                .tooltip(move |window, cx| {
                    gpui_kit::component::tooltip::Tooltip::new(label).build(window, cx)
                })
                .on_click(cx.listener(|this, _, _, cx| {
                    this.hub.start_voice_recording();
                    this.follow_voice_messages(cx);
                    cx.notify();
                }))
                .child(
                    svg()
                        .path(surface::LucideIcon::Mic.asset_path())
                        .size(px(15.))
                        .text_color(rest),
                )
                .into_any_element(),
        )
    }

    /// The recording in place of the text field and its tools; `None` leaves them.
    pub(super) fn render_voice_composer(&self, cx: &mut Context<Self>) -> Option<AnyElement> {
        let composer = self.hub.voice_composer()?;
        let discard = voice_button(
            "voice-discard",
            self.hub.chats_pending_discard_label(),
            false,
            cx.listener(|this, _, _, cx| {
                this.hub.discard_voice_recording();
                cx.notify();
            }),
        );
        let send = voice_button(
            "voice-send",
            self.hub.chats_send_label(),
            true,
            cx.listener(|this, _, _, cx| {
                this.hub.send_voice_message();
                this.follow_voice_messages(cx);
                cx.notify();
            }),
        );
        let (shown, middle) = match composer {
            VoiceComposer::Recording { time, levels } => {
                let stop = voice_button(
                    "voice-stop",
                    self.hub.voice_stop_label(),
                    false,
                    cx.listener(|this, _, _, cx| {
                        this.hub.stop_voice_recording();
                        this.follow_voice_messages(cx);
                        cx.notify();
                    }),
                );
                let strip = levels_strip(time, levels).into_any_element();
                (strip, Some(stop))
            }
            VoiceComposer::Finishing => {
                let text = div()
                    .h(px(LEVEL_HEIGHT))
                    .text_size(px(12.5))
                    .text_color(surface_rgba(surface::ObsidianText::Secondary.color()))
                    .child(self.hub.voice_finishing_text());
                (text.into_any_element(), None)
            }
            VoiceComposer::Ready { seconds } => {
                let again = voice_button(
                    "voice-again",
                    self.hub.voice_again_label(),
                    false,
                    cx.listener(|this, _, _, cx| {
                        this.hub.start_voice_recording();
                        this.follow_voice_messages(cx);
                        cx.notify();
                    }),
                );
                let player = self.render_voice_player(VOICE_DRAFT, seconds, cx);
                (player, Some(again))
            }
        };
        Some(
            v_flex()
                .w_full()
                .px(px(12.))
                .pt(px(12.))
                .pb(px(8.))
                .gap(px(12.))
                .child(shown)
                .child(
                    h_flex()
                        .w_full()
                        .justify_between()
                        .child(discard)
                        .child(h_flex().gap(px(6.)).children(middle).child(send)),
                )
                .into_any_element(),
        )
    }

    /// The sentence after a recording that gave no file.
    pub(super) fn render_voice_notice(&self, cx: &mut Context<Self>) -> Option<AnyElement> {
        let notice = self.hub.voice_notice()?;
        let close = stream_link("voice-notice-close".into(), notice.button).on_click(cx.listener(
            |this, _, _, cx| {
                this.hub.close_voice_notice();
                cx.notify();
            },
        ));
        Some(stream_bar("voice-notice", notice.text, close).into_any_element())
    }
}
