use gpui_kit::{
    AnyView, App, AppContext, Bounds, Context, Entity, IntoElement, Pixels, Render, Window,
    component::{input::InputState, v_flex},
    prelude::*,
    px,
};
use tweak_ui::{
    Role, tokens,
    widgets::{Dialog, Dialogs, Dropdown, MenuEvent, Press, Size, Variant, button, dialog, dialog_card, hint, modal, select, text_field},
};

use super::{page, row, section, view};

const OPTIONS: [&str; 4] = ["Flat", "Subtle", "Glass", "Outline"];

/// What the form's dropdown shows: kept here, as a dialog is rebuilt each frame.
struct Pick {
    current: usize,
    open: bool,
}

struct Demo {
    pick: Entity<Pick>,
    /// The new folder's name, kept as the dialog is rebuilt.
    name: Entity<InputState>,
    viewer: bool,
    from: Option<Bounds<Pixels>>,
}

pub fn make(window: &mut Window, cx: &mut App) -> AnyView {
    view(cx, |cx| Demo {
        pick: cx.new(|_| Pick { current: 0, open: false }),
        name: cx.new(|cx| InputState::new(window, cx).placeholder("Drafts")),
        viewer: false,
        from: None,
    })
}

/// A form that a press on the scrim leaves open, so what was typed stays.
fn new_folder(name: Entity<InputState>) -> Dialog {
    dialog("New folder", move |this, _, cx| {
        let create = this.clone();
        dialog_card()
            .title("New folder")
            .description("A press on the scrim leaves it open; Escape and the cross close it.")
            .closable(this)
            .child(text_field(&name, "Name").w_full())
            .actions([button("create", "Create", Variant::Solid, Role::Accent, Size::Md, cx).on_press(move |_, w, cx| create.close(w, cx))])
    })
    .ignore_scrim()
}

/// A dialog with a dropdown: its list opens over the dialog.
fn form(pick: Entity<Pick>) -> Dialog {
    dialog("Appearance", move |this, _, cx| {
        let (current, open) = (pick.read(cx).current, pick.read(cx).open);
        let weak = pick.downgrade();
        let on_event = move |event, _: &mut Window, cx: &mut App| {
            weak.update(cx, |pick, cx| {
                match event {
                    MenuEvent::Pick(at) => (pick.current, pick.open) = (at, false),
                    MenuEvent::Open(open) => pick.open = open,
                }
                cx.notify();
            })
            .ok();
        };
        let select = Dropdown::new(|label| select("surface", label, cx).w(px(240.)), "Surface", OPTIONS, current, on_event).open(open);
        let close = this.clone();
        dialog_card()
            .title("Appearance")
            .description("A list opened in a dialog is over the dialog, and under nothing but a tour or a tooltip.")
            .child(select)
            .actions([button("done", "Done", Variant::Solid, Role::Accent, Size::Md, cx).on_press(move |_, w, cx| close.close(w, cx))])
    })
}

/// A dialog that only its own buttons close.
fn terms() -> Dialog {
    dialog("Terms", |this, _, cx| {
        let agree = this.clone();
        dialog_card()
            .title("Terms")
            .description("Escape and a press outside do nothing: it closes only from its button.")
            .actions([button("agree", "I agree", Variant::Solid, Role::Accent, Size::Md, cx).on_press(move |_, w, cx| agree.close(w, cx))])
    })
    .persistent()
}

/// Opens `what` over the window's other dialogs.
fn open(what: Dialog, window: &mut Window, cx: &mut App) {
    if let Some(dialogs) = Dialogs::of(window, cx) {
        dialogs.open(what, window, cx);
    }
}

fn discard() -> Dialog {
    dialog("Discard draft?", |this, _, cx| {
        let (cancel, confirm) = (this.clone(), this.clone());
        dialog_card()
            .tile("icons/triangle-alert.svg", Role::Danger)
            .title("Discard draft?")
            .description("What you wrote is not saved anywhere else. Escape, or Keep editing, keeps it.")
            .actions([
                button("cancel", "Keep editing", Variant::Outline, Role::Neutral, Size::Md, cx)
                    .on_press(move |_, w, cx| cancel.close(w, cx)),
                button("discard", "Discard", Variant::Solid, Role::Danger, Size::Md, cx).on_press(move |_, w, cx| confirm.close(w, cx)),
            ])
    })
    .alert()
}

/// A long body: the title and the actions stay in view and the body scrolls. Enter confirms while the card has the focus.
fn long() -> Dialog {
    dialog("Release notes", |this, _, cx| {
        let close = this.clone();
        let lines = (1..=40).map(|at| hint(format!("Line {at} of a body taller than the window."), cx));
        dialog_card().title("Release notes").closable(this).children(lines).actions([button(
            "done",
            "Done",
            Variant::Solid,
            Role::Accent,
            Size::Md,
            cx,
        )
        .on_press(move |_, w, cx| close.close(w, cx))])
    })
    .on_confirm(|this, w, cx| this.close(w, cx))
}

/// A headed card that hangs from the top: its body is flush, and pads itself.
fn hung() -> Dialog {
    dialog("Settings", |this, _, cx| {
        let lines = (1..=12).map(|at| hint(format!("Row {at} of a body that may change height."), cx));
        dialog_card().headed().title("Settings").close_label("Close").closable(this).child(v_flex().p(px(16.)).children(lines))
    })
    .at_top()
}

