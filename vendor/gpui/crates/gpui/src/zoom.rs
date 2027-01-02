//! Fork: the zoom of the part of a window being drawn. GPUI draws nothing larger for it: whoever gives elements their
//! sizes (a theme) reads it.

use std::cell::Cell;

thread_local! {
    static ZOOM: Cell<f32> = const { Cell::new(1.) };
}

/// The zoom of what is being made, laid out or painted now: 1 outside [`with_zoom`]. A deferred draw and what a cached
/// view makes anew have that of where they stand, and a cached view is drawn again once it changes.
pub fn zoom() -> f32 {
    ZOOM.get()
}

/// Runs `f`, which makes elements or draws them, at `zoom`.
pub fn with_zoom<R>(zoom: f32, f: impl FnOnce() -> R) -> R {
    let outer = ZOOM.replace(zoom);
    let result = f();
    ZOOM.set(outer);
    result
}
