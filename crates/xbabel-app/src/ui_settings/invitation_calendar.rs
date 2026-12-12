//! «Einladungen eintragen in» on the IMAP mail **Account** card: a switch and the calendars
//! that can be the **InvitationCalendar**. The Hub hands every line and the selection; a click
//! saves the choice through the Hub and starts a sync, so the 30-day search runs at once.

use super::*;

impl XbabelHubView {
    pub(super) fn render_invitation_calendar_cards(
        &self,
        account_id: &AccountId,
        cx: &mut Context<Self>,
    ) -> Vec<AnyElement> {
        let mut body = surface::settings_body();
        body.size_px = self.step_size(surface::ShellStep::Body);
        self.hub
            .settings_invitation_calendar_cards(account_id)
            .into_iter()
            .enumerate()
            .map(|(card_index, card)| {
                let mail_source_id = card.mail_source_id.clone();
                // The switch turns the offered calendar on, or the assignment off.
                let switched = if card.enabled {
                    None
                } else {
                    card.selected_source_id.clone()
                };
                let can_switch = card.enabled || switched.is_some();
                let switch = self.obsidian_switch(
                    ("invitation-calendar-toggle", card_index),
                    card.enabled,
                    card.label.clone(),
                    {
                        let mail_source_id = mail_source_id.clone();
                        move |this, _, cx| {
                            if can_switch {
                                this.choose_invitation_calendar(
                                    &mail_source_id,
                                    switched.clone(),
                                    cx,
                                );
                            }
                        }
                    },
                    cx,
                );
                let choices = card.choices.iter().enumerate().map(|(index, choice)| {
                    let mail_source_id = mail_source_id.clone();
                    let source_id = choice.source_id.clone();
                    let selected = card.selected_source_id.as_deref() == Some(&choice.source_id);
                    self.settings_labeled_choice_button(
                        ("invitation-calendar-choice", card_index * 100 + index),
                        choice.name.clone(),
                        choice.account_label.clone(),
                        selected,
                        move |this, _, cx| {
                            this.choose_invitation_calendar(
                                &mail_source_id,
                                Some(source_id.clone()),
                                cx,
                            );
                        },
                        cx,
                    )
                });
                v_flex()
                    .id(("settings-invitation-calendar", card_index))
                    .gap_2()
                    .child(
                        h_flex()
                            .items_center()
                            .justify_between()
                            .child(
                                div()
                                    .font_family(body.family)
                                    .font_weight(FontWeight(f32::from(body.weight)))
                                    .text_size(px(f32::from(body.size_px)))
                                    .text_color(Self::settings_rgba(body.color))
                                    .child(card.label.clone()),
                            )
                            .child(switch),
                    )
                    .child(h_flex().flex_wrap().gap_2().children(choices))
                    .into_any_element()
            })
            .collect()
    }

    /// Saves the **InvitationCalendar** choice; a calendar switched on starts a sync.
    fn choose_invitation_calendar(
        &mut self,
        mail_source_id: &str,
        calendar_source_id: Option<String>,
        cx: &mut Context<Self>,
    ) {
        let turned_on = calendar_source_id.is_some();
        match self
            .hub
            .set_mail_invitation_calendar(mail_source_id, calendar_source_id)
        {
            Ok(()) if turned_on => self.trigger_sync(cx),
            Ok(()) => {}
            Err(err) => {
                self.onboarding_status = Some(onboarding_notice(
                    self.hub.visible_failure(&err.to_string()),
                    true,
                ));
            }
        }
        cx.notify();
    }
}
