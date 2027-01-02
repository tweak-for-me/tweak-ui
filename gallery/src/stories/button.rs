use gpui_kit::{AnyView, App, Context, IntoElement, Render, Window, div, prelude::*};
use tweak_ui::{
    Role, Text, tokens,
    widgets::{
        Press, Size, Variant, WithTip, badge, busy_button, button, button_with_icon, capped, capped_with, caption, dot, hint, icon,
        icon_button, keycap, keycap_button, pressable, readout, ring, text, tile, tip, toggle, toggle_chip, toggle_look,
    },
};

use super::{page, row, section, view};

struct Buttons([bool; 7]);

pub fn make(_: &mut Window, cx: &mut App) -> AnyView {
    view(cx, |_| Buttons([true, false, false, true, false, true, false]))
}

impl Render for Buttons {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let roles = [Role::Accent, Role::Neutral, Role::Danger];
        let variants = [
            (Variant::Solid, "Solid"),
            (Variant::Soft, "Soft"),
            (Variant::Outline, "Outline"),
            (Variant::Ghost, "Ghost"),
            (Variant::Link, "Link"),
        ];
        let sizes = [(Size::Sm, "Small"), (Size::Md, "Medium"), (Size::Lg, "Large")];
        let t = tokens(cx);
        let side = t.character.controls[Size::Md as usize].height;
        // The stock bundle's (`gpui_kit::assets::Assets`): a glyph outside it draws nothing.
        let glyphs =
            [("Star", "icons/star.svg"), ("Copy", "icons/copy.svg"), ("Search", "icons/search.svg"), ("Settings", "icons/settings.svg")];
        let change = |at: usize| {
            cx.listener(move |this: &mut Self, _, _, cx| {
                this.0[at] = !this.0[at];
                cx.notify();
            })
        };
        let flip = |id: &'static str, at: usize, name: &'static str, cx: &Context<Self>| {
            toggle((id, at), name, self.0[at], Size::Md, cx).on_press(change(at))
        };
        page(cx)
            .child(section("VARIANTS", cx).children(roles.iter().enumerate().map(|(r, &role)| {
                row(cx).children(
                    variants
                        .iter()
                        .enumerate()
                        .map(|(v, &(variant, name))| button(("variant", r * variants.len() + v), name, variant, role, Size::Md, cx)),
                )
            })))
            .child(section("SIZES", cx).child(row(cx).children(
                sizes.iter().enumerate().map(|(at, &(size, name))| button(("size", at), name, Variant::Solid, Role::Accent, size, cx)),
            )))
            .child(section("TOGGLE CHIPS", cx).child(row(cx).gap(t.u(1.5)).children(
                glyphs[..2].iter().zip(["S", "Ctrl+C"]).enumerate().map(|(at, (&(name, path), keys))| {
                    toggle_chip(("chip", at), name, path, keys, self.0[5 + at], cx).on_press(change(5 + at))
                        .tip(tip(format!("Show {name} on the toolbar")))
                }),
            )))
            .child(section("WITH AN ICON", cx).child(row(cx).children(variants.iter().take(4).enumerate().map(
                |(at, &(variant, name))| button_with_icon(("icon", at), name, "icons/plus.svg", variant, Role::Neutral, Size::Md, cx),
            ))))
            .child(section("GLYPH ONLY", cx).child(row(cx).children(glyphs.iter().enumerate().map(|(at, &(name, path))| {
                icon_button(("glyph", at), name, icon(path, 16., t.color.text_2), side, cx).on_press(|_, _, _| {})
            }))))
            .child(
                section("BUILT FROM PARTS", cx)
                    .child(
                        row(cx).child(
                            pressable("parts", "Inbox, 3 new", Variant::Soft, Role::Neutral, Size::Md, cx)
                                .child(icon("icons/inbox.svg", 16., t.color.text_2))
                                .child(caption("parts-caption", "Inbox", Size::Md, cx))
                                .child(badge("3", Role::Accent))
                                .on_press(|_, _, _| {}),
                        ),
                    )
                    .child(hint("A button's face with no content (`pressable`), its caption cut where it does not fit (`caption`).", cx)),
            )
            .child(
                section("ENDED BY A KEYCAP", cx)
                    .child(row(cx).children(sizes.iter().enumerate().map(|(at, &(size, name))| {
                        let (variant, role) = if at == 2 { (Variant::Solid, Role::Accent) } else { (Variant::Outline, Role::Neutral) };
                        let face = pressable(("capped", at), name, variant, role, size, cx).child(name).on_press(|_, _, _| {});
                        capped(face, ("capped-key", at), "Enter", variant, role, size, cx)
                    })))
                    .child(hint("`capped`: the cap as far from the end as from the top and bottom, as a text field's side.", cx)),
            )
            .child(
                section("CAPPED BY A KEY'S BUTTON", cx)
                    .child(row(cx).children([("Freeze", "Shift+6"), ("Money = 100000", "Shift+7")].iter().enumerate().map(
                        |(at, &(name, keys))| {
                            let (variant, role) = toggle_look(self.0[3 + at]);
                            let cap = keycap_button(("bound-key", at), keys, "Change the key", cx).on_press(|_, _, _| {});
                            capped_with(flip("bound", 3 + at, name, cx), cap, variant, role, Size::Md, cx)
                        },
                    )))
                    .child(row(cx).child({
                        let face = pressable("bound-button", "Apply", Variant::Outline, Role::Neutral, Size::Md, cx).child("Apply").on_press(|_, _, _| {});
                        let cap = keycap_button("bound-button-key", "Ctrl+Enter", "Change the key", cx).on_press(|_, _, _| {});
                        capped_with(face, cap, Variant::Outline, Role::Neutral, Size::Md, cx)
                    }))
                    .child(hint("`capped_with`: the cap is a button of its own; a press on it never reaches the face.", cx)),
            )
            .child(section("UNAVAILABLE", cx).child(row(cx).children(variants.iter().enumerate().map(|(at, &(variant, name))| {
                button(("off", at), name, variant, Role::Neutral, Size::Md, cx).on_press_unless(true, |_, _, _| {})
            }))))
            .child(section("UNDER WAY", cx).child(row(cx).children(sizes.iter().enumerate().map(|(at, &(size, _))| {
                let (variant, role) = [(Variant::Outline, Role::Neutral), (Variant::Solid, Role::Accent), (Variant::Ghost, Role::Accent)][at];
                busy_button(("busy", at), "Start", variant, role, size, cx)
            }))))
            .child(
                section("TOGGLES", cx)
                    .child(row(cx).children(["Bold", "Italic", "Underline"].iter().enumerate().map(|(at, &label)| flip("toggle", at, label, cx)))),
            )
            .child(
                section("BADGES", cx)
                    .child(row(cx).children(
                        [Role::Accent, Role::Neutral, Role::Success, Role::Warning, Role::Danger, Role::Info, Role::Mark]
                            .map(|role| badge(format!("{role:?}"), role)),
                    ))
                    .child(row(cx).children([Role::Accent, Role::Warning, Role::Mark, Role::Info].map(|role| badge(format!("{role:?}"), role).small())))
                    .child(row(cx).children([Role::Neutral, Role::Mark, Role::Info].map(|role| badge(format!("{role:?}"), role).outline(None).small())))
                    .child(row(cx).children([("icons/check.svg", "Done", Role::Neutral), ("icons/triangle-alert.svg", "Old", Role::Warning)].map(
                        |(glyph, word, role)| badge(word, role).glyph(glyph),
                    )).child(badge("In use", Role::Accent).solid().glyph("icons/check.svg")))
                    .child(hint("`small` for a dense row: 13 px, the tag's face a pixel smaller. `Mark` is a hue that stands for nothing: a kind's badge.", cx)),
            )
            .child(
                section("OUTLINE BADGES", cx)
                    .child(row(cx).children([Role::Success, Role::Neutral, Role::Warning, Role::Danger].map(|role| {
                        badge(format!("{role:?}"), role).outline(Some("icons/circle-check.svg"))
                    })))
                    .child(row(cx).children([Role::Accent, Role::Info].map(|role| badge(format!("{role:?}"), role).outline(None))))
                    .child(hint("A state a value is in: a hairline in the role's color and, when given, a small glyph; no wash, so it is not a button.", cx)),
            )
            .child(
                section("MARKS", cx)
                    .child(row(cx).children(
                        [Role::Accent, Role::Info, Role::Warning].map(|role| tile(role, 36., cx).child(text(Text::Heading, "A", cx))),
                    ))
                    .child(row(cx).children([Role::Accent, Role::Success, Role::Danger].map(|role| dot(t.color.tone(role).ink, 8., cx))))
                    .child(row(cx).children([Role::Accent, Role::Info, Role::Mark].map(|role| ring(t.color.tone(role).ink, 8., cx))))
                    .child(hint("A tile holds an initial or a glyph in a role's wash; a dot marks what a row is about, a ring what a framed badge would say.", cx)),
            )
            .child(
                section("READOUTS", cx)
                    .child(row(cx).child(readout("Sent", "99,999", Role::Neutral, cx)).child(readout("Game", "1,250", Role::Accent, cx)))
                    .child(hint("A value read off something live.", cx)),
            )
            .child(
                section("KEYCAPS", cx)
                    .child(
                        div().flex().gap(t.u(2.)).children(["Cmd", "K", "Ctrl K"].iter().enumerate().map(|(at, &keys)| keycap(("key", at), keys, cx))),
                    )
                    .child(div().flex().gap(t.u(2.)).children(["F1", "Alt Z"].iter().enumerate().map(|(at, &keys)| {
                        keycap_button(("bind", at), keys, "Change the key", cx).on_press(|_, _, _| {})
                    })))
                    .child(hint("A keycap that presses (`keycap_button`): a key to bind anew.", cx)),
            )
    }
}
