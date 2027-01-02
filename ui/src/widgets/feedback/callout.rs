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

/// A note with a two-line title, an optional description, what stands under it and what to do about it. With no title its
/// description takes the title's line.
/// Give repeated notes from the same call site distinct row ids for their title tips.
#[derive(IntoElement)]
pub struct Callout {
    role: Role,
    caller: &'static Location<'static>,
    title: SharedString,
    description: Option<SharedString>,
    body: Option<AnyElement>,
    /// The description's most lines, `None` for all of it.
    lines: Option<usize>,
    glyph: Option<&'static str>,
    fold: Option<(ElementId, bool, Handler<bool>)>,
    action: Option<AnyElement>,
    actions: Vec<AnyElement>,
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
        body: None,
        lines: None,
        glyph: None,
        fold: None,
        action: None,
        actions: Vec::new(),
        points: Vec::new(),
        root: div(),
    }
}

impl Callout {
    pub fn description(mut self, description: impl Into<SharedString>) -> Self {
        self.description = Some(description.into());
        self
    }

    /// Rich content under the plain description or in place of it, aligned with the title: a field, a text with links.
    pub fn body(mut self, body: impl IntoElement) -> Self {
        self.body = Some(body.into_any_element());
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

    /// The next steps in a line under the text and the body, the main one first: small buttons. A lone one may stand at its
    /// end (`action`).
    pub fn actions(mut self, actions: impl IntoIterator<Item = impl IntoElement>) -> Self {
        self.actions = actions.into_iter().map(IntoElement::into_any_element).collect();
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
        let Self { role, caller, title, description, body, lines, glyph, fold, action, actions, points, root } = self;
        let (root, style) = bare(root);
        let t = tokens(cx);
        let tone = t.color.tone(role);
        let untitled = title.is_empty();
        let words = |words| text(Text::Hint, words, cx).when_some(lines, |note, lines| note.line_clamp(lines).text_ellipsis());
        let (named, description) = match description {
            Some(alone) if untitled => (words(alone).flex_1().min_w_0().text_color(t.color.text_1).into_any_element(), None),
            description => {
                let named = clipped((ElementId::from(caller), title.clone()), Text::Heading, title.clone());
                (named.whitespace_normal().line_clamp(2).min_w_0().text_color(tone.ink).into_any_element(), description)
            }
        };
        let header = div()
            .flex()
            .items_center()
            .gap(t.u(2.5))
            .min_w_0()
            .when_some(glyph, |header, path| header.child(icon(path, GLYPH, tone.ink).flex_none()))
            .child(named);
        let noted = description.is_some() || body.is_some() || !actions.is_empty();
        let note = noted.then(|| {
            let steps = div().flex().flex_wrap().items_center().gap(t.u(2.));
            div()
                .flex()
                .flex_col()
                .gap(t.u(2.))
                .min_w_0()
                .pl(if glyph.is_some() { t.px(GLYPH) + t.u(2.5) } else { px(0.) })
                .text_color(t.color.text_2)
                .children(description.map(words))
                .children(body)
                .when(!actions.is_empty(), |note| note.child(steps.mt(t.u(1.)).children(actions)))
        });
        let open = fold.as_ref().is_none_or(|(_, open, _)| *open);
        let action = action.filter(|_| open);
        let body = match fold {
            Some((id, open, on_toggle)) => collapsible(header).fold_with(id, title, open, on_toggle).children(note).into_any_element(),
            None => div().flex().flex_col().gap(t.px(2.)).child(header).children(note).into_any_element(),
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
                .child(icon(path, GLYPH, tone.ink).mt(t.px(2.)))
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

#[cfg(test)]
mod tests {
    use std::{cell::Cell, rc::Rc};

    use super::*;
    use crate::{
        testing::{press, sample},
        widgets::{Press, Size, Variant, button},
    };

    #[test]
    fn a_description_with_no_title_takes_the_titles_line() {
        let height = |title: &'static str| {
            let (_, _, seen) = sample(300., move |_, _| callout(Role::Info, title).description("Words").into_any_element());
            seen.get().size.height
        };
        assert!(height("") < height("Title"), "{:?} against {:?}", height(""), height("Title"));
    }

    #[test]
    fn an_untitled_description_wraps_beside_its_glyph() {
        let height = |width| {
            let (_, _, seen) = sample(width, |_, _| {
                callout(Role::Info, "").glyph("icons/info.svg").description("One more line of text that needs room").into_any_element()
            });
            seen.get().size.height
        };
        assert!(height(160.) > height(480.));
    }

    #[test]
    fn its_actions_are_stops_in_their_order() {
        let pressed = Rc::new(Cell::new((0, 0)));
        let (mut cx, window, _) = sample(300., {
            let pressed = pressed.clone();
            move |_, cx| {
                let step = |name: &'static str, add: (i32, i32)| {
                    let pressed = pressed.clone();
                    button(name, name, Variant::Solid, Role::Accent, Size::Sm, cx).on_press(move |_, _, _| {
                        let (first, second) = pressed.get();
                        pressed.set((first + add.0, second + add.1));
                    })
                };
                let steps = [step("Use it", (1, 0)), step("Not now", (0, 1))];
                callout(Role::Accent, "Installed").description("Words").actions(steps).into_any_element()
            }
        });
        press(&mut cx, window, "tab enter");
        assert_eq!(pressed.get(), (1, 0));
        press(&mut cx, window, "tab enter");
        assert_eq!(pressed.get(), (1, 1));
    }
}
