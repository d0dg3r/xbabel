//! The bar on the media stage that asks somebody who is alone in a meeting whether to stay.
//! The text and the answer come from the **Hub**.

use super::*;

impl XbabelHubView {
    pub(super) fn render_call_alone_bar(
        &self,
        paints: &[surface::ShellActionPaint],
        cx: &mut Context<Self>,
    ) -> Option<AnyElement> {
        let question = self.hub.call_alone_view()?;
        let body = self.shell_face(surface::ShellPage::Calls, surface::ShellStep::Body);
        let calls_surface = surface::calls_obsidian_surface();
        let account_id = question.account_id;
        let answers = h_flex()
            .gap_2()
            .child(Self::shell_action(
                "call-alone-stay",
                question.stay_label,
                surface::ShellAction::Answer,
                paints,
                |this, _, cx| {
                    this.hub.stay_alone_in_meeting();
                    cx.notify();
                },
                cx,
            ))
            .child(Self::shell_action(
                "call-alone-hangup",
                question.hangup_label,
                surface::ShellAction::Hangup,
                paints,
                move |this, _, cx| {
                    this.apply_call_dock_action(&account_id, CallDockAction::HangUp, cx);
                },
                cx,
            ));
        Some(
            v_flex()
                .spoken("call-alone-bar", Role::Status, question.text.clone())
                .flex_none()
                .gap_1p5()
                .px_3()
                .py_2()
                .rounded_md()
                .bg(surface_rgba(calls_surface.card_bg))
                .border_1()
                .border_color(surface_rgba(calls_surface.border_default))
                .child(Self::shell_text(body, question.text))
                .child(answers)
                .into_any_element(),
        )
    }
}
