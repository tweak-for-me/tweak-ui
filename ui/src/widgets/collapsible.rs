use std::{cell::Cell, rc::Rc};

use gpui_kit::base::StyledExt;
use gpui_kit::{
    AnyElement, App, Div, ElementId, IntoElement, ParentElement, Pixels, RenderOnce, Role as Aria, SharedString, Window, div, prelude::*,
    px,
};

use crate::{
    Text,
    motion::slide,
    tokens,
    widgets::{
        Handler,
        button::glyph,
        control::{Press, control},
        forward::{bare, element},
        icon,
        surface::{Rows, indent},
        text::styled,
    },
};

const GLYPH: f32 = 14.;
/// A header with the chevron first: its start and end padding, and the gap after the chevron.
const SIDE: f32 = 16.;
const AFTER: f32 = 8.;
/// The least heights of a section's header, a sub-header and the fold line of a hidden group.
const SECTION: f32 = 40.;
const SUB: f32 = 34.;
const INLINE: f32 = 36.;
/// A fold's button, which lights its chevron on hover.
const GROUP: &str = "fold";

/// A header with no body of its own, at `level`.
#[derive(Clone, Copy)]
enum Look {
    /// A deeper group's sub-header, on a sunken fill.
    Sub(usize),
    /// The fold line that opens a hidden group of rows: no fill, its text in the meta role.
    Inline(usize),
    Tree {
        level: usize,
        inset: Pixels,
        pitch: Pixels,
    },
    /// A list's section head: no fill, the chevron at its end.
    Section,
}

struct Fold {
    id: ElementId,
    name: SharedString,
    open: bool,
    on_toggle: Handler<bool>,
}

/// A header over a body. With `fold` the whole header is a button with a chevron at its end that opens and closes the
/// body; without it the body is always there. The caller keeps whether it is open, as a select's owner does. The body
/// grows and shrinks while the theme's motion allows it, and is no part of the tree once it has shrunk.
#[derive(IntoElement)]
pub struct Collapsible {
    header: AnyElement,
    trailing: Option<AnyElement>,
    fold: Option<Fold>,
    glyphs: Option<(&'static str, &'static str)>,
    look: Option<Look>,
    body: Vec<AnyElement>,
    root: Div,
}

pub fn collapsible(header: impl IntoElement) -> Collapsible {
    Collapsible { header: header.into_any_element(), trailing: None, fold: None, glyphs: None, look: None, body: Vec::new(), root: div() }
}

