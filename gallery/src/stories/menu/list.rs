use gpui_kit::{
    AnyView, App, AppContext, Context, Entity, IntoElement, Render, ScrollHandle, Subscription, UniformListScrollHandle, Window,
    component::input::{InputEvent, InputState},
    div,
    prelude::*,
    px,
};
use tweak_ui::{
    Text, tokens,
    widgets::{Edge, ListBox, Press, bar, drives, flush_row, hint, list_option, list_row, long_list, panel, text, text_field},
};

use crate::stories::{page, section, setter, view};

const DOCUMENTS: [&str; 5] = ["Annual report", "Budget 2027", "Client notes", "Design review", "Roadmap"];
const COMMANDS: [&str; 4] = ["Rename", "Duplicate", "Export", "Delete"];

struct Lists {
    pick: usize,
    /// The menu's last command.
    ran: Option<&'static str>,
    query: Entity<InputState>,
    active: usize,
    found: Option<&'static str>,
    scroll: ScrollHandle,
    /// The long list's pick and its scroll.
    line: usize,
    lines: UniformListScrollHandle,
    _typed: Subscription,
}

const LINES: usize = 5000;

pub fn make(window: &mut Window, cx: &mut App) -> AnyView {
    view(cx, |cx| {
        let query = cx.new(|cx| InputState::new(window, cx).placeholder("search a document"));
        let _typed = cx.subscribe_in(&query, window, |this: &mut Lists, _, event: &InputEvent, _, cx| {
            match event {
                InputEvent::Change => this.active = 0,
                InputEvent::PressEnter { .. } => this.found = this.shown(cx).get(this.active).copied(),
                _ => return,
            }
            cx.notify();
        });
        Lists {
            pick: 0,
            ran: None,
            query,
            active: 0,
            found: None,
            scroll: ScrollHandle::new(),
            line: 0,
            lines: UniformListScrollHandle::new(),
            _typed,
        }
    })
}

impl Lists {
    /// The documents the query is in, in their order.
    fn shown(&self, cx: &App) -> Vec<&'static str> {
        let query = self.query.read(cx).value().to_lowercase();
        DOCUMENTS.iter().copied().filter(|document| document.to_lowercase().contains(&query)).collect()
    }
}

impl Render for Lists {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let t = tokens(cx);
        let rows = DOCUMENTS.iter().enumerate().map(|(at, &document)| {
            list_option(("document", at), document, at == self.pick, cx)
                .h(px(34.))
                .px(t.u(2.5))
                .child(text(Text::Body, document, cx))
                .on_activate(cx.listener(move |this, _, _, cx| {
                    this.pick = at;
                    cx.notify();
                }))
        });
        let list = ListBox::new(div().id("documents").flex().flex_col().gap(px(2.)), "Documents", Some(self.pick)).rows(rows);
        let commands = COMMANDS.iter().enumerate().map(|(at, &command)| {
            list_option(("command", at), command, false, cx).h(px(34.)).px(t.u(2.5)).child(text(Text::Body, command, cx)).on_activate(
                cx.listener(move |this, _, _, cx| {
                    this.ran = Some(command);
                    cx.notify();
                }),
            )
        });
        let menu = ListBox::new(div().id("commands").flex().flex_col().gap(px(2.)), "Actions", None).menu().rows(commands);
        let looks = [("Selected", true), ("Lit on hover", false)]
            .into_iter()
            .enumerate()
            .map(|(at, (name, selected))| list_row(("row", at), selected, cx).h(px(34.)).px(t.u(2.5)).child(text(Text::Body, name, cx)));
        let flush = [("Selected", true), ("Lit on hover", false)]
            .into_iter()
            .enumerate()
            .map(|(at, (name, selected))| flush_row(("flush", at), selected, cx).h(px(34.)).px(t.u(4.)).child(text(Text::Body, name, cx)));