/// A dialog that opens another over itself: `depth` is how many there are already.
fn stacked(depth: usize) -> Dialog {
    dialog(format!("Dialog {depth}"), move |this, _, cx| {
        let close = this.clone();
        dialog_card()
            .title(format!("Dialog {depth}"))
            .description("Open another over it: the ones under it lift and fade, a third deep goes. Escape closes the top one.")
            .actions([
                button("close", "Close", Variant::Outline, Role::Neutral, Size::Md, cx).on_press(move |_, w, cx| close.close(w, cx)),
                button("deeper", "Open another", Variant::Solid, Role::Accent, Size::Md, cx)
                    .on_press(move |_, w, cx| open(stacked(depth + 1), w, cx)),
            ])
    })
}

impl Render for Demo {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let pick = self.pick.clone();
        let view = cx.weak_entity();
        let close = move |_: &mut Window, cx: &mut App| {
            view.update(cx, |demo, cx| {
                demo.viewer = false;
                cx.notify();
            })
            .ok();
        };
        let closes = close.clone();
        let body = v_flex()
            .size_full()
            .items_center()
            .justify_center()
            .gap(tokens(cx).u(3.))
            .child(hint("As large as the window lets it.", cx))
            .child(
                button("viewer-close", "Close", Variant::Outline, Role::Neutral, Size::Md, cx)
                    .on_press(move |_, window, cx| closes(window, cx)),
            );
        let viewer = modal("viewer-modal", "Viewer", self.viewer, body).inset(px(40.)).out_of(self.from).on_close(close);
        page(cx)
            .child(
                section("DIALOG", cx)
                    .child(
                        row(cx).child(
                            button("open", "Open a dialog", Variant::Outline, Role::Neutral, Size::Md, cx)
                                .on_press(|_, w, cx| open(stacked(1), w, cx)),
                        ),
                    )
                    .child(hint(
                        "Focus goes into it, Tab stays in it, Escape or a press outside closes it and the focus goes back here.",
                        cx,
                    )),
            )
            .child(
                section("ALERT", cx)
                    .child(
                        row(cx).child(
                            button("alert", "Discard the draft", Variant::Outline, Role::Danger, Size::Md, cx)
                                .on_press(|_, w, cx| open(discard(), w, cx)),
                        ),
                    )
                    .child(hint("An alert has its own role and is not closed by a press on the scrim.", cx)),
            )
            .child(
                section("PERSISTENT", cx)
                    .child(
                        row(cx).child(
                            button("terms", "Open the terms", Variant::Outline, Role::Neutral, Size::Md, cx)
                                .on_press(|_, w, cx| open(terms(), w, cx)),
                        ),
                    )
                    .child(hint("For what must be answered: neither Escape nor the scrim closes it.", cx)),
            )
            .child(
                section("IGNORES THE SCRIM", cx)
                    .child(row(cx).child({
                        let name = self.name.clone();
                        button("new-folder", "New folder", Variant::Outline, Role::Neutral, Size::Md, cx)
                            .on_press(move |_, w, cx| open(new_folder(name.clone()), w, cx))
                    }))
                    .child(hint("A form: a stray press beside it keeps what was typed.", cx)),
            )
            .child(
                section("LONG BODY", cx)
                    .child(
                        row(cx).child(
                            button("long", "Open release notes", Variant::Outline, Role::Neutral, Size::Md, cx)
                                .on_press(|_, w, cx| open(long(), w, cx)),
                        ),
                    )
                    .child(hint("The body scrolls between the title and the actions; the cross closes; Enter confirms while the card has the focus.", cx)),
            )
            .child(
                section("HEADED, AT THE TOP", cx)
                    .child(
                        row(cx).child(
                            button("hung", "Open settings", Variant::Outline, Role::Neutral, Size::Md, cx)
                                .on_press(|_, w, cx| open(hung(), w, cx)),
                        ),
                    )
                    .child(hint("The title sits in a bar over a rule; it hangs from a line near the top, so a body that changes height does not jump.", cx)),
            )
            .child(
                section("MENU IN A DIALOG", cx)
                    .child(
                        row(cx).child(
                            button("form", "Open a form", Variant::Outline, Role::Neutral, Size::Md, cx)
                                .on_press(move |_, w, cx| open(form(pick.clone()), w, cx)),
                        ),
                    )
                    .child(hint("A dropdown in a dialog opens over it; it does not reach the tour.", cx)),
            )
            .child(
                section("MODAL", cx)
                    .child(
                        row(cx).child(button("viewer", "Open a viewer", Variant::Outline, Role::Neutral, Size::Md, cx).on_press(
                            cx.listener(|demo, _, window, cx| {
                                (demo.viewer, demo.from) = (true, window.clicked_on());
                                cx.notify();
                            }),
                        )),
                    )
                    .child(hint("A view its owner keeps and draws, over the page and under the dialogs. A press beside it closes it.", cx))
                    .child(viewer),
            )
            .child(section("MOTION", cx).child(hint(
                "Tweaks, Motion: full lifts and fades the dialogs under the top one, reduced only fades them, none snaps.",
                cx,
            )))
    }
}
