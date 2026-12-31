//! Calendar event editor in the right column beside the grid: title, mini month for the
//! date, start and end time, the target **CalendarSource** of a new **UnifiedEvent**, and
//! the meeting link. Mode, date and target live in the `HubController`
//! (`controller/catalog_calendar/editor.rs`); this file only renders them and keeps the
//! text inputs.

use super::*;

impl XbabelHubView {
    pub(crate) fn open_prefilled_event_editor(
        &mut self,
        prefill: controller::EventEditorPrefill,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        self.hub.begin_prefilled_event(&prefill);
        let (start, end) = local_times(prefill.start_epoch_secs, prefill.end_epoch_secs);
        self.reset_editor_choices(EditorLinkMode::None);
        self.fill_editor_inputs(
            EditorInputs {
                title: prefill.title,
                start,
                end,
                location: prefill.location.unwrap_or_default(),
                attendee: prefill.attendee_email.unwrap_or_default(),
                custom_link: String::new(),
            },
            window,
            cx,
        );
        // Event-Editor UI has no description field yet; keep value on the prefill model only.
        let _description = prefill.description;
    }

    pub(crate) fn open_new_event_editor(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        self.hub.begin_new_event();
        self.reset_editor_choices(EditorLinkMode::None);
        self.fill_editor_inputs(
            EditorInputs {
                title: String::new(),
                start: "10:00".into(),
                end: "11:00".into(),
                location: String::new(),
                attendee: String::new(),
                custom_link: String::new(),
            },
            window,
            cx,
        );
    }

    pub(crate) fn open_edit_event_editor(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if !self.hub.begin_edit_selected_event() {
            return;
        }
        let Some(ev) = self.hub.selected_event().cloned() else {
            return;
        };
        let (start, end) = local_times(ev.start_epoch_secs, ev.end_epoch_secs);
        let (link_mode, custom_link) = match ev.meeting_links.first() {
            Some(link) if link.platform == MeetingPlatform::Jitsi => {
                (EditorLinkMode::Jitsi, String::new())
            }
            Some(link) if link.platform == MeetingPlatform::GoogleMeet => {
                (EditorLinkMode::GoogleMeet, String::new())
            }
            Some(link) if link.platform == MeetingPlatform::Teams => {
                (EditorLinkMode::TeamsMeeting, String::new())
            }
            Some(link) => (EditorLinkMode::Custom, link.url.clone()),
            None => (EditorLinkMode::None, String::new()),
        };
        self.reset_editor_choices(link_mode);
        self.fill_editor_inputs(
            EditorInputs {
                title: ev.title,
                start,
                end,
                location: ev.location.unwrap_or_default(),
                attendee: String::new(),
                custom_link,
            },
            window,
            cx,
        );
    }

    fn reset_editor_choices(&mut self, link_mode: EditorLinkMode) {
        self.editor_status = None;
        self.ed_repeat = SimpleRepeat::None;
        self.ed_link_mode = link_mode;
        self.ed_extra_sources.clear();
    }

    fn fill_editor_inputs(
        &mut self,
        inputs: EditorInputs,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let fields = [
            (&self.ed_title_input, inputs.title),
            (&self.ed_start_input, inputs.start),
            (&self.ed_end_input, inputs.end),
            (&self.ed_location_input, inputs.location),
            (&self.ed_attendee_input, inputs.attendee),
            (&self.ed_custom_link_input, inputs.custom_link),
        ];
        for (input, value) in fields {
            input.update(cx, |i, cx| i.set_value(value, window, cx));
        }
    }

