use super::*;

impl XbabelHubView {
    pub(crate) fn render_session_starts(
        &self,
        prefix: &'static str,
        cx: &mut Context<Self>,
    ) -> impl IntoElement {
        let specs: Vec<_> = self
            .hub
            .teams_session_specs()
            .into_iter()
            .filter(|spec| {
                self.hub
                    .chats_and_calls_offer_start_control(&spec.account_id)
            })
            .collect();
        h_flex()
            .gap_2()
            .children(specs.into_iter().enumerate().map(|(idx, spec)| {
                let kind = self.hub.session_kind_label(spec.kind);
                let label = format!(
                    "{kind} · {}",
                    self.hub.account_display_name(&spec.account_id)
                );
                let account_id = spec.account_id.clone();
                Self::pill_button(
                    (prefix, idx),
                    label,
                    false,
                    move |this, _, cx| {
                        this.hub.open_teams_window_from_chats_or_calls(&account_id);
                        cx.notify();
                    },
                    cx,
                )
            }))
    }

    pub(crate) fn render_chats(&mut self, cx: &mut Context<Self>) -> impl IntoElement {
        let sheet = self
            .hub
            .person_sheet()
            .is_some()
            .then(|| self.render_person_sheet(cx).into_any_element());
        let conversations = self.hub.visible_conversations();
        let thread = self.hub.open_thread().cloned();
        v_flex()
            .flex_1()
            .gap_2()
            .child(self.render_session_starts("chat-session", cx))
            .child(Self::pill_button(
                "chat-refresh",
                self.hub.chats_refresh_label(),
                false,
                |this, _, cx| {
                    this.hub.refresh_live_inbox_at(Local::now().hour() as u8);
                    cx.notify();
                },
                cx,
            ))
            .children(
                self.hub
                    .chat_error()
                    .map(|err| div().text_xs().text_color(rgb(GOLD)).child(err.to_string())),
            )
            .children(sheet)
            .child(if let Some(thread) = thread {
                let title = conversations
                    .iter()
                    .copied()
                    .find(|chat| chat.id == thread.conversation_id)
                    .map(|chat| chat.title.clone())
                    .unwrap_or_else(|| self.hub.chats_untitled_label().into());
                let peer_title = title.clone();
                let conversation_id = thread.conversation_id.clone();
                let is_group = conversations
                    .iter()
                    .copied()
                    .find(|chat| chat.id == conversation_id)
                    .is_some_and(|chat| chat.kind == xbabel_core::ConversationKind::Group);
                let show_babelfish = crate::babelfish::babelfish_actions_visible(self.hub.config());
                v_flex()
                    .gap_2()
                    .child(
                        h_flex()
                            .items_center()
                            .justify_between()
                            .child(div().text_sm().font_semibold().child(title))
                            .child(
                                h_flex()
                                    .gap_2()
                                    .when(show_babelfish, |el| {
                                        el.child(
                                            h_flex()
                                                .id("babelfish-actions")
                                                .gap_2()
                                                .child(Self::pill_button(
                                                    "chat-babelfish-summary",
                                                    self.hub.chats_summarize_label(),
                                                    false,
                                                    |this, _, cx| {
                                                        match crate::babelfish::babelfish_ui_outcome(
                                                            this.hub.summarize_open_thread(),
                                                        ) {
                                                            crate::babelfish::BabelfishUiOutcome::DraftCreated { draft_id } => {
                                                                this.stage_status = None;
                                                                this.hub.select_draft(Some(&draft_id));
                                                                this.hub.set_section(HubSection::Drafts);
                                                            }
                                                            crate::babelfish::BabelfishUiOutcome::Failed { message } => {
                                                                this.stage_status = Some(message);
                                                            }
                                                        }
                                                        cx.notify();
                                                    },
                                                    cx,
                                                ))
                                                .child(Self::pill_button(
                                                    "chat-babelfish-translate",
                                                    self.hub.chats_translate_label(),
                                                    false,
                                                    |this, _, cx| {
                                                        match crate::babelfish::babelfish_ui_outcome(
                                                            this.hub.translate_open_thread(None),
                                                        ) {
                                                            crate::babelfish::BabelfishUiOutcome::DraftCreated { draft_id } => {
                                                                this.stage_status = None;
                                                                this.hub.select_draft(Some(&draft_id));
                                                                this.hub.set_section(HubSection::Drafts);
                                                            }
                                                            crate::babelfish::BabelfishUiOutcome::Failed { message } => {
                                                                this.stage_status = Some(message);
                                                            }
                                                        }
                                                        cx.notify();
                                                    },
                                                    cx,
                                                )),
                                        )
                                    })
                                    .child(Self::pill_button(
                                        "chat-mails",
                                        self.hub.chats_mails_label(),
                                        false,
                                        move |this, _, cx| {
                                            if is_group {
                                                // Group chats require picking a participant first.
                                                let _ = this
                                                    .hub
                                                    .open_person_sheet_from_group_requires_pick();
                                                this.hub.open_person_sheet_for_participant(
                                                    &peer_title,
                                                    None,
                                                    Utc::now().timestamp(),
                                                );
                                            } else {
                                                this.hub.open_person_sheet_for_participant(
                                                    &peer_title,
                                                    None,
                                                    Utc::now().timestamp(),
                                                );
                                            }
                                            cx.notify();
                                        },
                                        cx,
                                    ))
                                    .child(Self::pill_button(
                                        "chat-back",
                                        self.hub.chats_back_label(),
                                        false,
                                        |this, _, cx| {
                                            this.hub.close_thread();
                                            cx.notify();
                                        },
                                        cx,
                                    )),
                            ),
                    )
                    .children(
                        thread
                            .lines
                            .into_iter()
                            .map(|line| div().text_sm().child(line.body)),
                    )
                    .child(Input::new(&self.chat_draft))
                    .child(Self::pill_button(
                        "chat-send",
                        self.hub.chats_send_label(),
                        false,
                        move |this, window, cx| {
                            let text = this.chat_draft.read(cx).value().trim().to_string();
                            if text.is_empty() {
                                return;
                            }
                            if this
                                .hub
                                .send_conversation_text(&conversation_id, &text)
                                .is_ok()
                            {
                                this.chat_draft.update(cx, |input, cx| {
                                    input.set_value("", window, cx);
                                });
                            }
                            cx.notify();
                        },
                        cx,
                    ))
                    .into_any_element()
            } else if conversations.is_empty() {
                div()
                    .text_sm()
                    .text_color(rgb(TEXT_MUTED))
                    .child(self.hub.chats_empty_label())
                    .into_any_element()
            } else {
                v_flex()
                    .gap_2()
                    .children(
                        conversations
                            .iter()
                            .copied()
                            .enumerate()
                            .map(|(idx, chat)| {
                                let badge = self.hub.account_display_name(&chat.account_id);
                                let presence = chat
                                    .presence
                                    .or_else(|| self.hub.account_presence(&chat.account_id))
                                    .map(|status| self.hub.presence_label(status).to_string())
                                    .unwrap_or_else(|| "—".into());
                                let chat_id = chat.id.clone();
                                let can_call = self.hub.can_place_call(&chat.id);
                                div()
                                    .id(("chat-row", idx))
                                    .p_3()
                                    .rounded_md()
                                    .bg(rgb(PANEL_BG))
                                    .border_1()
                                    .border_color(rgb(BORDER_HEX))
                                    .cursor_pointer()
                                    .on_click(cx.listener(move |this, _, _, cx| {
                                        let _ = this.hub.open_conversation(&chat_id);
                                        cx.notify();
                                    }))
                                    .child(
                                        h_flex()
                                            .items_center()
                                            .justify_between()
                                            .gap_2()
                                            .child(
                                                div()
                                                    .text_sm()
                                                    .font_semibold()
                                                    .child(chat.title.clone()),
                                            )
                                            .child(
                                                h_flex()
                                                    .gap_2()
                                                    .items_center()
                                                    .child(
                                                        div()
                                                            .text_xs()
                                                            .px_2()
                                                            .rounded_full()
                                                            .bg(rgb(BORDER_HEX))
                                                            .child(badge),
                                                    )
                                                    .child(
                                                        div()
                                                            .text_xs()
                                                            .text_color(rgb(TEXT_MUTED))
                                                            .child(presence),
                                                    )
                                                    .child(
                                                        div()
                                                            .text_xs()
                                                            .text_color(rgb(GOLD))
                                                            .child(chat.unread_count.to_string()),
                                                    ),
                                            ),
                                    )
                                    .child(
                                        div()
                                            .text_xs()
                                            .text_color(rgb(TEXT_MUTED))
                                            .child(chat.latest_line.clone()),
                                    )
                                    .when(can_call, |row| {
                                        let call_id = chat.id.clone();
                                        row.child(Self::pill_button(
                                            ("chat-call", idx),
                                            self.hub.chats_place_call_label(),
                                            false,
                                            move |this, _, cx| {
                                                let _ = this.hub.place_call(&call_id);
                                                cx.notify();
                                            },
                                            cx,
                                        ))
                                    })
                            }),
                    )
                    .into_any_element()
            })
    }

