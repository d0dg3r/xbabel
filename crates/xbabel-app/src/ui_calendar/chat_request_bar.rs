//! The line above the composer of a **Conversation** somebody new started. Its text and its
//! buttons come from the **Hub**.

use super::message_actions::stream_link;
use super::*;

impl XbabelHubView {
    pub(super) fn render_chat_request_bar(&self, cx: &mut Context<Self>) -> Option<AnyElement> {
        let request = self.hub.open_chat_request()?;
        let buttons = request.buttons.into_iter().map(|(button, label)| {
            let painted = format!("chat-request {button:?}");
            stream_link(painted.clone().into(), label)
                .debug_selector(move || painted)
                .on_click(cx.listener(move |this, click: &ClickEvent, _, cx| {
                    // The second click of a double click would answer an unread question.
                    if click.click_count() == 1 {
                        this.hub.press_chat_request_button(button);
                        cx.notify();
                    }
                }))
        });
        Some(
            v_flex()
                .id("chat-request-bar")
                .w_full()
                .gap(px(4.))
                .px(px(12.))
                .py(px(8.))
                .rounded(px(8.))
                .bg(surface_rgba(surface::ObsidianElevation::Elevated.color()))
                .border_1()
                .border_color(surface_rgba(surface::ObsidianBorder::Default.color()))
                .child(
                    div()
                        .text_size(px(12.5))
                        .text_color(surface_rgba(surface::ObsidianText::Primary.color()))
                        .child(request.text),
                )
                .child(h_flex().gap(px(8.)).children(buttons))
                .into_any_element(),
        )
    }
}