        let shown = self.shown(cx);
        let found = shown.iter().enumerate().map(|(at, &document)| {
            list_option(("found", at), document, at == self.active, cx).h(px(34.)).px(t.u(2.5)).child(text(Text::Body, document, cx))
        });
        let results = div().id("found").max_h(px(120.)).overflow_y_scroll().track_scroll(&self.scroll).flex().flex_col().gap(px(2.));
        let results = ListBox::new(results, "Found", Some(self.active)).driven().rows(found);
        let field = drives(text_field(&self.query, "Search").w(px(280.)), shown.len(), self.active, Some(self.scroll.clone()), {
            let set = setter(cx, |this: &mut Self, at| this.active = at);
            move |at, window, cx| set(at, window, cx)
        });
        let line = self.line;
        let make = move |range: std::ops::Range<usize>, _: &mut Window, cx: &mut App| {
            let t = tokens(cx);
            range
                .map(|at| {
                    list_option(("line", at), format!("Line {}", at + 1), at == line, cx).h(px(30.)).px(t.u(2.5)).child(text(
                        Text::Hint,
                        format!("Line {}", at + 1),
                        cx,
                    ))
                })
                .collect()
        };
        let lines = long_list(div().id("lines").h(px(180.)), "Lines", LINES, Some(self.line), &self.lines, make)
            .on_pick(setter(cx, |this: &mut Self, at: usize| this.line = at));
        let picked = self.pick;
        let pick = std::rc::Rc::new(setter(cx, |this: &mut Self, at| this.pick = at));
        let embedded = ListBox::windowed(
            div().id("embedded"),
            "Documents on the page",
            Some(picked),
            DOCUMENTS.len(),
            |at| px((at * 32 + at / 2 * 12) as f32),
            |at, _| DOCUMENTS[at].into(),
            move |at, _, cx| {
                let pick = pick.clone();
                list_option("document", DOCUMENTS[at], at == picked, cx)
                    .px(tokens(cx).u(2.5))
                    .child(text(Text::Body, DOCUMENTS[at], cx))
                    .on_activate(move |_, window, cx| pick(at, window, cx))
            },
        );
        page(cx)
            .child(section("LIST BOX", cx).child(panel(cx).w(px(260.)).p(t.u(2.)).child(list)))
            .child(section("WINDOWED IN THE PAGE", cx).child(panel(cx).w(px(260.)).p(t.u(2.)).child(embedded)))
            .child(section("A MENU OF COMMANDS", cx).child(panel(cx).w(px(260.)).p(t.u(2.)).child(menu)).child(hint(
                match self.ran {
                    Some(command) => format!("Ran {command}."),
                    None => "`menu`: commands, not a list to choose from; no row stays selected.".into(),
                },
                cx,
            )))
            .child(
                section("A ROW'S LOOK", cx)
                    .child(panel(cx).w(px(260.)).p(t.u(2.)).flex().flex_col().gap(px(2.)).children(looks))
                    .child(hint("`list_row` alone, for a collection of the caller's, which gives it its role.", cx)),
            )
            .child(
                section("A ROW EDGE TO EDGE", cx)
                    .child(bar(Edge::Right, cx).w(px(260.)).py(t.u(2.)).flex().flex_col().children(flush))
                    .child(hint("`flush_row`: a list that fills a bar edge to edge, square at any radius.", cx)),
            )
            .child(section("LONG LIST", cx).child(panel(cx).w(px(260.)).p(t.u(2.)).child(lines)).child(hint(
                format!(
                    "{LINES} rows, a screenful made at a time. One tab stop: Up, Down, Home and End move, Enter picks. Line {} is picked.",
                    self.line + 1
                ),
                cx,
            )))
            .child(section("DRIVEN BY A FIELD", cx).child(field).child(panel(cx).w(px(280.)).p(t.u(2.)).child(results)).child(hint(
                match self.found {
                    Some(document) => format!("Picked {document}."),
                    None => "Up and Down move the row, and wrap; the focus stays in the field; Enter picks.".into(),
                },
                cx,
            )))
    }
}