    pub(crate) fn save_event_editor(&mut self, cx: &mut Context<Self>) {
        let title = self.ed_title_input.read(cx).value().trim().to_string();
        if title.is_empty() {
            self.editor_status = Some(self.hub.calendar_title_required().to_string());
            return;
        }
        let start_str = self.ed_start_input.read(cx).value().trim().to_string();
        let end_str = self.ed_end_input.read(cx).value().trim().to_string();
        let Ok(start) = NaiveTime::parse_from_str(&start_str, "%H:%M") else {
            self.editor_status = Some(self.hub.calendar_start_invalid().to_string());
            return;
        };
        let Ok(end) = NaiveTime::parse_from_str(&end_str, "%H:%M") else {
            self.editor_status = Some(self.hub.calendar_end_invalid().to_string());
            return;
        };
        let location = {
            let loc = self.ed_location_input.read(cx).value().trim().to_string();
            (!loc.is_empty()).then_some(loc)
        };
        let description = {
            let attendee = self.ed_attendee_input.read(cx).value().trim().to_string();
            (!attendee.is_empty()).then(|| format!("Teilnehmer: {attendee}"))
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
        let form = controller::EditorForm {
            title,
            start,
            end,
            location,
            description,
            repeat: self.ed_repeat,
            meeting_link,
            extra_target_source_ids: self.ed_extra_sources.clone(),
        };
        match self.hub.save_event_editor(form) {
            Ok(_) => self.editor_status = None,
            Err(err) => {
                self.editor_status = Some(
                    self.hub
                        .calendar_save_failed(&self.hub.settings_shown_message(&err.to_string())),
                );
            }
        }
    }

    /// The editor as the right column's second mode; the grid stays in the center.
    pub(crate) fn render_event_editor(&self, cx: &mut Context<Self>) -> impl IntoElement {
        let meta_size = px(f32::from(self.step_size(surface::ShellStep::Meta)));
        let secondary = surface_rgba(surface::ObsidianText::Secondary.color());
        let chosen_target = self
            .hub
            .editor_target_sources()
            .into_iter()
            .find(|source| source.chosen)
            .map(|source| source.id);
        let writable_ids_names: Vec<(String, String)> = self
            .hub
            .writable_sources_for_active_context()
            .into_iter()
            .filter(|s| chosen_target.as_deref() != Some(s.id.as_str()))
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

        let link_modes = [
            (
                "ed-link-none",
                self.hub.calendar_link_none(),
                EditorLinkMode::None,
            ),
            (
                "ed-link-jitsi",
                self.hub.calendar_link_jitsi(),
                EditorLinkMode::Jitsi,
            ),
            (
                "ed-link-meet",
                self.hub.calendar_link_google_meet(),
                EditorLinkMode::GoogleMeet,
            ),
            (
                "ed-link-teams",
                self.hub.calendar_link_teams(),
                EditorLinkMode::TeamsMeeting,
            ),
            (
                "ed-link-custom",
                self.hub.calendar_link_custom(),
                EditorLinkMode::Custom,
            ),
        ];
        let link_buttons: Vec<_> = link_modes
            .into_iter()
            .map(|(id, label, mode)| {
                Self::pill_button(
                    id,
                    label,
                    self.ed_link_mode == mode,
                    move |this, _, _| this.ed_link_mode = mode,
                    cx,
                )
            })
            .collect();

        let field_label = |label: &'static str| {
            div()
                .font_family("Inter")
                .text_size(meta_size)
                .text_color(secondary)
                .child(label)
        };

        v_flex()
            .gap_3()
            .child(
                h_flex()
                    .items_center()
                    .justify_between()
                    .gap_2()
                    .child(
                        div()
                            .text_base()
                            .font_bold()
                            .text_color(surface_rgba(
                                surface::shell_type(surface::ShellStep::Title).color,
                            ))
                            .child(self.hub.calendar_editor_heading()),
                    )
                    .child(Self::pill_button(
                        "ed-cancel",
                        self.hub.calendar_cancel(),
                        false,
                        |this, _, _| {
                            this.hub.cancel_event_editor();
                            this.editor_status = None;
                        },
                        cx,
                    )),
            )
            .child(Input::new(&self.ed_title_input))
            .child(self.editor_mini_month(cx))
            .child(
                h_flex()
                    .gap_2()
                    .child(div().flex_1().child(Input::new(&self.ed_start_input)))
                    .child(div().flex_1().child(Input::new(&self.ed_end_input))),
            )
            .child(self.editor_target_choice(cx))
            .child(Input::new(&self.ed_location_input))
            .child(Input::new(&self.ed_attendee_input))
            .child(
                v_flex()
                    .gap_1()
                    .child(field_label(self.hub.calendar_repeat_label()))
                    .child(h_flex().flex_wrap().gap_2().children(repeat_buttons)),
            )
            .child(
                v_flex()
                    .gap_1()
                    .child(field_label(self.hub.calendar_online_meeting()))
                    .child(h_flex().flex_wrap().gap_2().children(link_buttons)),
            )
            .when(self.ed_link_mode == EditorLinkMode::Custom, |el| {
                el.child(Input::new(&self.ed_custom_link_input))
            })
            .when(!extra_buttons.is_empty(), |el| {
                el.child(
                    v_flex()
                        .gap_1()
                        .child(field_label(self.hub.calendar_extra_calendars()))
                        .child(h_flex().flex_wrap().gap_2().children(extra_buttons)),
                )
            })
            .child(
                h_flex()
                    .gap_3()
                    .items_center()
                    .child(self.editor_save_button(cx))
                    .when_some(self.editor_status.clone(), |el, status| {
                        el.child(
                            div()
                                .text_xs()
                                .text_color(surface_rgba(
                                    surface::status(surface::StatusRole::Warning).color,
                                ))
                                .child(status),
                        )
                    }),
            )
    }

