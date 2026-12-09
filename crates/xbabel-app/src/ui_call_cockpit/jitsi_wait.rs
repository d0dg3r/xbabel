//! The cockpit while a native Jitsi join waits: the room password field, or «Warten auf
//! Gastgeber». The text comes from the **Hub**; the password lives only in the input field.

use super::*;
use controller::JitsiJoinPrompt;

/// A button on the waiting cockpit.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum JitsiWaitAction {
    Submit,
    Cancel,
}

/// Hand the click to the **Hub**. Returns the error line to show, if the retry failed.
pub(crate) fn dispatch_jitsi_wait_action(
    hub: &mut HubController,
    action: JitsiWaitAction,
    password: &str,
) -> Option<String> {
    match action {
        JitsiWaitAction::Submit => hub
            .submit_jitsi_password(password)
            .err()
            .map(|err| hub.settings_shown_message(&err.to_string())),
        JitsiWaitAction::Cancel => {
            hub.cancel_jitsi_join();
            None
        }
    }
}

impl XbabelHubView {
    pub(crate) fn render_jitsi_join_wait(
        &self,
        prompt: JitsiJoinPrompt,
        cx: &mut Context<Self>,
    ) -> impl IntoElement {
        let paints = self.chats_and_calls_paints();
        let meta = self.shell_face(surface::ShellPage::Calls, surface::ShellStep::Meta);
        let body = self.shell_face(surface::ShellPage::Calls, surface::ShellStep::Body);
        let calls_surface = surface::calls_obsidian_surface();
        let password_input = self.jitsi_password_input.clone();
        let submit = prompt.submit_label.map(|label| {
            Self::shell_action(
                "jitsi-password-submit",
                label,
                surface::ShellAction::PlaceCall,
                &paints,
                move |this, window, cx| {
                    let password = password_input.read(cx).value().to_string();
                    // The field is emptied at once: the password is not kept on screen.
                    password_input.update(cx, |input, cx| input.set_value("", window, cx));
                    this.stage_status = dispatch_jitsi_wait_action(
                        &mut this.hub,
                        JitsiWaitAction::Submit,
                        &password,
                    );
                },
                cx,
            )
        });
        v_flex()
            .id("jitsi-join-wait")
            .flex_1()
            .min_h(px(320.))
            .m(px(24.))
            .rounded(px(10.))
            .bg(surface_rgba(calls_surface.stage_bg))
            .border_1()
            .border_color(surface_rgba(calls_surface.border_default))
            .items_center()
            .justify_center()
            .gap(px(14.))
            .child(Self::shell_text(body, prompt.title))
            .when_some(prompt.hint, |col, hint| {
                col.child(Self::shell_text(meta, hint))
            })
            .when(prompt.password_field, |col| {
                col.child(
                    div()
                        .w(px(280.))
                        .child(Input::new(&self.jitsi_password_input)),
                )
            })
            .child(h_flex().gap_2().children(submit).child(Self::shell_action(
                "jitsi-join-cancel",
                prompt.cancel_label,
                surface::ShellAction::Hangup,
                &paints,
                move |this, _, _cx| {
                    dispatch_jitsi_wait_action(&mut this.hub, JitsiWaitAction::Cancel, "");
                },
                cx,
            )))
    }
}
