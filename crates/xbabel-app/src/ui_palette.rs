use super::*;

impl XbabelHubView {
    pub(crate) fn palette_results(&self, cx: &App) -> Vec<PaletteItem> {
        let query = self.palette_input.read(cx).value().to_string();
        self.hub.search_palette(&query).unwrap_or_default()
    }
    pub(crate) fn open_palette(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        self.palette_open = true;
        self.palette_selected_idx = 0;
        self.palette_input
            .update(cx, |input, cx| input.set_value("", window, cx));
        let input_focus = self.palette_input.read(cx).focus_handle(cx);
        window.focus(&input_focus, cx);
        cx.notify();
    }
    pub(crate) fn close_palette(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        self.palette_open = false;
        self.palette_selected_idx = 0;
        window.focus(&self.focus_handle, cx);
        cx.notify();
    }
    pub(crate) fn move_palette_selection(&mut self, delta: isize, cx: &mut Context<Self>) {
        let len = self.palette_results(cx).len();
        if len == 0 {
            self.palette_selected_idx = 0;
            return;
        }
        let cur = self.palette_selected_idx.min(len - 1) as isize;
        let next = (cur + delta).rem_euclid(len as isize) as usize;
        self.palette_selected_idx = next;
        cx.notify();
    }
    pub(crate) fn execute_selected_palette_item(
        &mut self,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let results = self.palette_results(cx);
        let idx = self
            .palette_selected_idx
            .min(results.len().saturating_sub(1));
        if let Some(item) = results.get(idx).cloned() {
            self.run_palette_item(&item, window, cx);
        }
    }
    pub(crate) fn run_palette_item(
        &mut self,
        item: &PaletteItem,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let now_secs = Utc::now().timestamp();
        let res = self.hub.execute_palette_item(item, now_secs);
        self.close_palette(window, cx);
        match res {
            Ok(PaletteOutcome::OpenNewEventEditor) => self.open_new_event_editor(window, cx),
            Ok(PaletteOutcome::TriggerSync) => self.trigger_sync(cx),
            Ok(PaletteOutcome::JoinedMeeting(_)) => self.stage_status = None,
            Ok(PaletteOutcome::NoNextMeeting) => {
                self.stage_status =
                    Some(String::from("Kein anstehendes Meeting mit Link gefunden"));
            }
            Ok(
                PaletteOutcome::JumpedToEvent(_)
                | PaletteOutcome::SwitchedContext(_)
                | PaletteOutcome::JumpedToday,
            ) => {}
            Err(err) => self.stage_status = Some(err.to_string()),
        }
        cx.notify();
    }
    pub(crate) fn render_command_palette(&self, cx: &mut Context<Self>) -> impl IntoElement {
        let items = self.palette_results(cx);
        let selected_idx = self.palette_selected_idx.min(items.len().saturating_sub(1));

        v_flex()
            .id("palette-backdrop")
            .absolute()
            .inset_0()
            .bg(rgba(0x040712CC))
            .items_center()
            .pt(px(72.))
            .on_mouse_down(
                MouseButton::Left,
                cx.listener(|this, _, window, cx| this.close_palette(window, cx)),
            )
            .child(
                v_flex()
                    .id("palette-card")
                    .w(px(620.))
                    .max_h(px(520.))
                    .overflow_hidden()
                    .shadow_lg()
                    .p_4()
                    .gap_3()
                    .rounded_lg()
                    .bg(rgb(PANEL_BG))
                    .border_1()
                    .border_color(rgb(GOLD))
                    .on_mouse_down(
                        MouseButton::Left,
                        cx.listener(|_, _, _, cx| cx.stop_propagation()),
                    )
                    .child(
                        h_flex()
                            .flex_shrink_0()
                            .items_center()
                            .justify_between()
                            .child(
                                div()
                                    .text_xs()
                                    .font_bold()
                                    .text_color(rgb(GOLD))
                                    .child("COMMAND PALETTE & OFFLINE FTS5-SUCHE"),
                            )
                            .child(
                                div()
                                    .text_xs()
                                    .text_color(rgb(TEXT_MUTED))
                                    .child("↑/↓ navigieren · Enter ausführen · Esc schließen"),
                            ),
                    )
                    .child(Input::new(&self.palette_input))
                    .child(
                        v_flex()
                            .id("palette-results")
                            .max_h(px(360.))
                            .overflow_y_scroll()
                            .gap_1()
                            .pr_1()
                            .when(items.is_empty(), |el| {
                                el.child(
                                    div()
                                        .p_3()
                                        .text_xs()
                                        .text_color(rgb(TEXT_MUTED))
                                        .child("Keine passenden Termine oder Befehle im Offline-Cache gefunden."),
                                )
                            })
                            .children(items.into_iter().enumerate().map(|(idx, item)| {
                                let is_selected = idx == selected_idx;
                                let border = if is_selected { GOLD } else { BORDER_HEX };
                                let bg = if is_selected { CARD_BG } else { RAIL_BG };
                                let click_item = item.clone();
                                let (title, subtitle, badge, badge_color) = match &item {
                                    PaletteItem::Command { label, hint, .. } => (
                                        (*label).to_string(),
                                        (*hint).to_string(),
                                        "Befehl",
                                        GOLD,
                                    ),
                                    PaletteItem::Event {
                                        title,
                                        subtitle,
                                        has_meeting_link,
                                        ..
                                    } => (
                                        title.clone(),
                                        subtitle.clone(),
                                        if *has_meeting_link {
                                            "Meeting"
                                        } else {
                                            "Termin"
                                        },
                                        TEAL,
                                    ),
                                };

                                h_flex()
                                    .id(("pal-row", idx))
                                    .flex_shrink_0()
                                    .px_3()
                                    .py_2()
                                    .rounded_md()
                                    .bg(rgb(bg))
                                    .border_1()
                                    .border_color(rgb(border))
                                    .items_center()
                                    .justify_between()
                                    .cursor_pointer()
                                    .on_click(cx.listener(move |this, _, window, cx| {
                                        this.run_palette_item(&click_item, window, cx);
                                    }))
                                    .child(
                                        v_flex()
                                            .gap_1()
                                            .child(
                                                div()
                                                    .text_xs()
                                                    .font_semibold()
                                                    .text_color(rgb(TEXT_MAIN))
                                                    .child(title),
                                            )
                                            .child(
                                                div()
                                                    .text_xs()
                                                    .text_color(rgb(TEXT_MUTED))
                                                    .child(subtitle),
                                            ),
                                    )
                                    .child(
                                        div()
                                            .px_2()
                                            .py_1()
                                            .rounded_sm()
                                            .bg(rgb(PANEL_BG))
                                            .text_xs()
                                            .text_color(rgb(badge_color))
                                            .child(badge),
                                    )
                            })),
                    ),
            )
    }
}
