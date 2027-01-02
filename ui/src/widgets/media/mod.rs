//! Pictures of things: the frame, a tile of a grid and a row of a list.

mod miniature;
mod picture;
mod row;
mod tile;

pub use miniature::miniature;
pub use picture::{Picture, picture};
pub use row::{MediaRow, media_row, media_row_skeleton};
pub use tile::{PictureTile, add_tile, picture_tile, picture_tile_skeleton};

use gpui_kit::{App, Div, Styled, div};

use crate::{Radius, tokens};

/// A part of what is still loading: a plain fill of the size the caller gives it.
pub fn skeleton(cx: &App) -> Div {
    let t = tokens(cx);
    div().flex_none().rounded(t.radius(Radius::Sm)).bg(t.color.neutral.soft)
}

#[cfg(test)]
mod tests;
