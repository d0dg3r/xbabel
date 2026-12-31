//! Throwaway: what does the published UI toolkit tell a screen reader on Linux?
//! `./run.sh` opens this window on an own X server and session bus and reads it over AT-SPI.

use gpui_kit::prelude::*;
use gpui_kit::{AccessibleAction, App, Context, Role, SharedString, Window, WindowOptions, div};

struct Probe {
    opened: usize,
}

impl Render for Probe {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let rows = ["Ada, Unread: 2", "Ops"].into_iter().enumerate();
        let rows = rows.map(|(at, name)| {
            div()
                .id(("row", at))
                .role(Role::ListItem)
                .aria_label(name)
                .aria_selected(self.opened == at)
                .aria_position_in_set(at + 1)
                .aria_size_of_set(2)
                .on_click(cx.listener(move |this, _, _, cx| {
                    this.opened = at;
                    cx.notify();
                }))
                .child(name)
        });
        div()
            .id("root")
            .role(Role::Application)
            .aria_label("probe")
            .size_full()
            .child(
                div()
                    .id("list")
                    .role(Role::List)
                    .aria_label("Chats")
                    .children(rows),
            )
            .child(
                div()
                    .id("message")
                    .role(Role::Article)
                    .aria_label("Ada, 11:32: hello")
                    .on_a11y_action(AccessibleAction::Click, |_, _, _| {})
                    .child("hello"),
            )
            // What the Hub has today: an id and a click, no role and no name.
            .child(div().id("silent").on_click(|_, _, _| {}).child("no role"))
            // A role without a name.
            .child(div().id("nameless").role(Role::Button).child("no name"))
            .child(SharedString::from("plain text"))
    }
}

fn main() {
    gpui_kit::application().run(|cx: &mut App| {
        gpui_kit::init(cx);
        cx.open_window(WindowOptions::default(), |_, cx| cx.new(|_| Probe { opened: 0 }))
            .expect("window");
    });
}
