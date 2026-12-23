use gpui_kit::{AnyView, App, Axis, Context, IntoElement, Render, Window, prelude::*, px};
use tweak_ui::{
    Role, Text, tokens,
    widgets::{Press, Size, Variant, badge, button, hint, pages, separator, tabs, text, toolbar},
};

use crate::stories::{page, section, setter, view};

const PAGES: [&str; 3] = ["General", "Shortcuts", "About"];
const SECTIONS: [&str; 4] = ["Appearance", "Language", "Updates", "About"];
const ENGINES: [&str; 2] = ["Wand", "Cheat Engine"];
const MANY: [&str; 9] = ["Appearance", "Overlay", "Hotkeys", "Sounds", "App", "Resources", "Sync", "Plugins", "About"];

struct Pages {
    top: usize,
    rail: usize,
    many: usize,
    engine: usize,
}

pub fn make(_: &mut Window, cx: &mut App) -> AnyView {
    view(cx, |_| Pages { top: 0, rail: 0, many: 0, engine: 1 })
}

fn tool(id: &'static str, name: &'static str, cx: &App) -> impl IntoElement {
    button(id, name, Variant::Ghost, Role::Neutral, Size::Sm, cx).on_press(|_, _, _| {})
}

impl Render for Pages {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let rail = tabs("rail", "Settings", SECTIONS, self.rail, setter(cx, |this: &mut Self, at| this.rail = at))
            .vertical()
            .icons(["icons/palette.svg", "icons/globe.svg", "icons/refresh-cw.svg", "icons/info.svg"])
            .w(px(200.))
            .badge(2, "1 update", badge("1", Role::Accent));
        page(cx)
            .child(
                section("TABS", cx).child(tabs("pages", "Pages", PAGES, self.top, setter(cx, |this: &mut Self, at| this.top = at))).child(
                    pages(
                        "page",
                        self.top,
                        Axis::Horizontal,
                        hint(format!("The {} page: the panel is the caller's, by the current index, in `pages`.", PAGES[self.top].to_lowercase()), cx),
                    ),
                ),
            )
            .child(
                section("FILL", cx)
                    .child(
                        tabs("fill", "Pages", PAGES, self.top, setter(cx, |this: &mut Self, at| this.top = at)).fill().w(px(420.)),
                    )
                    .child(hint("`fill`: the tabs share the strip's width, each centered in its share; it never scrolls.", cx)),
            )
            .child(
                section("COMPACT", cx)
                    .child(
                        tabs("many", "Settings", MANY, self.many, setter(cx, |this: &mut Self, at| this.many = at))
                            .compact()
                            .w(px(360.)),
                    )
                    .child(hint(
                        "`compact` for a dense dialog: the tag's face. Wider than its box, the strip scrolls; a new pick brings its tab into view.",
                        cx,
                    )),
            )
            .child({
                let pick = setter(cx, |this: &mut Self, at| this.engine = at);
                let count = |n: &'static str| text(Text::Meta, n, cx).text_color(tokens(cx).color.text_3);
                section("BOXED", cx)
                    .child(tabs("engines", "Engine", ENGINES, self.engine, pick).boxed().live(0).live(1).badge(0, "9 mods", count("9")).badge(1, "41 mods", count("41")))
                    .child(
                        tabs("engines-live", "Engine", ENGINES, 1, |_, _, _| {})
                            .boxed()
                            .live(1)
                            .locked(0, "icons/ban.svg", "One run at a time")
                            .badge(0, "9 mods", count("9"))
                            .badge(1, "41 mods", count("41")),
                    )
                    .child(hint("`boxed`: a few tabs in a frame. A live tab leads with a dot; a locked one shows its glyph and its reason as a tip, and takes no pick.", cx))
            })
            .child(
                section("TOOLBAR", cx)
                    .child(
                        toolbar("tools", "Text tools", cx)
                            .child(tool("bold", "Bold", cx))
                            .child(tool("italic", "Italic", cx))
                            .child(separator(cx))
                            .child(tool("link", "Link", cx))
                            .child(tool("code", "Code", cx)),
                    )
                    .child(hint("Tab walks every control; Left and Right do too, wrapping at the ends, and never leave the row.", cx)),
            )
            .child(
                section("RAIL", cx)
                    .child(rail)
                    .child(hint("Down the side: Up and Down pick, and a tab may end with a badge, which assistive tech reads too.", cx)),
            )
    }
}