    pub(crate) fn render_call_banner(&self, cx: &mut Context<Self>) -> impl IntoElement {
        let banner = self.hub.call_banner().cloned();
        let actions = self.hub.call_actions();
        if let Some(banner) = banner {
            let account_id = banner.account_id.clone();
            let answer_id = account_id.clone();
            let reject_id = account_id.clone();
            let mute_id = account_id.clone();
            let hangup_id = account_id.clone();
            let name = self.hub.account_display_name(&account_id);
            let title = self.hub.call_banner_label(banner.state, &name);
            let answer_label = self.hub.calls_answer_label();
            let reject_label = self.hub.calls_reject_label();
            let mute_label = self.hub.calls_mute_label();
            let hangup_label = self.hub.calls_hangup_label();
            h_flex()
                .p_3()
                .rounded_md()
                .bg(rgb(AMBER_WARN_BG))
                .border_1()
                .border_color(rgb(GOLD))
                .items_center()
                .justify_between()
                .gap_3()
                .child(div().text_sm().font_semibold().child(title))
                .child(
                    h_flex()
                        .gap_2()
                        .when(actions.answer, |row| {
                            row.child(Self::pill_button(
                                "call-answer",
                                answer_label,
                                true,
                                move |this, _, cx| {
                                    let _ = this.hub.answer_call(&answer_id);
                                    cx.notify();
                                },
                                cx,
                            ))
                        })
                        .when(actions.reject, |row| {
                            row.child(Self::pill_button(
                                "call-reject",
                                reject_label,
                                false,
                                move |this, _, cx| {
                                    let _ = this.hub.reject_call(&reject_id);
                                    cx.notify();
                                },
                                cx,
                            ))
                        })
                        .when(actions.mute, |row| {
                            row.child(Self::pill_button(
                                "call-mute",
                                mute_label,
                                false,
                                move |this, _, cx| {
                                    let _ = this.hub.mute_call(&mute_id, true);
                                    cx.notify();
                                },
                                cx,
                            ))
                        })
                        .when(actions.hangup, |row| {
                            row.child(Self::pill_button(
                                "call-hangup",
                                hangup_label,
                                false,
                                move |this, _, cx| {
                                    let _ = this.hub.hangup_call(&hangup_id);
                                    cx.notify();
                                },
                                cx,
                            ))
                        }),
                )
                .into_any_element()
        } else {
            div().into_any_element()
        }
    }

    pub(crate) fn render_calls(&self, cx: &mut Context<Self>) -> impl IntoElement {
        let video = self.hub.call_video_account().cloned();
        v_flex()
            .flex_1()
            .gap_2()
            .child(self.render_session_starts("call-session", cx))
            .child(if let Some(account_id) = video {
                let name = self.hub.account_display_name(&account_id);
                div()
                    .flex_1()
                    .p_4()
                    .rounded_lg()
                    .bg(rgb(PANEL_BG))
                    .border_1()
                    .border_color(rgb(TEAL))
                    .child(
                        div()
                            .text_sm()
                            .font_semibold()
                            .child(self.hub.calls_session_window_label(&name)),
                    )
                    .child(
                        div()
                            .mt_2()
                            .text_xs()
                            .text_color(rgb(TEXT_MUTED))
                            .child(self.hub.calls_media_hint()),
                    )
                    .into_any_element()
            } else {
                div()
                    .text_sm()
                    .text_color(rgb(TEXT_MUTED))
                    .child(self.hub.calls_empty_label())
                    .into_any_element()
            })
    }

    pub(crate) fn open_prefilled_event_editor(
        &mut self,
        prefill: controller::EventEditorPrefill,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let local_start = DateTime::from_timestamp(prefill.start_epoch_secs, 0)
            .map(|dt| dt.with_timezone(&Local))
            .unwrap_or_else(Local::now);
        let local_end = DateTime::from_timestamp(prefill.end_epoch_secs, 0)
            .map(|dt| dt.with_timezone(&Local))
            .unwrap_or(local_start + Duration::hours(1));

        self.editing_event_id = prefill.event_id;
        self.editor_open = true;
        self.editor_status = None;
        self.ed_repeat = SimpleRepeat::None;
        self.ed_link_mode = EditorLinkMode::None;
        self.ed_extra_sources.clear();
        self.ed_title_input
            .update(cx, |i, cx| i.set_value(prefill.title, window, cx));
        self.ed_date_input.update(cx, |i, cx| {
            i.set_value(local_start.format("%Y-%m-%d").to_string(), window, cx)
        });
        self.ed_start_input.update(cx, |i, cx| {
            i.set_value(local_start.format("%H:%M").to_string(), window, cx)
        });
        self.ed_end_input.update(cx, |i, cx| {
            i.set_value(local_end.format("%H:%M").to_string(), window, cx)
        });
        self.ed_location_input.update(cx, |i, cx| {
            i.set_value(prefill.location.unwrap_or_default(), window, cx)
        });
        self.ed_custom_link_input
            .update(cx, |i, cx| i.set_value("", window, cx));
        // Event-Editor UI has no description field yet; keep value on the prefill model only.
        let _description = prefill.description;
    }

