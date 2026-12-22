mod ground;
#[cfg(not(target_family = "wasm"))]
mod native;
#[cfg(not(target_family = "wasm"))]
mod picture;
#[cfg(not(target_family = "wasm"))]
mod video;
#[cfg(target_family = "wasm")]
mod web;
pub(crate) mod winter;

pub(crate) use ground::paint_grid;
#[cfg(not(target_family = "wasm"))]
pub use native::{Artwork, Stage};
#[cfg(target_family = "wasm")]
pub use web::Stage;

impl gpui_kit::EventEmitter<crate::Picked> for Stage {}

const GROUND: &str = "ground";
