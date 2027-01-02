//! Tiles of one size inside a page that scrolls. Only those in view are made, and the lines a key reaches from them.

use std::ops::Range;

use gpui_kit::{
    AnyElement, App, AvailableSpace, Axis, Bounds, Div, Element, ElementId, GlobalElementId, InspectorElementId, IntoElement, LayoutId,
    Pixels, ScrollHandle, Size, Stateful, Style, Styled, Window, base::StyledExt, component::scroll::ScrollableElement, div, point,
    prelude::*, px, relative, size,
};

use super::{
    control::id_of,
    forward::{bare, element},
    viewport,
};

type Make = Box<dyn FnMut(usize, Size<Pixels>, &mut Window, &mut App) -> AnyElement>;

/// `make` builds tile `i` and it is given its size; its name, focus and press are the caller's.
#[derive(IntoElement)]
pub struct Tiles {
    root: Stateful<Div>,
    lay: Lay,
    gap: Pixels,
    count: usize,
    current: Option<usize>,
    make: Make,
}

#[derive(Clone, Copy, Debug)]
enum Lay {
    Rows(Pixels),
    Grid(Grid),
    Shelf(Size<Pixels>),
}

#[derive(Clone, Copy, Debug)]
struct Grid {
    least: Size<Pixels>,
    /// Under the part that widens in its shape.
    foot: Pixels,
    /// Between lines, where it is not the gap between columns.
    lines: Option<Pixels>,
    lead: bool,
}

/// What a box's width makes of it.
#[derive(Clone, Copy, Debug, PartialEq)]
struct Lines {
    across: usize,
    tile: Size<Pixels>,
    gap: Pixels,
    line_gap: Pixels,
    count: usize,
    /// The first tile takes two columns.
    lead: bool,
}

impl Tiles {
    /// One to a line, each as wide as the box.
    pub fn rows<E: Styled + IntoElement + 'static>(
        id: impl Into<ElementId>,
        height: Pixels,
        gap: Pixels,
        count: usize,
        make: impl FnMut(usize, &mut Window, &mut App) -> E + 'static,
    ) -> Self {
        Self::new(id, Lay::Rows(height), gap, count, make)
    }

    /// As many of `least` to a line as fit, all widened in their shape, by whole device pixels, until the line is full.
    pub fn grid<E: Styled + IntoElement + 'static>(
        id: impl Into<ElementId>,
        least: Size<Pixels>,
        gap: Pixels,
        count: usize,
        make: impl FnMut(usize, &mut Window, &mut App) -> E + 'static,
    ) -> Self {
        Self::new(id, Lay::Grid(Grid { least, foot: px(0.), lines: None, lead: false }), gap, count, make)
    }

    /// One line that scrolls aside; a plain wheel over it still scrolls the page.
    pub fn shelf<E: Styled + IntoElement + 'static>(
        id: impl Into<ElementId>,
        tile: Size<Pixels>,
        gap: Pixels,
        count: usize,
        make: impl FnMut(usize, &mut Window, &mut App) -> E + 'static,
    ) -> Self {
        Self::new(id, Lay::Shelf(tile), gap, count, make)
    }

    fn new<E: Styled + IntoElement + 'static>(
        id: impl Into<ElementId>,
        lay: Lay,
        gap: Pixels,
        count: usize,
        mut make: impl FnMut(usize, &mut Window, &mut App) -> E + 'static,
    ) -> Self {
        let make: Make =
            Box::new(move |i, tile, window, cx| make(i, window, cx).flex_none().w(tile.width).h(tile.height).into_any_element());
        Self { root: div().id(id), lay, gap, count, current: None, make }
    }

    /// A grid's tiles are `foot` taller than `least` says at any width: the words under a picture
    /// (`PictureTile::foot`).
    pub fn foot(self, foot: Pixels) -> Self {
        self.grid_of(|grid| grid.foot = foot)
    }

    /// `gap` between a grid's lines, where it is not the one between its columns.
    pub fn line_gap(self, gap: Pixels) -> Self {
        self.grid_of(|grid| grid.lines = Some(gap))
    }

    /// A grid's first tile takes two columns, where there are two: a `PictureTile::lead` beside the rest.
    pub fn lead(self) -> Self {
        self.grid_of(|grid| grid.lead = true)
    }

    fn grid_of(mut self, set: impl FnOnce(&mut Grid)) -> Self {
        if let Lay::Grid(grid) = &mut self.lay {
            set(grid);
        }
        self
    }

    /// The tile the focus is on or goes to next: made wherever the page is scrolled to.
    pub fn current(mut self, at: Option<usize>) -> Self {
        self.current = at;
        self
    }
}

