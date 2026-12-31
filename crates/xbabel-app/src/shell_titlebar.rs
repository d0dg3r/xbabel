//! Title-bar chrome: brand, **Context** filter, **Today** target, palette field, live pill.

use super::*;

impl XbabelHubView {
    pub(crate) fn render_titlebar(&self, cx: &mut Context<Self>) -> impl IntoElement {
        let filter = self.hub.context_filter();
        let inset = surface::inset_workspace_geometry();
        let shell_bg = surface_rgba(surface::ObsidianElevation::ShellCanvas.color());
        let panel_bg = surface_rgba(surface::ObsidianElevation::Panel.color());
        let elevated_bg = surface_rgba(surface::ObsidianElevation::Elevated.color());
        let border_subtle = surface_rgba(surface::ObsidianBorder::Subtle.color());
        let border_default = surface_rgba(surface::ObsidianBorder::Default.color());
        let border_strong = surface_rgba(surface::ObsidianBorder::Strong.color());
        let text_primary = surface_rgba(surface::ObsidianText::Primary.color());
        let text_secondary = surface_rgba(surface::ObsidianText::Secondary.color());
        let text_muted = surface_rgba(surface::ObsidianText::Muted.color());
        let accent = surface_rgba(surface::ObsidianAccent::Champagne.color());

        let self_badge = self.hub.topbar_self_badge();
        let presence_color = surface_rgba(surface::presence_status_color(self_badge.presence));
        let subtle_hover = surface_rgba(surface::ObsidianElevation::SubtleHover.color());
        let today = self.hub.title_bar_today_target();
        let today_active = self.hub.section() == HubSection::Today;

        let mut context_seg = h_flex()
            .items_center()
            .p(px(2.))
            .rounded(px(7.))
            .bg(rgba(0xFFFF_FF09))
            .border_1()
            .border_color(border_subtle);
        for choice in self.hub.title_bar_context_filters() {
            let id = match choice {
                ContextFilter::All => "ctx-all",
                ContextFilter::Work => "ctx-work",
                ContextFilter::Personal => "ctx-pers",
            };
            let is_active = filter == choice;
            context_seg = context_seg.child(
                div()
                    .spoken(id, Role::Button, self.hub.context_filter_label(choice))
                    .aria_selected(is_active)
                    .px(px(9.))
                    .py(px(3.))
                    .rounded(px(5.))
                    .text_size(px(12.))
                    .font_weight(FontWeight::MEDIUM)
                    .cursor_pointer()
                    .when(is_active, |btn| {
                        btn.bg(elevated_bg).text_color(text_primary)
                    })
                    .when(!is_active, |btn| {
                        btn.text_color(text_secondary)
                            .hover(move |s| s.text_color(text_primary))
                    })
                    .on_click(cx.listener(move |this, _, _, cx| {
                        this.hub.set_context_filter(choice);
                        cx.notify();
                    }))
                    .child(self.hub.context_filter_label(choice)),
            );
        }

        let today_target = div()
            .spoken(today.id, Role::Button, today.label.clone())
            .aria_selected(today_active)
            .px(px(9.))
            .py(px(3.))
            .rounded(px(5.))
            .text_size(px(12.))
            .font_weight(FontWeight::MEDIUM)
            .cursor_pointer()
            .when(today_active, |btn| {
                btn.bg(elevated_bg).text_color(text_primary)
            })
            .when(!today_active, |btn| {
                btn.text_color(text_secondary)
                    .hover(move |s| s.text_color(text_primary))
            })
            .on_click(cx.listener(|this, _, _, cx| {
                this.hub.open_title_bar_today();
                cx.notify();
            }))
            .child(today.label);

        let overflow_label = self.hub.title_bar_overflow_label();
        let overflow_open = self.titlebar_overflow_open;
        let mut overflow_menu = v_flex()
            .spoken("titlebar-overflow-menu", Role::Menu, overflow_label)
            .absolute()
            .top(surface::shell_geometry_px(inset.topbar_height_px))
            .right(px(12.))
            .min_w(px(180.))
            .p(px(6.))
            .gap(px(2.))
            .rounded(px(8.))
            .bg(panel_bg)
            .border_1()
            .border_color(border_default);
        for job in self.hub.title_bar_overflow_jobs() {
            let section = job.section;
            overflow_menu = overflow_menu.child(
                div()
                    .spoken(job.id, Role::MenuItem, self.hub.area_spoken(section))
                    .aria_selected(self.hub.section() == section)
                    .px(px(10.))
                    .py(px(6.))
                    .rounded(px(5.))
                    .text_size(px(12.))
                    .cursor_pointer()
                    .text_color(text_primary)
                    .hover(move |s| s.bg(elevated_bg))
                    .on_click(cx.listener(move |this, _, _, cx| {
                        this.hub.open_title_bar_overflow_job(section);
                        this.titlebar_overflow_open = false;
                        cx.notify();
                    }))
                    .child(
                        h_flex()
                            .items_center()
                            .gap(px(8.))
                            .child(
                                svg()
                                    .path(job.icon.lucide_icon().asset_path())
                                    .size(px(14.))
                                    .text_color(text_secondary),
                            )
                            .child(job.label),
                    ),
            );
        }

        let bar = h_flex()
            .w_full()
            .h(surface::shell_geometry_px(inset.topbar_height_px))
            .flex_none()
            .items_center()
            .pl(px(14.))
            .pr(px(12.))
            .gap(px(12.))
            .bg(shell_bg)
            .child(
                h_flex()
                    .flex_1()
                    .min_w_0()
                    .items_center()
                    .gap(px(14.))
                    .when_some(
                        surface::title_bar_leading_cluster().forced_width_px,
                        |cluster, width| cluster.w(surface::shell_geometry_px(width)),
                    )
                    .child(
                        h_flex()
                            .items_center()
                            .gap(px(8.))
                            .child(
                                svg()
                                    .path("icons/xbabel-mark.svg")
                                    .size(px(28.))
                                    .text_color(accent),
                            )
                            .child(
                                h_flex()
                                    .items_baseline()
                                    .text_size(px(15.))
                                    .line_height(px(17.))
                                    .font_weight(FontWeight::BOLD)
                                    .child(div().text_color(accent).child("x"))
                                    .child(div().text_color(text_primary).child("Babel")),
                            ),
                    )
                    .child(context_seg)
                    .child(today_target),
            )
            .child(
                h_flex()
                    .spoken(
                        "titlebar-palette",
                        Role::Button,
                        self.hub.palette_rail_label(),
                    )
                    .w(px(400.))
                    .h(px(30.))
                    .flex_none()
                    .px(px(10.))
                    .rounded(px(7.))
                    .bg(panel_bg)
                    .border_1()
                    .border_color(border_default)
                    .items_center()
                    .justify_between()
                    .text_size(px(12.5))
                    .text_color(text_muted)
                    .hover(move |s| {
                        s.bg(elevated_bg)
                            .border_color(border_strong)
                            .text_color(text_secondary)
                    })
                    .cursor_pointer()
                    .on_click(cx.listener(|this, _, window, cx| {
                        if this.palette_open {
                            this.close_palette(window, cx);
                        } else {
                            this.open_palette(window, cx);
                        }
                        cx.notify();
                    }))
                    .child(
                        h_flex()
                            .items_center()
                            .gap(px(8.))
                            .overflow_hidden()
                            .child(
                                svg()
                                    .path(surface::LucideIcon::Search.asset_path())
                                    .size(px(14.))
                                    .text_color(text_muted),
                            )
                            .child(self.hub.palette_rail_label()),
                    )
                    .child(
                        div()
                            .px(px(5.))
                            .py(px(1.))
                            .rounded(px(4.))
                            .bg(subtle_hover)
                            .border_1()
                            .border_color(border_default)
                            .font_family("JetBrains Mono")
                            .text_size(px(10.5))
                            .text_color(text_muted)
                            .child("Ctrl+K"),
                    ),
            )
            .child(
                h_flex()
                    .flex_1()
                    .min_w_0()
                    .items_center()
                    .justify_end()
                    .gap(px(10.))
                    .children(self.render_topbar_live_pill(cx))
                    .child(
                        div()
                            .spoken("titlebar-overflow", Role::Button, overflow_label)
                            .aria_expanded(overflow_open)
                            .px(px(9.))
                            .py(px(3.))
                            .rounded(px(5.))
                            .text_size(px(12.))
                            .font_weight(FontWeight::MEDIUM)
                            .cursor_pointer()
                            .text_color(text_secondary)
                            .hover(move |s| s.text_color(text_primary))
                            .on_click(cx.listener(|this, _, _, cx| {
                                this.titlebar_overflow_open = !this.titlebar_overflow_open;
                                cx.notify();
                            }))
                            .child(overflow_label),
                    )
                    .child(
                        div()
                            .spoken(
                                "topbar-self-avatar",
                                Role::Button,
                                self.hub.rail_hover_name(HubSection::Settings),
                            )
                            .relative()
                            .size(px(28.))
                            .flex_none()
                            .rounded_full()
                            .bg(elevated_bg)
                            .border_1()
                            .border_color(border_default)
                            .flex()
                            .items_center()
                            .justify_center()
                            .text_size(px(11.))
                            .font_weight(FontWeight::SEMIBOLD)
                            .text_color(text_primary)
                            .cursor_pointer()
                            .on_click(cx.listener(|this, _, _, cx| {
                                this.hub.set_section(HubSection::Settings);
                                cx.notify();
                            }))
                            .child(self_badge.initials)
                            .child(
                                div()
                                    .absolute()
                                    .bottom(px(-1.))
                                    .right(px(-1.))
                                    .size(px(9.))
                                    .rounded_full()
                                    .bg(presence_color)
                                    .border_2()
                                    .border_color(shell_bg),
                            ),
                    ),
            );

        div()
            .relative()
            .w_full()
            .child(bar)
            .when(overflow_open, |el| {
                el.child(deferred(overflow_menu).with_priority(1))
            })
    }
}
