use gpui_kit::{
    AnyView, App, AppContext, Context, Entity, Focusable as _, IntoElement, Render, Window, base::Align, component::input::InputState, div,
    prelude::*, px,
};
use tweak_ui::{
    Text, tokens,
    widgets::{Dropdown, MenuEvent, MultiSelection, Press, frame, hint, icon, icon_button, input, select},
};

use crate::{
    icons,
    stories::{page, row, section, setter, view},
};

const OPTIONS: [&str; 4] = ["Flat", "Subtle", "Glass", "Outline"];
const FOLDERS: [&str; 3] = ["C:\\Projects", "D:\\Archive", "E:\\Shared drive"];

/// Which select: as wide as its trigger, a wide list from its start, a wide list to its end.
const SELECTS: usize = 3;

const ACTIONS: [&str; 3] = ["Copy", "Move", "Open with"];
const OPENERS: [&str; 3] = ["Editor", "Viewer", "Browser"];
/// Two groups: the file's, then the edit's; Open recent a branch.
const GROUPED: [&str; 5] = ["New file", "Open recent", "Copy", "Paste", "Delete"];
const RECENT: [(&str, &str); 3] = [("notes_v1.4.txt", "2 KB"), ("Draft (2).md", "14 KB"), ("report.csv", "1 MB")];
/// Two groups of files, then the footer's commands.
const FILES: [&str; 5] = ["notes_v1.4", "notes_experimental", "shared_v1.5", "Add file...", "All files"];
const FILE_ACTIONS: [&str; 2] = ["Show", "Remove"];
const LABELS: [&str; 6] = ["Design", "Research", "Backend", "Frontend", "Docs", "Release"];

struct Selects {
    /// Each select's current option, and whether its list is open.
    state: [(usize, bool); SELECTS],
    choices: std::rc::Rc<[gpui_kit::SharedString]>,
    folder: Entity<InputState>,
    folder_open: bool,
    branch_open: bool,
    grouped_open: bool,
    /// The files' select: its current file, whether it is open, the last action pressed.
    files: (usize, bool, Option<(usize, usize)>),
    /// The last pick of the select with a branch: the option, then the item of its branch.
    branch_picked: Option<(usize, Option<usize>)>,
    /// The multiselects: a short one and one over the 2000 options, each with its picks and whether it is open.
    labels: [(MultiSelection, bool); 2],
}

pub fn make(window: &mut Window, cx: &mut App) -> AnyView {
    let choices: std::rc::Rc<[gpui_kit::SharedString]> = (1..=2000).map(|i| format!("Option {i}").into()).collect();
    view(cx, |cx| Selects {
        state: [(0, false); SELECTS],
        choices: choices.clone(),
        folder: cx.new(|cx| InputState::new(window, cx).default_value(FOLDERS[0])),
        folder_open: false,
        branch_open: false,
        grouped_open: false,
        files: (0, false, None),
        branch_picked: None,
        labels: [
            (MultiSelection::new(LABELS.map(Into::into).into(), [0, 2, 3], "No labels"), false),
            (MultiSelection::new(choices, [1, 1500], "No options"), false),
        ],
    })
}

impl Selects {
    fn select(&self, which: usize, width: f32, cx: &mut Context<Self>) -> Dropdown {
        let on_event = setter(cx, move |this: &mut Self, event| match event {
            MenuEvent::Pick(at) => this.state[which] = (at, false),
            MenuEvent::Open(open) => this.state[which].1 = open,
            MenuEvent::PickIn(..) => {}
        });
        let (current, open) = self.state[which];
        let id = ("dropdown", which);
        let face = move |label| select(id, label, cx).w(px(width));
        if which == 0 {
            return Dropdown::windowed(face, "Options", self.choices.clone(), current, px(width), on_event)
                .details(|i, _| (format!("#{i}").into(), Vec::new()))
                .open(open);
        }
        Dropdown::new(face, "Surface", OPTIONS, current, on_event).open(open)
    }

