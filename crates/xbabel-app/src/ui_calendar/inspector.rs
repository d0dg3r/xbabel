//! Calendar event inspector: the right column beside the grid, and the event detail block
//! the **Today** slot reuses. View data comes from the `HubController` calendar catalog.

use super::*;
use crate::controller::{EventAnswer, EventInspector, run_event_answer};

impl XbabelHubView {
    /// A **Babelfish** action on the selected event; it stands back while a request runs.
    fn babelfish_event_button(
        &self,
        id: &'static str,
        icon: surface::LucideIcon,
        action: &'static str,
        start: fn(&mut HubController) -> Result<(), xbabel_babelfish::BabelfishError>,
        cx: &mut Context<Self>,
    ) -> impl IntoElement {
        super::icon_button::icon_button(
            id,
            icon,
            None,
            self.hub.babelfish_control_label(action),
            cx.listener(move |this, _, _, cx| {
                this.start_babelfish(start);
                cx.notify();
            }),
        )
        .debug_selector(move || id.into())
        .when(self.hub.babelfish_busy(), super::icon_button::standing_back)
    }

    pub(super) fn inspector_details(
        &self,
        mut paints: Option<&mut TodayPaints>,
        cx: &mut Context<Self>,
    ) -> impl IntoElement + use<> {
        let conflicts = self.hub.selected_event_conflicts();
        let now = paints.as_ref().map_or_else(Local::now, |paints| paints.now);
        let offers_join = self.hub.selected_event_offers_join(now);
        match (self.hub.selected_event(), self.hub.event_inspector()) {
            (Some(ev), Some(view)) => {
                let conflict_names = conflicts
                    .iter()
                    .map(|c| c.title.as_str())
                    .collect::<Vec<_>>()
                    .join(", ");

                let ev_join_id = ev.id.clone();
                let offers_room_sound = offers_join && self.hub.event_offers_room_sound(ev);
                let first_link = ev.meeting_links.first().cloned();
                let show_babelfish = self.hub.event_babelfish_actions_visible();
                let on_today = paints.is_some();
                let body_size = px(f32::from(self.step_size(surface::ShellStep::Body)));
                let meta_size = px(f32::from(self.step_size(surface::ShellStep::Meta)));
                let join_paint = paints.as_mut().and_then(|paints| {
                    (first_link.is_some() && offers_join).then(|| paints.take())
                });
                let edit_paints = paints.as_mut().and_then(|paints| {
                    (!ev.read_only)
                        .then(|| (paints.take(), paints.take(), paints.take(), paints.take()))
                });

                v_flex()
                    .gap_3()
                    .child(if on_today {
                        div()
                            .font_family("Inter")
                            .font_weight(FontWeight::SEMIBOLD)
                            .text_size(body_size)
                            .text_color(surface_rgba(surface::ObsidianText::Primary.color()))
                            .child(ev.title.clone())
                            .into_any_element()
                    } else {
                        div()
                            .text_base()
                            .font_bold()
                            .text_color(surface_rgba(
                                surface::shell_type(surface::ShellStep::Title).color,
                            ))
                            .child(ev.title.clone())
                            .into_any_element()
                    })
                    .when(show_babelfish, |el| {
                        el.child(
                            h_flex()
                                .id("babelfish-event-actions")
                                .gap_2()
                                .child(self.babelfish_event_button(
                                    "event-babelfish-summary",
                                    surface::LucideIcon::Sparkles,
                                    self.hub.calendar_summarize(),
                                    |hub| hub.start_selected_event_summary(),
                                    cx,
                                ))
                                .child(self.babelfish_event_button(
                                    "event-babelfish-translate",
                                    surface::LucideIcon::Languages,
                                    self.hub.calendar_translate(),
                                    |hub| hub.start_selected_event_translation(None),
                                    cx,
                                )),
                        )
                    })
                    .child(if on_today {
                        inter_line(
                            surface::TypeStep::Meta,
                            self.step_size(surface::ShellStep::Meta),
                            format_event_time(&self.hub, ev),
                        )
                        .into_any_element()
                    } else {
                        div()
                            .text_xs()
                            .text_color(surface_rgba(surface::ObsidianText::Secondary.color()))
                            .child(format_event_time(&self.hub, ev))
                            .into_any_element()
                    })
                    .when_some(first_link, |el, link| {
                        let join_id = ev_join_id.clone();
                        let room_join_id = ev_join_id.clone();
                        el.child(
                            v_flex()
                                .gap_1()
                                .when(offers_join, |col| {
                                    let on_calendar = self.hub.section() == HubSection::Calendar;
                                    col.child(if on_calendar {
                                        self.calendar_action_control(
                                            "insp-join",
                                            self.hub
                                                .calendar_join_label(platform_label(link.platform)),
                                            surface::calendar_action(
                                                surface::CalendarAction::Secondary,
                                            ),
                                            move |this, _, cx| this.join_meeting(&join_id, cx),
                                            cx,
                                        )
                                        .into_any_element()
                                    } else {
                                        match join_paint {
                                            Some(paint) => {
                                                let join_id = join_id.clone();
                                                let join_bg = paint
                                                    .fill
                                                    .map(surface_rgba)
                                                    .unwrap_or_else(|| {
                                                        surface_rgba(
                                                            surface::ObsidianAccent::Champagne
                                                                .color(),
                                                        )
                                                    });
                                                let join_text = if paint.fill.is_some() {
                                                    surface_rgba(paint.text)
                                                } else {
                                                    surface_rgba(
                                                        surface::ObsidianAccent::OnChampagne
                                                            .color(),
                                                    )
                                                };
                                                let champagne_hover = surface_rgba(
                                                    surface::ObsidianAccent::ChampagneHover.color(),
                                                );
                                                h_flex()
                                                    .child(
                                                        h_flex()
                                                            .spoken(
                                                                "insp-join",
                                                                Role::Button,
                                                                self.hub.calendar_join_label(
                                                                    platform_label(link.platform),
                                                                ),
                                                            )
                                                            .items_center()
                                                            .gap(px(6.))
                                                            .px(px(14.))
                                                            .py(px(8.))
                                                            .rounded_md()
                                                            .bg(join_bg)
                                                            .text_color(join_text)
                                                            .text_size(body_size)
                                                            .font_weight(FontWeight::SEMIBOLD)
                                                            .cursor_pointer()
                                                            .hover(move |s| s.bg(champagne_hover))
                                                            .on_click(cx.listener(
                                                                move |this, _, _, cx| {
                                                                    cx.stop_propagation();
                                                                    this.join_meeting(&join_id, cx);
                                                                    cx.notify();
                                                                },
                                                            ))
                                                            .child(
                                                                svg()
                                                                    .path(
                                                                        surface::LucideIcon::Video
                                                                            .asset_path(),
                                                                    )
                                                                    .size(px(14.))
                                                                    .text_color(join_text),
                                                            )
                                                            .child(div().child(
                                                                self.hub.calendar_join_label(
                                                                    platform_label(link.platform),
                                                                ),
                                                            )),
                                                    )
                                                    .into_any_element()
                                            }
                                            None => {
                                                let join_id = join_id.clone();
                                                Self::pill_button(
                                                    "insp-join",
                                                    self.hub.calendar_join_label(platform_label(
                                                        link.platform,
                                                    )),
                                                    true,
                                                    move |this, _, cx| {
                                                        this.join_meeting(&join_id, cx)
                                                    },
                                                    cx,
                                                )
                                                .into_any_element()
                                            }
                                        }
                                    })
                                })
                                .when(offers_room_sound, |col| {
                                    col.child(h_flex().child(Self::pill_button(
                                        "insp-join-room-sound",
                                        self.hub.call_join_with_room_sound_label(),
                                        false,
                                        move |this, _, cx| {
                                            let sound = controller::MeetingSound::Room;
                                            this.join_meeting_with(&room_join_id, sound, cx);
                                        },
                                        cx,
                                    )))
                                })
                                .child(if on_today {
                                    inter_line(
                                        surface::TypeStep::Meta,
                                        self.step_size(surface::ShellStep::Meta),
                                        link.url.clone(),
                                    )
                                    .into_any_element()
                                } else if self.hub.section() == HubSection::Calendar {
                                    let mut meta = surface::calendar_meta();
                                    meta.size_px = self.step_size(surface::ShellStep::Meta);
                                    div()
                                        .font_family(meta.family)
                                        .text_size(px(f32::from(meta.size_px)))
                                        .text_color(surface_rgba(meta.color))
                                        .child(link.url.clone())
                                        .into_any_element()
                                } else {
                                    div()
                                        .text_xs()
                                        .text_color(surface_rgba(
                                            surface::ChromeRole::Muted.color(),
                                        ))
                                        .child(link.url.clone())
                                        .into_any_element()
                                }),
                        )
                    })
                    .when(!conflicts.is_empty(), |el| {
                        let warn = surface::status_banner_paint(surface::StatusRole::Warning);
                        el.child(
                            div()
                                .p_2()
                                .rounded_md()
                                .bg(surface_rgba(warn.background))
                                .border_1()
                                .border_color(surface_rgba(warn.border))
                                .text_xs()
                                .text_color(surface_rgba(warn.text))
                                .child(self.hub.calendar_conflict_line(&conflict_names)),
                        )
                    })
                    .child(self.inspector_source_row(&view, meta_size))
                    .when(!ev.read_only, |el| {
                        el.child(match edit_paints {
                            Some((_yes, _maybe, _no, edit)) => {
                                let agenda_surface = surface::today_agenda_surface();
                                let panel_bg = surface_rgba(agenda_surface.panel_bg);
                                let hover_bg = surface_rgba(agenda_surface.row_hover_bg);
                                let border_default =
                                    surface_rgba(surface::ObsidianBorder::Default.color());
                                let edit_text = surface_rgba(edit.text);
                                v_flex()
                                    .gap_2()
                                    .child(inter_line(
                                        surface::TypeStep::Meta,
                                        self.step_size(surface::ShellStep::Meta),
                                        self.hub.calendar_rsvp(),
                                    ))
                                    .child(self.inspector_answer(&view, cx))
                                    .child(
                                        h_flex().child(
                                            div()
                                                .spoken(
                                                    "insp-edit",
                                                    Role::Button,
                                                    self.hub.calendar_editor_edit(),
                                                )
                                                .px(px(10.))
                                                .py(px(5.))
                                                .rounded_md()
                                                .bg(panel_bg)
                                                .border_1()
                                                .border_color(border_default)
                                                .text_size(meta_size)
                                                .font_weight(FontWeight::MEDIUM)
                                                .text_color(edit_text)
                                                .cursor_pointer()
                                                .hover(move |s| s.bg(hover_bg))
                                                .on_click(cx.listener(|this, _, window, cx| {
                                                    cx.stop_propagation();
                                                    this.open_edit_event_editor(window, cx);
                                                    this.hub.set_section(HubSection::Calendar);
                                                    cx.notify();
                                                }))
                                                .child(self.hub.calendar_editor_edit()),
                                        ),
                                    )
                                    .into_any_element()
                            }
                            None => v_flex()
                                .gap_1()
                                .child(
                                    div()
                                        .text_xs()
                                        .text_color(surface_rgba(
                                            surface::ObsidianText::Secondary.color(),
                                        ))
                                        .child(self.hub.calendar_rsvp()),
                                )
                                .child(self.inspector_answer(&view, cx))
                                .child(Self::pill_button(
                                    "insp-edit",
                                    self.hub.calendar_editor_edit(),
                                    false,
                                    |this, window, cx| {
                                        this.open_edit_event_editor(window, cx);
                                        this.hub.set_section(HubSection::Calendar);
                                    },
                                    cx,
                                ))
                                .into_any_element(),
                        })
                    })
                    .when_some(ev.location.clone(), |el, loc| {
                        el.child(div().text_xs().child(self.hub.calendar_location_line(&loc)))
                    })
                    .into_any_element()
            }
            _ => div()
                .text_xs()
                .text_color(surface_rgba(surface::ObsidianText::Secondary.color()))
                .child(self.hub.calendar_select_prompt())
                .into_any_element(),
        }
    }