    pub(crate) fn open_new_event_editor(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let date_str = self.hub.anchor_date().format("%Y-%m-%d").to_string();
        self.editing_event_id = None;
        self.editor_open = true;
        self.editor_status = None;
        self.ed_repeat = SimpleRepeat::None;
        self.ed_link_mode = EditorLinkMode::None;
        self.ed_extra_sources.clear();
        self.ed_title_input
            .update(cx, |i, cx| i.set_value("", window, cx));
        self.ed_date_input
            .update(cx, |i, cx| i.set_value(date_str, window, cx));
        self.ed_start_input
            .update(cx, |i, cx| i.set_value("10:00", window, cx));
        self.ed_end_input
            .update(cx, |i, cx| i.set_value("11:00", window, cx));
        self.ed_location_input
            .update(cx, |i, cx| i.set_value("", window, cx));
        self.ed_custom_link_input
            .update(cx, |i, cx| i.set_value("", window, cx));
    }
    pub(crate) fn open_edit_event_editor(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let Some(ev) = self.hub.selected_event().cloned() else {
            return;
        };
        if ev.read_only {
            return;
        }
        let local_start = DateTime::from_timestamp(ev.start_epoch_secs, 0)
            .map(|dt| dt.with_timezone(&Local))
            .unwrap_or_else(Local::now);
        let local_end = DateTime::from_timestamp(ev.end_epoch_secs, 0)
            .map(|dt| dt.with_timezone(&Local))
            .unwrap_or(local_start + Duration::hours(1));

        self.editing_event_id = Some(ev.id.clone());
        self.editor_open = true;
        self.editor_status = None;
        self.ed_repeat = SimpleRepeat::None;
        self.ed_extra_sources.clear();
        self.ed_title_input
            .update(cx, |i, cx| i.set_value(ev.title, window, cx));
        self.ed_date_input.update(cx, |i, cx| {
            i.set_value(local_start.format("%Y-%m-%d").to_string(), window, cx)
        });
        self.ed_start_input.update(cx, |i, cx| {
            i.set_value(local_start.format("%H:%M").to_string(), window, cx)
        });
        self.ed_end_input.update(cx, |i, cx| {
            i.set_value(local_end.format("%H:%M").to_string(), window, cx)
        });
        self.ed_location_input.update(cx, |i, cx| {
            i.set_value(ev.location.unwrap_or_default(), window, cx)
        });
        if let Some(link) = ev.meeting_links.first() {
            if link.platform == MeetingPlatform::Jitsi {
                self.ed_link_mode = EditorLinkMode::Jitsi;
                self.ed_custom_link_input
                    .update(cx, |i, cx| i.set_value("", window, cx));
            } else if link.platform == MeetingPlatform::GoogleMeet {
                self.ed_link_mode = EditorLinkMode::GoogleMeet;
                self.ed_custom_link_input
                    .update(cx, |i, cx| i.set_value("", window, cx));
            } else if link.platform == MeetingPlatform::Teams {
                self.ed_link_mode = EditorLinkMode::TeamsMeeting;
                self.ed_custom_link_input
                    .update(cx, |i, cx| i.set_value("", window, cx));
            } else {
                self.ed_link_mode = EditorLinkMode::Custom;
                self.ed_custom_link_input
                    .update(cx, |i, cx| i.set_value(link.url.clone(), window, cx));
            }
        } else {
            self.ed_link_mode = EditorLinkMode::None;
            self.ed_custom_link_input
                .update(cx, |i, cx| i.set_value("", window, cx));
        }
    }
    pub(crate) fn save_event_editor(&mut self, cx: &mut Context<Self>) {
        let title = self.ed_title_input.read(cx).value().trim().to_string();
        if title.is_empty() {
            self.editor_status = Some(self.hub.calendar_title_required().to_string());
            return;
        }
        let date_str = self.ed_date_input.read(cx).value().trim().to_string();
        let start_str = self.ed_start_input.read(cx).value().trim().to_string();
        let end_str = self.ed_end_input.read(cx).value().trim().to_string();

        let Ok(date) = NaiveDate::parse_from_str(&date_str, "%Y-%m-%d") else {
            self.editor_status = Some(self.hub.calendar_date_invalid().to_string());
            return;
        };
        let Ok(start_t) = NaiveTime::parse_from_str(&start_str, "%H:%M") else {
            self.editor_status = Some(self.hub.calendar_start_invalid().to_string());
            return;
        };
        let Ok(end_t) = NaiveTime::parse_from_str(&end_str, "%H:%M") else {
            self.editor_status = Some(self.hub.calendar_end_invalid().to_string());
            return;
        };

        let start_utc = Local
            .from_local_datetime(&NaiveDateTime::new(date, start_t))
            .single()
            .map(|dt| dt.with_timezone(&Utc).timestamp())
            .unwrap_or(0);
        let end_utc = Local
            .from_local_datetime(&NaiveDateTime::new(date, end_t))
            .single()
            .map(|dt| dt.with_timezone(&Utc).timestamp())
            .unwrap_or(start_utc + 3600)
            .max(start_utc + 300);

        let location = {
            let loc = self.ed_location_input.read(cx).value().trim().to_string();
            (!loc.is_empty()).then_some(loc)
        };
        let meeting_link = match self.ed_link_mode {
            EditorLinkMode::None => MeetingLinkChoice::None,
            EditorLinkMode::Jitsi => MeetingLinkChoice::Jitsi,
            EditorLinkMode::GoogleMeet => MeetingLinkChoice::GoogleMeet,
            EditorLinkMode::TeamsMeeting => MeetingLinkChoice::TeamsMeeting,
            EditorLinkMode::Custom => {
                MeetingLinkChoice::Custom(self.ed_custom_link_input.read(cx).value().to_string())
            }
        };

        let draft = EventDraft {
            title,
            start_epoch_secs: start_utc,
            end_epoch_secs: end_utc,
            location,
            description: None,
            repeat: self.ed_repeat,
            meeting_link,
            extra_target_source_ids: self.ed_extra_sources.clone(),
        };

        let res = match self.editing_event_id.clone() {
            Some(id) => self.hub.update_event(&id, draft),
            None => self.hub.create_event(draft),
        };
        match res {
            Ok(_) => {
                self.editor_open = false;
                self.editing_event_id = None;
                self.editor_status = None;
            }
            Err(err) => self.editor_status = Some(self.hub.calendar_save_failed(&err.to_string())),
        }
    }
    pub(crate) fn render_event_editor(&self, cx: &mut Context<Self>) -> impl IntoElement {
        let writable_ids_names: Vec<(String, String)> = self
            .hub
            .writable_sources_for_active_context()
            .into_iter()
            .map(|s| (s.id.clone(), s.name.clone()))
            .collect();
        let repeats = [
            SimpleRepeat::None,
            SimpleRepeat::Daily,
            SimpleRepeat::Weekly,
            SimpleRepeat::Monthly,
        ];

        let mut repeat_buttons = Vec::with_capacity(repeats.len());
        for (idx, rep) in repeats.into_iter().enumerate() {
            let label = match rep {
                SimpleRepeat::None => self.hub.calendar_repeat_none(),
                SimpleRepeat::Daily => self.hub.calendar_repeat_daily(),
                SimpleRepeat::Weekly => self.hub.calendar_repeat_weekly(),
                SimpleRepeat::Monthly => self.hub.calendar_repeat_monthly(),
            };
            repeat_buttons.push(Self::pill_button(
                ("ed-rep", idx),
                label,
                self.ed_repeat == rep,
                move |this, _, _| this.ed_repeat = rep,
                cx,
            ));
        }

        let mut extra_buttons = Vec::with_capacity(writable_ids_names.len());
        for (idx, (sid, sname)) in writable_ids_names.into_iter().enumerate() {
            let active = self.ed_extra_sources.contains(&sid);
            extra_buttons.push(Self::pill_button(
                ("ed-extra", idx),
                sname,
                active,
                move |this, _, _| {
                    if let Some(pos) = this.ed_extra_sources.iter().position(|x| x == &sid) {
                        this.ed_extra_sources.remove(pos);
                    } else {
                        this.ed_extra_sources.push(sid.clone());
                    }
                },
                cx,
            ));
        }

        v_flex()
            .p_4()
            .rounded_lg()
            .bg(rgb(PANEL_BG))
            .border_1()
            .border_color(rgb(GOLD))
            .gap_3()
            .child(
                h_flex()
                    .items_center()
                    .justify_between()
                    .child(div().text_sm().font_bold().text_color(rgb(GOLD)).child(
                        if self.editing_event_id.is_some() {
                            self.hub.calendar_editor_edit()
                        } else {
                            self.hub.calendar_editor_new()
                        },
                    ))
                    .child(Self::pill_button(
                        "ed-cancel",
                        self.hub.calendar_cancel(),
                        false,
                        |this, _, _| this.editor_open = false,
                        cx,
                    )),
            )
            .child(Input::new(&self.ed_title_input))
            .child(
                h_flex()
                    .gap_2()
                    .child(div().flex_1().child(Input::new(&self.ed_date_input)))
                    .child(div().w(px(110.)).child(Input::new(&self.ed_start_input)))
                    .child(div().w(px(110.)).child(Input::new(&self.ed_end_input))),
            )
            .child(Input::new(&self.ed_location_input))
            .child(
                h_flex()
                    .gap_2()
                    .items_center()
                    .child(
                        div()
                            .text_xs()
                            .text_color(rgb(TEXT_MUTED))
                            .child(self.hub.calendar_repeat_label()),
                    )
                    .children(repeat_buttons),
            )
            .child(
                h_flex()
                    .gap_2()
                    .items_center()
                    .child(
                        div()
                            .text_xs()
                            .text_color(rgb(TEXT_MUTED))
                            .child(self.hub.calendar_online_meeting()),
                    )
                    .child(Self::pill_button(
                        "ed-link-none",
                        self.hub.calendar_link_none(),
                        self.ed_link_mode == EditorLinkMode::None,
                        |this, _, _| this.ed_link_mode = EditorLinkMode::None,
                        cx,
                    ))
                    .child(Self::pill_button(
                        "ed-link-jitsi",
                        self.hub.calendar_link_jitsi(),
                        self.ed_link_mode == EditorLinkMode::Jitsi,
                        |this, _, _| this.ed_link_mode = EditorLinkMode::Jitsi,
                        cx,
                    ))
                    .child(Self::pill_button(
                        "ed-link-meet",
                        self.hub.calendar_link_google_meet(),
                        self.ed_link_mode == EditorLinkMode::GoogleMeet,
                        |this, _, _| this.ed_link_mode = EditorLinkMode::GoogleMeet,
                        cx,
                    ))
                    .child(Self::pill_button(
                        "ed-link-teams",
                        self.hub.calendar_link_teams(),
                        self.ed_link_mode == EditorLinkMode::TeamsMeeting,
                        |this, _, _| this.ed_link_mode = EditorLinkMode::TeamsMeeting,
                        cx,
                    ))
                    .child(Self::pill_button(
                        "ed-link-custom",
                        self.hub.calendar_link_custom(),
                        self.ed_link_mode == EditorLinkMode::Custom,
                        |this, _, _| this.ed_link_mode = EditorLinkMode::Custom,
                        cx,
                    )),
            )
            .when(self.ed_link_mode == EditorLinkMode::Custom, |el| {
                el.child(Input::new(&self.ed_custom_link_input))
            })
            .when(!extra_buttons.is_empty(), |el| {
                el.child(
                    h_flex()
                        .gap_2()
                        .items_center()
                        .child(
                            div()
                                .text_xs()
                                .text_color(rgb(TEXT_MUTED))
                                .child(self.hub.calendar_extra_calendars()),
                        )
                        .children(extra_buttons),
                )
            })
            .child(
                h_flex()
                    .gap_3()
                    .items_center()
                    .child(Self::pill_button(
                        "ed-save",
                        self.hub.calendar_save(),
                        true,
                        |this, _, cx| this.save_event_editor(cx),
                        cx,
                    ))
                    .when_some(self.editor_status.clone(), |el, status| {
                        el.child(
                            div()
                                .text_xs()
                                .text_color(rgb(AMBER_WARN_TEXT))
                                .child(status),
                        )
                    }),
            )
    }
    pub(crate) fn render_day_columns(
        &self,
        events: &[&UnifiedEvent],
        selected_id: Option<&str>,
        cx: &mut Context<Self>,
    ) -> impl IntoElement {
        let all_day: Vec<&UnifiedEvent> = events
            .iter()
            .copied()
            .filter(|e| e.all_day_date.is_some())
            .collect();
        let positioned = layout_day_events(events);

        v_flex()
            .flex_1()
            .gap_3()
            .when(!all_day.is_empty(), |el| {
                el.child(
                    h_flex()
                        .gap_2()
                        .children(all_day.into_iter().enumerate().map(|(idx, ev)| {
                            let ev_id = ev.id.clone();
                            let border = if selected_id == Some(ev.id.as_str()) {
                                GOLD
                            } else {
                                BORDER_HEX
                            };
                            div()
                                .id(("ad-ev", idx))
                                .px_3()
                                .py_1()
                                .rounded_md()
                                .bg(surface_rgba(surface::calendar_card()))
                                .border_1()
                                .border_color(rgb(border))
                                .text_xs()
                                .font_semibold()
                                .cursor_pointer()
                                .on_click(cx.listener(move |this, _, _, cx| {
                                    this.hub.select_event(&ev_id);
                                    cx.notify();
                                }))
                                .child(self.hub.calendar_all_day_chip(&ev.title))
                        })),
                )
            })
            .child(
                div()
                    .relative()
                    .w_full()
                    .h(px(520.))
                    .rounded_lg()
                    .bg(rgb(PANEL_BG))
                    .border_1()
                    .border_color(rgb(BORDER_HEX))
                    .children(positioned.into_iter().enumerate().map(|(idx, pos)| {
                        let ev = pos.event;
                        let ev_id = ev.id.clone();
                        let border = if selected_id == Some(ev.id.as_str()) {
                            GOLD
                        } else {
                            BORDER_HEX
                        };
                        let local_start = DateTime::from_timestamp(ev.start_epoch_secs, 0)
                            .map(|dt| dt.with_timezone(&Local))
                            .unwrap_or_else(Local::now);
                        let minute_of_day = (local_start
                            .format("%H")
                            .to_string()
                            .parse::<f32>()
                            .unwrap_or(9.0)
                            * 60.0)
                            + local_start
                                .format("%M")
                                .to_string()
                                .parse::<f32>()
                                .unwrap_or(0.0);
                        let top_px = ((minute_of_day - 360.0).max(0.0) / 960.0 * 480.0).min(440.0);
                        let dur_mins =
                            ((ev.end_epoch_secs - ev.start_epoch_secs) as f32 / 60.0).max(30.0);
                        let height_px = (dur_mins / 960.0 * 480.0).clamp(44.0, 220.0);
                        let col_width = 1.0 / pos.column_count.max(1) as f32;
                        let left_frac = col_width * pos.column as f32;

                        div()
                            .id(("day-col-ev", idx))
                            .absolute()
                            .top(px(top_px + 8.0))
                            .left(relative(left_frac))
                            .w(relative(col_width))
                            .h(px(height_px))
                            .p_2()
                            .rounded_md()
                            .bg(surface_rgba(surface::calendar_card()))
                            .border_1()
                            .border_color(rgb(border))
                            .cursor_pointer()
                            .on_click(cx.listener(move |this, _, _, cx| {
                                this.hub.select_event(&ev_id);
                                cx.notify();
                            }))
                            .child(
                                div()
                                    .text_xs()
                                    .font_semibold()
                                    .text_color(rgb(TEXT_MAIN))
                                    .child(ev.title.clone()),
                            )
                            .child(
                                div()
                                    .text_xs()
                                    .text_color(rgb(TEXT_MUTED))
                                    .child(format_event_time(&self.hub, ev)),
                            )
                    })),
            )
    }
    pub(crate) fn render_week_grid(
        &self,
        events: &[&UnifiedEvent],
        selected_id: Option<&str>,
        cx: &mut Context<Self>,
    ) -> impl IntoElement {
        let week_start = self.hub.anchor_date().week(Weekday::Mon).first_day();
        let days: Vec<NaiveDate> = (0..7).map(|i| week_start + Duration::days(i)).collect();

        h_flex()
            .flex_1()
            .gap_2()
            .children(days.into_iter().enumerate().map(|(day_idx, day)| {
                let day_events: Vec<&UnifiedEvent> = events
                    .iter()
                    .copied()
                    .filter(|ev| event_falls_on_day(ev, day))
                    .collect();
                let is_today = day == Local::now().date_naive();
                let header_color = if is_today { GOLD } else { TEXT_MAIN };

                v_flex()
                    .flex_1()
                    .min_w_0()
                    .h_full()
                    .p_2()
                    .rounded_md()
                    .bg(rgb(PANEL_BG))
                    .border_1()
                    .border_color(rgb(if is_today { GOLD } else { BORDER_HEX }))
                    .gap_2()
                    .child(
                        div()
                            .text_xs()
                            .font_bold()
                            .text_color(rgb(header_color))
                            .child(self.hub.calendar_day_heading(day)),
                    )
                    .children(day_events.into_iter().enumerate().map(|(ev_idx, ev)| {
                        let ev_id = ev.id.clone();
                        let all_day = ev
                            .all_day_date
                            .as_deref()
                            .map(|day| self.hub.calendar_all_day_dated(day))
                            .unwrap_or_default();
                        let border = if selected_id == Some(ev.id.as_str()) {
                            GOLD
                        } else {
                            BORDER_HEX
                        };
                        div()
                            .id(("wk-ev", day_idx * 100 + ev_idx))
                            .p_2()
                            .rounded_sm()
                            .bg(surface_rgba(surface::calendar_card()))
                            .border_1()
                            .border_color(rgb(border))
                            .cursor_pointer()
                            .on_click(cx.listener(move |this, _, _, cx| {
                                this.hub.select_event(&ev_id);
                                cx.notify();
                            }))
                            .child(div().text_xs().font_semibold().child(ev.title.clone()))
                            .child(
                                div()
                                    .text_xs()
                                    .text_color(rgb(TEXT_MUTED))
                                    .child(format_short_time(ev, &all_day)),
                            )
                    }))
            }))
    }
    pub(crate) fn render_month_grid(
        &self,
        events: &[&UnifiedEvent],
        selected_id: Option<&str>,
        cx: &mut Context<Self>,
    ) -> impl IntoElement {
        let first_of_month = NaiveDate::from_ymd_opt(
            self.hub.anchor_date().year(),
            self.hub.anchor_date().month(),
            1,
        )
        .unwrap_or_else(|| self.hub.anchor_date());
        let grid_start = first_of_month.week(Weekday::Mon).first_day();

        v_flex().flex_1().gap_1().children((0..5).map(|row| {
            h_flex().flex_1().gap_1().children((0..7).map(|col| {
                let day = grid_start + Duration::days(row * 7 + col);
                let in_month = day.month() == first_of_month.month();
                let day_events: Vec<&UnifiedEvent> = events
                    .iter()
                    .copied()
                    .filter(|ev| event_falls_on_day(ev, day))
                    .collect();

                v_flex()
                    .flex_1()
                    .min_w_0()
                    .p_2()
                    .rounded_sm()
                    .bg(rgb(if in_month { PANEL_BG } else { RAIL_BG }))
                    .border_1()
                    .border_color(rgb(BORDER_HEX))
                    .gap_1()
                    .child(
                        div()
                            .text_xs()
                            .font_semibold()
                            .text_color(rgb(if in_month { TEXT_MAIN } else { TEXT_MUTED }))
                            .child(day.format("%d").to_string()),
                    )
                    .children(
                        day_events
                            .into_iter()
                            .take(3)
                            .enumerate()
                            .map(|(ev_idx, ev)| {
                                let ev_id = ev.id.clone();
                                let border = if selected_id == Some(ev.id.as_str()) {
                                    GOLD
                                } else {
                                    BORDER_HEX
                                };
                                div()
                                    .id(("mo-ev", (row * 7 + col) as usize * 10 + ev_idx))
                                    .px_1()
                                    .py_0p5()
                                    .rounded_sm()
                                    .bg(surface_rgba(surface::calendar_card()))
                                    .border_1()
                                    .border_color(rgb(border))
                                    .text_xs()
                                    .cursor_pointer()
                                    .on_click(cx.listener(move |this, _, _, cx| {
                                        this.hub.select_event(&ev_id);
                                        cx.notify();
                                    }))
                                    .child(ev.title.clone())
                            }),
                    )
            }))
        }))
    }
    fn render_today_slot(&self, cx: &mut Context<Self>) -> impl IntoElement + use<> {
        match self.hub.today_slot(Local::now()) {
            controller::TodaySlot::Empty => div()
                .id("today-slot")
                .w_full()
                .h(px(88.))
                .p_4()
                .rounded_lg()
                .bg(rgb(PANEL_BG))
                .border_1()
                .border_color(rgb(BORDER_HEX))
                .text_sm()
                .text_color(rgb(TEXT_MAIN))
                .child(self.hub.today_nothing_to_join())
                .into_any_element(),
            controller::TodaySlot::Call {
                account_id,
                label,
                actions,
                stage_line,
                ..
            } => {
                let answer_id = account_id.clone();
                let reject_id = account_id.clone();
                let mute_id = account_id.clone();
                let hangup_id = account_id.clone();
                let answer_label = self.hub.calls_answer_label().to_string();
                let reject_label = self.hub.calls_reject_label().to_string();
                let mute_label = self.hub.calls_mute_label().to_string();
                let hangup_label = self.hub.calls_hangup_label().to_string();
                let slot_h = if stage_line.is_some() { 128. } else { 88. };
                v_flex()
                    .id("today-slot")
                    .w_full()
                    .h(px(slot_h))
                    .p_4()
                    .rounded_lg()
                    .bg(rgb(PANEL_BG))
                    .border_1()
                    .border_color(rgb(BORDER_HEX))
                    .justify_between()
                    .gap_2()
                    .child(
                        h_flex()
                            .items_center()
                            .justify_between()
                            .gap_3()
                            .child(
                                div()
                                    .text_sm()
                                    .font_semibold()
                                    .text_color(rgb(TEXT_MAIN))
                                    .child(label),
                            )
                            .child(
                                h_flex()
                                    .gap_2()
                                    .when(actions.answer, |row| {
                                        row.child(Self::pill_button(
                                            "today-call-answer",
                                            answer_label,
                                            true,
                                            move |this, _, cx| {
                                                let _ = this.hub.answer_call(&answer_id);
                                                cx.notify();
                                            },
                                            cx,
                                        ))
                                    })
                                    .when(actions.reject, |row| {
                                        row.child(Self::pill_button(
                                            "today-call-reject",
                                            reject_label,
                                            false,
                                            move |this, _, cx| {
                                                let _ = this.hub.reject_call(&reject_id);
                                                cx.notify();
                                            },
                                            cx,
                                        ))
                                    })
                                    .when(actions.mute, |row| {
                                        row.child(Self::pill_button(
                                            "today-call-mute",
                                            mute_label,
                                            false,
                                            move |this, _, cx| {
                                                let _ = this.hub.mute_call(&mute_id, true);
                                                cx.notify();
                                            },
                                            cx,
                                        ))
                                    })
                                    .when(actions.hangup, |row| {
                                        row.child(Self::pill_button(
                                            "today-call-hangup",
                                            hangup_label,
                                            false,
                                            move |this, _, cx| {
                                                let _ = this.hub.hangup_call(&hangup_id);
                                                cx.notify();
                                            },
                                            cx,
                                        ))
                                    }),
                            ),
                    )
                    .when_some(stage_line, |slot, line: controller::TodayStageLine| {
                        slot.child(
                            h_flex()
                                .items_center()
                                .justify_between()
                                .gap_3()
                                .child(
                                    div()
                                        .text_xs()
                                        .text_color(rgb(TEXT_MUTED))
                                        .child(format!("{} · {}", line.title, line.running)),
                                )
                                .child(Self::pill_button(
                                    "today-slot-stage-leave",
                                    line.leave_label,
                                    false,
                                    |this, _, cx| this.leave_stage(cx),
                                    cx,
                                )),
                        )
                    })
                    .into_any_element()
            }
            controller::TodaySlot::Stage(line) => div()
                .id("today-slot")
                .w_full()
                .h(px(88.))
                .p_4()
                .rounded_lg()
                .bg(rgb(PANEL_BG))
                .border_1()
                .border_color(rgb(BORDER_HEX))
                .flex()
                .items_center()
                .justify_between()
                .gap_3()
                .child(
                    div()
                        .text_sm()
                        .font_semibold()
                        .text_color(rgb(TEXT_MAIN))
                        .child(format!("{} · {}", line.title, line.running)),
                )
                .child(Self::pill_button(
                    "today-stage-leave",
                    line.leave_label,
                    false,
                    |this, _, cx| this.leave_stage(cx),
                    cx,
                ))
                .into_any_element(),
            controller::TodaySlot::Event {
                title, time_label, ..
            } => div()
                .id("today-slot")
                .w_full()
                .h(px(88.))
                .p_4()
                .rounded_lg()
                .bg(rgb(PANEL_BG))
                .border_1()
                .border_color(rgb(BORDER_HEX))
                .cursor_pointer()
                .on_click(cx.listener(|this, _, _, cx| {
                    match this.hub.join_today_slot(Local::now()) {
                        Ok(()) => this.stage_status = None,
                        Err(err) => this.stage_status = Some(err.to_string()),
                    }
                    cx.notify();
                }))
                .child(
                    div()
                        .text_xs()
                        .text_color(rgb(TEXT_MUTED))
                        .child(time_label),
                )
                .child(
                    div()
                        .text_sm()
                        .font_semibold()
                        .text_color(rgb(TEXT_MAIN))
                        .child(title),
                )
                .into_any_element(),
        }
    }
    /// Slot above, local-day agenda below.
    fn render_today_agenda(&self, cx: &mut Context<Self>) -> impl IntoElement + use<> {
        let agenda = self.hub.today_agenda(Local::now());
        v_flex()
            .flex_1()
            .gap_3()
            .child(self.render_today_slot(cx))
            .child(if self.hub.selected_event().is_some() {
                self.render_today_inspector(cx).into_any_element()
            } else if agenda.is_empty() {
                div()
                    .id("today-agenda-empty")
                    .flex_1()
                    .p_4()
                    .rounded_lg()
                    .bg(rgb(PANEL_BG))
                    .border_1()
                    .border_color(rgb(BORDER_HEX))
                    .text_sm()
                    .text_color(rgb(TEXT_MAIN))
                    .child(self.hub.today_day_is_free())
                    .into_any_element()
            } else {
                v_flex()
                    .id("today-agenda")
                    .flex_1()
                    .gap_2()
                    .children(agenda.into_iter().enumerate().map(|(idx, row)| {
                        let event_id = row.event_id.clone();
                        let dot = (!row.source_color_hex.is_empty()).then(|| {
                            surface_rgba(surface::calendar_source_color(parse_hex_color(
                                &row.source_color_hex,
                            )))
                        });
                        h_flex()
                            .id(("today-agenda-row", idx))
                            .items_center()
                            .gap_3()
                            .p_3()
                            .rounded_md()
                            .bg(rgb(CARD_BG))
                            .border_1()
                            .border_color(rgb(BORDER_HEX))
                            .cursor_pointer()
                            .on_click(cx.listener(move |this, _, _, cx| {
                                this.hub.select_event(&event_id);
                                cx.notify();
                            }))
                            .when_some(dot, |el, color| {
                                el.child(div().w(px(12.)).h(px(12.)).rounded_full().bg(color))
                            })
                            .child(
                                div()
                                    .min_w(px(96.))
                                    .text_xs()
                                    .text_color(rgb(TEXT_MUTED))
                                    .child(row.time_label),
                            )
                            .child(
                                div()
                                    .text_xs()
                                    .font_semibold()
                                    .text_color(rgb(TEXT_MAIN))
                                    .child(row.title),
                            )
                    }))
                    .into_any_element()
            })
    }
    pub(crate) fn render_agenda_list(
        &self,
        events: &[&UnifiedEvent],
        selected_id: Option<&str>,
        cx: &mut Context<Self>,
    ) -> impl IntoElement {
        v_flex()
            .flex_1()
            .gap_2()
            .children(events.iter().copied().enumerate().map(|(idx, ev)| {
                let ev_id = ev.id.clone();
                let join_ev_id = ev.id.clone();
                let is_selected = selected_id == Some(ev.id.as_str());
                let border = if is_selected { GOLD } else { BORDER_HEX };
                let first_link = ev.meeting_links.first().cloned();
                let platform_badge = first_link
                    .as_ref()
                    .map(|l| platform_label(l.platform))
                    .unwrap_or(self.hub.calendar_plain_badge());
                let time_summary = format_event_time(&self.hub, ev);

                div()
                    .id(("ev-row", idx))
                    .p_3()
                    .rounded_md()
                    .bg(rgb(PANEL_BG))
                    .border_1()
                    .border_color(rgb(border))
                    .cursor_pointer()
                    .on_click(cx.listener(move |this, _, _, cx| {
                        this.hub.select_event(&ev_id);
                        cx.notify();
                    }))
                    .child(
                        h_flex()
                            .items_center()
                            .justify_between()
                            .gap_2()
                            .child(div().text_sm().font_semibold().child(ev.title.clone()))
                            .child(
                                h_flex()
                                    .items_center()
                                    .gap_2()
                                    .child(
                                        div()
                                            .px_2()
                                            .py_1()
                                            .rounded_sm()
                                            .bg(surface_rgba(surface::calendar_card()))
                                            .text_xs()
                                            .text_color(surface_rgba(
                                                surface::calendar_meta().color,
                                            ))
                                            .child(platform_badge),
                                    )
                                    .when_some(first_link, |el, link| {
                                        let paint = surface::calendar_action(
                                            surface::CalendarAction::Secondary,
                                        );
                                        let copy = surface::calendar_body();
                                        el.child(
                                            div()
                                                .id(("agenda-join", idx))
                                                .px_2()
                                                .py_1()
                                                .rounded_sm()
                                                .font_family(copy.family)
                                                .font_weight(FontWeight(f32::from(copy.weight)))
                                                .text_size(px(f32::from(copy.size_px)))
                                                .text_color(surface_rgba(paint.text))
                                                .cursor_pointer()
                                                .on_click(cx.listener(move |this, _, _, cx| {
                                                    cx.stop_propagation();
                                                    this.join_meeting(&join_ev_id, cx);
                                                }))
                                                .child(self.hub.calendar_join_label(
                                                    platform_label(link.platform),
                                                )),
                                        )
                                    }),
                            ),
                    )
                    .child(
                        div().text_xs().text_color(rgb(TEXT_MUTED)).child(
                            self.hub
                                .calendar_agenda_meta(&time_summary, ev.source_accounts.len()),
                        ),
                    )
            }))
    }
    pub(crate) fn render_today(&mut self, cx: &mut Context<Self>) -> impl IntoElement + use<> {
        let column = self.hub.today_unread_column();
        let rows = if column.rows.is_empty() {
            div()
                .text_sm()
                .text_color(rgb(TEXT_MUTED))
                .child(self.hub.today_nothing_unread())
                .into_any_element()
        } else {
            v_flex()
                .gap_2()
                .children(column.rows.iter().cloned().enumerate().map(|(idx, row)| {
                    let conversation_id = row.conversation_id.clone();
                    div()
                        .id(("today-unread", idx))
                        .p_3()
                        .rounded_md()
                        .bg(rgb(PANEL_BG))
                        .border_1()
                        .border_color(rgb(BORDER_HEX))
                        .cursor_pointer()
                        .on_click(cx.listener(move |this, _, _, cx| {
                            let _ = this.hub.open_today_unread(&conversation_id);
                            cx.notify();
                        }))
                        .child(
                            h_flex()
                                .items_center()
                                .justify_between()
                                .gap_2()
                                .child(div().text_sm().font_semibold().child(row.title.clone()))
                                .child(
                                    h_flex()
                                        .gap_2()
                                        .items_center()
                                        .child(
                                            div()
                                                .text_xs()
                                                .px_2()
                                                .rounded_full()
                                                .bg(rgb(BORDER_HEX))
                                                .child(row.account_badge.clone()),
                                        )
                                        .child(
                                            div()
                                                .text_xs()
                                                .text_color(rgb(GOLD))
                                                .child(row.unread_count.to_string()),
                                        ),
                                ),
                        )
                        .child(
                            div()
                                .text_xs()
                                .text_color(rgb(TEXT_MUTED))
                                .child(row.latest_line.clone()),
                        )
                }))
                .into_any_element()
        };

        h_flex()
            .flex_1()
            .min_h_0()
            .items_start()
            .gap_3()
            .child(self.render_today_agenda(cx))
            .child(
                v_flex()
                    .w(px(320.))
                    .gap_2()
                    .child(rows)
                    .when(column.show_all_chats, |column| {
                        column.child(Self::pill_button(
                            "today-all-chats",
                            self.hub.today_all_chats(),
                            false,
                            |this, _, _| this.hub.open_today_all_chats(),
                            cx,
                        ))
                    }),
            )
    }

