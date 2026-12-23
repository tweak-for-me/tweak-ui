use gpui_kit::{AnyView, App, Context, IntoElement, Render, Window, prelude::*, px};
use tweak_ui::{
    Text,
    widgets::{ContextMenu, Item, frame, hint, text},
};

use crate::stories::{page, section, view};

const COMMANDS: [&str; 5] = ["Rename", "Duplicate", "Share", "Pinned", "Delete"];
/// Branches of the menu, and what is in them.
const BRANCHES: [(&str, &str, &[&str]); 2] = [
    ("Move to", "icons/folder-open.svg", &["Projects", "Archive", "Shared drive", "Desktop", "Downloads"]),
    ("Sort by", "icons/sort-ascending.svg", &["Name", "Date", "Size"]),
];
const PINNED: usize = 3;

struct Menus {
    last: Option<usize>,
    pinned: bool,
}

pub fn make(_: &mut Window, cx: &mut App) -> AnyView {
    view(cx, |_| Menus { last: None, pinned: true })
}

impl Render for Menus {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let area = frame(cx).id("files").w(px(420.)).h(px(180.)).flex().items_center().justify_center().child(text(
            Text::Body,
            "Right-click anywhere here",
            cx,
        ));
        let (menus, pinned) = (cx.weak_entity(), self.pinned);
        let items = move |_: &App| {
            let items = [
                Item::new(COMMANDS[0]).icon("icons/file-text.svg"),
                Item::new(COMMANDS[1]).icon("icons/copy.svg"),
                Item::new(COMMANDS[2]).icon("icons/external-link.svg").disabled(true),
                Item::new(COMMANDS[PINNED]).checked(pinned).rule(),
                Item::new(COMMANDS[4]).icon("icons/delete.svg").danger().rule(),
            ];
            let branches =
                BRANCHES.map(|(name, icon, inside)| Item::new(name).icon(icon).branch(inside.iter().map(|name| Item::new(*name))));
            let commands = items.into_iter().enumerate().map(move |(at, item)| {
                item.on_pick_in(&menus, move |menus, _, cx| {
                    menus.last = Some(at);
                    menus.pinned ^= at == PINNED;
                    cx.notify();
                })
            });
            commands.chain(branches)
        };
        let said = match self.last {
            Some(at) => format!("Picked: {}", COMMANDS[at]),
            None => "Nothing picked yet".into(),
        };
        page(cx).child(
            section("AT THE POINT", cx)
                .child(ContextMenu::new("File", area, items))
                .child(text(Text::Body, said, cx))
                .child(hint(
                    "The first command has the focus; the arrows, Enter and Escape work, so does a press outside. Near the window's edge it opens to the other side of the point. Pinned is checked: a pick turns it on or off.",
                    cx,
                )),
        )
    }
}
