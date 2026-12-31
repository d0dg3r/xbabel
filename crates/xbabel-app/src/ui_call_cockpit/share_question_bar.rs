//! The bar on the media stage that asks before a share ends the presentation of another
//! **Participant**. The text and the answer come from the **Hub**.

use super::*;

impl XbabelHubView {
    pub(super) fn render_call_share_question_bar(
        &self,
        paints: &[surface::ShellActionPaint],
        cx: &mut Context<Self>,
    ) -> Option<AnyElement> {
        let question = self.hub.call_share_question_view()?;
        let body = self.shell_face(surface::ShellPage::Calls, surface::ShellStep::Body);
        let calls_surface = surface::calls_obsidian_surface();
        let answers = h_flex()
            .gap_2()
            .child(Self::shell_action(
                "call-share-question-confirm",
                question.confirm_label,
                surface::ShellAction::Answer,
                paints,
                |this, _, cx| {
                    this.stage_status = this
                        .hub
                        .confirm_call_share_question()
                        .err()
                        .map(|err| this.hub.settings_shown_message(&err.to_string()));
                    this.sync_call_pictures(cx);
                    cx.notify();
                },
                cx,
            ))
            .child(Self::shell_action(
                "call-share-question-cancel",
                question.cancel_label,
                surface::ShellAction::Back,
                paints,
                |this, _, cx| {
                    this.hub.cancel_call_share_question();
                    cx.notify();
                },
                cx,
            ));
        Some(
            v_flex()
                .spoken(
                    "call-share-question-bar",
                    Role::Status,
                    question.detail.clone(),
                )
                .flex_none()
                .gap_1p5()
                .px_3()
                .py_2()
                .rounded_md()
                .bg(surface_rgba(calls_surface.card_bg))
                .border_1()
                .border_color(surface_rgba(calls_surface.border_default))
                .child(Self::shell_text(body, question.detail))
                .child(answers)
                .into_any_element(),
        )
    }
}
