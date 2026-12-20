use std::{
    cell::{Cell, RefCell},
    rc::Rc,
};

use gpui_kit::{Context, FocusHandle, IntoElement, Render, SharedString, Window, div, prelude::*, px};

use super::MultiSelection;
use crate::{
    testing::{app, click, draw, press, window_of},
    widgets::{Dropdown, MenuEvent, navigable},
};

fn labels(len: usize) -> Rc<[SharedString]> {
    (0..len).map(|i| SharedString::from(format!("Tag {i}"))).collect()
}

#[test]
fn membership_is_indexed_and_the_value_follows_the_options_order() {
    let options = labels(70);
    let mut picks = MultiSelection::new(options.clone(), [65, 3, 3, 99], "None");
    assert_eq!(picks.indices().collect::<Vec<_>>(), [3, 65], "a repeat and an index out of range are dropped");
    assert!(picks.contains(65) && !picks.contains(64) && !picks.contains(70) && !picks.contains(usize::MAX));
    assert_eq!(picks.value().as_ref(), "Tag 3, Tag 65");
    assert_eq!((picks.chips().0, picks.chips().1), (&[options[3].clone(), options[65].clone()][..], 0));
    picks.toggle(3);
    picks.toggle(500);
    assert_eq!((picks.len(), picks.value().as_ref()), (1, "Tag 65"));
    picks.toggle(65);
    assert!(picks.is_empty());
    assert_eq!(picks.value().as_ref(), "None", "nothing picked says the placeholder, which is no option");
}

#[test]
fn a_face_shows_two_chips_and_counts_the_rest() {
    let picks = MultiSelection::new(labels(10), [0, 4, 5, 9], "None");
    let (shown, more) = picks.chips();
    assert_eq!((shown.iter().map(|chip| chip.as_ref()).collect::<Vec<_>>(), more), (vec!["Tag 0", "Tag 4"], 2));
    let picks = MultiSelection::new(labels(10), [7], "None");
    assert_eq!((picks.chips().0.len(), picks.chips().1), (1, 0));
}

#[test]
fn a_clone_shares_the_snapshot_and_a_toggle_leaves_the_clone_alone() {
    let options = labels(30);
    let mut picks = MultiSelection::new(options.clone(), [1], "None");
    let before = picks.clone();
    assert!(Rc::ptr_eq(&before.picks, &picks.picks), "a clone shares its picks");
    picks.toggle(2);
    assert!(Rc::ptr_eq(picks.options(), &options) && Rc::ptr_eq(before.options(), &options));
    assert_eq!((before.len(), picks.len()), (1, 2));
}

#[test]
fn a_large_synthetic_set_is_indexed_and_prepared_once() {
    let options = labels(200_000);
    let mut picks = MultiSelection::new(options, (0..200_000).step_by(3), "None");
    assert_eq!(picks.len(), 66_667);
    assert!(picks.contains(199_998) && !picks.contains(199_999) && picks.contains(0));
    assert_eq!(picks.first(), Some(0));
    assert_eq!(picks.chips().1, 66_665);
    assert!(picks.value().starts_with("Tag 0, Tag 3, Tag 6"));
    picks.toggle(0);
    assert_eq!((picks.first(), picks.len()), (Some(3), 66_666));
}

struct View {
    root: FocusHandle,
    picks: Rc<RefCell<MultiSelection>>,
    open: Rc<Cell<bool>>,
    events: Rc<RefCell<Vec<String>>>,
    built: Rc<Cell<usize>>,
}

impl Render for View {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let (picks, open, events, built, this) =
            (self.picks.clone(), self.open.clone(), self.events.clone(), self.built.clone(), cx.weak_entity());
        let shown = picks.borrow().clone();
        built.set(0);
        let on_event = move |event, _: &mut Window, cx: &mut gpui_kit::App| {
            events.borrow_mut().push(format!("{event:?}"));
            match event {
                MenuEvent::Pick(at) => picks.borrow_mut().toggle(at),
                MenuEvent::Open(on) => open.set(on),
                MenuEvent::PickIn(..) => {}
            }
            this.update(cx, |_, cx| cx.notify()).ok();
        };
        let dropdown = Dropdown::windowed_multi("tags", "Tags", shown, px(200.), on_event, cx)
            .details(move |_, _| {
                built.set(built.get() + 1);
                ("".into(), Vec::new())
            })
            .open(self.open.get());
        navigable(div().size_full()).track_focus(&self.root).child(dropdown)
    }
}

