use std::rc::Rc;

use gpui_kit::{
    App, Axis, Context, Div, Entity, Pixels, Role as Aria, SharedString, Subscription, Window,
    component::input::{Enter, InputEvent, InputState},
    div, point,
    prelude::*,
    px,
};

use super::{Dropdown, Held, MenuEvent, Opened, Shown};
use crate::{
    Text, tokens,
    widgets::{
        Press, Size, drives, hint,
        menu::{list::MENU_ROW, pop::scrolled},
        pop, rule, text, text_field, viewport,
    },
};

pub(super) struct Search {
    placeholder: SharedString,
    empty: SharedString,
    hint: Option<SharedString>,
}

impl Dropdown {
    /// A filter above a flat list. Picks still index the original options. The field keeps focus between checks.
    pub fn search(mut self, placeholder: impl Into<SharedString>, empty: impl Into<SharedString>) -> Self {
        self.shown.search = Some(Search { placeholder: placeholder.into(), empty: empty.into(), hint: None });
        self
    }

    /// A note below the filtered rows, outside their scroll.
    pub fn search_hint(mut self, hint: impl Into<SharedString>) -> Self {
        if let Some(search) = &mut self.shown.search {
            search.hint = Some(hint.into());
        }
        self
    }
}

/// One opening of the list, not one render. Matching is paid only on an edit or a new snapshot.
pub(super) struct Query {
    field: Entity<InputState>,
    matches: Rc<[usize]>,
    active: usize,
    _typed: Subscription,
}

fn matching(labels: &[SharedString], query: &str) -> Rc<[usize]> {
    let query = query.trim().to_lowercase();
    (0..labels.len()).filter(|&at| query.is_empty() || labels[at].to_lowercase().contains(&query)).collect()
}

impl Query {
    pub(super) fn new(shown: &Shown, window: &mut Window, cx: &mut Context<Held>) -> Option<Self> {
        let search = shown.search.as_ref()?;
        let field = cx.new(|cx| InputState::new(window, cx).placeholder(search.placeholder.clone()));
        let focus = field.clone();
        window.defer(cx, move |window, cx| focus.update(cx, |state, cx| state.focus(window, cx)));
        let typed = cx.subscribe_in(&field, window, |held, field, event: &InputEvent, window, cx| {
            if !matches!(event, InputEvent::Change) || !held.open {
                return;
            }
            let (Some(query), Some(shown)) = (&mut held.query, &held.shown) else { return };
            query.matches = matching(shown.options.labels(), &field.read(cx).value());
            query.active = 0;
            held.scroll.set_offset(Default::default());
            window.refresh();
        });
        let matches = matching(shown.options.labels(), "");
        Some(Self { field, matches, active: shown.start().unwrap_or(0), _typed: typed })
    }
}

