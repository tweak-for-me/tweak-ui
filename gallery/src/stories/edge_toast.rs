use gpui_kit::{AnyView, App, AppContext, Context, Entity, IntoElement, Render, Window, prelude::*};
use tweak_ui::{
    Role,
    widgets::{
        EDGE_AREA, EdgeLook, EdgeToast, EdgeToasts, Press, Side, Size, Trail, Variant, button, edge_stack, edge_toast, hint, segmented,
        well,
    },
};

use super::{page, row, section, view};

struct Demo {
    toasts: Entity<EdgeToasts>,
    pushed: u32,
}

pub fn make(_: &mut Window, cx: &mut App) -> AnyView {
    let toasts = cx.new(|_| EdgeToasts::default());
    view(cx, |_| Demo { toasts, pushed: 0 })
}

fn samples() -> [EdgeToast; 6] {
    [
        edge_toast("Ready").detail("Press to open").icon("icons/info.svg").trail(Trail::Key("Alt+Z".into())),
        edge_toast("Moved").detail("To the gate").icon("icons/check.svg").trail(Trail::Labeled("Back".into(), "F9".into())),
        edge_toast("Found").detail("Chests, the gate").role(Role::Success).trail(Trail::Count("12 / 40".into())),
        edge_toast("Cannot show here").detail("Switch the game to borderless").role(Role::Warning),
        edge_toast("A title alone, too long for its line").role(Role::Info),
        edge_toast("Ready").look(EdgeLook::Pill).trail(Trail::Key("Alt+Z".into())),
    ]
}

impl Render for Demo {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let push = |id: &'static str, label: &'static str, key: Option<&'static str>, cx: &mut Context<Self>| {
            button(id, label, Variant::Outline, Role::Neutral, Size::Md, cx).on_press(cx.listener(move |demo, _, _, cx| {
                demo.pushed += 1;
                let toast = edge_toast(format!("Toast {}", demo.pushed)).detail("It goes by itself").trail(Trail::Key("F1".into()));
                let key = key.map_or_else(|| demo.pushed.to_string(), str::to_owned);
                demo.toasts.update(cx, |toasts, cx| toasts.push(key, toast, cx));
            }))
        };
        let now = self.toasts.read(cx).side();
        let picker = segmented("side", "Side", ["Left", "Right"], usize::from(now != Side::Left), {
            let toasts = self.toasts.clone();
            move |at, _, cx| toasts.update(cx, |toasts, cx| toasts.set_side(if at == 0 { Side::Left } else { Side::Right }, cx))
        });
        let area = well(cx).w(EDGE_AREA.width).h(EDGE_AREA.height).overflow_hidden().child(self.toasts.clone());
        page(cx)
            .child(
                section("LOOKS", cx)
                    .child(edge_stack(&samples(), now, cx).w(EDGE_AREA.width))
                    .child(hint(
                        "A card: a tone's stripe, a glyph or a picture, a title, a detail cut to a line, a key, a word and a key, or a count. A pill: a dot, the title and the key. The tone colors the stripe, the glyph and the bar; a role brings its stock glyph, or `tint` any color.",
                        cx,
                    )),
            )
            .child(
                section("STACK", cx)
                    .child(row(cx).child(push("new", "Push", None, cx)).child(push("same", "Push the same key", Some("same"), cx)).child(picker))
                    .child(area)
                    .child(hint(
                        "It slides in from its side, the newest on top; three show and the rest wait. The same key is replaced in place, its time anew. The bar drains while it shows.",
                        cx,
                    )),
            )
    }
}
