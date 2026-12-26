use gpui_kit::{Bounds, Pixels, PlatformInput, ScrollDelta, ScrollEvent, base::test_support::find, point};

use super::{super::Toast, *};

impl Run {
    fn bounds(&mut self, id: u64) -> Bounds<Pixels> {
        self.cx.update_window(self.window, |_, w, _| find(w, &[], &("toast-root", id).into()).unwrap().bounds()).unwrap()
    }
}

fn height_of(shown: Toast) -> u32 {
    height_in(ToastLook::Card, shown)
}

fn height_in(look: ToastLook, shown: Toast) -> u32 {
    let mut run = Run::new(Motion::None);
    run.cx.update(|cx| {
        run.toasts.look(look, cx);
        run.toasts.push(shown, cx);
    });
    run.wait(0);
    f32::from(run.bounds(0).size.height).round() as u32
}

#[test]
fn card_fits_its_lines_and_the_description_has_no_glyph_inset() {
    let one = height_of(toast("Saved"));
    assert_eq!(height_of(note("Saved\n\n\n\n")), one);
    let two = height_of(note("First\nSecond"));
    let long = height_of(note("Long text. ".repeat(80)));
    assert!(one >= 36 && two > one && long > two && long < 110, "{one}, {two}, {long}");
    let both = toast("Imported").description("New entries: 123, existing entries: 171, updated: 20.");
    let plain = height_of(both.clone());
    assert!(plain > one);
    assert_eq!(height_of(both.role(crate::Role::Success)), plain);
}

#[test]
fn only_edge_keeps_a_single_action_beside_the_words() {
    let plain = toast("Saved").description("Where it went");
    let one = plain.clone().action_with_icon("Undo", "icons/undo-2.svg", |_, _| {});
    let two = one.clone().action("Show", |_, _| {});
    let footer = height_of(one.clone());
    assert!(footer > height_of(plain.clone()) + 20);
    assert_eq!(height_of(two.clone()), footer);
    let edge = |shown| height_in(ToastLook::Edge, shown);
    assert_eq!(edge(plain), edge(one.clone()));
    assert!(edge(two) > edge(one) + 20);
}

#[test]
fn both_actions_precede_the_close_in_tab_order() {
    for (keys, expected) in [("tab enter", 1), ("tab tab enter", 2), ("tab tab tab enter", 0)] {
        let mut run = Run::new(Motion::None);
        let chosen = Rc::new(Cell::new(0));
        let (first, second) = (chosen.clone(), chosen.clone());
        let card = toast("Signed out").sticky().action("Settings", move |_, _| first.set(1)).action("Sign in", move |_, _| second.set(2));
        run.cx.update(|cx| run.toasts.push(card, cx));
        run.wait(0);
        press(&mut run.cx, run.window, keys);
        assert_eq!((chosen.get(), run.mounted()), (expected, 0), "{keys}");
    }
}

#[test]
fn tall_stacks_follow_the_bottom_until_the_wheel_or_tab_moves_them() {
    let mut run = tall_stack(Motion::Full);
    let scroll = run.cx.update(|cx| run.toasts.host.read(cx).scroll.clone());
    hover(&mut run.cx, run.window, 500., 300.);
    for millis in [80, 80, 400, 0] {
        run.wait(millis);
    }
    let bottom = -scroll.max_offset().y;
    assert!(bottom < px(-200.), "{bottom:?}");
    assert_eq!(scroll.offset().y, bottom);
    let event = ScrollEvent { position: point(px(500.), px(300.)), delta: ScrollDelta::Lines(point(0., 2.)), ..Default::default() };
    run.cx.update_window(run.window, |_, w, cx| w.dispatch_event(PlatformInput::Scroll(event), cx)).unwrap();
    run.wait(300);
    assert!(scroll.offset().y > bottom, "the wheel can leave the bottom");
    press(&mut run.cx, run.window, "tab");
    let first = run.bounds(0);
    assert!(first.bottom() > px(30.) && first.bottom() <= px(360.), "{first:?}");
    press(&mut run.cx, run.window, "enter");
    run.wait(500);
    assert_eq!(run.mounted(), 4);
}

fn tall_stack(motion: Motion) -> Run {
    let mut run = Run::new(motion);
    run.cx.update(|cx| {
        let card = toast("First\nSecond").description("One\nTwo\nThree").sticky().action("Undo", |_, _| {});
        for _ in 0..5 {
            run.toasts.push(card.clone(), cx);
        }
        cx.set_smooth_wheel(Duration::from_millis(100));
    });
    run.wait(0);
    run.wait(500);
    run.wait(500);
    run
}

#[test]
fn tab_reveals_each_action_from_a_collapsed_stack() {
    for motion in [Motion::None, Motion::Full] {
        let mut run = tall_stack(motion);
        for id in (0..5).rev() {
            press(&mut run.cx, run.window, "shift-tab shift-tab");
            run.wait(1000);
            run.wait(0);
            let bounds = run.bounds(id);
            assert!(bounds.bottom() > px(40.) && bounds.bottom() <= px(360.), "{motion:?} {id} {bounds:?}");
        }
        press(&mut run.cx, run.window, "enter");
        run.wait(500);
        assert_eq!(run.mounted(), 4);
    }
}

#[test]
fn a_short_card_does_not_block_the_wheel_in_its_margin() {
    let mut run = Run::new(Motion::None);
    run.cx.update(|cx| run.toasts.push(toast("Saved").sticky(), cx));
    run.wait(0);
    run.wait(0);
    let card = run.bounds(0);
    for (x, outside) in [(card.left() - px(8.), true), (card.left() + px(8.), false)] {
        let position = point(x, card.center().y);
        hover(&mut run.cx, run.window, x.into(), position.y.into());
        let event = ScrollEvent { position, delta: ScrollDelta::Lines(point(0., 1.)), ..Default::default() };
        let result = run.cx.update_window(run.window, |_, w, cx| w.dispatch_event(PlatformInput::Scroll(event), cx)).unwrap();
        assert_eq!(result.propagate, outside);
    }
}

#[test]
fn the_top_right_dismisses_without_running_the_action() {
    let mut run = Run::new(Motion::None);
    let card = toast("Hidden").sticky().action("Undo", |_, _| panic!("Undo fired"));
    run.cx.update(|cx| run.toasts.push(card, cx));
    run.wait(0);
    run.wait(0);
    let card = run.bounds(0);
    click(&mut run.cx, run.window, f32::from(card.right()) - 20., f32::from(card.top()) + 20.);
    assert_eq!(run.mounted(), 0);
}
