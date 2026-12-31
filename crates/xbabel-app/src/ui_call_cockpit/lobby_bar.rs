//! The lobby bar on the media stage: each waiting **Participant** marked «Wartet» with
//! «Zulassen», and «Alle zulassen». The text and the admitting come from the **Hub**.

use super::*;

impl XbabelHubView {
    pub(super) fn render_call_lobby_bar(
        &self,
        paints: &[surface::ShellActionPaint],
        cx: &mut Context<Self>,
    ) -> Option<AnyElement> {
        let lobby = self.hub.call_lobby_view()?;
        let body = self.shell_face(surface::ShellPage::Calls, surface::ShellStep::Body);
        let meta = self.shell_face(surface::ShellPage::Calls, surface::ShellStep::Meta);
        let calls_surface = surface::calls_obsidian_surface();
        let rows = lobby.rows.into_iter().enumerate().map(|(index, row)| {
            let participant_id = row.participant_id.clone();
            let spoken = [
                Some(row.display_name.as_str()),
                row.origin_mark,
                Some(row.waiting_label),
            ]
            .into_iter()
            .flatten()
            .collect::<Vec<_>>()
            .join(", ");
            h_flex()
                .spoken(("call-lobby-row", index), Role::Status, spoken)
                .gap_2()
                .items_center()
                .child(Self::shell_text(body, row.display_name))
                .children(row.origin_mark.map(|mark| {
                    let color = surface_rgba(surface::ObsidianText::Secondary.color());
                    super::tile_marks::origin_badge(mark, color)
                }))
                .child(Self::shell_text(meta, row.waiting_label))
                .child(Self::shell_action(
                    ("call-lobby-admit", index),
                    row.admit_label,
                    surface::ShellAction::Answer,
                    paints,
                    move |this, _, _cx| {
                        this.stage_status = this
                            .hub
                            .admit_call_participant(&participant_id)
                            .err()
                            .map(|err| this.hub.settings_shown_message(&err.to_string()));
                    },
                    cx,
                ))
        });
        Some(
            v_flex()
                .id("call-lobby-bar")
                .flex_none()
                .gap_1p5()
                .px_3()
                .py_2()
                .rounded_md()
                .bg(surface_rgba(calls_surface.card_bg))
                .border_1()
                .border_color(surface_rgba(calls_surface.border_default))
                .children(rows)
                .when_some(lobby.failure, |bar, failure| {
                    bar.child(Self::shell_text(meta, failure))
                })
                .child(Self::shell_action(
                    "call-lobby-admit-all",
                    lobby.admit_all_label,
                    surface::ShellAction::Answer,
                    paints,
                    |this, _, _cx| {
                        this.stage_status = this
                            .hub
                            .admit_all_call_participants()
                            .err()
                            .map(|err| this.hub.settings_shown_message(&err.to_string()));
                    },
                    cx,
                ))
                .into_any_element(),
        )
    }
}
