use std::{panic::Location, rc::Rc};

use gpui_kit::base::StyledExt;
use gpui_kit::{
    AnyElement, App, Div, ElementId, IntoElement, ParentElement, RenderOnce, SharedString, Styled, Window, div, prelude::*, px,
};

use crate::{
    Radius, Role, Text,
    effects::{Decorate, Surface},
    tokens,
    widgets::{
        Handler, clipped, collapsible,
        forward::{bare, element},
        icon, text,
    },
};

const GLYPH: f32 = 14.;

enum Description {
    Plain(SharedString),
    Rich(AnyElement),
}

/// A note with a two-line title, an optional description and an action.
/// Give repeated notes from the same call site distinct row ids for their title tips.
#[derive(IntoElement)]
pub struct Callout {
    role: Role,
    caller: &'static Location<'static>,
    title: SharedString,
    description: Option<Description>,
    /// The description's most lines, `None` for all of it.
    lines: Option<usize>,
    glyph: Option<&'static str>,
    fold: Option<(ElementId, bool, Handler<bool>)>,
    action: Option<AnyElement>,
    points: Vec<(&'static str, SharedString)>,
    root: Div,
}

#[track_caller]
pub fn callout(role: Role, title: impl Into<SharedString>) -> Callout {
    // GPUI's line clamp preserves trailing blank lines.
    let title = title.into();
    let trimmed = title.trim_end();
    Callout {
        role,
        caller: Location::caller(),
        title: if trimmed.len() == title.len() { title } else { SharedString::new(trimmed) },
        description: None,
        lines: None,
        glyph: None,
        fold: None,
        action: None,
        points: Vec::new(),
        root: div(),
    }
}

impl Callout {
    pub fn description(mut self, description: impl Into<SharedString>) -> Self {
        self.description = Some(Description::Plain(description.into()));
        self
    }

    /// Rich content in place of the plain description, aligned under the title.
    pub fn body(mut self, body: impl IntoElement) -> Self {
        self.description = Some(Description::Rich(body.into_any_element()));
        self
    }

    /// Limits the plain description only; rich content controls its own wrapping.
    pub fn lines(mut self, lines: usize) -> Self {
        self.lines = Some(lines);
        self
    }

    /// An svg before the title: a path in the app's assets, none by default.
    pub fn glyph(mut self, path: &'static str) -> Self {
        self.glyph = Some(path);
        self
    }

    /// What to do about it, at its end: a small button.
    pub fn action(mut self, action: impl IntoElement) -> Self {
        self.action = Some(action.into_any_element());
        self
    }

    /// Icon and text pairs spanning the width below the description and action.
    pub fn points(mut self, points: impl IntoIterator<Item = (&'static str, impl Into<SharedString>)>) -> Self {
        self.points = points.into_iter().map(|(glyph, label)| (glyph, label.into())).collect();
        self
    }

    /// Makes it fold: closed it shows only its title. `on_toggle` gets the state asked for.
    pub fn collapsible(mut self, id: impl Into<ElementId>, open: bool, on_toggle: impl Fn(bool, &mut Window, &mut App) + 'static) -> Self {
        self.fold = Some((id.into(), open, Rc::new(on_toggle)));
        self
    }
}

element!(Callout, root);

impl RenderOnce for Callout {
    fn render(self, _: &mut Window, cx: &mut App) -> impl IntoElement {
        let Self { role, caller, title, description, lines, glyph, fold, action, points, root } = self;
        let (root, style) = bare(root);
        let t = tokens(cx);
        let tone = t.color.tone(role);
        let header = div()
            .flex()
            .items_center()
            .gap(t.u(2.5))
            .min_w_0()
            .when_some(glyph, |header, path| header.child(icon(path, GLYPH, tone.ink).flex_none()))
            .child(
                clipped((ElementId::from(caller), title.clone()), Text::Heading, title.clone())
                    .min_w_0()
                    .whitespace_normal()
                    .line_clamp(2)
                    .text_color(tone.ink),
            );
        let note = description.map(|description| {
            let indent = if glyph.is_some() { px(GLYPH) + t.u(2.5) } else { px(0.) };
            let note = match description {
                Description::Plain(words) => {
                    text(Text::Hint, words, cx).when_some(lines, |note, lines| note.line_clamp(lines).text_ellipsis())
                }
                Description::Rich(body) => div().child(body),
            };
            note.min_w_0().pl(indent).text_color(t.color.text_2)
        });
        let open = fold.as_ref().is_none_or(|(_, open, _)| *open);
        let action = action.filter(|_| open);
        let body = match fold {
            Some((id, open, on_toggle)) => collapsible(header).fold_with(id, title, open, on_toggle).children(note).into_any_element(),
            None => div().flex().flex_col().gap(px(2.)).child(header).children(note).into_any_element(),
        };
        let root = root
            .py(t.u(2.5))
            .px(t.u(3.))
            .rounded(t.radius(Radius::Base))
            .bg(tone.soft)
            .border_1()
            .border_color(tone.edge)
            .decorate(Surface::Callout, cx);
        let row = |row: Div| row.flex().items_center().gap(t.u(2.5)).child(div().flex_1().min_w_0().child(body)).children(action);
        if !open || points.is_empty() {
            return row(root).refine_style(&style);
        }
        let lines = points.into_iter().map(|(path, label)| {
            div()
                .flex()
                .items_start()
                .gap(t.u(2.5))
                .child(icon(path, GLYPH, tone.ink).mt(px(2.)))
                .child(text(Text::Hint, label, cx).flex_1().min_w_0())
        });
        let footer = div()
            .flex()
            .flex_col()
            .w_full()
            .gap(t.u(2.))
            .border_t_1()
            .border_color(t.color.stroke_1)
            .pt(t.u(2.5))
            .text_color(t.color.text_2)
            .children(lines);
        root.flex().flex_col().gap(t.u(2.5)).child(row(div().w_full())).child(footer).refine_style(&style)
    }
}