    /// The calendar's right column: the inspector, or the event editor in its second mode.
    pub(crate) fn render_inspector(&self, cx: &mut Context<Self>) -> impl IntoElement {
        let inspector_w = surface::shell_geometry_px(surface::shell_geometry().inspector_width_px);
        v_flex()
            .w(inspector_w)
            .flex_none()
            .h_full()
            .bg(surface_rgba(surface::ObsidianElevation::Panel.color()))
            .border_l_1()
            .border_color(surface_rgba(surface::ObsidianBorder::Subtle.color()))
            .id("calendar-right-column")
            .overflow_y_scroll()
            .p_4()
            .gap_3()
            .child(match self.hub.calendar_right_column() {
                controller::CalendarRightColumn::Editor => {
                    self.render_event_editor(cx).into_any_element()
                }
                controller::CalendarRightColumn::Inspector => {
                    self.inspector_details(None, cx).into_any_element()
                }
            })
    }

    /// The answer: the RSVP segments, or the note of an **Invitation** that does not name the
    /// owner (no answer then). An answer still running in the background, or a reply to the
    /// organizer that failed, shows beneath.
    fn inspector_answer(&self, view: &EventInspector, cx: &mut Context<Self>) -> AnyElement {
        let answer = self.inspector_answer_control(view, cx);
        if view.answer_pending.is_none() && view.reply_error.is_none() {
            return answer;
        }
        v_flex()
            .gap_1()
            .child(answer)
            .child(
                div()
                    .text_xs()
                    .text_color(surface_rgba(surface::ObsidianText::Secondary.color()))
                    .when_some(view.answer_pending, |column, pending| column.child(pending)),
            )
            .when_some(view.reply_error.clone(), |column, error| {
                column.child(
                    div()
                        .text_xs()
                        .text_color(surface_rgba(
                            surface::status(surface::StatusRole::Error).color,
                        ))
                        .child(error),
                )
            })
            .into_any_element()
    }

