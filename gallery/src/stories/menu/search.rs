use std::rc::Rc;

use gpui_kit::{AnyView, App, Context, IntoElement, Render, SharedString, Window, prelude::*};
use tweak_ui::{
    far, tokens,
    widgets::{Dropdown, MenuEvent, MultiSelection, picture, quiet_select, select},
};

use crate::{
    art::{NAMES, art, name},
    stories::{page, section, setter, view},
};

struct Demo {
    labels: Rc<[SharedString]>,
    picks: MultiSelection,
    one: Option<usize>,
    open: [bool; 3],
}

pub fn make(_: &mut Window, cx: &mut App) -> AnyView {
    let labels = (1..=200).map(|i| format!("Option {i}").into()).collect();
    let picks = MultiSelection::new(NAMES.map(Into::into).into(), [1, 3], "None");
    view(cx, |_| Demo { labels, picks, one: None, open: [false; 3] })
}

impl Render for Demo {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let set = setter(cx, |view: &mut Self, event| match event {
            MenuEvent::Open(on) => view.open[0] = on,
            MenuEvent::Pick(at) => view.picks.toggle(at),
        });
        let trigger = quiet_select("many", self.picks.value().clone(), cx);
        let many = Dropdown::multi(trigger, "Used by", self.picks.clone(), tokens(cx).px(268.), set)
            .search("filter", "Nothing found")
            .search_hint("Items in this list share their settings and collections.")
            .option_lead(|at, _| picture(name(at), art(at)).size(18.).decoration())
            .open(self.open[0]);
        let one = |id: usize| {
            let set = setter(cx, move |view: &mut Self, event| match event {
                MenuEvent::Open(on) => view.open[id] = on,
                MenuEvent::Pick(at) => {
                    view.one = Some(at);
                    view.open[id] = false;
                }
            });
            let width = tokens(cx).px(268.);
            let trigger = |label: SharedString| select(id, if label.is_empty() { "Choose one".into() } else { label }, cx).w(width);
            Dropdown::windowed(trigger, "Options", self.labels.clone(), self.one, width, set)
                .when(self.labels.len() >= 12, |d| d.search("filter", "Nothing found"))
                .open(self.open[id])
        };
        page(cx)
            .child(section("SEVERAL CHECKED", cx).child(many.self_start()))
            .child(section("ONE OF TWO HUNDRED", cx).child(one(1)))
            .child(section("FAR VIEW", cx).child(far(|| one(2))))
    }
}