element!(Tiles, root, stateful);

impl RenderOnce for Tiles {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let Self { root, lay, gap, count, current, mut make } = self;
        let (mut root, style) = bare(root);
        let id = id_of(&mut root);
        let root = root.flex_none().relative();
        let root = match lay {
            _ if count == 0 => root,
            Lay::Shelf(tile) => {
                let scroll = window.use_keyed_state((id, "scroll"), cx, |_, _| ScrollHandle::new()).read(cx).clone();
                let lines = Lines { across: 1, tile, gap, line_gap: gap, count, lead: false };
                let run = lines.run(Axis::Horizontal, tile.width, current, move |i, window, cx| div().child(make(i, tile, window, cx)));
                let line = div().id("line").size_full().overflow_x_scroll().restrict_scroll_to_axis().track_scroll(&scroll).child(run);
                root.h(tile.height).child(line).horizontal_scrollbar(&scroll)
            }
            lay => root.child(Filled { lay, gap, count, run: Some((current, make)) }),
        };
        root.refine_style(&style)
    }
}

impl Lay {
    /// `scale`: device pixels in one of ours.
    fn lines(self, width: Pixels, gap: Pixels, count: usize, scale: f32) -> Lines {
        let whole = |length: Pixels| (length * scale + px(0.01)).floor() / scale;
        match self {
            Self::Rows(height) => Lines { across: 1, tile: size(width, height), gap, line_gap: gap, count, lead: false },
            Self::Shelf(tile) => Lines { across: 1, tile, gap, line_gap: gap, count, lead: false },
            Self::Grid(Grid { least, foot, lines, lead }) => {
                let across = ((width + gap) / (least.width + gap)).floor().max(1.);
                let gap = whole(gap);
                let wide = whole((width - gap * (across - 1.)) / across);
                let tile = size(wide, whole(least.height * (wide / least.width) + foot));
                let across = across as usize;
                Lines { across, tile, gap, line_gap: whole(lines.unwrap_or(gap)), count, lead: lead && across > 1 }
            }
        }
    }
}

impl Lines {
    /// The column and line of tile `i`, by the cells before it.
    fn cell(&self, i: usize) -> usize {
        if self.lead && i > 0 { i + 1 } else { i }
    }

    /// The tiles of line `line`.
    fn on(&self, line: usize) -> Range<usize> {
        let first = |line: usize| if self.lead && line > 0 { line * self.across - 1 } else { line * self.across };
        first(line).min(self.count)..first(line + 1).min(self.count)
    }

    fn of(&self, i: usize) -> Size<Pixels> {
        let Size { width, height } = self.tile;
        if self.lead && i == 0 { size(width * 2. + self.gap, height) } else { self.tile }
    }

    fn lines(&self) -> usize {
        self.cell(self.count).div_ceil(self.across)
    }

    fn height(&self) -> Pixels {
        self.edge(self.lines(), self.tile.height)
    }

    /// Where line `i` of tiles `long` along it starts; the last has no gap after it.
    fn edge(&self, i: usize, long: Pixels) -> Pixels {
        let gaps = if i == self.lines() { i.saturating_sub(1) } else { i };
        long * i as f32 + self.line_gap * gaps as f32
    }