    fn editor_save_button(&self, cx: &mut Context<Self>) -> impl IntoElement {
        let front = self.front_surface();
        let save = if matches!(
            front,
            surface::FrontSurface::Cover(surface::FrontCover::Editor)
        ) {
            surface::front_commit(front, surface::Commit::Present).expect("the editor commits")
        } else {
            surface::shell_chrome(surface::ShellChrome::CommandPalette).button
        };
        let mut copy = surface::shell_chrome(surface::ShellChrome::CommandPalette).body;
        copy.size_px = self.step_size(surface::ShellStep::Body);
        div()
            .spoken("ed-save", Role::Button, self.hub.calendar_save())
            .px_3()
            .py_2()
            .rounded_md()
            .font_family(copy.family)
            .font_weight(FontWeight(f32::from(copy.weight)))
            .text_size(px(f32::from(copy.size_px)))
            .text_color(surface_rgba(save.text))
            .when_some(save.fill, |button, fill| button.bg(surface_rgba(fill)))
            .cursor_pointer()
            .on_click(cx.listener(|this, _, _, cx| {
                this.save_event_editor(cx);
                cx.notify();
            }))
            .child(self.hub.calendar_save())
    }

    /// The date as a mini month: one click picks the day, the arrows show other months.
    fn editor_mini_month(&self, cx: &mut Context<Self>) -> AnyElement {
        let Some(month) = self.hub.editor_mini_month() else {
            return div().into_any_element();
        };
        let cal = surface::calendar_obsidian_surface();
        let accent = surface_rgba(surface::ObsidianAccent::Champagne.color());
        let on_accent = surface_rgba(surface::ObsidianAccent::OnChampagne.color());
        let text_primary = surface_rgba(surface::ObsidianText::Primary.color());
        let text_secondary = surface_rgba(surface::ObsidianText::Secondary.color());
        let text_muted = surface_rgba(surface::ObsidianText::Muted.color());
        let hover_bg = surface_rgba(surface::ObsidianElevation::Hover.color());
        let weekdays: Vec<_> = month
            .days
            .iter()
            .take(7)
            .map(|day| {
                div()
                    .flex_1()
                    .flex()
                    .justify_center()
                    .font_family(cal.mono_font_family)
                    .text_size(px(10.))
                    .text_color(text_muted)
                    .child(
                        self.hub
                            .calendar_weekday_short(day.date.weekday())
                            .chars()
                            .take(2)
                            .collect::<String>(),
                    )
            })
            .collect();
        let weeks: Vec<_> = month
            .days
            .chunks(7)
            .enumerate()
            .map(|(week, days)| {
                h_flex()
                    .w_full()
                    .gap(px(2.))
                    .children(days.iter().enumerate().map(|(col, day)| {
                        let date = day.date;
                        div()
                            .spoken(
                                ("ed-day", week * 7 + col),
                                Role::Button,
                                self.hub.day_spoken(date),
                            )
                            .aria_selected(day.picked)
                            .flex_1()
                            .h(px(24.))
                            .rounded(px(5.))
                            .flex()
                            .items_center()
                            .justify_center()
                            .font_family(cal.mono_font_family)
                            .text_size(px(11.))
                            .cursor_pointer()
                            .when(day.picked, |el| {
                                el.bg(accent)
                                    .text_color(on_accent)
                                    .font_weight(FontWeight::SEMIBOLD)
                            })
                            .when(!day.picked, |el| {
                                el.text_color(if day.in_month {
                                    text_secondary
                                } else {
                                    text_muted
                                })
                                .hover(move |s| s.bg(hover_bg).text_color(text_primary))
                            })
                            .on_click(cx.listener(move |this, _, _, cx| {
                                this.hub.pick_editor_date(date);
                                cx.notify();
                            }))
                            .child(date.day().to_string())
                    }))
            })
            .collect();
        v_flex()
            .gap(px(4.))
            .p(px(8.))
            .rounded_md()
            .border_1()
            .border_color(surface_rgba(surface::ObsidianBorder::Subtle.color()))
            .child(
                h_flex()
                    .items_center()
                    .justify_between()
                    .child(
                        self.obsidian_icon_button(
                            "ed-month-prev",
                            surface::calendar_step_icon(surface::CalendarStep::Previous),
                            self.hub
                                .calendar_step_label(surface::CalendarStep::Previous),
                            |this, _, _| this.hub.step_editor_month(-1),
                            cx,
                        ),
                    )
                    .child(
                        div()
                            .text_size(px(13.))
                            .font_weight(FontWeight::SEMIBOLD)
                            .text_color(text_primary)
                            .child(month.title),
                    )
                    .child(self.obsidian_icon_button(
                        "ed-month-next",
                        surface::calendar_step_icon(surface::CalendarStep::Next),
                        self.hub.calendar_step_label(surface::CalendarStep::Next),
                        |this, _, _| this.hub.step_editor_month(1),
                        cx,
                    )),
            )
            .child(h_flex().w_full().gap(px(2.)).children(weekdays))
            .children(weeks)
            .when_some(self.hub.editor_date(), |el, date| {
                el.child(
                    div()
                        .pt(px(4.))
                        .font_family("Inter")
                        .text_size(px(f32::from(self.step_size(surface::ShellStep::Meta))))
                        .text_color(text_secondary)
                        .child(self.hub.visible_date(date)),
                )
            })
            .into_any_element()
    }

