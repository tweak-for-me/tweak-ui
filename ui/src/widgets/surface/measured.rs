use std::{cell::RefCell, rc::Rc};

use gpui_kit::{App, AvailableSpace, Bounds, ElementId, IntoElement, Pixels, ScrollHandle, Window, div, point, prelude::*, px, size};

use super::{Place, Row, Rows};
use crate::widgets::viewport::{frame, lower_bound};

/// Natural-height rows sharing the enclosing page's vertical scroll.
pub struct MeasuredRows {
    pub scroll: ScrollHandle,
    pub count: usize,
    /// Change when the order changes. Discards positional estimates without resetting keyboard focus.
    pub revision: u64,
    /// An unseen row's pitch, including its divider. Mounted rows always use their actual width and height.
    pub estimate: Pixels,
    /// Sorted indices of rows containing tab stops, in document order.
    pub tabs: Rc<[usize]>,
    /// Extra rows to keep mounted, e.g. open popover triggers.
    pub retain: Vec<usize>,
}

impl MeasuredRows {
    fn pinned(&mut self, focus: Option<usize>) {
        let tabs = &self.tabs;
        self.retain.extend(tabs.first());
        self.retain.extend(tabs.last());
        if let Some(i) = focus {
            self.retain.push(i);
            self.retain.extend(tabs[..tabs.partition_point(|&at| at < i)].last());
            self.retain.extend(tabs[tabs.partition_point(|&at| at <= i)..].first());
        }
        self.retain.sort_unstable_by(|a, b| b.cmp(a));
        self.retain.dedup();
    }
}

impl Rows {
    /// `key` follows the record across reorders. Keep drafts and other lasting state outside the rows.
    pub fn measured(
        mut self,
        id: impl Into<ElementId>,
        mut run: MeasuredRows,
        key: impl Fn(usize, &App) -> ElementId + 'static,
        mut make: impl FnMut(usize, &mut Window, &mut App) -> Row + 'static,
    ) -> Self {
        let count = run.count;
        if count == 0 {
            return self;
        }
        let id = id.into();
        self.rows.push(Row(Box::new(move |place, window| {
            let last = place.last + count - 1;
            let heights = window.with_global_id(id.clone(), |global, window| {
                window.with_element_state(global, |old: Option<Rc<RefCell<Heights>>>, _| {
                    let old = old.filter(|old| old.borrow().tree.len() == count && old.borrow().revision == run.revision);
                    let state = old.unwrap_or_else(|| Rc::new(RefCell::new(Heights::new(&run))));
                    (state.clone(), state)
                })
            });
            let height = heights.borrow().top(count);
            // Sibling runs can adjust the same offset during prepaint.
            let bottom = at_bottom(&run.scroll);
            let content = frame(id, count, height, key, move |frame, window, cx| {
                let mut heights = heights.borrow_mut();
                let reveal = heights.reveal.take();
                let bounds = frame.bounds;
                let width = bounds.size.width;
                let space = size(width.into(), AvailableSpace::MinContent);
                let clip = bounds.intersect(&window.content_mask().bounds);
                let start = clip.top() - bounds.top();
                let first = lower_bound(count, |i| heights.top(i + 1) > start);
                let mut next = if clip.is_empty() { count } else { first.saturating_sub(1) };
                run.pinned(frame.focus);
                let mut shift = px(0.);
                let mut changed = false;
                loop {
                    let i = next.min(run.retain.last().copied().unwrap_or(count));
                    if i >= count {
                        break;
                    }
                    if run.retain.last() == Some(&i) {
                        run.retain.pop();
                    }
                    let top = heights.top(i);
                    if next == i {
                        next = if bounds.top() + top - shift < clip.bottom() { i + 1 } else { count };
                    }
                    frame.mount(i, (frame.key)(i, cx), window, |window| {
                        let Row(body) = make(i, window, cx);
                        let body = body(Place { at: place.at + i, last, ..place }, window);
                        let mut row = div().flex().flex_col().w(width).child(body).into_any_element();
                        let measured = row.layout_as_root(space, window, cx).height;
                        let delta = heights.set(i, window.pixel_snap(measured));
                        changed |= delta != px(0.);
                        // Keep the first visible row at the same screen position as earlier estimates settle.
                        if i < first {
                            shift += delta;
                        } else if i == first && delta < px(0.) {
                            let clipped = start - (top - shift);
                            shift -= (clipped - measured + px(1.)).max(px(0.));
                        }
                        let origin = point(bounds.left(), bounds.top() + window.pixel_snap(top - shift));
                        let focus = row.prepaint_at(origin, window, cx);
                        if focus.is_some() {
                            // Tab may first reveal an estimate. Carry the control's bounds through destination reflow.
                            if let Some(mut target) = window.take_autoscroll() {
                                window.request_autoscroll(target);
                                target.origin -= origin;
                                heights.reveal = Some((i, target));
                            } else if let Some((at, mut target)) = reveal
                                && at == i
                                && changed
                            {
                                heights.reveal = reveal;
                                target.origin += origin;
                                window.request_autoscroll(target);
                            }
                        }
                        (row, focus)
                    });
                }
                if changed {
                    let scroll = &run.scroll;
                    let mut offset = scroll.offset();
                    if bottom || at_bottom(scroll) {
                        shift = heights.top(count) - height;
                    }
                    offset.y -= shift;
                    scroll.set_offset(offset);
                    window.request_animation_frame();
                }
            });
            div().flex_none().overflow_hidden().child(content).into_any_element()
        })));
        self
    }
}

fn at_bottom(scroll: &ScrollHandle) -> bool {
    let y = scroll.offset().y;
    y < px(0.) && y == -scroll.max_offset().y
}

/// Fenwick tree of corrections to the pitch. A new measurement never moves a whole suffix in memory.
struct Heights {
    tree: Vec<Pixels>,
    pitch: Pixels,
    revision: u64,
    reveal: Option<(usize, Bounds<Pixels>)>,
}

impl Heights {
    fn new(run: &MeasuredRows) -> Self {
        Self { tree: vec![px(0.); run.count], pitch: run.estimate.max(px(1.)), revision: run.revision, reveal: None }
    }

    fn top(&self, mut i: usize) -> Pixels {
        let mut y = self.pitch * i as f32;
        while i > 0 {
            y += self.tree[i - 1];
            i &= i - 1;
        }
        y
    }

    fn set(&mut self, mut i: usize, height: Pixels) -> Pixels {
        let delta = height - (self.top(i + 1) - self.top(i));
        if delta.abs() < px(0.05) {
            return px(0.);
        }
        while i < self.tree.len() {
            self.tree[i] += delta;
            i |= i + 1;
        }
        delta
    }
}

#[cfg(test)]
mod tests;
