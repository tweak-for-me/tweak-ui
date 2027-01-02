use std::cell::RefCell;

use super::*;
use crate::widgets::{Dialogs, Toast, dialog, segmented};

/// A trial that notes what was done: its picks by number, `"back"`, `"keep"`.
fn trial(told: &Rc<RefCell<Vec<String>>>) -> Toast {
    let note = |told: &Rc<RefCell<Vec<String>>>, what: String| told.borrow_mut().push(what);
    let (picks, back, keep) = (told.clone(), told.clone(), told.clone());
    toast("Trying")
        .description("Yours comes back")
        .bar(40.)
        .picture("Night", None)
        .body(move |_, _| {
            let picks = picks.clone();
            segmented("look", "Look", ["A", "B"], 0, move |at, _, _| note(&picks, at.to_string()))
        })
        .action("Back", move |_, _| note(&back, "back".into()))
        .action("Keep", move |_, _| note(&keep, "keep".into()))
}

fn bar(run: &mut Run) -> (f32, f32, f32, f32) {
    draw(&mut run.cx, run.window);
    draw(&mut run.cx, run.window);
    let at = run.cx.update(|cx| run.toasts.host.read(cx).bars.seen());
    (at.left().into(), at.top().into(), at.right().into(), at.bottom().into())
}

#[test]
fn a_bar_stands_over_the_foot_and_its_controls_leave_the_focus_with_the_page() {
    let (mut run, told) = (Run::new(Motion::None), Rc::new(RefCell::new(Vec::new())));
    let toast = trial(&told);
    let up = run.cx.update(|cx| run.toasts.push(toast, cx));
    let (left, top, right, bottom) = bar(&mut run);
    assert_eq!((bottom, (left + right) / 2.), (360. - 40. - 1., 320.), "inside its edge");
    let page = run.cx.update_window(run.window, |_, window, cx| window.focused(cx)).unwrap();
    let middle = (top + bottom) / 2.;
    let pick = (left as i32..right as i32).step_by(8).find(|&x| {
        click(&mut run.cx, run.window, x as f32, middle);
        !told.borrow().is_empty()
    });
    assert_eq!((pick.is_some(), told.borrow()[0].as_str()), (true, "0"), "the pick is the bar's own");
    let focus = run.cx.update_window(run.window, |_, window, cx| window.focused(cx)).unwrap();
    assert_eq!(focus, page);
    click(&mut run.cx, run.window, right - 24., middle);
    assert_eq!(told.borrow().last().unwrap(), "keep");
    assert!(!run.cx.update(|cx| up.is_up(cx)));
    assert_eq!(run.under.get().0, 0, "no press fell through");
}

#[test]
fn escape_is_a_bars_first_action_and_a_new_bar_takes_its_place() {
    let (mut run, told) = (Run::new(Motion::None), Rc::new(RefCell::new(Vec::new())));
    let (one, two) = (trial(&told), trial(&told));
    let first = run.cx.update(|cx| run.toasts.push(one, cx));
    let second = run.cx.update(|cx| run.toasts.push(two, cx));
    draw(&mut run.cx, run.window);
    assert_eq!(run.cx.update(|cx| (first.is_up(cx), second.is_up(cx))), (false, true));
    press(&mut run.cx, run.window, "escape");
    press(&mut run.cx, run.window, "escape");
    assert_eq!(*told.borrow(), ["back"], "once: then the key is the page's again");
}

#[test]
fn a_dialog_closes_before_the_bar_over_it() {
    /// A page with a dialog's host too.
    struct Both(Dialogs, Toasts, FocusHandle);
    impl Render for Both {
        fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
            navigable(div().size_full()).track_focus(&self.2).child(self.0.clone()).child(self.1.clone())
        }
    }
    let mut cx = app();
    let told = Rc::new(RefCell::new(Vec::new()));
    let toast = trial(&told);
    let both: AnyWindowHandle = cx
        .add_window(|window, cx| {
            let root = cx.focus_handle();
            root.focus(window, cx);
            Both(Dialogs::new(window, cx), Toasts::new(window, cx), root)
        })
        .into();
    let open = cx
        .update_window(both, |_, window, cx| {
            Toasts::of(window, cx).unwrap().push(toast, cx);
            Dialogs::of(window, cx).unwrap().open(dialog("About", |_, _, _| div()), window, cx)
        })
        .unwrap();
    press(&mut cx, both, "escape");
    assert!(told.borrow().is_empty() && !cx.update(|cx| open.is_open(cx)));
    press(&mut cx, both, "escape");
    assert_eq!(*told.borrow(), ["back"]);
}

#[test]
fn cards_stand_over_a_bar_they_would_lie_on() {
    let (mut run, told) = (Run::new(Motion::None), Rc::new(RefCell::new(Vec::new())));
    run.cx.update(|cx| run.toasts.push(toast("Saved").sticky(), cx));
    draw(&mut run.cx, run.window);
    let card = |run: &mut Run, y: f32| {
        hover(&mut run.cx, run.window, 640. - 30., y);
        run.under.get().1 == 0
    };
    assert!(card(&mut run, 360. - 30.));
    let toast = trial(&told);
    run.cx.update(|cx| run.toasts.push(toast, cx));
    let (_, top, ..) = bar(&mut run);
    assert!(!card(&mut run, 360. - 30.) && card(&mut run, top - 30.));
}