    /// Picks that stay: a press, Enter or Space toggles a row and keeps the list, the focus and the scroll.
    fn multiple(&self, which: usize, cx: &mut Context<Self>) -> Dropdown {
        let on_event = setter(cx, move |this: &mut Self, event| match event {
            MenuEvent::Pick(at) => this.labels[which].0.toggle(at),
            MenuEvent::Open(open) => this.labels[which].1 = open,
            MenuEvent::PickIn(..) => {}
        });
        let (picks, open) = self.labels[which].clone();
        let name = if which == 0 { "Labels" } else { "Options" };
        Dropdown::windowed_multi(("multi", which), name, picks, px(280.), on_event, cx).open(open)
    }

    /// An option that opens a list of its own beside it.
    fn branched(&self, cx: &mut Context<Self>) -> Dropdown {
        let open = self.branch_open;
        let on_event = setter(cx, move |this: &mut Self, event| match event {
            MenuEvent::Pick(at) => (this.branch_picked, this.branch_open) = (Some((at, None)), false),
            MenuEvent::PickIn(at, item) => (this.branch_picked, this.branch_open) = (Some((at, Some(item))), false),
            MenuEvent::Open(open) => this.branch_open = open,
        });
        let current = self.branch_picked.map_or(usize::MAX, |(at, _)| at);
        let picked = self.branch_picked.and_then(|(_, item)| item);
        Dropdown::new(move |label| select("branch", label, cx).w(px(160.)), "Action", ACTIONS, current, on_event)
            .branch(2, OPENERS, picked)
            .commands()
            .open(open)
    }

    /// A menu in groups, a head over each, words at a row's end.
    fn grouped(&self, cx: &mut Context<Self>) -> Dropdown {
        let t = tokens(cx);
        let on_event = setter(cx, |this: &mut Self, event| match event {
            MenuEvent::Open(open) => this.grouped_open = open,
            MenuEvent::Pick(_) | MenuEvent::PickIn(..) => this.grouped_open = false,
        });
        let trigger = icon_button("grouped", "More", icon(icons::MORE, 16., t.color.text_2), 30., cx);
        Dropdown::new(move |_| trigger, "More", GROUPED, usize::MAX, on_event)
            .group(0, "File", None)
            .icon(0, "icons/plus.svg")
            .icon(1, "icons/folder-open.svg")
            .icon(2, "icons/copy.svg")
            .icon(3, "icons/inbox.svg")
            .icon(4, "icons/delete.svg")
            .meta(1, "3 files")
            .branch_metas(1, RECENT.map(|(name, size)| (name.into(), Some(size.into()))), None)
            .group(2, "Edit", Some("Ctrl".into()))
            .meta(3, "Ctrl V")
            .commands()
            .width(px(300.))
            .open(self.grouped_open)
    }

    /// Files in groups, each of the first with its own actions, and commands at the list's end.
    fn files(&self, cx: &mut Context<Self>) -> Dropdown {
        let on_event = setter(cx, |this: &mut Self, event| match event {
            MenuEvent::Pick(at) if at < 3 => this.files = (at, false, None),
            MenuEvent::Pick(_) | MenuEvent::PickIn(..) => this.files.1 = false,
            MenuEvent::Open(open) => this.files.1 = open,
        });
        let on_act = setter(cx, |this: &mut Self, (file, action)| this.files = (this.files.0, false, Some((file, action))));
        let actions = || [("icons/eye.svg", FILE_ACTIONS[0].into()), (icons::CLOSE, FILE_ACTIONS[1].into())];
        let (current, open, _) = self.files;
        Dropdown::new(move |label| select("files", label, cx).w(px(200.)), "File", FILES, current, on_event)
            .group(0, "Yours", None)
            .meta(0, "41 · 2 Dec")
            .meta(1, "63 · 28 Nov")
            .actions(0, actions())
            .actions(1, actions())
            .group(2, "From a folder", Some("3 files".into()))
            .meta(2, "44")
            .footer(3)
            .icon(3, "icons/plus.svg")
            .icon(4, "icons/folder.svg")
            .meta(4, "Settings")
            .on_act(move |file, action, window, cx| on_act((file, action), window, cx))
            .width(px(320.))
            .open(open)
    }

