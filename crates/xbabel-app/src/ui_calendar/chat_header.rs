//! The header of the open **Conversation**: back, avatar, title, and the action buttons. In a
//! narrow header the buttons that `surface::conversation_header_layout` moves stand in one
//! overflow menu, so the title stays readable (hub-upstream-ui-ports ticket 11).

use std::rc::Rc;

use gpui_kit::gpui::{App, Bounds, Pixels, RenderOnce, TextRun};

use super::icon_button::{icon_button, standing_back};
use super::*;
use crate::surface::{ConversationHeaderAction, ConversationHeaderLayout};

type HeaderClick = Rc<dyn Fn(&ClickEvent, &mut Window, &mut App)>;

/// One action of the header. It looks like a button or a menu row; the click is the same.
#[derive(Clone)]
pub(super) struct ChatHeaderAction {
    pub(super) action: ConversationHeaderAction,
    pub(super) id: &'static str,
    pub(super) icon: surface::LucideIcon,
    pub(super) label: SharedString,
    /// `Some` for a switch: whether it is on. A plain action has no state.
    pub(super) switched_on: Option<bool>,
    /// The action is at work already; its control stands back until it is done.
    pub(super) busy: bool,
    pub(super) on_click: HeaderClick,
}

#[derive(IntoElement)]
pub(super) struct ChatHeader {
    pub(super) conversation_id: String,
    pub(super) back: AnyElement,
    pub(super) avatar: AnyElement,
    pub(super) title: SharedString,
    pub(super) peer_line: Option<SharedString>,
    pub(super) actions: Vec<ChatHeaderAction>,
    pub(super) more_label: SharedString,
}

/// What the header remembers from the last paint, and whose menu is open.
#[derive(Default)]
struct ChatHeaderState {
    width_px: Option<f32>,
    menu_button: Bounds<Pixels>,
    menu_open_for: Option<String>,
}

const TITLE_PX: f32 = 14.;

/// How long the title is when nothing cuts it.
fn title_width_px(title: &str, window: &Window) -> f32 {
    let style = window.text_style();
    let mut font = style.font();
    font.weight = FontWeight::SEMIBOLD;
    let line: SharedString = title.replace(['\n', '\r'], " ").into();
    let run = TextRun {
        len: line.len(),
        font,
        color: style.color,
        background_color: None,
        underline: None,
        strikethrough: None,
    };
    let shaped = window
        .text_system()
        .shape_line(line, px(TITLE_PX), &[run], None);
    f32::from(shaped.width).ceil()
}

impl RenderOnce for ChatHeader {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let state = window.use_keyed_state("chat-header", cx, |_, _| ChatHeaderState::default());
        let kinds: Vec<_> = self.actions.iter().map(|action| action.action).collect();
        // The first paint does not know its width yet and assumes room for everything.
        let ConversationHeaderLayout {
            direct,
            menu,
            pad_px,
        } = surface::conversation_header_layout(
            state.read(cx).width_px.unwrap_or(f32::MAX),
            title_width_px(&self.title, window),
            &kinds,
        );
        let menu_open = !menu.is_empty()
            && state.read(cx).menu_open_for.as_deref() == Some(self.conversation_id.as_str());
        if !menu_open && state.read(cx).menu_open_for.is_some() {
            // The menu went with its **Conversation** or with the narrow header; it must not
            // come back with them.
            state.update(cx, |state, _| state.menu_open_for = None);
        }
        let pick = |wanted: &[ConversationHeaderAction]| -> Vec<ChatHeaderAction> {
            self.actions
                .iter()
                .filter(|action| wanted.contains(&action.action))
                .cloned()
                .collect()
        };
        let direct_actions = pick(&direct);
        let menu_actions = pick(&menu);

        let geometry = surface::conversation_header_geometry();
        let text_primary = surface_rgba(surface::ObsidianText::Primary.color());
        let text_muted = surface_rgba(surface::ObsidianText::Muted.color());
        let measured = state.clone();
        let width_probe = canvas(
            move |bounds, window, cx| {
                let width = f32::from(bounds.size.width);
                if measured.read(cx).width_px != Some(width) {
                    // A notify while the window draws is dropped, so it waits for the end.
                    window.defer(cx, move |_, cx| {
                        measured.update(cx, |state, cx| {
                            state.width_px = Some(width);
                            cx.notify();
                        });
                    });
                }
            },
            |_, _, _, _| {},
        )
        .absolute()
        .top_0()
        .left_0()
        .size_full();

