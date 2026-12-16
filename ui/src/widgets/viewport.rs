//! A run of rows inside the parent's scroll. The clip is current only at prepaint.

use gpui_kit::{AnyElement, App, Bounds, ElementId, FocusHandle, IntoElement, Pixels, Styled, Window, canvas, point, px, size};

type Key = dyn Fn(usize, &App) -> ElementId;

struct Stops {
    at: usize,
    key: ElementId,
    handles: Vec<FocusHandle>,
}

impl Stops {
    fn locate(&self, count: usize, key: &Key, cx: &App) -> Option<usize> {
        if self.at < count && key(self.at, cx) == self.key {
            return Some(self.at);
        }
        // Only a reorder or removal needs a search.
        (0..count).find(|&i| key(i, cx) == self.key)
    }
}

pub(super) struct Frame<'a> {
    pub bounds: Bounds<Pixels>,
    pub focus: Option<usize>,
    pub key: &'a Key,
    stops: &'a mut Vec<Stops>,
    rows: Vec<(ElementId, AnyElement)>,
}

impl Frame<'_> {
    pub fn mount(
        &mut self,
        at: usize,
        key: ElementId,
        window: &mut Window,
        draw: impl FnOnce(&mut Window) -> (AnyElement, Option<FocusHandle>),
    ) {
        let ((row, focused), mut handles) = window.capture_focus(|window| window.with_id(key.clone(), draw));
        // Cached views replay dispatch focus without registering their handles again.
        if let Some(focused) = focused
            && !handles.contains(&focused)
        {
            handles.push(focused);
        }
        self.stops.push(Stops { at, key: key.clone(), handles });
        self.rows.push((key, row));
    }
}

pub(super) fn frame(
    id: ElementId,
    count: usize,
    height: Pixels,
    key: impl Fn(usize, &App) -> ElementId + 'static,
    prepaint: impl FnOnce(&mut Frame, &mut Window, &mut App) + 'static,
) -> AnyElement {
    let run = id.clone();
    canvas(
        move |bounds, window, cx| {
            window.with_global_id(run, |global, window| {
                window.with_element_state(global, |previous: Option<Vec<Stops>>, window| {
                    let mut stops = previous.unwrap_or_default();
                    let focus = stops.iter().find(|row| row.handles.iter().any(|handle| handle.is_focused(window)));
                    let focus = focus.and_then(|row| row.locate(count, &key, cx));
                    stops.clear();
                    let rows = Vec::with_capacity(stops.capacity());
                    let mut frame = Frame { bounds, focus, key: &key, stops: &mut stops, rows };
                    prepaint(&mut frame, window, cx);
                    (frame.rows, stops)
                })
            })
        },
        move |_, rows, window, cx| {
            window.with_id(id, |window| {
                for (key, mut row) in rows {
                    window.with_id(key, |window| row.paint(window, cx));
                }
            });
        },
    )
    .w_full()
    .flex_none()
    .h(height.max(px(0.)))
    .into_any_element()
}

/// `prepare` sees the logical indices and keys of the whole mounted batch before any row takes focus.
pub(super) fn run<E, Make>(
    id: ElementId,
    count: usize,
    current: Option<usize>,
    offset: impl Fn(usize) -> Pixels + 'static,
    key: impl Fn(usize, &App) -> ElementId + 'static,
    prepare: impl FnOnce(&[(usize, ElementId)], &mut Window, &mut App) -> Make + 'static,
) -> AnyElement
where
    Make: FnMut(usize, usize, &mut Window, &mut App) -> E + 'static,
    E: Styled + IntoElement + 'static,
{
    frame(id, count, offset(count), key, move |frame, window, cx| {
        let bounds = frame.bounds;
        let clip = bounds.intersect(&window.content_mask().bounds);
        let mut indexes = Vec::with_capacity(frame.rows.capacity());
        if !clip.is_empty() {
            let edge = |i| window.pixel_snap(offset(i));
            let start = lower_bound(count, |i| edge(i + 1) > clip.top() - bounds.top());
            let end = lower_bound(count, |i| edge(i) >= clip.bottom() - bounds.top());
            indexes.extend(start.saturating_sub(1)..(end + 1).min(count));
        }
        // Tab, Home and End enter from either end. Arrows need the focused row's logical neighbors.
        indexes.extend([0, count - 1]);
        for i in [frame.focus, current].into_iter().flatten() {
            indexes.extend(i.saturating_sub(1)..(i + 2).min(count));
        }
        indexes.sort_unstable();
        indexes.dedup();
        let batch: Vec<_> = indexes.into_iter().map(|i| (i, (frame.key)(i, cx))).collect();
        let mut make = prepare(&batch, window, cx);
        for (slot, (i, key)) in batch.into_iter().enumerate() {
            // Rounding heights independently would leave gaps between fractional edges.
            let top = window.pixel_snap(offset(i));
            let size = size(bounds.size.width, window.pixel_snap(offset(i + 1)) - top);
            frame.mount(i, key, window, |window| {
                let mut row = make(slot, i, window, cx).w(size.width).h(size.height).into_any_element();
                let focus = row.prepaint_as_root(point(bounds.left(), bounds.top() + top), size.into(), window, cx);
                (row, focus)
            });
        }
    })
}

pub(super) fn lower_bound(mut end: usize, is_after: impl Fn(usize) -> bool) -> usize {
    let mut start = 0;
    while start < end {
        let mid = start + (end - start) / 2;
        if is_after(mid) {
            end = mid;
        } else {
            start = mid + 1;
        }
    }
    start
}