    /// A field with a chevron: typing is the field's, the chevron and Down open the list of folders.
    fn editable(&self, cx: &mut Context<Self>) -> Dropdown {
        let (t, this) = (tokens(cx), cx.weak_entity());
        let (open, field) = (self.folder_open, self.folder.focus_handle(cx));
        let on_event = move |event, window: &mut Window, cx: &mut App| {
            this.update(cx, |this, cx| {
                match event {
                    MenuEvent::Pick(at) => {
                        this.folder.update(cx, |state, cx| state.set_value(FOLDERS[at], window, cx));
                        this.folder_open = false;
                    }
                    MenuEvent::Open(open) => this.folder_open = open,
                    MenuEvent::PickIn(..) => {}
                }
                cx.notify();
            })
            .ok();
        };
        let toggle = setter(cx, move |this: &mut Self, ()| this.folder_open = !open);
        let face = frame(cx)
            .id("folder")
            .w(px(320.))
            .h(px(30.))
            .flex()
            .items_center()
            .pl(t.u(2.5))
            .child(div().flex_1().min_w_0().child(input(&self.folder, Text::Field, cx)))
            .child(
                icon_button("folder-choices", "Choose a folder", icon(icons::CHEVRON_DOWN, 11., t.color.text_3), 28., cx)
                    .on_press(move |_, window, cx| toggle((), window, cx)),
            );
        Dropdown::new(move |_| face, "Folder", FOLDERS, usize::MAX, on_event).editable(&field).open(open)
    }
}

impl Render for Selects {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let locked = Dropdown::new(|label| select("locked", label, cx).w(px(240.)), "Surface", OPTIONS, 2, |_, _, _| {}).disabled(true);
        page(cx)
            .child(section("A MENU IN GROUPS", cx).child(self.grouped(cx)).child(hint(
                "`commands`: rows as captions, values otherwise; `group` a head before an option, `meta` words at its end.",
                cx,
            )))
            .child(section("SELECT", cx).child(self.select(0, 240., cx)))
            .child(
                section("MULTISELECT", cx)
                    .child(row(cx).child(self.multiple(0, cx)).child(self.multiple(1, cx)))
                    .child(hint(
                        "`Dropdown::windowed_multi`: checkbox rows keep the list open; the face shows two chips and +N. The second has 2000 options.",
                        cx,
                    )),
            )
            .child(
                section("DISABLED", cx)
                    .child(locked)
                    .child(hint("Shows its value, takes no input and no tab stop; dimmed as any unavailable control.", cx)),
            )
            .child(
                section("A LIST WIDER THAN ITS TRIGGER", cx)
                    .child(
                        row(cx)
                            .child(self.select(1, 110., cx).width(px(240.)))
                            .child(self.select(2, 110., cx).width(px(240.)).align(Align::End)),
                    )
                    .child(hint("The first list lines up with its trigger's start, the second with its end.", cx)),
            )
            .child(section("OPTIONS WITH ACTIONS", cx).child(self.files(cx)).child(hint(
                match self.files.2 {
                    Some((file, action)) => format!("{} on {}.", FILE_ACTIONS[action], FILES[file]),
                    None => "`actions`: buttons at an option's end, under the pointer or by Tab from it; `footer`: commands.".into(),
                },
                cx,
            )))
            .child(
                section("A BRANCH", cx)
                    .child(self.branched(cx))
                    .child(hint("Hovering Open with, or Right on it, opens its list beside it; Left or Escape closes that list.", cx)),
            )
            .child(
                section("EDITABLE", cx)
                    .child(self.editable(cx))
                    .child(hint("A field in the trigger: a press in it types, and Down or the chevron opens the list of folders.", cx)),
            )
    }
}