    /// The part down the box to show for `wanted` to be in `view`: its line, or from a line's top where that is how far the
    /// page goes down, so it scrolls by whole lines.
    fn reveal(&self, wanted: Pixels, view: Range<Pixels>) -> Range<Pixels> {
        let pitch = self.tile.height + self.line_gap;
        let line = (wanted / pitch).floor().clamp(0., self.lines() as f32 - 1.);
        let (top, tall) = (pitch * line, view.end - view.start);
        let bottom = top + self.tile.height;
        if bottom <= view.end {
            return top..bottom;
        }
        let first = pitch * ((bottom - tall) / pitch).ceil().clamp(0., line);
        first..first + tall
    }

    fn run(
        self,
        axis: Axis,
        long: Pixels,
        current: Option<usize>,
        mut line: impl FnMut(usize, &mut Window, &mut App) -> Div + 'static,
    ) -> AnyElement {
        let current = current.map(|at| self.cell(at.min(self.count - 1)) / self.across);
        let offset = move |i| self.edge(i, long);
        viewport::run(
            "tiles".into(),
            axis,
            self.lines(),
            current,
            offset,
            |i, _| i.into(),
            move |_, _, _| move |_, i, window: &mut Window, cx: &mut App| line(i, window, cx),
        )
    }
}

/// Lines under one another, as high as the width they are given makes them.
struct Filled {
    lay: Lay,
    gap: Pixels,
    count: usize,
    run: Option<(Option<usize>, Make)>,
}

impl Element for Filled {
    type RequestLayoutState = ();
    type PrepaintState = AnyElement;

    fn id(&self) -> Option<ElementId> {
        None
    }

    fn source_location(&self) -> Option<&'static std::panic::Location<'static>> {
        None
    }

    fn request_layout(
        &mut self,
        _: Option<&GlobalElementId>,
        _: Option<&InspectorElementId>,
        window: &mut Window,
        _: &mut App,
    ) -> (LayoutId, ()) {
        let (lay, gap, count) = (self.lay, self.gap, self.count);
        let mut style = Style::default();
        style.size.width = relative(1.).into();
        let layout = window.request_measured_layout(style, move |known, space, window, _| {
            let given = match space.width {
                AvailableSpace::Definite(width) => width,
                _ => px(0.),
            };
            let width = known.width.unwrap_or(given);
            size(width, lay.lines(width, gap, count, window.scale_factor()).height())
        });
        (layout, ())
    }

    fn prepaint(
        &mut self,
        _: Option<&GlobalElementId>,
        _: Option<&InspectorElementId>,
        bounds: Bounds<Pixels>,
        _: &mut (),
        window: &mut Window,
        cx: &mut App,
    ) -> AnyElement {
        let (current, mut make) = self.run.take().expect("an element is laid out once");
        let lines = self.lay.lines(bounds.size.width, self.gap, self.count, window.scale_factor());
        let mut run = lines.run(Axis::Vertical, lines.tile.height, current, move |line, window, cx| {
            div().flex().gap(lines.gap).children(lines.on(line).map(|i| make(i, lines.of(i), window, cx)))
        });
        let around = window.take_autoscroll();
        run.prepaint_as_root(bounds.origin, bounds.size.into(), window, cx);
        // The focused tile asked to be seen: its line is, and the page stops at a line's top.
        if let Some(asked) = window.take_autoscroll() {
            let (clip, top) = (window.content_mask().bounds, bounds.top());
            let shown = lines.reveal(asked.center().y - top, clip.top() - top..clip.bottom() - top);
            let origin = point(asked.left(), top + shown.start);
            window.request_autoscroll(Bounds::new(origin, size(asked.size.width, shown.end - shown.start)));
        } else if let Some(around) = around {
            window.request_autoscroll(around);
        }
        run
    }

    fn paint(
        &mut self,
        _: Option<&GlobalElementId>,
        _: Option<&InspectorElementId>,
        _: Bounds<Pixels>,
        _: &mut (),
        run: &mut AnyElement,
        window: &mut Window,
        cx: &mut App,
    ) {
        run.paint(window, cx);
    }
}

#[cfg(test)]
mod tests;
