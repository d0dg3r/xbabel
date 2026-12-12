//! «Einladungen eintragen in» on the IMAP mail **Account** card: a switch and the calendars
//! that can be the **InvitationCalendar**. The Hub hands every line and the selection; a click
//! saves the choice through the Hub and starts a sync, so the 30-day search runs at once.
//! Beneath, the SMTP server for the replies to **Invitation**s: one text field, bound to the
//! IMAP **MailSource** of the **Account** shown, saved on Enter or when it loses focus.

use super::*;

/// The SMTP host field of the IMAP mail **Account** card.
pub(crate) struct SmtpHostField {
    pub(crate) input: Entity<InputState>,
    /// The IMAP **MailSource** whose host the field shows.
    bound: Option<String>,
    _sub: Subscription,
}

impl SmtpHostField {
    pub(crate) fn new(window: &mut Window, cx: &mut Context<XbabelHubView>) -> Self {
        let input = cx.new(|cx| InputState::new(window, cx));
        let _sub = cx.subscribe_in(
            &input,
            window,
            |this: &mut XbabelHubView, _, event: &InputEvent, window, cx| {
                if matches!(event, InputEvent::PressEnter { .. } | InputEvent::Blur) {
                    this.commit_smtp_host_field(window, cx);
                }
            },
        );
        Self {
            input,
            bound: None,
            _sub,
        }
    }
}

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
                let smtp_host = if self.smtp_host_field.bound.as_deref() == Some(&mail_source_id) {
                    Input::new(&self.smtp_host_field.input).into_any_element()
                } else {
                    div().child(card.smtp_host.clone()).into_any_element()
                };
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
                    .child(
                        div()
                            .font_family(body.family)
                            .font_weight(FontWeight(f32::from(body.weight)))
                            .text_size(px(f32::from(body.size_px)))
                            .text_color(Self::settings_rgba(body.color))
                            .child(card.smtp_host_label.clone()),
                    )
                    .child(smtp_host)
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

    /// The IMAP **MailSource** the shown **Account** draws first, and its SMTP host.
    fn shown_smtp_host(&self) -> Option<(String, String)> {
        let detail = self.hub.settings_account_detail()?;
        self.hub
            .settings_invitation_calendar_cards(&detail.account_id)
            .into_iter()
            .next()
            .map(|card| (card.mail_source_id, card.smtp_host))
    }

    /// Before a frame: when the shown **Account** has another IMAP **MailSource** than the field
    /// holds, fill the field with its SMTP host on the next frame.
    pub(crate) fn schedule_smtp_host_sync(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let shown = self
            .shown_smtp_host()
            .map(|(mail_source_id, _)| mail_source_id);
        if shown.is_some() && shown != self.smtp_host_field.bound {
            cx.on_next_frame(window, |this: &mut Self, window, cx| {
                this.sync_smtp_host_field(window, cx);
                cx.notify();
            });
        }
    }

    fn sync_smtp_host_field(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let Some((mail_source_id, host)) = self.shown_smtp_host() else {
            return;
        };
        self.smtp_host_field.bound = Some(mail_source_id);
        self.smtp_host_field.input.update(cx, |input, cx| {
            input.set_value(host, window, cx);
        });
    }

    /// Saves the typed SMTP host through the Hub and shows what the Hub kept (blank: the IMAP
    /// host again).
    fn commit_smtp_host_field(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let Some(mail_source_id) = self.smtp_host_field.bound.clone() else {
            return;
        };
        let typed = self.smtp_host_field.input.read(cx).value().to_string();
        if let Err(err) = self.hub.set_mail_smtp_host(&mail_source_id, &typed) {
            self.onboarding_status = Some(onboarding_notice(
                self.hub.visible_failure(&err.to_string()),
                true,
            ));
        }
        self.smtp_host_field.bound = None;
        self.sync_smtp_host_field(window, cx);
        cx.notify();
    }
}
