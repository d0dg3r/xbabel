//! Calendar event inspector: the right column beside the grid, and the event detail block
//! the **Today** slot reuses. View data comes from the `HubController` calendar catalog.

use super::*;

impl XbabelHubView {
    pub(super) fn inspector_details(
        &self,
        mut paints: Option<&mut TodayPaints>,
        cx: &mut Context<Self>,
    ) -> impl IntoElement + use<> {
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
                                                this.stage_status = Some(this.hub.settings_shown_message(&message));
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
                                                this.stage_status = Some(this.hub.settings_shown_message(&message));
                                            }
                                        }
                                        cx.notify();
                                    },
                                    cx,
                                )),
                        )
                    })
                    .child(if on_today {
                        inter_line(
                            surface::TypeStep::Meta, self.step_size(surface::ShellStep::Meta),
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
                        el.child(
                            v_flex()
                                .gap_1()
                                .when(offers_join, |col| {
                                    let on_calendar =
                                        self.hub.section() == HubSection::Calendar;
                                    col.child(if on_calendar {
                                        self.calendar_action_control(
                                            "insp-join",
                                            self.hub.calendar_join_label(platform_label(
                                                link.platform,
                                            )),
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
                                                            .id("insp-join")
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
                                                            .child(
                                                                div().child(
                                                                    self.hub.calendar_join_label(
                                                                        platform_label(
                                                                            link.platform,
                                                                        ),
                                                                    ),
                                                                ),
                                                            ),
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
                                .child(if on_today {
                                    inter_line(surface::TypeStep::Meta, self.step_size(surface::ShellStep::Meta), link.url.clone())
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
                                        .text_color(surface_rgba(surface::ChromeRole::Muted.color()))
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
                    .child(div().text_xs().child(self.hub.calendar_sources_line(&sources)))
                    .child(div().text_xs().child(if ev.read_only {
                        self.hub.calendar_status_read_only()
                    } else {
                        self.hub.calendar_status_writable()
                    }))
                    .when(!ev.read_only, |el| {
                        el.child(match edit_paints {
                            Some((_yes, _maybe, _no, edit)) => {
                                let agenda_surface = surface::today_agenda_surface();
                                let panel_bg = surface_rgba(agenda_surface.panel_bg);
                                let hover_bg = surface_rgba(agenda_surface.row_hover_bg);
                                let border_subtle = surface_rgba(agenda_surface.row_border);
                                let border_default =
                                    surface_rgba(surface::ObsidianBorder::Default.color());
                                let active_bg =
                                    surface_rgba(surface::ObsidianAccent::Tint.color());
                                let active_border =
                                    surface_rgba(surface::ObsidianAccent::Border.color());
                                let active_text =
                                    surface_rgba(surface::ObsidianAccent::Champagne.color());
                                let inactive_text =
                                    surface_rgba(surface::ObsidianText::Secondary.color());
                                let edit_text = surface_rgba(edit.text);
                                let rsvp_pill = |id: &'static str,
                                                 label: &'static str,
                                                 status: RsvpStatus,
                                                 cx: &mut Context<Self>| {
                                    let active = current_rsvp == Some(status);
                                    div()
                                        .id(id)
                                        .px(px(10.))
                                        .py(px(5.))
                                        .rounded_sm()
                                        .text_size(meta_size)
                                        .font_weight(if active {
                                            FontWeight::SEMIBOLD
                                        } else {
                                            FontWeight::MEDIUM
                                        })
                                        .text_color(if active { active_text } else { inactive_text })
                                        .when(active, |pill| {
                                            pill.bg(active_bg)
                                                .border_1()
                                                .border_color(active_border)
                                        })
                                        .when(!active, |pill| {
                                            pill.hover(move |s| s.bg(hover_bg))
                                        })
                                        .cursor_pointer()
                                        .on_click(cx.listener(move |this, _, _, cx| {
                                            cx.stop_propagation();
                                            let _ = this.hub.rsvp_selected_event(status);
                                            cx.notify();
                                        }))
                                        .child(label)
                                };
                                v_flex()
                                    .gap_2()
                                    .child(inter_line(
                                        surface::TypeStep::Meta,
                                        self.step_size(surface::ShellStep::Meta),
                                        self.hub.calendar_rsvp(),
                                    ))
                                    .child(
                                        h_flex().child(
                                            h_flex()
                                                .p(px(2.))
                                                .gap(px(2.))
                                                .rounded_md()
                                                .bg(panel_bg)
                                                .border_1()
                                                .border_color(border_subtle)
                                                .child(rsvp_pill(
                                                    "rsvp-yes",
                                                    self.hub.calendar_rsvp_yes(),
                                                    RsvpStatus::Accepted,
                                                    cx,
                                                ))
                                                .child(rsvp_pill(
                                                    "rsvp-maybe",
                                                    self.hub.calendar_rsvp_maybe(),
                                                    RsvpStatus::Tentative,
                                                    cx,
                                                ))
                                                .child(rsvp_pill(
                                                    "rsvp-no",
                                                    self.hub.calendar_rsvp_no(),
                                                    RsvpStatus::Declined,
                                                    cx,
                                                )),
                                        ),
                                    )
                                    .child(
                                        h_flex().child(
                                            div()
                                                .id("insp-edit")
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
                                ))
                                .into_any_element(),
                        })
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
                .text_color(surface_rgba(surface::ObsidianText::Secondary.color()))
                .child(self.hub.calendar_select_prompt())
                .into_any_element(),
        }
    }

    pub(crate) fn render_inspector(&self, cx: &mut Context<Self>) -> impl IntoElement {
        let inspector_w = surface::shell_geometry_px(surface::shell_geometry().inspector_width_px);
        v_flex()
            .w(inspector_w)
            .flex_none()
            .h_full()
            .bg(surface_rgba(surface::ObsidianElevation::Panel.color()))
            .border_l_1()
            .border_color(surface_rgba(surface::ObsidianBorder::Subtle.color()))
            .p_4()
            .gap_3()
            .child(
                div()
                    .text_xs()
                    .font_semibold()
                    .text_color(surface_rgba(surface::ObsidianText::Secondary.color()))
                    .child(self.hub.calendar_inspector()),
            )
            .child(self.inspector_details(None, cx))
    }
}