impl Collapsible {
    /// Makes the header a button named `name`, which sends the state it asks for.
    pub fn fold(
        self,
        id: impl Into<ElementId>,
        name: impl Into<SharedString>,
        open: bool,
        on_toggle: impl Fn(bool, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.fold_with(id, name, open, Rc::new(on_toggle))
    }

    /// `fold` for a callback already boxed.
    pub(crate) fn fold_with(
        mut self,
        id: impl Into<ElementId>,
        name: impl Into<SharedString>,
        open: bool,
        on_toggle: Handler<bool>,
    ) -> Self {
        self.fold = Some(Fold { id: id.into(), name: name.into(), open, on_toggle });
        self
    }

    /// Controls at the header's end, beside it and not in it: a press on them is theirs, and never folds the body.
    pub fn trailing(mut self, controls: impl IntoElement) -> Self {
        self.trailing = Some(controls.into_any_element());
        self
    }

    /// The svgs of the chevron closed and open, paths in the app's assets, over the stock down and up.
    pub fn glyphs(mut self, closed: &'static str, open: &'static str) -> Self {
        self.glyphs = Some((closed, open));
        self
    }

    /// A sub-header of a group `level` deep: the chevron first, a sunken fill, the start in by `indent(level)`. The
    /// header holds the name, a count and an aside at its end. Without a fold it is no button and keeps the chevron's room.
    pub fn level(mut self, level: usize) -> Self {
        self.look = Some(Look::Sub(level));
        self
    }

    /// The fold line that opens a hidden group of rows at `level`: no fill, the header in the meta role.
    pub fn inline(mut self, level: usize) -> Self {
        self.look = Some(Look::Inline(level));
        self
    }

    /// A disclosure among sibling rows, not an ARIA tree. `inset` precedes the guides and `pitch` includes the divider.
    /// The caller supplies the fill. The chevron occupies one indent after the guides.
    pub fn tree(mut self, level: usize, inset: Pixels, pitch: Pixels) -> Self {
        self.look = Some(Look::Tree { level, inset, pitch });
        self
    }

    /// A list's section head, 40 px tall with the chevron at its end; as `level`'s, its padding is the button's, so a
    /// press anywhere on the line folds.
    pub fn section(mut self) -> Self {
        self.look = Some(Look::Section);
        self
    }
}

impl ParentElement for Collapsible {
    fn extend(&mut self, elements: impl IntoIterator<Item = AnyElement>) {
        self.body.extend(elements);
    }
}

element!(Collapsible, root);

impl RenderOnce for Collapsible {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let Self { header, trailing, fold, glyphs, look, body, root } = self;
        let (root, style) = bare(root);
        let t = tokens(cx);
        let gap = t.u(2.);
        let column = root.flex().flex_col();
        let body = (!body.is_empty()).then(|| div().flex().flex_col().gap(gap).pt(gap).children(body));
        // The header and its controls in a row; the controls are no part of what folds.
        let beside = |head: AnyElement, trailing: Option<AnyElement>| match trailing {
            Some(trailing) => {
                let tree = matches!(look, Some(Look::Tree { .. }));
                let main = div().flex_1().min_w_0().when(tree, |main| main.self_stretch().flex().flex_col());
                div()
                    .flex()
                    .items_center()
                    .gap(gap)
                    .when(tree, |row| row.flex_1())
                    .child(main.child(head))
                    .child(trailing)
                    .into_any_element()
            }
            None => head,
        };
        if fold.is_none() && look.is_none() {
            return column.child(beside(header, trailing)).children(body).refine_style(&style);
        }
        let ink = t.color.text_3;
        let header = div().min_w_0().flex_1().child(header);
        let (closed, shown) = glyphs.unwrap_or(match look {
            None => (glyph::CHEVRON_DOWN, glyph::CHEVRON_UP),
            Some(_) => (glyph::CHEVRON_RIGHT, glyph::CHEVRON_DOWN),
        });
        let lit = t.color.text_1;
        let chevron = fold.as_ref().map(|fold| {
            let glyph = icon(if fold.open { shown } else { closed }, GLYPH, ink);
            glyph.group_hover(GROUP, move |style| style.text_color(lit)).into_any_element()
        });
        let row = div().flex().items_center().w_full();
        let (row, column) = match look {
            None => (row.justify_between().gap(gap).child(header).children(chevron), column),
            // The height is the root's, a list's divider in it; the button fills what is left.
            Some(Look::Section) => (row.flex_1().gap(gap).px(px(SIDE)).child(header).children(chevron), column.min_h(px(SECTION))),
            Some(Look::Tree { level, inset, pitch }) => {
                let slot = div().flex().flex_none().w(indent(1, cx)).justify_center().children(chevron);
                let row = row.flex_1().pl(inset).pr(px(SIDE)).children(Rows::guides(level, cx)).child(slot).child(header.ml(t.u(1.)));
                (row, column.min_h(pitch))
            }
            Some(Look::Sub(level) | Look::Inline(level)) => {
                let sub = matches!(look, Some(Look::Sub(_)));
                let header = if sub { header } else { styled(header, Text::Meta, t).text_color(ink) };
                // Without a fold (a filter on) the chevron's room stays, so the name does not move.
                let chevron = chevron.unwrap_or_else(|| div().w(px(GLYPH)).flex_none().into_any_element());
                let row = row.min_h(px(if sub { SUB } else { INLINE })).gap(px(AFTER)).pl(px(SIDE) + indent(level, cx)).pr(px(SIDE));
                // The fill is the root's: a list rounds the root at its ends.
                (row.child(chevron).child(header), column.when(sub, |column| column.bg(t.color.sunken)))
            }
        };
        let Some(Fold { id, name, open, on_toggle }) = fold else {
            return column.child(beside(row.into_any_element(), trailing)).children(body).refine_style(&style);
        };
        let row = row.id(id.clone()).group(GROUP).cursor_pointer();
        let head = control(row, Aria::Button, name, cx).aria_expanded(open).on_press(move |_, window, cx| on_toggle(!open, window, cx));
        let head = beside(head.into_any_element(), trailing);
        let body = body.and_then(|body| {
            let progress = slide((id.clone(), "reveal"), open, window, cx);
            if !open && progress == 0. {
                return None;
            }
            // gpui-base's `MotionReveal` sizes itself only after its own first prepaint: a body that starts to close
            // would be zero tall for a frame. The height of the last frame is kept here instead; a body at rest is
            // unclipped, whatever overhangs it shows.
            let seen = window.use_keyed_state((id, "height"), cx, |_, _| Cell::<Pixels>::new(px(0.)));
            let moving = !open || progress < 1.;
            let remember = seen.clone();
            Some(
                div()
                    .on_children_prepainted(move |bounds, _, cx| remember.read(cx).set(bounds[0].size.height))
                    .when(moving, |clip| clip.h(seen.read(cx).get() * progress).overflow_hidden())
                    .child(body.flex_none()),
            )
        });
        column.child(head).children(body).refine_style(&style)
    }
}

