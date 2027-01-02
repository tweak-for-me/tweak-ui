//! A theme as data: knobs, a file that patches a preset, and their resolution to plain colors, shadows and sizes.
//! No GPUI: an adapter converts the result once per change; `css` writes it for the web kit.

mod accent;
mod calc;
mod color;
mod css;
mod file;
mod knobs;
#[cfg(test)]
mod live;
mod resolve;
mod style;
mod theme;

pub use accent::{ACCENTS, Accent, Auto, MediaSource, Picked, accent_of};
pub use calc::hex;
pub use color::{Oklch, Rgba};
pub use css::css;
pub use file::{BASE, PRESETS, Patch, VERSION, base, changes, defaults, edit, extending, faults, parse, read, stored, upgrade};
pub use knobs::*;
pub use resolve::resolve;
pub use style::*;
pub use theme::*;
