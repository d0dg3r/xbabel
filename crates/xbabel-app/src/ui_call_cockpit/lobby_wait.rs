//! The cockpit while this **Account** waits in a Teams Org **Lobby**: the waiting line
//! and hangup. The text and the hangup come from the **Hub**. Jitsi wait stays in
//! `jitsi_wait.rs`.

use super::*;

impl XbabelHubView {
    pub(crate) fn render_org_lobby_wait(&self, cx: &mut Context<Self>) -> Option<impl IntoElement> {
        let wait = self.hub.call_lobby_wait_view()?;
        let paints = self.chats_and_calls_paints();
        let body = self.shell_face(surface::ShellPage::Calls, surface::ShellStep::Body);
        let calls_surface = surface::calls_obsidian_surface();
        let hangup_id = wait.account_id.clone();
        Some(
            v_flex()
                .id("org-lobby-wait")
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
                .child(Self::shell_text(body, wait.title))
                .child(Self::shell_action(
                    "org-lobby-wait-hangup",
                    wait.hangup_label,
                    surface::ShellAction::Hangup,
                    &paints,
                    move |this, _, cx| {
                        let _ = this.hub.hangup_call(&hangup_id);
                        cx.notify();
                    },
                    cx,
                )),
        )
    }
}
