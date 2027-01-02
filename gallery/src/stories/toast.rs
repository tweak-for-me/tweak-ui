use std::{cell::Cell, rc::Rc};

use gpui_kit::{AnyView, App, Context, IntoElement, Render, Window, prelude::*};
use tweak_ui::{
    Role,
    widgets::{Press, Size, Spot, Toast, ToastLook, Toasts, Variant, button, hint, note, segmented, toast},
};

use super::{page, row, section, view};
use crate::art::art;

const SPOTS: [(&str, &str, Spot); 6] = [
    ("top-left", "Top left", Spot::TopLeft),
    ("top-center", "Top center", Spot::TopCenter),
    ("top-right", "Top right", Spot::TopRight),
    ("bottom-left", "Bottom left", Spot::BottomLeft),
    ("bottom-center", "Bottom center", Spot::BottomCenter),
    ("bottom-right", "Bottom right", Spot::BottomRight),
];

struct Demo;

/// A look on trial, its pick kept by `at`.
fn trial(at: Rc<Cell<usize>>) -> Toast {
    let (back, keep) = (|_: &mut Window, _: &mut App| {}, |_: &mut Window, _: &mut App| {});
    toast("Trying Velvet Tides")
        .description("Yours comes back unless you keep this one")
        .bar(54.)
        .picture("Velvet Tides", art(1))
        .body(move |_, _| {
            let picked = at.clone();
            segmented("look", "Look", ["Dusk", "Rain", "Blackout"], at.get(), move |at, window, _| {
                picked.set(at);
                window.refresh();
            })
            .size(Size::Md)
        })
        .action("Back to default", back)
        .action("Keep", keep)
}

pub fn make(_: &mut Window, cx: &mut App) -> AnyView {
    view(cx, |_| Demo)
}

/// Shows `what` in the window's corner.
fn show(what: Toast, window: &mut Window, cx: &mut App) {
    if let Some(toasts) = Toasts::of(window, cx) {
        toasts.push(what, cx);
    }
}

impl Render for Demo {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let tone = |id: &'static str, label: &'static str, role: Role, what: Toast, cx: &App| {
            button(id, label, Variant::Outline, role, Size::Md, cx).on_press(move |_, w, cx| show(what.clone(), w, cx))
        };
        page(cx)
            .child(
                section("TONES", cx)
                    .child(
                        row(cx)
                            .child(tone("neutral", "Neutral", Role::Neutral, toast("Saved").description("The preset is on disk."), cx))
                            .child(tone("success", "Success", Role::Success, toast("Updated").role(Role::Success), cx))
                            .child(tone("warning", "Warning", Role::Warning, toast("Low on space").role(Role::Warning), cx))
                            .child(tone("danger", "Danger", Role::Danger, toast("Could not save").role(Role::Danger), cx))
                            .child(tone("info", "Info", Role::Info, toast("A new version is out").role(Role::Info), cx)),
                    )
                    .child(hint(
                        "The tone colors the icon and the corner. A toast stays for five seconds. Hover or focus pauses the stack.",
                        cx,
                    )),
            )
            .child(
                section("CONTENT", cx)
                    .child(
                        row(cx)
                            .child(tone(
                                "icon",
                                "With a glyph",
                                Role::Success,
                                toast("Updated").description("Version 0.3 is installed.").icon("icons/check.svg").role(Role::Success),
                                cx,
                            ))
                            .child(tone("note", "Description only", Role::Neutral, note("A line of a description, with no title."), cx))
                            .child(tone(
                                "two",
                                "Long note",
                                Role::Neutral,
                                note("The backup is on this computer. Connect to the network to finish syncing the remaining files."),
                                cx,
                            ))
                            .child(tone(
                                "title-two",
                                "Long title only",
                                Role::Danger,
                                toast("Could not save the new preset because the destination folder is read-only").role(Role::Danger),
                                cx,
                            ))
                            .child(tone(
                                "long",
                                "Long title and detail",
                                Role::Warning,
                                toast("Some files could not be imported")
                                    .description("The archive contains 12 files from a newer version. Update the app to open them.")
                                    .role(Role::Warning),
                                cx,
                            )),
                    )
                    .child(hint("The card grows with its text. The description uses the full width below the title and close button.", cx)),
            )
            .child(
                section("ACTION", cx)
                    .child(
                        row(cx)
                            .child(tone(
                                "action",
                                "Hide",
                                Role::Neutral,
                                toast("Preset hidden").icon("icons/eye-off.svg").sticky().action_with_icon(
                                    "Undo",
                                    "icons/undo-2.svg",
                                    |_, _| {},
                                ),
                                cx,
                            ))
                            .child(tone(
                                "actions",
                                "Two actions",
                                Role::Warning,
                                toast("Signed out")
                                    .description("Or turn it off in Settings")
                                    .role(Role::Warning)
                                    .sticky()
                                    .action("Settings", |_, _| {})
                                    .action("Sign in", |_, _| {}),
                                cx,
                            )),
                    )
                    .child(hint(
                        "It stays until it is dismissed, from its button, its action or the cross. The focus goes back where it was.",
                        cx,
                    )),
            )
            .child(
                section("ON TRIAL", cx)
                    .child(row(cx).child(button("trial", "Try a look", Variant::Outline, Role::Neutral, Size::Md, cx).on_press(
                        |_, w, cx| show(trial(Rc::default()), w, cx),
                    )))
                    .child(hint(
                        "`.bar(..)`: at the middle of the bottom edge, over dialogs, until it is decided. It leaves the focus with the page; Escape is its first action's. Cards stand over it.",
                        cx,
                    )),
            )
            .child(
                section("PLACE", cx)
                    .child(row(cx).children(SPOTS.iter().map(|&(id, label, spot)| {
                        button(id, label, Variant::Outline, Role::Neutral, Size::Md, cx).on_press(move |_, w, cx| {
                            if let Some(toasts) = Toasts::of(w, cx) {
                                toasts.place(spot, cx);
                            }
                            show(toast(label).description("The stack stands here from now on."), w, cx);
                        })
                    })))
                    .child(hint(
                        "A corner, or the middle of the top or the bottom edge. It is the window's, and it starts at the bottom right.",
                        cx,
                    )),
            )
            .child(
                section("LOOK", cx)
                    .child(row(cx).children([("card", "Card", ToastLook::Card), ("edge", "Edge", ToastLook::Edge)].map(
                        |(id, label, look)| {
                            button(id, label, Variant::Outline, Role::Neutral, Size::Md, cx).on_press(move |_, w, cx| {
                                if let Some(toasts) = Toasts::of(w, cx) {
                                    toasts.look(look, cx);
                                }
                                show(toast("Preset deleted").description("Drawn this way from now on.").action("Undo", |_, _| {}), w, cx);
                            })
                        },
                    )))
                    .child(hint(
                        "Edge: the edge toast's card, flush with the window's side; its time, hold and keys stay the stack's.",
                        cx,
                    )),
            )
            .child(
                section("STACK", cx)
                    .child(row(cx).child(button("many", "Show several", Variant::Outline, Role::Neutral, Size::Md, cx).on_press(
                        |_, w, cx| {
                            for at in 1..=4 {
                                show(
                                    toast(format!("Toast {at}"))
                                        .description("Older ones sit behind the newest, and open under the pointer."),
                                    w,
                                    cx,
                                );
                            }
                        },
                    )))
                    .child(hint("Five show at once; the older ones are hidden, and still run out their time.", cx)),
            )
    }
}
