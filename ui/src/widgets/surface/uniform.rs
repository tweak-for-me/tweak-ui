use gpui_kit::{AnyElement, App, Bounds, ElementId, FocusHandle, IntoElement, Pixels, Styled, Window, canvas, point, px, size};

use super::{DIVIDER, Place, Row, Rows, place_row};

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

impl Rows {
    /// Equal-height bodies inside a scrolling page. `height` excludes the divider.
    /// `key` names a row across reorders. Use row-order tab stops and keep lasting state outside the row.
    pub fn uniform<E: Styled + IntoElement + 'static>(
        mut self,
        id: impl Into<ElementId>,
        count: usize,
        height: Pixels,
        key: impl Fn(usize, &App) -> ElementId + 'static,
        mut make: impl FnMut(usize, &mut Window, &mut App) -> E + 'static,
    ) -> Self {
        if count == 0 {
            return self;
        }
        let id = id.into();
        self.rows.push(Row(Box::new(move |place, window| {
            let divider = window.pixel_snap(DIVIDER);
            let pitch = window.pixel_snap(height) + divider;
            let skip = if place.at == 0 { divider } else { px(0.) };
            let last = place.last + count - 1;
            let run = id.clone();
            let mut prepaint = move |bounds: Bounds<Pixels>, stops: &mut Vec<Stops>, window: &mut Window, cx: &mut App| {
                let clip = bounds.intersect(&window.content_mask().bounds);
                let focus = stops.iter().find(|row| row.handles.iter().any(|handle| handle.is_focused(window)));
                let focus = focus.and_then(|row| row.locate(count, &key, cx));
                stops.clear();
                let mut rows = Vec::with_capacity(stops.capacity());
                for i in mounted(count, bounds, clip, pitch, skip, focus) {
                    let at = place.at + i;
                    let y = f32::from(pitch).mul_add(i as f32, bounds.top().into());
                    let top = if i == 0 { bounds.top() } else { px(y) - skip };
                    let h = if i == 0 { pitch - skip } else { pitch };
                    let size = size(bounds.size.width, h);
                    let key = key(i, cx);
                    let (row, handles) = window.capture_focus(|window| {
                        window.with_id(key.clone(), |window| {
                            let row = make(i, window, cx).w(size.width).h(h);
                            let mut row = place_row(row, &Place { at, last, ..place }).into_any_element();
                            row.prepaint_as_root(point(bounds.left(), top), size.into(), window, cx);
                            row
                        })
                    });
                    stops.push(Stops { at: i, key: key.clone(), handles });
                    rows.push((key, row));
                }
                rows
            };
            canvas(
                move |bounds, window, cx| {
                    window.with_global_id(run, |global, window| {
                        window.with_element_state(global, |previous: Option<Vec<Stops>>, window| {
                            let mut stops = previous.unwrap_or_default();
                            (prepaint(bounds, &mut stops, window, cx), stops)
                        })
                    })
                },
                move |_, rows: Vec<(ElementId, AnyElement)>, window, cx| {
                    window.with_id(id, |window| {
                        for (key, mut row) in rows {
                            window.with_id(key, |window| row.paint(window, cx));
                        }
                    });
                },
            )
            .w_full()
            .flex_none()
            .h(pitch * count as f32 - skip)
            .into_any_element()
        })));
        self
    }
}

fn mounted(
    count: usize,
    bounds: Bounds<Pixels>,
    clip: Bounds<Pixels>,
    pitch: Pixels,
    skip: Pixels,
    focus: Option<usize>,
) -> impl Iterator<Item = usize> {
    let at = |y| (y - bounds.top() + skip) / pitch;
    let visible = if clip.is_empty() {
        0..0
    } else {
        let start = at(clip.top()).floor() as usize;
        let end = at(clip.bottom()).ceil() as usize;
        start.saturating_sub(1)..(end + 1).min(count)
    };
    // Tab enters at either end and must still reach a neighbor after a wheel jump.
    let last = count - 1;
    let neighbors = focus.map_or(0..0, |i| i.saturating_sub(1)..(i + 2).min(count));
    let before = neighbors.start..neighbors.end.min(visible.start);
    let after = neighbors.start.max(visible.end)..neighbors.end;
    let middle = before.chain(visible).chain(after).filter(move |&i| i > 0 && i < last);
    std::iter::once(0).chain(middle).chain((last > 0).then_some(last))
}

#[cfg(test)]
mod tests;