    /// Where a new **UnifiedEvent** is saved: one chip per writable calendar, colour dot first.
    fn editor_target_choice(&self, cx: &mut Context<Self>) -> AnyElement {
        let targets = self.hub.editor_target_sources();
        if targets.is_empty() {
            return div().into_any_element();
        }
        let meta_size = px(f32::from(self.step_size(surface::ShellStep::Meta)));
        let secondary = surface_rgba(surface::ObsidianText::Secondary.color());
        let primary = surface_rgba(surface::ObsidianText::Primary.color());
        let accent = surface_rgba(surface::ObsidianAccent::Champagne.color());
        let border = surface_rgba(surface::ObsidianBorder::Default.color());
        let hover_bg = surface_rgba(surface::ObsidianElevation::Hover.color());
        v_flex()
            .gap_1()
            .child(
                div()
                    .font_family("Inter")
                    .text_size(meta_size)
                    .text_color(secondary)
                    .child(self.hub.calendar_editor_target_heading()),
            )
            .child(
                h_flex()
                    .flex_wrap()
                    .gap_2()
                    .children(targets.into_iter().enumerate().map(|(idx, target)| {
                        let id = target.id.clone();
                        h_flex()
                            .spoken(("ed-target", idx), Role::Button, target.name.clone())
                            .aria_selected(target.chosen)
                            .items_center()
                            .gap(px(6.))
                            .px(px(10.))
                            .py(px(4.))
                            .rounded_md()
                            .border_1()
                            .border_color(if target.chosen { accent } else { border })
                            .cursor_pointer()
                            .hover(move |s| s.bg(hover_bg))
                            .on_click(cx.listener(move |this, _, _, cx| {
                                this.hub.choose_editor_target_source(&id);
                                this.ed_extra_sources.retain(|extra| extra != &id);
                                cx.notify();
                            }))
                            .child(
                                div()
                                    .size(px(8.))
                                    .flex_none()
                                    .rounded_full()
                                    .bg(surface_rgba(surface::calendar_source_color(
                                        parse_hex_color(&target.color_hex),
                                    ))),
                            )
                            .child(
                                div()
                                    .font_family("Inter")
                                    .text_size(meta_size)
                                    .text_color(if target.chosen { primary } else { secondary })
                                    .child(target.name),
                            )
                    })),
            )
            .into_any_element()
    }
}

/// The editor's text inputs besides the date, which the mini month owns.
struct EditorInputs {
    title: String,
    start: String,
    end: String,
    location: String,
    attendee: String,
    custom_link: String,
}

/// Local «HH:MM» of a start and end instant, for the time inputs.
fn local_times(start_epoch_secs: i64, end_epoch_secs: i64) -> (String, String) {
    let start = DateTime::from_timestamp(start_epoch_secs, 0)
        .map(|dt| dt.with_timezone(&Local))
        .unwrap_or_else(Local::now);
    let end = DateTime::from_timestamp(end_epoch_secs, 0)
        .map(|dt| dt.with_timezone(&Local))
        .unwrap_or(start + Duration::hours(1));
    (
        start.format("%H:%M").to_string(),
        end.format("%H:%M").to_string(),
    )
}