        h_flex()
            .relative()
            .h(px(geometry.height_px))
            .w_full()
            .min_w_0()
            .flex_shrink_0()
            .px(px(pad_px))
            .gap(px(geometry.side_gap_px))
            .items_center()
            .justify_between()
            .border_b_1()
            .border_color(surface_rgba(surface::ObsidianBorder::Subtle.color()))
            .child(width_probe)
            .child(
                h_flex()
                    .flex_1()
                    .min_w_0()
                    .items_center()
                    .gap(px(geometry.lead_gap_px))
                    .child(self.back)
                    .child(self.avatar)
                    .child(
                        v_flex()
                            .debug_selector(|| "chat-header-title".into())
                            .flex_1()
                            .min_w_0()
                            .justify_center()
                            .gap(px(1.))
                            .child(
                                div()
                                    .min_w_0()
                                    .truncate()
                                    .text_size(px(TITLE_PX))
                                    .font_weight(FontWeight::SEMIBOLD)
                                    .text_color(text_primary)
                                    .child(self.title),
                            )
                            .when_some(self.peer_line, |col, line| {
                                col.child(
                                    div()
                                        .min_w_0()
                                        .truncate()
                                        .text_size(px(11.))
                                        .text_color(text_muted)
                                        .child(line),
                                )
                            }),
                    ),
            )
            .child(
                h_flex()
                    .flex_shrink_0()
                    .items_center()
                    .gap(px(geometry.button_gap_px))
                    .children(direct_actions.into_iter().map(header_button))
                    .when(!menu_actions.is_empty(), |row| {
                        row.child(overflow_menu(
                            state,
                            self.conversation_id,
                            self.more_label,
                            menu_open.then_some(menu_actions),
                        ))
                    }),
            )
    }
}

fn header_button(action: ChatHeaderAction) -> AnyElement {
    let ChatHeaderAction {
        id,
        icon,
        label,
        switched_on,
        busy,
        on_click,
        ..
    } = action;
    let click = move |event: &ClickEvent, window: &mut Window, cx: &mut App| {
        on_click(event, window, cx);
    };
    match switched_on {
        None => icon_button(id, icon, None, label, click),
        Some(on) => switch_button(id, icon, label, on, click),
    }
    .when(busy, standing_back)
    .debug_selector(move || id.into())
    .into_any_element()
}

/// A button without a frame that stays lit while its switch is on.
fn switch_button(
    id: &'static str,
    icon: surface::LucideIcon,
    label: SharedString,
    on: bool,
    on_click: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static,
) -> Spoken {
    let text_primary = surface_rgba(surface::ObsidianText::Primary.color());
    let text_secondary = surface_rgba(surface::ObsidianText::Secondary.color());
    let active_bg = surface_rgba(surface::ObsidianElevation::Active.color());
    let hover_bg = surface_rgba(surface::ObsidianElevation::Hover.color());
    div()
        .spoken(id, Role::Button, label.clone())
        .aria_toggled(on.into())
        .tooltip(move |window, cx| {
            gpui_kit::component::tooltip::Tooltip::new(label.clone()).build(window, cx)
        })
        .size(px(surface::conversation_header_geometry().button_px))
        .flex_none()
        .rounded(px(6.))
        .flex()
        .items_center()
        .justify_center()
        .cursor_pointer()
        .when(on, |el| el.bg(active_bg).text_color(text_primary))
        .when(!on, |el| {
            el.text_color(text_secondary)
                .hover(move |style| style.bg(hover_bg).text_color(text_primary))
        })
        .on_click(on_click)
        .child(
            svg()
                .path(icon.asset_path())
                .size(px(16.))
                .text_color(if on { text_primary } else { text_secondary }),
        )
}

/// The «…» button and, while it is open, the menu under it.
fn overflow_menu(
    state: Entity<ChatHeaderState>,
    conversation_id: String,
    label: SharedString,
    open_actions: Option<Vec<ChatHeaderAction>>,
) -> impl IntoElement {
    let measured = state.clone();
    let toggled = state.clone();
    let is_open = open_actions.is_some();
    div()
        .relative()
        .flex_none()
        .child(
            canvas(
                move |bounds, _, cx| measured.update(cx, |state, _| state.menu_button = bounds),
                |_, _, _, _| {},
            )
            .absolute()
            .top_0()
            .left_0()
            .size_full(),
        )
        .child(
            icon_button(
                "chat-header-more",
                surface::LucideIcon::Ellipsis,
                None,
                label,
                move |_, _, cx| {
                    toggled.update(cx, |state, cx| {
                        state.menu_open_for = (!is_open).then(|| conversation_id.clone());
                        cx.notify();
                    });
                },
            )
            .debug_selector(|| "chat-header-more".into()),
        )
        .when_some(open_actions, |wrap, actions| {
            wrap.child(deferred(overflow_panel(state, actions)))
        })
}