pub(super) fn draw(mut menu: Opened, width: Pixels, first: bool, height: Pixels, cx: &App) -> Div {
    let held = menu.held.read(cx);
    let query = held.query.as_ref().unwrap();
    let search = menu.shown.search.as_ref().unwrap();
    let (active, matches, scroll) = (query.active, query.matches.clone(), held.scroll.clone());
    let note = search.hint.clone();
    let t = tokens(cx);
    let row = t.px(MENU_ROW);
    let field = text_field(&query.field, search.placeholder.clone())
        .h(px(t.character.controls[Size::Sm as usize].height))
        .leading(text(Text::Field, "/", cx).text_color(t.color.accent.ink));
    let move_to = menu.held.clone();
    let field = drives(field, matches.len(), active, None, move |to, window, cx| {
        move_to.update(cx, |held, _| {
            if let Some(query) = &mut held.query {
                query.active = to;
            }
            let top = row * to as f32;
            let visible = held.scroll.bounds().size.height.max(row);
            let offset = (-held.scroll.offset().y).clamp(top + row - visible, top);
            held.scroll.set_offset(point(px(0.), -offset));
        });
        window.refresh();
    });
    let (pick, focus, multi) = (menu.on_event.clone(), menu.focus.clone(), menu.shown.multi.is_some());
    let current = matches.get(active).copied();
    let field = field.capture_action(move |_: &Enter, window, cx| {
        if let Some(at) = current {
            if !multi {
                focus.focus(window, cx);
            }
            pick(MenuEvent::Pick(at), window, cx);
        }
        cx.stop_propagation();
    });
    let mut face = pop(cx)
        .w(width)
        .max_h(height)
        .flex()
        .flex_col()
        .p(t.u(1.))
        .child(div().flex_none().mx(t.u(0.75)).mt(t.u(0.75)).mb(t.u(1.5)).child(field));
    if matches.is_empty() {
        face = face.child(hint(search.empty.clone(), cx).p(t.u(2.5)));
    } else {
        if first {
            scroll.set_offset(point(px(0.), -row * active as f32));
        }
        let list = div()
            .id("matches")
            .role(if multi { Aria::Menu } else { Aria::ListBox })
            .aria_label(menu.name.clone())
            .overflow_y_scroll()
            .track_scroll(&scroll)
            .max_h(row * 8.);
        let keys = matches.clone();
        let wash = t.color.hover;
        let rows = viewport::run(
            ("filtered", held.revision).into(),
            Axis::Vertical,
            matches.len(),
            Some(active),
            move |i| row * i as f32,
            move |i, _| keys[i].into(),
            move |batch, window, cx| {
                super::options::prepare(batch.iter().map(|(i, _)| matches[*i]), &mut menu, window, cx);
                move |_, i: usize, _: &mut Window, cx: &mut App| {
                    let at = matches[i];
                    menu.row(at, cx)
                        .keeps_focus()
                        .when(i == active, |row| row.bg(wash).aria_active_descendant())
                        .when(!multi, |row| row.aria_selected(Some(at) == menu.shown.chosen()))
                }
            },
        );
        face = face.child(scrolled(list.child(rows), &scroll).min_h_0().flex().flex_col());
    }
    face.when_some(note, |face, note| face.child(rule(cx)).child(hint(note, cx).px(t.u(2.5)).pb(t.u(1.25))))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{
        far,
        testing::{draw, press, sample},
        widgets::MultiSelection,
    };
    use std::cell::{Cell, RefCell};

    #[test]
    fn filtering_keeps_original_indices_and_preserves_the_field_between_picks() {
        let labels: Rc<[SharedString]> = ["Autumn", "Frühling", "Summer", "Frühling 2"].map(Into::into).into();
        let picks = Rc::new(RefCell::new(MultiSelection::new(labels, [0], "None")));
        let open = Rc::new(Cell::new(false));
        let (shown, state) = (open.clone(), picks.clone());
        let (mut cx, win, _) = sample(300., move |_, cx| {
            let (show, set) = (shown.clone(), state.clone());
            Dropdown::windowed_multi(
                "season",
                "Season",
                state.borrow().clone(),
                px(280.),
                move |event, window, _| {
                    match event {
                        MenuEvent::Open(on) => show.set(on),
                        MenuEvent::Pick(at) => set.borrow_mut().toggle(at),
                    }
                    window.refresh();
                },
                cx,
            )
            .search("Filter", "None")
            .open(shown.get())
            .into_any_element()
        });
        press(&mut cx, win, "tab enter");
        cx.simulate_input(win, "fr");
        press(&mut cx, win, "down enter up enter");
        assert_eq!(picks.borrow().indices().collect::<Vec<_>>(), [0, 1, 3]);
        cx.simulate_input(win, "zz");
        press(&mut cx, win, "enter");
        assert_eq!(picks.borrow().len(), 3, "no results");
        press(&mut cx, win, "escape");
        assert!(!open.get());
        press(&mut cx, win, "enter enter");
        assert_eq!(picks.borrow().indices().collect::<Vec<_>>(), [1, 3], "opens without the old filter");
    }

    #[test]
    fn a_far_filter_builds_only_the_viewport_and_uses_the_original_option_after_search() {
        let labels: Rc<[SharedString]> = (0..10000).map(|i| format!("File {i}").into()).collect();
        let (built, hit) = (Rc::new(Cell::new(0)), Rc::new(Cell::new(None)));
        let (count, picked) = (built.clone(), hit.clone());
        let (mut cx, win, _) = sample(300., move |_, _| {
            count.set(0);
            let (count, picked) = (count.clone(), picked.clone());
            far(|| {
                Dropdown::windowed(
                    |_| div().id("files").size(px(90.)),
                    "Files",
                    labels.clone(),
                    None,
                    px(300.),
                    move |event, _, _| {
                        if let MenuEvent::Pick(at) = event {
                            picked.set(Some(at));
                        }
                    },
                )
                .search("Filter", "None")
                .open(true)
                .option_lead(move |_, cx| {
                    assert_eq!(tokens(cx).px(10.), px(15.));
                    count.set(count.get() + 1);
                    div()
                })
            })
            .into_any_element()
        });
        draw(&mut cx, win);
        assert!((1..20).contains(&built.get()), "{} built", built.get());
        cx.simulate_input(win, "9999");
        press(&mut cx, win, "enter");
        assert_eq!(hit.get(), Some(9999));
    }
}
