use gpui_kit::{AnyView, App, Context, Entity, IntoElement, Render, WeakEntity, Window, base::Align, prelude::*, px};
use tweak_ui::{
    Role, Text, tokens,
    widgets::{Item, Menu, Size, Variant, button, hint, icon, icon_button, text},
};

use crate::{
    icons,
    stories::{page, row, section, view},
};

const RECENT: [(&str, &str); 3] = [("notes_v1.4.txt", "2 KB"), ("Draft (2).md", "14 KB"), ("report.csv", "1 MB")];
const SORTS: [&str; 3] = ["Name", "Date", "Size"];
const COLUMNS: [&str; 3] = ["Owner", "Tags", "Date"];

struct Menus {
    last: &'static str,
    sort: usize,
    columns: [bool; COLUMNS.len()],
    wrap: bool,
    marked: bool,
}

pub fn make(_: &mut Window, cx: &mut App) -> AnyView {
    view(cx, |_| Menus { last: "Nothing picked yet", sort: 0, columns: [true, false, true], wrap: true, marked: false })
}

/// `item`, whose pick is `set`.
fn picks(this: &WeakEntity<Menus>, item: Item, set: impl Fn(&mut Menus) + 'static) -> Item {
    item.on_pick(sets(this, set))
}

fn sets(this: &WeakEntity<Menus>, set: impl Fn(&mut Menus) + 'static) -> impl Fn(&mut Window, &mut App) + 'static {
    let this = this.clone();
    move |_, cx| {
        this.update(cx, |menus, cx| {
            set(menus);
            cx.notify();
        })
        .ok();
    }
}

/// The file's group, then the view's: a branch of files, one of a choice, one of checkboxes.
fn items(this: &Entity<Menus>, cx: &App) -> Vec<Item> {
    let (menus, this) = (this.read(cx), this.downgrade());
    let recent = RECENT.map(|(name, size)| {
        let act = |last| sets(&this, move |menus| menus.last = last);
        let item = Item::new(name).meta(size);
        let item =
            item.act("icons/folder.svg", "Show in folder", act("Shown in its folder")).act("icons/close.svg", "Forget", act("Forgotten"));
        picks(&this, item, move |menus| menus.last = name)
    });
    let sorts = (0..SORTS.len()).map(|at| picks(&this, Item::new(SORTS[at]).current(menus.sort == at), move |menus| menus.sort = at));
    let columns = (0..COLUMNS.len())
        .map(|at| picks(&this, Item::new(COLUMNS[at]).checked(menus.columns[at]), move |menus| menus.columns[at] ^= true));
    let shown = menus.columns.iter().filter(|on| **on).count();
    vec![
        picks(&this, Item::new("New file").group("File").icon("icons/plus.svg"), |menus| menus.last = "New file"),
        Item::new("Open recent").icon("icons/folder-open.svg").branch(recent),
        Item::new("Paste").icon("icons/inbox.svg").meta("Ctrl V").disabled(true),
        Item::new("Sort by").group("View").icon("icons/sort-ascending.svg").meta(SORTS[menus.sort]).branch(sorts),
        Item::new("Columns").icon("icons/settings-2.svg").meta(format!("{shown} / {}", COLUMNS.len())).branch(columns),
        picks(&this, Item::new("Wrap lines").icon("icons/menu.svg").checked(menus.wrap), |menus| menus.wrap ^= true),
        picks(&this, Item::new("Marked").icon("icons/star.svg").tint(tokens(cx).color.hues[0]).checked(menus.marked).stays(), |menus| {
            menus.marked ^= true
        }),
        picks(&this, Item::new("Delete").icon("icons/delete.svg").danger().rule(), |menus| menus.last = "Delete"),
    ]
}

impl Render for Menus {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let made = || {
            let this = cx.entity();
            move |cx: &App| items(&this, cx)
        };
        let more = Menu::new(
            "More",
            |open, cx| {
                let color = &tokens(cx).color;
                icon_button("more", "More", icon(icons::MORE, 16., if open { color.accent.ink } else { color.text_2 }), 30., cx)
            },
            made(),
        );
        let word = |id: &'static str, label: &'static str| {
            move |_: bool, cx: &App| button(id, label, Variant::Outline, Role::Neutral, Size::Md, cx)
        };
        page(cx)
            .child(
                section("A MENU IN GROUPS", cx).child(more.width(px(280.)).tipped()).child(text(Text::Body, self.last, cx)).child(
                    hint(
                        "Each item has its own action. The kit keeps the menu open or closed and tells the button, lit here meanwhile. Columns' checkboxes leave the menu open for the next pick, and so does Marked. A recent file has actions of its own under the pointer.",
                        cx,
                    ),
                ),
            )
            .child(
                section("AT ITS END, AND DISABLED", cx).child(
                    row(cx)
                        .child(Menu::new("Actions", word("end", "Actions"), made()).width(px(280.)).align(Align::End))
                        .child(Menu::new("Locked", word("locked", "Locked"), made()).disabled(true)),
                ),
            )
    }
}