fn overflow_panel(
    state: Entity<ChatHeaderState>,
    actions: Vec<ChatHeaderAction>,
) -> impl IntoElement {
    let outside = state.clone();
    v_flex()
        .id("chat-header-menu")
        .debug_selector(|| "chat-header-menu".into())
        .occlude()
        .absolute()
        .top_full()
        .right_0()
        .mt_1()
        .p_1()
        .gap(px(2.))
        .rounded_md()
        .bg(surface_rgba(surface::ObsidianElevation::Elevated.color()))
        .border_1()
        .border_color(surface_rgba(surface::ObsidianBorder::Default.color()))
        .on_mouse_down_out(move |event, _, cx| {
            // The «…» button closes its own menu; closing here too would open it again.
            if outside.read(cx).menu_button.contains(&event.position) {
                return;
            }
            close_menu(&outside, cx);
        })
        .children(actions.into_iter().map(|action| menu_row(&state, action)))
}

fn menu_row(state: &Entity<ChatHeaderState>, action: ChatHeaderAction) -> impl IntoElement {
    let state = state.clone();
    let on_click = action.on_click;
    let id = action.id;
    let text = surface_rgba(surface::ObsidianText::Primary.color());
    let icon_color = surface_rgba(surface::ObsidianText::Secondary.color());
    let active_bg = surface_rgba(surface::ObsidianElevation::Active.color());
    let hover_bg = surface_rgba(surface::ObsidianElevation::Hover.color());
    h_flex()
        .spoken(id, Role::MenuItem, action.label.clone())
        .debug_selector(move || id.into())
        .h(px(28.))
        .px(px(8.))
        .gap(px(8.))
        .items_center()
        .rounded(px(5.))
        .cursor_pointer()
        .whitespace_nowrap()
        .text_size(px(12.5))
        .text_color(text)
        .when(action.switched_on == Some(true), |row| row.bg(active_bg))
        .hover(move |style| style.bg(hover_bg))
        .when(action.busy, standing_back)
        .on_click(move |event, window, cx| {
            close_menu(&state, cx);
            on_click(event, window, cx);
        })
        .child(
            svg()
                .path(action.icon.asset_path())
                .size(px(14.))
                .flex_none()
                .text_color(icon_color),
        )
        .child(action.label)
}

fn close_menu(state: &Entity<ChatHeaderState>, cx: &mut App) {
    state.update(cx, |state, cx| {
        state.menu_open_for = None;
        cx.notify();
    });
}

#[cfg(test)]
mod tests {
    use std::cell::RefCell;
    use std::rc::Rc;

    use gpui::{
        Context, Entity, IntoElement, Modifiers, ParentElement, Render, Styled, TestAppContext,
        VisualTestContext, Window, div, px,
    };

    use super::{ChatHeader, ChatHeaderAction};
    use crate::surface::ConversationHeaderAction::{
        self, Call, Inspector, Mails, Summary, Translate, Video,
    };
    use crate::surface::LucideIcon;

    const ACTIONS: [(ConversationHeaderAction, &str); 6] = [
        (Call, "call"),
        (Video, "video"),
        (Summary, "summary"),
        (Translate, "translate"),
        (Mails, "mails"),
        (Inspector, "inspector"),
    ];
    const LONG_TITLE: &str = "Projektgruppe Umbau Verwaltungsgebäude und Aussenanlagen 2027";

    /// A header `width` wide that notes which action ran.
    struct Stage {
        width: f32,
        conversation_id: &'static str,
        ran: Rc<RefCell<Vec<&'static str>>>,
    }

