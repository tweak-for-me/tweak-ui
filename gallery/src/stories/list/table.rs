use std::rc::Rc;

use gpui_kit::{
    AnyView, App, Context, Div, ElementId, ExternalPaths, IntoElement, Render, Window, component::input::InputState, div, prelude::*,
};
use tweak_ui::{
    Text, tokens,
    widgets::{
        ColumnGrid, Direction, Press, checkbox, clipped, columns, drag_card, group_row, hint, icon, icon_button, picture, rows,
        scroll_area, text, text_field,
    },
};

use crate::{
    art::{art, name},
    stories::{page, section, view},
};

const GRID: ColumnGrid = ColumnGrid::new(&[16., 0., 44., 92., 142., 92., 28.]);
const LABELS: [&str; 7] = ["", "Name", "Size", "Code", "Used by", "Imported", ""];
const FILES: [[&str; 5]; 5] = [
    ["All in one", "214", "Trusted", "In use", "14 Dec 2026"],
    ["AUSDAUER UND TRAGKRAFT + alle Gegenstände", "31", "Off", "Summer Field", "8 Jun 2026"],
    ["Old settings", "180", "Off", "-", "3 Mar 2026"],
    ["Free camera and time of day", "6", "None", "-", "14 Oct 2026"],
    ["Workshop", "24", "Off", "Running", "5 Dec 2026"],
];
const COUNTS: [&str; 6] = ["0", "1", "2", "3", "4", "5"];

#[derive(Clone, Copy)]
enum Line {
    Group(usize, usize),
    File(usize),
}

impl Line {
    fn key(self) -> ElementId {
        match self {
            Self::Group(at, _) => ("group", at).into(),
            Self::File(at) => ("file", at).into(),
        }
    }
}

struct Demo {
    order: (usize, Direction),
    groups: [usize; 5],
    folded: [bool; 3],
    lines: Rc<[Line]>,
    selected: bool,
}

impl Demo {
    fn update(&mut self) {
        let mut lines = Vec::new();
        for (group, folded) in self.folded.iter().enumerate() {
            let mut files: Vec<_> = (0..FILES.len()).filter(|&i| self.groups[i] == group).collect();
            lines.push(Line::Group(group, files.len()));
            if !folded {
                let (at, dir) = self.order;
                files.sort_by_key(|&i| match at {
                    2 => FILES[i][1].parse::<usize>().unwrap(),
                    5 => [1214, 608, 303, 1014, 1205][i],
                    _ => FILES.iter().filter(|file| file[at - 1] < FILES[i][at - 1]).count(),
                });
                if dir == Direction::Descending {
                    files.reverse();
                }
                lines.extend(files.into_iter().map(Line::File));
            }
        }
        self.lines = lines.into();
    }
}

pub fn make(_: &mut Window, cx: &mut App) -> AnyView {
    view(cx, |_| {
        let mut demo = Demo {
            order: (5, Direction::Descending),
            groups: [0, 0, 0, 2, 2],
            folded: [false, true, false],
            lines: Rc::default(),
            selected: false,
        };
        demo.update();
        demo
    })
}

fn file(at: usize, selected: bool, cx: &App) -> Div {
    let c = tokens(cx).color;
    let [title, size, code, used, date] = FILES[at];
    let mark = if selected {
        checkbox("selected", title, true, cx).into_any_element()
    } else {
        icon("icons/file.svg", 14., c.text_3).into_any_element()
    };
    let cells = [
        mark,
        clipped("title", Text::Name, title).min_w_0().into_any_element(),
        text(Text::Field, size, cx).into_any_element(),
        hint(code, cx).into_any_element(),
        hint(used, cx).into_any_element(),
        hint(date, cx).into_any_element(),
        icon("icons/ellipsis.svg", 14., c.text_3).into_any_element(),
    ];
    GRID.row(cells, cx).h_full().when(selected, |row| row.bg(c.selected)).hover(move |s| s.bg(c.hover))
}

impl Render for Demo {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let field = window.use_keyed_state("new-name", cx, InputState::new);
        let t = tokens(cx);
        let (selected, order) = (self.selected, self.order);
        let sort = cx.entity();
        let all = checkbox("all", "All files", selected, cx).on_press(cx.listener(|view, _, _, cx| {
            view.selected = !view.selected;
            cx.notify();
        }));
        let head = columns("header", GRID, LABELS).cell(0, all).sort(order.0, order.1).on_sort(move |at, dir, _, cx| {
            sort.update(cx, |view, cx| {
                view.order = (at, dir);
                view.update();
                cx.notify();
            });
        });
        let (keys, lines, folded, view) = (self.lines.clone(), self.lines.clone(), self.folded, cx.entity());
        let list = rows().flush().uniform(
            "files",
            lines.len(),
            t.px(36.),
            move |i, _| keys[i].key(),
            move |i, _, cx| {
                let t = tokens(cx);
                match lines[i] {
                    Line::File(at) => file(at, selected, cx).id("file").on_drag(at, drag_card(FILES[at][0], "1").drag()),
                    Line::Group(at, count) => {
                        let (toggle, take) = (view.clone(), view.clone());
                        let label = if at == 2 { "To try" } else { name(at) };
                        let lead = if at == 2 {
                            icon("icons/folder.svg", 14., t.color.text_3).into_any_element()
                        } else {
                            picture(label, art(at)).size(18.).decoration().into_any_element()
                        };
                        let group = group_row("group", label, COUNTS[count])
                            .lead(lead)
                            .folded(folded[at])
                            .on_toggle(move |next, _, cx| {
                                toggle.update(cx, |demo, cx| {
                                    demo.folded[at] = next;
                                    demo.update();
                                    cx.notify();
                                });
                            })
                            .accepts::<usize>(None, "Move here")
                            .accepts::<ExternalPaths>(Some("icons/inbox.svg"), "Drop to import here")
                            .on_drop(move |file: &usize, _, cx| {
                                take.update(cx, |demo, cx| {
                                    demo.groups[*file] = at;
                                    demo.update();
                                    cx.notify();
                                })
                            })
                            .on_drop(|_: &ExternalPaths, _, _| {})
                            .when(count == 0 && !cx.has_active_drag(), |g| g.trailing(hint("Drop files here", cx)))
                            .trailing(
                                icon_button("more", "More", icon("icons/ellipsis.svg", 14., t.color.text_3), 28., cx)
                                    .on_press(|_, _, _| {}),
                            );
                        div().id("heading").child(group)
                    }
                }
            },
        );
        let new = group_row("new", "New group", "")
            .lead(icon("icons/folder.svg", 14., t.color.text_3))
            .editor(text_field(&field, "Name").w(t.px(300.)).h(t.px(26.)))
            .trailing(hint("Enter makes it, Esc drops it", cx));
        page(cx)
            .w(t.px(740.))
            .child(
                section("SORT, FOLD OR DRAG TO A GROUP", cx)
                    .child(div().flex().flex_col().child(head).child(scroll_area("area").h(t.px(240.)).child(list))),
            )
            .child(section("NEW GROUP", cx).child(new))
            .child(section("WHILE DRAGGING", cx).child(drag_card("Free camera and time of day", "2").face(cx).self_start()))
            .child(
                section("PICKER", cx)
                    .child(
                        columns("picker", ColumnGrid::new(&[16., 0., 44., 84., 142.]).spacing(10., 12., 12.), LABELS[..5].iter().copied())
                            .into_any_element(),
                    )
                    .child(group_row("none", "No group", "4")),
            )
    }
}
