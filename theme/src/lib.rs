//! A theme as data: knobs, a file that patches a preset, and their resolution to plain colors, shadows and sizes.
//! No GPUI: an adapter converts the result once per change; `css` writes it for the web kit.

mod accent;
mod color;
mod css;
mod file;
mod knobs;
mod resolve;
mod style;
mod theme;

pub use accent::{ACCENTS, Accent, Auto, MediaSource, Picked, accent_of};
pub use color::{Oklch, Rgba};
pub use css::{css, sheet};
pub use file::{BASE, PRESETS, Patch, VERSION, base, changes, defaults, edit, extending, parse, read, stored, upgrade};
pub use knobs::*;
pub use resolve::resolve;
pub use style::*;
pub use theme::*;