    /// Runs a chosen answer on the background executor, as the sync runs its fetches (own
    /// keyring, the live SMTP sender for the reply), and hands the result to the Hub.
    fn run_answer_in_background(&mut self, answer: EventAnswer, cx: &mut Context<Self>) {
        cx.spawn(async move |this, cx| {
            let answered = cx
                .background_executor()
                .spawn(async move {
                    run_event_answer(
                        answer,
                        &OsKeyringSecretStore,
                        &xbabel_mail::LiveSmtpSender::default(),
                    )
                })
                .await;
            let _ = this.update(cx, |view, cx| {
                let _ = view.hub.apply_event_answer(answered);
                cx.notify();
            });
        })
        .detach();
    }

    fn inspector_answer_control(
        &self,
        view: &EventInspector,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        match view.invitation_note {
            Some(note) => div()
                .text_xs()
                .text_color(surface_rgba(surface::ObsidianText::Secondary.color()))
                .child(note)
                .into_any_element(),
            None => h_flex()
                .child(self.rsvp_segmented_control(view, cx))
                .into_any_element(),
        }
    }

    /// «Zusagen | Vielleicht | Absagen» as the shared segmented control.
    fn rsvp_segmented_control(&self, view: &EventInspector, cx: &mut Context<Self>) -> AnyElement {
        let segments = view
            .rsvp
            .iter()
            .map(|segment| {
                let status = segment.status;
                Segment {
                    id: format!("rsvp-{status:?}").into(),
                    label: segment.label.into(),
                    active: segment.active,
                    on_click: Box::new(
                        move |this: &mut Self, _: &mut Window, cx: &mut Context<Self>| {
                            if let Ok(Some(answer)) = this.hub.rsvp_selected_event(status) {
                                this.run_answer_in_background(answer, cx);
                            }
                        },
                    ),
                }
            })
            .collect();
        self.obsidian_segmented_control("insp-rsvp", segments, cx)
    }