struct Run {
    cx: gpui_kit::TestAppContext,
    window: gpui_kit::AnyWindowHandle,
    picks: Rc<RefCell<MultiSelection>>,
    open: Rc<Cell<bool>>,
    events: Rc<RefCell<Vec<String>>>,
    built: Rc<Cell<usize>>,
}

impl Run {
    fn new(len: usize, selected: impl IntoIterator<Item = usize>) -> Self {
        let mut cx = app();
        let picks = Rc::new(RefCell::new(MultiSelection::new(labels(len), selected, "None")));
        let (open, events, built) = (Rc::new(Cell::new(true)), Rc::new(RefCell::new(Vec::new())), Rc::new(Cell::new(0)));
        let window = window_of(&mut cx, {
            let (picks, open, events, built) = (picks.clone(), open.clone(), events.clone(), built.clone());
            move |root| View { root, picks, open, events, built }
        });
        draw(&mut cx, window);
        draw(&mut cx, window);
        Self { cx, window, picks, open, events, built }
    }

    fn press(&mut self, keys: &'static str) -> Vec<usize> {
        press(&mut self.cx, self.window, keys);
        self.picked()
    }

    fn picked(&self) -> Vec<usize> {
        self.picks.borrow().indices().collect()
    }
}

#[test]
fn keys_switch_repeatedly_in_a_short_list_and_the_list_stays_open() {
    let mut run = Run::new(5, [1]);
    assert_eq!(run.press("enter"), Vec::<usize>::new(), "the list opens with the focus on the first pick");
    assert_eq!(run.press("down enter"), [2]);
    assert_eq!(run.press("space"), Vec::<usize>::new(), "the focus stayed on the row");
    assert_eq!(run.press("down space down enter up up space"), [2, 3, 4]);
    assert!(run.open.get());
    assert!(run.events.borrow().iter().all(|event| event.starts_with("Pick")), "no Open(false) from a pick");
}

#[test]
fn keys_switch_repeatedly_in_a_large_list_without_the_list_jumping_back() {
    let mut run = Run::new(2002, [1500]);
    assert_eq!(run.press("enter"), Vec::<usize>::new());
    assert_eq!(run.press("down space"), [1501]);
    assert_eq!(run.press("down space"), [1501, 1502], "the focus kept its row as the first pick moved");
    assert_eq!(run.press("end space"), [1501, 1502, 2001]);
    assert_eq!(run.press("home space"), [0, 1501, 1502, 2001]);
    assert_eq!(run.press("down enter"), [0, 1, 1501, 1502, 2001]);
    assert!(run.open.get());
    assert!((8..=18).contains(&run.built.get()), "{} built", run.built.get());
}

#[test]
fn a_press_toggles_and_keeps_the_list_and_escape_closes_it() {
    let mut run = Run::new(5, []);
    let y = |at: usize| 30. + 3. * 4. + 32. * at as f32 + 16.;
    click(&mut run.cx, run.window, 100., y(2));
    click(&mut run.cx, run.window, 100., y(4));
    assert_eq!(run.picked(), [2, 4]);
    click(&mut run.cx, run.window, 100., y(2));
    assert_eq!(run.picked(), [4]);
    assert!(run.open.get());
    run.press("escape");
    assert!(!run.open.get());
    assert_eq!(run.events.borrow().last().map(String::as_str), Some("Open(false)"));
}

#[test]
fn closing_after_moving_off_the_toggled_row_restores_trigger_focus() {
    for len in [6, 2000] {
        let mut run = Run::new(len, [2]);
        run.press("space down");
        run.open.set(false);
        run.window.downcast::<View>().unwrap().update(&mut run.cx, |_, _, cx| cx.notify()).unwrap();
        draw(&mut run.cx, run.window);
        draw(&mut run.cx, run.window);
        run.press("enter");
        assert!(run.open.get());
    }
}

#[test]
fn an_owner_reset_over_the_same_options_keeps_the_focused_row() {
    let mut run = Run::new(2002, [1500]);
    run.press("down");
    run.picks.borrow_mut().set_selected([3]);
    run.window.downcast::<View>().unwrap().update(&mut run.cx, |_, _, cx| cx.notify()).unwrap();
    assert_eq!(run.press("space"), [3, 1501], "the same snapshot is no new list: the focus stays on row 1501");
}
