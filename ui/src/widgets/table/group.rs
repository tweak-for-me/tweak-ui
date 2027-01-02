use std::rc::Rc;

use gpui_kit::{
    AnyElement, App, Div, ElementId, IntoElement, RenderOnce, Role as Aria, SharedString, Stateful, Window, base::StyledExt, div,
    prelude::*,
};

use crate::{
    Role, Text, tokens,
    widgets::{
        DropTarget, Handler, Press,
        button::glyph,
        clipped, control,
        forward::{bare, element},
        icon, text,
    },
};

type Target = Box<dyn FnOnce(Stateful<Div>, &App) -> Stateful<Div>>;

/// A disclosure in the same `Rows::uniform` run as the rows it heads. Its owner keeps the fold.
#[derive(IntoElement)]
pub struct GroupRow {
    title: SharedString,
    count: SharedString,
    lead: Option<AnyElement>,
    editor: Option<AnyElement>,
    trailing: Vec<AnyElement>,
    folded: bool,
    toggle: Option<Handler<bool>>,
    targets: Vec<Target>,
    root: Stateful<Div>,
}

pub fn group_row(id: impl Into<ElementId>, title: impl Into<SharedString>, count: impl Into<SharedString>) -> GroupRow {
    GroupRow {
        title: title.into(),
        count: count.into(),
        lead: None,
        editor: None,
        trailing: Vec::new(),
        folded: false,
        toggle: None,
        targets: Vec::new(),
        root: div().id(id),
    }
}

impl GroupRow {
    /// An 18 px picture or a 14 px glyph before the name.
    pub fn lead(mut self, lead: impl IntoElement) -> Self {
        self.lead = Some(lead.into_any_element());
        self
    }

    /// In place of the name and count, outside the fold button.
    pub fn editor(mut self, editor: impl IntoElement) -> Self {
        self.editor = Some(editor.into_any_element());
        self
    }

    pub fn trailing(mut self, action: impl IntoElement) -> Self {
        self.trailing.push(action.into_any_element());
        self
    }

    pub fn folded(mut self, folded: bool) -> Self {
        self.folded = folded;
        self
    }

    /// Reports the requested folded state. A trailing control takes its own press.
    pub fn on_toggle(mut self, toggle: impl Fn(bool, &mut Window, &mut App) + 'static) -> Self {
        self.toggle = Some(Rc::new(toggle));
        self
    }

    /// Highlight for a drag of `T` only. The caller takes it with `on_drop::<T>`.
    pub fn accepts<T: 'static>(mut self, glyph: Option<&'static str>, hint: impl Into<SharedString>) -> Self {
        let hint = hint.into();
        self.targets.push(Box::new(move |row, cx| DropTarget::row::<T>(row, glyph, hint, cx)));
        self
    }
}

element!(GroupRow, root, stateful);

impl RenderOnce for GroupRow {
    fn render(self, _: &mut Window, cx: &mut App) -> impl IntoElement {
        let Self { title, count, lead, editor, trailing, folded, toggle, targets, root } = self;
        let (root, style) = bare(root);
        let t = tokens(cx);
        let c = t.color;
        let path = if folded { glyph::CHEVRON_RIGHT } else { glyph::CHEVRON_DOWN };
        let arrow = div().w(t.px(16.)).flex_none().child(icon(path, 14., c.text_3));
        let ink = if lead.is_none() { c.text_2 } else { c.text_1 };
        let label = div().min_w_0().flex().items_center().gap(t.u(2.)).children(lead);
        let mut head = div().id("fold").flex().items_center().gap(t.px(12.)).pl(t.px(10.)).h_full().child(arrow);
        let mut row = root
            .role(Aria::Row)
            .aria_label(title.clone())
            .flex()
            .items_center()
            .gap(t.px(12.))
            .pr(t.px(4.))
            .h(t.px(36.))
            .bg(c.tone(Role::Neutral).soft);
        let edit = match editor {
            Some(editor) => Some(label.flex_1().child(editor)),
            None => {
                let label = label
                    .child(clipped("name", Text::Name, title.clone()).min_w_0().text_color(ink))
                    .child(text(Text::Field, count, cx).flex_none().text_color(c.text_3));
                head = head.flex_1().min_w_0().child(label);
                None
            }
        };
        let head = head.when_some(toggle, |head, toggle| {
            control(head, Aria::Button, title, cx)
                .aria_expanded(!folded)
                .cursor_pointer()
                .hover(move |s| s.bg(c.hover))
                .on_press(move |_, window, cx| toggle(!folded, window, cx))
        });
        row = row.child(head).children(edit);
        for target in targets {
            row = target(row, cx);
        }
        row.children(trailing).refine_style(&style)
    }
}