    /// The **CalendarSource** names with their colour dot, then the read-only badge if any.
    fn inspector_source_row(&self, view: &EventInspector, meta_size: Pixels) -> AnyElement {
        let text = surface_rgba(surface::ObsidianText::Secondary.color());
        h_flex()
            .flex_wrap()
            .items_center()
            .gap_2()
            .children(view.sources.iter().map(|source| {
                h_flex()
                    .items_center()
                    .gap(px(6.))
                    .child(
                        div()
                            .size(px(8.))
                            .flex_none()
                            .rounded_full()
                            .bg(surface_rgba(surface::calendar_source_color(
                                parse_hex_color(&source.color_hex),
                            ))),
                    )
                    .child(
                        div()
                            .font_family("Inter")
                            .text_size(meta_size)
                            .text_color(text)
                            .child(source.name.clone()),
                    )
            }))
            .when_some(view.read_only_badge, |row, badge| {
                row.child(
                    div()
                        .px(px(6.))
                        .py(px(1.))
                        .rounded(px(4.))
                        .border_1()
                        .border_color(surface_rgba(surface::ObsidianBorder::Default.color()))
                        .font_family("Inter")
                        .text_size(meta_size)
                        .text_color(text)
                        .child(badge),
                )
            })
            .into_any_element()
    }
}