    impl Render for Stage {
        fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
            let actions = ACTIONS
                .into_iter()
                .map(|(action, id)| {
                    let ran = Rc::clone(&self.ran);
                    ChatHeaderAction {
                        action,
                        id,
                        icon: LucideIcon::Mail,
                        label: id.into(),
                        switched_on: (action == Inspector).then_some(true),
                        busy: false,
                        on_click: Rc::new(move |_, _, _| ran.borrow_mut().push(id)),
                    }
                })
                .collect();
            div()
                .size_full()
                .child(div().w(px(self.width)).child(ChatHeader {
                    conversation_id: self.conversation_id.into(),
                    back: div().size(px(26.)).flex_none().into_any_element(),
                    avatar: div().size(px(30.)).flex_none().into_any_element(),
                    title: LONG_TITLE.into(),
                    peer_line: None,
                    actions,
                    more_label: "more".into(),
                }))
        }
    }

    type Ran = Rc<RefCell<Vec<&'static str>>>;

    fn on_stage(width: f32, check: impl FnOnce(Entity<Stage>, Ran, &mut VisualTestContext)) {
        let mut app = TestAppContext::single();
        app.update(gpui_kit::component::init);
        let ran = Ran::default();
        let noted = Rc::clone(&ran);
        let (stage, window) = app.add_window_view(|_, _| Stage {
            width,
            conversation_id: "ada",
            ran: noted,
        });
        window.run_until_parked();
        check(stage, ran, window);
    }

    fn painted(window: &mut VisualTestContext) -> Vec<&'static str> {
        ACTIONS
            .into_iter()
            .map(|(_, id)| id)
            .filter(|id| window.debug_bounds(id).is_some())
            .collect()
    }

    fn click(window: &mut VisualTestContext, selector: &'static str) {
        let at = window.debug_bounds(selector).expect(selector).center();
        window.simulate_click(at, Modifiers::default());
        window.run_until_parked();
    }

    #[test]
    fn a_wide_header_paints_every_button_and_no_menu_button() {
        on_stage(900., |_, ran, window| {
            assert_eq!(painted(window), ACTIONS.map(|(_, id)| id));
            assert!(window.debug_bounds("chat-header-more").is_none());
            click(window, "summary");
            assert_eq!(*ran.borrow(), ["summary"]);
        });
    }

    #[test]
    fn the_narrowest_header_keeps_160_px_of_title_and_both_call_buttons() {
        on_stage(358., |_, _, window| {
            assert_eq!(painted(window), ["call", "video"]);
            let title = window.debug_bounds("chat-header-title").expect("title");
            assert!(f32::from(title.size.width) >= 160., "{title:?}");
        });
    }

    #[test]
    fn every_moved_action_runs_from_the_menu_and_closes_it() {
        on_stage(358., |_, ran, window| {
            for id in ["summary", "translate", "mails", "inspector"] {
                click(window, "chat-header-more");
                click(window, id);
                assert!(window.debug_bounds("chat-header-menu").is_none(), "{id}");
            }
            assert_eq!(
                *ran.borrow(),
                ["summary", "translate", "mails", "inspector"]
            );
        });
    }

    #[test]
    fn the_menu_closes_on_its_button_on_a_click_beside_it_and_with_the_conversation() {
        on_stage(358., |stage, ran, window| {
            click(window, "chat-header-more");
            assert!(window.debug_bounds("chat-header-menu").is_some());
            click(window, "chat-header-more");
            assert!(window.debug_bounds("chat-header-menu").is_none());

            click(window, "chat-header-more");
            click(window, "chat-header-title");
            assert!(window.debug_bounds("chat-header-menu").is_none());

            click(window, "chat-header-more");
            stage.update(window, |stage, cx| {
                stage.conversation_id = "ben";
                cx.notify();
            });
            window.run_until_parked();
            assert!(window.debug_bounds("chat-header-menu").is_none());

            stage.update(window, |stage, cx| {
                stage.conversation_id = "ada";
                cx.notify();
            });
            window.run_until_parked();
            assert!(
                window.debug_bounds("chat-header-menu").is_none(),
                "back in the first Conversation the menu stays closed"
            );
            assert!(ran.borrow().is_empty());
        });
    }

    #[test]
    fn a_header_that_grows_shows_its_buttons_again() {
        on_stage(358., |stage, _, window| {
            stage.update(window, |stage, cx| {
                stage.width = 900.;
                cx.notify();
            });
            window.run_until_parked();
            assert_eq!(painted(window), ACTIONS.map(|(_, id)| id));
        });
    }

    #[test]
    fn a_menu_that_a_wide_header_took_away_does_not_come_back() {
        on_stage(358., |stage, _, window| {
            click(window, "chat-header-more");
            for width in [900., 358.] {
                stage.update(window, |stage, cx| {
                    stage.width = width;
                    cx.notify();
                });
                window.run_until_parked();
            }
            assert!(window.debug_bounds("chat-header-more").is_some());
            assert!(window.debug_bounds("chat-header-menu").is_none());
        });
    }

    /// The open **Conversation** hands each of its actions with its own work to this header.
    #[test]
    fn the_open_conversation_hands_every_action_to_the_header() {
        let thread = include_str!("chat_thread.rs");
        assert!(thread.contains("let stage_header = ChatHeader {"));
        for (action, work) in [
            ("Call", "xbabel_core::CallStartMedia::Audio"),
            ("Video", "xbabel_core::CallStartMedia::Video"),
            ("Summary", "start_open_conversation_summary()"),
            ("Translate", "start_open_conversation_translation(None)"),
            ("Mails", "open_person_sheet_for_open_conversation("),
            ("Inspector", "toggle_context_inspector()"),
        ] {
            let after = thread
                .split_once(&format!("ConversationHeaderAction::{action},"))
                .unwrap_or_else(|| panic!("{action} missing"))
                .1;
            let own = after.split("ConversationHeaderAction::").next().unwrap();
            assert!(own.contains(work), "{action} without {work}");
        }
    }
}
