use gpui_kit::{App, Axis, ElementId, IntoElement, Pixels, Styled, Window, px};

use super::{DIVIDER, Place, Row, Rows, place_row};
use crate::widgets::viewport;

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
        self.rows.push(Row(Box::new(move |place, window, _| {
            let divider = window.pixel_snap(DIVIDER);
            let pitch = window.pixel_snap(height) + divider;
            let skip = if place.at == 0 { divider } else { px(0.) };
            let last = place.last + count - 1;
            let offset = move |i| if i == 0 { px(0.) } else { pitch * i as f32 - skip };
            viewport::run(id, Axis::Vertical, count, None, offset, key, move |_, _, _| {
                move |_, i, window: &mut Window, cx: &mut App| place_row(make(i, window, cx), &Place { at: place.at + i, last, ..place })
            })
        })));
        self
    }
}

#[cfg(test)]
mod tests;
