use std::rc::Rc;

use gpui_kit::{
    AnyElement, App, Div, ElementId, IntoElement, RenderOnce, Role as Aria, SharedString, Stateful, Window, accesskit::SortDirection,
    base::StyledExt, div, prelude::*,
};

use crate::{
    Text, tokens,
    widgets::{
        Press,
        button::glyph,
        clipped, control,
        forward::{bare, element},
        icon,
    },
};

/// Shared by the head and each body row. Widths are near pixels, zero shares the remaining space.
#[derive(Clone, Copy)]
pub struct ColumnGrid {
    widths: &'static [f32],
    gap: f32,
    left: f32,
    right: f32,
}

impl ColumnGrid {
    pub const fn new(widths: &'static [f32]) -> Self {
        Self { widths, gap: 12., left: 10., right: 4. }
    }

    pub const fn spacing(self, left: f32, gap: f32, right: f32) -> Self {
        Self { left, gap, right, ..self }
    }

    /// One child per column, including blank cells.
    pub fn row(self, cells: impl IntoIterator<Item = impl IntoElement>, cx: &App) -> Div {
        self.layout(div(), cells, cx)
    }

    fn layout<E: Styled + ParentElement>(self, row: E, cells: impl IntoIterator<Item = impl IntoElement>, cx: &App) -> E {
        let t = tokens(cx);
        let cells = self.widths.iter().zip(cells).map(|(&width, cell)| {
            let slot = div().flex().items_center().min_w_0();
            let slot = if width == 0. { slot.flex_1() } else { slot.flex_none().w(t.px(width)) };
            slot.child(cell)
        });
        row.flex().items_center().pl(t.px(self.left)).pr(t.px(self.right)).gap(t.px(self.gap)).children(cells)
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Direction {
    Ascending,
    Descending,
}

type Sort = Rc<dyn Fn(usize, Direction, &mut Window, &mut App)>;

/// A fixed head. Put it before the scrolling `rows`, in the same column.
#[derive(IntoElement)]
pub struct Columns {
    grid: ColumnGrid,
    labels: Vec<SharedString>,
    cells: Vec<(usize, AnyElement)>,
    sorted: Option<(usize, Direction)>,
    change: Option<Sort>,
    root: Stateful<Div>,
}

/// Empty captions reserve a slot without adding a button.
pub fn columns(id: impl Into<ElementId>, grid: ColumnGrid, labels: impl IntoIterator<Item = impl Into<SharedString>>) -> Columns {
    Columns {
        grid,
        labels: labels.into_iter().map(Into::into).collect(),
        cells: Vec::new(),
        sorted: None,
        change: None,
        root: div().id(id),
    }
}

impl Columns {
    pub fn sort(mut self, at: usize, direction: Direction) -> Self {
        self.sorted = Some((at, direction));
        self
    }

    /// The owner orders its rows and supplies the new `sort`.
    pub fn on_sort(mut self, change: impl Fn(usize, Direction, &mut Window, &mut App) + 'static) -> Self {
        self.change = Some(Rc::new(change));
        self
    }

    /// Replace a caption with a control such as Select all.
    pub fn cell(mut self, at: usize, cell: impl IntoElement) -> Self {
        self.cells.push((at, cell.into_any_element()));
        self
    }
}

element!(Columns, root, stateful);

impl RenderOnce for Columns {
    fn render(self, _: &mut Window, cx: &mut App) -> impl IntoElement {
        let Self { grid, labels, cells, sorted, change, root } = self;
        let (root, style) = bare(root);
        let t = tokens(cx);
        let c = t.color;
        let mut heads: Vec<_> = labels
            .into_iter()
            .enumerate()
            .map(|(at, label)| {
                if label.is_empty() {
                    return div().into_any_element();
                }
                let direction = sorted.filter(|(i, _)| *i == at).map(|(_, dir)| dir);
                let ink = if direction.is_some() { c.text_1 } else { c.text_3 };
                let mut head = div()
                    .id(at)
                    .flex()
                    .items_center()
                    .w_full()
                    .h(t.px(26.))
                    .gap(t.u(1.))
                    .text_color(ink)
                    .child(clipped("caption", Text::Eyebrow, label.clone()).min_w_0());
                if let Some(dir) = direction {
                    let (path, sort) = match dir {
                        Direction::Ascending => (glyph::CHEVRON_UP, SortDirection::Ascending),
                        Direction::Descending => (glyph::CHEVRON_DOWN, SortDirection::Descending),
                    };
                    head = head.aria_sort(sort).child(icon(path, 12., ink));
                }
                let head = control(head, Aria::ColumnHeader, label, cx);
                head.when_some(change.clone(), |head, change| {
                    let next = if direction == Some(Direction::Ascending) { Direction::Descending } else { Direction::Ascending };
                    head.cursor_pointer().hover(move |s| s.text_color(c.text_1)).on_press(move |_, window, cx| change(at, next, window, cx))
                })
                .into_any_element()
            })
            .collect();
        for (at, cell) in cells {
            heads[at] = cell;
        }
        grid.layout(root, heads, cx).role(Aria::Row).flex_none().h(t.px(30.)).border_b_1().border_color(c.stroke_2).refine_style(&style)
    }
}
