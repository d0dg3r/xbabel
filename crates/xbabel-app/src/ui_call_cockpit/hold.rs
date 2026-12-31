//! **Hold** on the call dock: «Halten» / «Hold» and «Fortsetzen» / «Resume» from the **Hub**.

use super::*;

impl XbabelHubView {
    pub(super) fn render_call_hold_button(
        &self,
        account_id: &AccountId,
        cx: &mut Context<Self>,
    ) -> Option<AnyElement> {
        let hold = self.hub.call_hold_view()?;
        let hold_id = account_id.clone();
        let body = self.shell_face(surface::ShellPage::Calls, surface::ShellStep::Body);
        let meta = self.shell_face(surface::ShellPage::Calls, surface::ShellStep::Meta);
        let dock_surface = surface::call_control_dock_surface();
        let button_hover_bg = surface_rgba(dock_surface.button_hover_bg);
        let icon_primary = surface_rgba(surface::ObsidianText::Primary.color());
        Some(
            v_flex()
                .items_center()
                .gap_1()
                .children(hold.status.map(|status| {
                    div()
                        .text_xs()
                        .text_color(icon_primary)
                        .child(Self::shell_text(meta, status))
                }))
                .children(hold.failure.map(|failure| {
                    div()
                        .text_xs()
                        .text_color(icon_primary)
                        .child(Self::shell_text(meta, failure))
                }))
                .child(
                    div()
                        .spoken("call-dock-hold", Role::Button, hold.button_label)
                        .aria_toggled(hold.held_here.into())
                        .flex()
                        .items_center()
                        .justify_center()
                        .h(px(32.))
                        .px_3()
                        .rounded_full()
                        .cursor_pointer()
                        .hover(move |s| s.bg(button_hover_bg))
                        .on_click(cx.listener(move |this, _, _, cx| {
                            this.apply_call_dock_action(&hold_id, CallDockAction::ToggleHold, cx);
                        }))
                        .child(Self::shell_text(body, hold.button_label)),
                )
                .into_any_element(),
        )
    }
}