    pub(crate) fn render_center(&mut self, cx: &mut Context<Self>) -> impl IntoElement {
        let view = self.hub.calendar_view();
        let events = self.hub.events_for_active_view();
        let selected_id = self.hub.selected_event().map(|ev| ev.id.clone());
        let sync_errors = self.hub.last_sync_errors().to_vec();
        let period_label = self.hub.calendar_period_label(self.hub.anchor_date());
        let on_calendar = self.hub.section() == HubSection::Calendar;
        let empty_connect = on_calendar
            && !self.editor_open
            && events.is_empty()
            && self.hub.config().calendar_sources.is_empty();
        let new_event_role = if on_calendar && !self.editor_open && !empty_connect {
            surface::CalendarAction::CommitOrEnter
        } else {
            surface::CalendarAction::Secondary
        };
        let connect_role = if empty_connect {
            surface::CalendarAction::CommitOrEnter
        } else {
            surface::CalendarAction::Secondary
        };
        let paints = surface::calendar_front_actions(&[
            surface::CalendarAction::Secondary,
            surface::CalendarAction::Secondary,
            surface::CalendarAction::Secondary,
            new_event_role,
            surface::CalendarAction::Secondary,
            connect_role,
        ]);
        let page_header = surface::calendar_page_header();
        let meta = surface::calendar_meta();

        let header = h_flex()
            .items_center()
            .justify_between()
            .pb_3()
            .border_b_1()
            .border_color(rgb(BORDER_HEX))
            .child(
                h_flex()
                    .items_center()
                    .gap_2()
                    .child(if on_calendar {
                        div()
                            .font_family(page_header.family)
                            .font_weight(FontWeight(f32::from(page_header.weight)))
                            .text_size(px(f32::from(page_header.size_px)))
                            .text_color(surface_rgba(page_header.color))
                            .child(self.hub.section_heading())
                            .into_any_element()
                    } else {
                        div()
                            .text_lg()
                            .font_bold()
                            .text_color(rgb(TEXT_MAIN))
                            .child(self.hub.section_heading())
                            .into_any_element()
                    })
                    .when(on_calendar, |el| {
                        el.child(Self::calendar_action_control(
                            "btn-prev-period",
                            "◀",
                            paints[0],
                            |this, _, _| this.hub.step_period(-1),
                            cx,
                        ))
                        .child(Self::calendar_action_control(
                            "btn-today",
                            self.hub.calendar_jump_today(),
                            paints[1],
                            |this, _, _| this.hub.jump_today(Local::now()),
                            cx,
                        ))
                        .child(Self::calendar_action_control(
                            "btn-next-period",
                            "▶",
                            paints[2],
                            |this, _, _| this.hub.step_period(1),
                            cx,
                        ))
                        .child(
                            div()
                                .font_family(meta.family)
                                .font_weight(FontWeight(f32::from(meta.weight)))
                                .text_size(px(f32::from(meta.size_px)))
                                .text_color(surface_rgba(meta.color))
                                .child(period_label),
                        )
                    }),
            )
            .child(
                h_flex()
                    .gap_2()
                    .child(if on_calendar {
                        Self::calendar_action_control(
                            "btn-new-event",
                            self.hub.calendar_new_event(),
                            paints[3],
                            |this, window, cx| {
                                this.hub.set_section(HubSection::Calendar);
                                this.open_new_event_editor(window, cx);
                            },
                            cx,
                        )
                        .into_any_element()
                    } else {
                        Self::pill_button(
                            "btn-new-event",
                            self.hub.calendar_new_event(),
                            true,
                            |this, window, cx| {
                                this.hub.set_section(HubSection::Calendar);
                                this.open_new_event_editor(window, cx);
                            },
                            cx,
                        )
                        .into_any_element()
                    })
                    .child(if on_calendar {
                        Self::calendar_action_control(
                            "btn-sync-now",
                            if self.sync_in_flight {
                                self.hub.calendar_sync_busy()
                            } else {
                                self.hub.calendar_sync_idle()
                            },
                            paints[4],
                            |this, _, cx| this.trigger_sync(cx),
                            cx,
                        )
                        .into_any_element()
                    } else {
                        Self::pill_button(
                            "btn-sync-now",
                            if self.sync_in_flight {
                                self.hub.calendar_sync_busy()
                            } else {
                                self.hub.calendar_sync_idle()
                            },
                            false,
                            |this, _, cx| this.trigger_sync(cx),
                            cx,
                        )
                        .into_any_element()
                    })
                    .when(self.hub.shows_calendar_view_controls(), |row| {
                        row.child(Self::calendar_view_control(
                            "view-day",
                            self.hub.calendar_view_day(),
                            view == CalendarView::Day,
                            |this, _, _| this.hub.set_calendar_view(CalendarView::Day),
                            cx,
                        ))
                        .child(Self::calendar_view_control(
                            "view-week",
                            self.hub.calendar_view_week(),
                            view == CalendarView::Week,
                            |this, _, _| this.hub.set_calendar_view(CalendarView::Week),
                            cx,
                        ))
                        .child(Self::calendar_view_control(
                            "view-month",
                            self.hub.calendar_view_month(),
                            view == CalendarView::Month,
                            |this, _, _| this.hub.set_calendar_view(CalendarView::Month),
                            cx,
                        ))
                        .child(Self::calendar_view_control(
                            "view-agenda",
                            self.hub.calendar_view_agenda(),
                            view == CalendarView::Agenda,
                            |this, _, _| this.hub.set_calendar_view(CalendarView::Agenda),
                            cx,
                        ))
                    }),
            );

        let body = match self.hub.section() {
            HubSection::Today => self.render_today(cx).into_any_element(),
            HubSection::Calendar => {
                if self.editor_open {
                    self.render_event_editor(cx).into_any_element()
                } else if empty_connect {
                    let body = surface::calendar_body();
                    let hint = surface::calendar_meta();
                    v_flex()
                        .flex_1()
                        .items_center()
                        .justify_center()
                        .gap_3()
                        .p_6()
                        .rounded_lg()
                        .bg(surface_rgba(surface::calendar_card()))
                        .border_1()
                        .border_color(rgb(BORDER_HEX))
                        .child(
                            div()
                                .font_family(body.family)
                                .font_weight(FontWeight(f32::from(body.weight)))
                                .text_size(px(f32::from(body.size_px)))
                                .text_color(surface_rgba(body.color))
                                .child(self.hub.calendar_empty_title()),
                        )
                        .child(
                            div()
                                .font_family(hint.family)
                                .font_weight(FontWeight(f32::from(hint.weight)))
                                .text_size(px(f32::from(hint.size_px)))
                                .text_color(surface_rgba(hint.color))
                                .child(self.hub.calendar_empty_hint()),
                        )
                        .child(Self::calendar_action_control(
                            "empty-go-settings",
                            self.hub.calendar_connect(),
                            paints[5],
                            |this, _, _| this.hub.set_section(HubSection::Settings),
                            cx,
                        ))
                        .into_any_element()
                } else {
                    match view {
                        CalendarView::Day => self
                            .render_day_columns(&events, selected_id.as_deref(), cx)
                            .into_any_element(),
                        CalendarView::Week => self
                            .render_week_grid(&events, selected_id.as_deref(), cx)
                            .into_any_element(),
                        CalendarView::Month => self
                            .render_month_grid(&events, selected_id.as_deref(), cx)
                            .into_any_element(),
                        CalendarView::Agenda => self
                            .render_agenda_list(&events, selected_id.as_deref(), cx)
                            .into_any_element(),
                    }
                }
            }
            HubSection::Settings => self.render_settings(cx).into_any_element(),
            HubSection::Chats => self.render_chats(cx).into_any_element(),
            HubSection::Calls => self.render_calls(cx).into_any_element(),
            HubSection::Drafts => self.render_drafts(cx).into_any_element(),
        };

        let active_stage = self.hub.stage_bar().cloned();
        let active_reminder = self.hub.reminder_banner().cloned();
        let stage_status = self.stage_status.clone();
        let show_call_banner = self.hub.call_bar().is_some();

        v_flex()
            .flex_1()
            .h_full()
            .min_w_0()
            .p_5()
            .gap_4()
            .child(header)
            .when(show_call_banner, |el| el.child(self.render_call_banner(cx)))
            .when_some(active_stage, |el, stage| {
                let elapsed = Utc::now()
                    .timestamp()
                    .saturating_sub(stage.started_epoch_secs);
                let timer_str = format!("{:02}:{:02}", elapsed / 60, elapsed % 60);
                let mute_label = self.hub.meeting_stage_mute_label();
                let status_line = stage_status.clone();
                el.child(
                    h_flex()
                        .p_3()
                        .rounded_md()
                        .bg(rgb(PANEL_BG))
                        .border_1()
                        .border_color(rgb(TEAL))
                        .items_center()
                        .justify_between()
                        .gap_3()
                        .child(
                            h_flex()
                                .items_center()
                                .gap_2()
                                .child(
                                    div()
                                        .px_2()
                                        .py_1()
                                        .rounded_sm()
                                        .bg(rgb(CARD_BG))
                                        .text_xs()
                                        .font_bold()
                                        .text_color(rgb(TEAL))
                                        .child(format!(
                                            "{} · {} · {timer_str}",
                                            self.hub.meeting_stage_live_label(),
                                            platform_label(stage.link.platform)
                                        )),
                                )
                                .child(div().text_xs().font_semibold().child(stage.title))
                                .when(self.hub.incoming_call_on_meeting_stage(), |row| {
                                    row.child(
                                        div()
                                            .text_xs()
                                            .font_semibold()
                                            .text_color(rgb(GOLD))
                                            .child(self.hub.meeting_stage_incoming_call_label()),
                                    )
                                })
                                .when_some(status_line, |el, msg| {
                                    el.child(div().text_xs().text_color(rgb(TEXT_MUTED)).child(msg))
                                }),
                        )
                        .child(
                            h_flex()
                                .gap_2()
                                .child(Self::pill_button(
                                    "stage-mute",
                                    mute_label,
                                    stage.muted,
                                    |this, _, cx| this.toggle_stage_mute(cx),
                                    cx,
                                ))
                                .child(Self::pill_button(
                                    "stage-leave",
                                    self.hub.meeting_stage_leave_label(),
                                    false,
                                    |this, _, cx| this.leave_stage(cx),
                                    cx,
                                )),
                        ),
                )
            })
            .when_some(active_reminder, |el, rem| {
                let rem_join_id = rem.event_id.clone();
                let rem_dismiss_id = rem.event_id.clone();
                let rem_has_link = rem.primary_link.is_some();
                let mins = (rem.seconds_until_start.max(0) + 59) / 60;
                let platform = rem
                    .primary_link
                    .as_ref()
                    .map(|link| platform_label(link.platform));
                el.child(
                    h_flex()
                        .p_3()
                        .rounded_md()
                        .bg(rgb(AMBER_WARN_BG))
                        .border_1()
                        .border_color(rgb(GOLD))
                        .items_center()
                        .justify_between()
                        .gap_3()
                        .child(
                            div()
                                .text_xs()
                                .font_semibold()
                                .text_color(rgb(AMBER_WARN_TEXT))
                                .child(self.hub.calendar_reminder_line(&rem.title, mins, platform)),
                        )
                        .child(
                            h_flex()
                                .gap_2()
                                .when(rem_has_link, |el| {
                                    el.child(Self::pill_button(
                                        "rem-join",
                                        self.hub.calendar_join_now(),
                                        true,
                                        move |this, _, cx| this.join_meeting(&rem_join_id, cx),
                                        cx,
                                    ))
                                })
                                .child(Self::pill_button(
                                    "rem-dismiss",
                                    self.hub.calendar_dismiss(),
                                    false,
                                    move |this, _, _| this.hub.dismiss_reminder(&rem_dismiss_id),
                                    cx,
                                )),
                        ),
                )
            })
            .when_some(
                self.stage_status
                    .clone()
                    .filter(|_| self.hub.active_stage().is_none()),
                |el, err_msg| {
                    el.child(
                        div()
                            .p_2()
                            .rounded_md()
                            .bg(rgb(DANGER_BG))
                            .text_xs()
                            .child(self.hub.visible_notice(&err_msg)),
                    )
                },
            )
            .when(!sync_errors.is_empty(), |el| {
                let msg = sync_errors
                    .iter()
                    .map(|e| format!("{}: {}", e.source_name, e.message))
                    .collect::<Vec<_>>()
                    .join(" | ");
                el.child(
                    div()
                        .p_2()
                        .rounded_md()
                        .bg(rgb(DANGER_BG))
                        .text_xs()
                        .child(self.hub.calendar_sync_notice(&msg)),
                )
            })
            .child(body)
    }
    fn render_today_inspector(&self, cx: &mut Context<Self>) -> impl IntoElement + use<> {
        v_flex()
            .id("today-inspector")
            .flex_1()
            .min_h_0()
            .gap_3()
            .p_4()
            .rounded_lg()
            .bg(rgb(PANEL_BG))
            .border_1()
            .border_color(rgb(BORDER_HEX))
            .child(Self::pill_button(
                "today-back-to-agenda",
                self.hub.today_back_to_agenda(),
                false,
                |this, _, _| this.hub.clear_today_selection(),
                cx,
            ))
            .child(self.inspector_details(cx))
    }
    fn inspector_details(&self, cx: &mut Context<Self>) -> impl IntoElement + use<> {
        let conflicts = self.hub.selected_event_conflicts();
        let offers_join = self.hub.selected_event_offers_join(Local::now());
        match self.hub.selected_event() {
            Some(ev) => {
                let sources = ev
                    .source_accounts
                    .iter()
                    .map(|a| {
                        let ctx = self
                            .hub
                            .config()
                            .accounts
                            .iter()
                            .find(|cfg| &cfg.id == a)
                            .map(|cfg| match cfg.context {
                                ContextKind::Work => self.hub.calendar_context_work(),
                                ContextKind::Personal => self.hub.calendar_context_personal(),
                            })
                            .unwrap_or(self.hub.calendar_context_unknown());
                        format!("{} ({ctx})", a.0)
                    })
                    .collect::<Vec<_>>()
                    .join(", ");

                let current_rsvp = ev.rsvp_status;
                let conflict_names = conflicts
                    .iter()
                    .map(|c| c.title.as_str())
                    .collect::<Vec<_>>()
                    .join(", ");

                let ev_join_id = ev.id.clone();
                let first_link = ev.meeting_links.first().cloned();
                let show_babelfish = self.hub.event_babelfish_actions_visible();

                v_flex()
                    .gap_3()
                    .child(
                        div()
                            .text_base()
                            .font_bold()
                            .text_color(rgb(GOLD))
                            .child(ev.title.clone()),
                    )
                    .when(show_babelfish, |el| {
                        el.child(
                            h_flex()
                                .id("babelfish-event-actions")
                                .gap_2()
                                .child(Self::pill_button(
                                    "event-babelfish-summary",
                                    self.hub.calendar_summarize(),
                                    false,
                                    |this, _, cx| {
                                        match crate::babelfish::babelfish_ui_outcome(
                                            this.hub.summarize_selected_event(),
                                        ) {
                                            crate::babelfish::BabelfishUiOutcome::DraftCreated { draft_id } => {
                                                this.stage_status = None;
                                                this.hub.select_draft(Some(&draft_id));
                                                this.hub.set_section(HubSection::Drafts);
                                            }
                                            crate::babelfish::BabelfishUiOutcome::Failed { message } => {
                                                this.stage_status = Some(message);
                                            }
                                        }
                                        cx.notify();
                                    },
                                    cx,
                                ))
                                .child(Self::pill_button(
                                    "event-babelfish-translate",
                                    self.hub.calendar_translate(),
                                    false,
                                    |this, _, cx| {
                                        match crate::babelfish::babelfish_ui_outcome(
                                            this.hub.translate_selected_event(None),
                                        ) {
                                            crate::babelfish::BabelfishUiOutcome::DraftCreated { draft_id } => {
                                                this.stage_status = None;
                                                this.hub.select_draft(Some(&draft_id));
                                                this.hub.set_section(HubSection::Drafts);
                                            }
                                            crate::babelfish::BabelfishUiOutcome::Failed { message } => {
                                                this.stage_status = Some(message);
                                            }
                                        }
                                        cx.notify();
                                    },
                                    cx,
                                )),
                        )
                    })
                    .child(
                        div()
                            .text_xs()
                            .text_color(rgb(TEXT_MUTED))
                            .child(format_event_time(&self.hub, ev)),
                    )
                    .when_some(first_link, |el, link| {
                        let join_id = ev_join_id.clone();
                        el.child(
                            v_flex()
                                .gap_1()
                                .when(offers_join, |col| {
                                    col.child(Self::calendar_action_control(
                                        "insp-join",
                                        self.hub.calendar_join_label(platform_label(link.platform)),
                                        surface::calendar_action(surface::CalendarAction::Secondary),
                                        move |this, _, cx| this.join_meeting(&join_id, cx),
                                        cx,
                                    ))
                                })
                                .child(
                                    div()
                                        .font_family(surface::calendar_meta().family)
                                        .text_size(px(f32::from(surface::calendar_meta().size_px)))
                                        .text_color(surface_rgba(surface::calendar_meta().color))
                                        .child(link.url),
                                ),
                        )
                    })
                    .when(!conflicts.is_empty(), |el| {
                        el.child(
                            div()
                                .p_2()
                                .rounded_md()
                                .bg(rgb(AMBER_WARN_BG))
                                .text_xs()
                                .text_color(rgb(AMBER_WARN_TEXT))
                                .child(self.hub.calendar_conflict_line(&conflict_names)),
                        )
                    })
                    .child(div().text_xs().child(self.hub.calendar_sources_line(&sources)))
                    .child(div().text_xs().child(if ev.read_only {
                        self.hub.calendar_status_read_only()
                    } else {
                        self.hub.calendar_status_writable()
                    }))
                    .when(!ev.read_only, |el| {
                        el.child(
                            v_flex()
                                .gap_1()
                                .child(div().text_xs().text_color(rgb(TEXT_MUTED)).child(self.hub.calendar_rsvp()))
                                .child(
                                    h_flex()
                                        .gap_1()
                                        .child(Self::pill_button(
                                            "rsvp-yes",
                                            self.hub.calendar_rsvp_yes(),
                                            current_rsvp == Some(RsvpStatus::Accepted),
                                            |this, _, _| {
                                                let _ = this
                                                    .hub
                                                    .rsvp_selected_event(RsvpStatus::Accepted);
                                            },
                                            cx,
                                        ))
                                        .child(Self::pill_button(
                                            "rsvp-maybe",
                                            self.hub.calendar_rsvp_maybe(),
                                            current_rsvp == Some(RsvpStatus::Tentative),
                                            |this, _, _| {
                                                let _ = this
                                                    .hub
                                                    .rsvp_selected_event(RsvpStatus::Tentative);
                                            },
                                            cx,
                                        ))
                                        .child(Self::pill_button(
                                            "rsvp-no",
                                            self.hub.calendar_rsvp_no(),
                                            current_rsvp == Some(RsvpStatus::Declined),
                                            |this, _, _| {
                                                let _ = this
                                                    .hub
                                                    .rsvp_selected_event(RsvpStatus::Declined);
                                            },
                                            cx,
                                        )),
                                )
                                .child(Self::pill_button(
                                    "insp-edit",
                                    self.hub.calendar_editor_edit(),
                                    false,
                                    |this, window, cx| {
                                        this.open_edit_event_editor(window, cx);
                                        this.hub.set_section(HubSection::Calendar);
                                    },
                                    cx,
                                )),
                        )
                    })
                    .child(div().text_xs().child(
                        self.hub.calendar_ical_line(ev.ical_uid.as_deref().unwrap_or("—")),
                    ))
                    .when_some(ev.location.clone(), |el, loc| {
                        el.child(div().text_xs().child(self.hub.calendar_location_line(&loc)))
                    })
                    .into_any_element()
            }
            None => div()
                .text_xs()
                .text_color(rgb(TEXT_MUTED))
                .child(self.hub.calendar_select_prompt())
                .into_any_element(),
        }
    }
    pub(crate) fn render_inspector(&self, cx: &mut Context<Self>) -> impl IntoElement {
        v_flex()
            .w(px(300.))
            .h_full()
            .bg(rgb(RAIL_BG))
            .border_l_1()
            .border_color(rgb(BORDER_HEX))
            .p_4()
            .gap_3()
            .child(
                div()
                    .text_xs()
                    .font_semibold()
                    .text_color(rgb(TEXT_MUTED))
                    .child(self.hub.calendar_inspector()),
            )
            .child(self.inspector_details(cx))
    }
}