#[cfg(test)]
mod tests {
    use std::{cell::Cell, rc::Rc, time::Duration};

    use gpui_kit::{Context, Render, TestAppContext, base::ElementExt};
    use tweak_theme::{Knobs, Motion};

    use super::*;
    use crate::testing::{app, draw, set_knobs, window_of};
    use crate::widgets::surface::indent;

    /// A folding header over a 40 px body, and the height the pair is drawn at.
    struct Fold {
        open: bool,
        height: Rc<Cell<f32>>,
    }

    impl Render for Fold {
        fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
            let height = self.height.clone();
            div().on_children_prepainted(move |bounds, _, _| height.set(bounds[0].size.height.into())).child(
                collapsible(div().h(px(20.)).child("Header")).fold("fold", "Details", self.open, |_, _, _| {}).child(div().h(px(40.))),
            )
        }
    }

    /// The heights closed, a third of the way into opening, open, as it starts to close, and closed again, at the level
    /// `motion`.
    fn heights(motion: Motion) -> [f32; 5] {
        let mut cx: TestAppContext = app();
        cx.update(|cx| set_knobs(cx, Knobs { motion, ..Knobs::default() }));
        let height = Rc::new(Cell::new(0.));
        let window = window_of(&mut cx, {
            let height = height.clone();
            move |_| Fold { open: false, height }
        });
        let view = window.downcast::<Fold>().unwrap();
        let mut at = |open: Option<bool>, elapsed: Duration, frames: usize| {
            if let Some(open) = open {
                view.update(&mut cx, |view, _, cx| {
                    view.open = open;
                    cx.notify();
                })
                .unwrap();
            }
            cx.executor().advance_clock(elapsed);
            (0..frames).for_each(|_| draw(&mut cx, window));
            height.get()
        };
        let closed = at(None, Duration::ZERO, 3);
        let opening = at(Some(true), Duration::from_millis(60), 3);
        let open = at(None, Duration::from_secs(1), 3);
        let closing = at(Some(false), Duration::ZERO, 1);
        let closed_again = at(None, Duration::from_secs(1), 3);
        [closed, opening, open, closing, closed_again]
    }

    #[test]
    fn a_body_grows_and_shrinks_with_full_motion_and_snaps_with_none() {
        let [closed, opening, open, closing, closed_again] = heights(Motion::Full);
        assert!(closed_again == closed && open > closed, "{closed} {open} {closed_again}");
        assert!(opening > closed && opening < open, "{closed} {opening} {open}");
        assert_eq!(closing, open, "a body that starts to close is not smaller for it, not even for its first frame");
        let [closed, opening, open, ..] = heights(Motion::None);
        assert!(opening == open && open > closed, "{closed} {opening} {open}");
    }

    /// A folding header 300 px wide, its control 20 px at the end, and what each did.
    struct Trailing {
        folds: Rc<Cell<usize>>,
        marks: Rc<Cell<usize>>,
    }

    impl Render for Trailing {
        fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
            let (folds, marks) = (self.folds.clone(), self.marks.clone());
            div().w(px(300.)).child(
                collapsible(div().h(px(30.)).child("Header"))
                    .fold("fold", "Details", false, move |_, _, _| folds.set(folds.get() + 1))
                    .trailing(div().id("mark").w(px(20.)).h(px(30.)).on_click(move |_, _, _| marks.set(marks.get() + 1)))
                    .child(div().h(px(40.))),
            )
        }
    }

    #[test]
    fn a_control_at_the_headers_end_is_pressed_alone_and_the_header_folds() {
        let mut cx: TestAppContext = app();
        let (folds, marks) = (Rc::new(Cell::new(0)), Rc::new(Cell::new(0)));
        let window = window_of(&mut cx, {
            let (folds, marks) = (folds.clone(), marks.clone());
            move |_| Trailing { folds, marks }
        });
        draw(&mut cx, window);
        crate::testing::click(&mut cx, window, 290., 15.);
        assert_eq!((folds.get(), marks.get()), (0, 1), "the control is the control's");
        crate::testing::click(&mut cx, window, 20., 15.);
        assert_eq!((folds.get(), marks.get()), (1, 1), "the rest of the header folds");
    }

    /// A closed fold in a 300 px box, its header 20 px tall: the fold's height and where its header starts.
    struct Looked {
        look: fn(Collapsible) -> Collapsible,
        seen: Rc<Cell<(f32, f32)>>,
    }

    impl Render for Looked {
        fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
            let (height, start) = (self.seen.clone(), self.seen.clone());
            let header = div().h(px(20.)).on_prepaint(move |bounds, _, _| start.set((start.get().0, bounds.origin.x.into())));
            let fold = (self.look)(collapsible(header).fold("fold", "Group", false, |_, _, _| {}));
            div()
                .w(px(300.))
                .on_children_prepainted(move |bounds, _, _| height.set((bounds[0].size.height.into(), height.get().1)))
                .child(fold)
        }
    }

    /// The height of a fold in `look` and the x its header starts at, with `indent(level)` the window's.
    fn looked(look: fn(Collapsible) -> Collapsible) -> (f32, f32) {
        looked_with(look, Knobs::default())
    }

    fn looked_with(look: fn(Collapsible) -> Collapsible, knobs: Knobs) -> (f32, f32) {
        let mut cx: TestAppContext = app();
        cx.update(|cx| set_knobs(cx, knobs));
        let seen = Rc::new(Cell::new((0., 0.)));
        let window = window_of(&mut cx, {
            let seen = seen.clone();
            move |_| Looked { look, seen }
        });
        cx.simulate_window_scale_factor_change(window, 1.);
        draw(&mut cx, window);
        draw(&mut cx, window);
        seen.get()
    }

    #[test]
    fn a_sub_header_is_34_px_tall_and_a_fold_line_36_with_the_chevron_before_the_header() {
        let unit = |level| {
            let cx = app();
            cx.update(|cx| f32::from(indent(level, cx)))
        };
        // The start padding 16, the chevron 14, the gap 8, and the level's units.
        assert_eq!(looked(|c| c.level(1)), (34., 16. + 14. + 8. + unit(1)));
        assert_eq!(looked(|c| c.level(2)), (34., 16. + 14. + 8. + unit(2)));
        assert_eq!(looked(|c| c.inline(1)), (36., 16. + 14. + 8. + unit(1)));
        assert_eq!(looked(|c| c), (20., 0.), "the stock fold keeps its chevron at the end");
        assert_eq!(looked(Collapsible::section), (40., 16.), "a section's chevron is at its end too");
        assert_eq!(looked(|c| c.section().border_t_1()).0, 40., "a list's divider is in a section's height");
    }

    #[test]
    fn a_tree_header_uses_the_row_pitch_and_one_indent_for_its_chevron() {
        use tweak_theme::Density;

        for density in [Density::Compact, Density::Comfortable, Density::Spacious] {
            let knobs = Knobs { density, ..Knobs::default() };
            let left = 10. + 16. * density.unit();
            assert_eq!(looked_with(|c| c.tree(2, px(10.), px(31.)).border_t_1(), knobs.clone()), (31., left));
            assert_eq!(looked_with(|c| c.tree(2, px(10.), px(40.)).trailing(div().size(px(16.))), knobs), (40., left));
        }
    }

    /// A section head 300 px wide, and how often it folded.
    struct Section(Rc<Cell<usize>>);

    impl Render for Section {
        fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
            let folds = self.0.clone();
            div().w(px(300.)).child(collapsible("Player").section().fold("fold", "Player", true, move |_, _, _| folds.set(folds.get() + 1)))
        }
    }

    #[test]
    fn a_press_on_a_sections_padding_folds_it() {
        let mut cx: TestAppContext = app();
        let folds = Rc::new(Cell::new(0));
        let window = window_of(&mut cx, {
            let folds = folds.clone();
            move |_| Section(folds)
        });
        draw(&mut cx, window);
        crate::testing::click(&mut cx, window, 4., 3.);
        crate::testing::click(&mut cx, window, 296., 37.);
        assert_eq!(folds.get(), 2);
    }
}
