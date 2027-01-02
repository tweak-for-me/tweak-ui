//! Controls that take a value: switches, picks, sliders, text.

mod check_tile;
mod checkbox;
mod chips;
mod choice;
mod field;
mod input;
mod number;
mod radio;
mod slider;
mod stepper;
mod switch;
#[cfg(test)]
mod tests;
mod text_field;
mod textarea;

pub use check_tile::{CheckTile, check_tile};
pub use checkbox::{Check, Checkbox, checkbox};
pub use chips::{ChipRow, chip, chip_row};
pub use choice::swatch;
pub use field::{Field, field};
pub use input::input;
pub use number::{NumberInput, number_input};
pub use radio::{RadioGroup, RadioLook, radio_group, segmented};
pub use slider::{Slider, SliderLook};
pub use stepper::{Stepper, stepper};
pub use switch::{Switch, SwitchRow, switch, switch_pair, switch_row};
pub use text_field::{TextField, text_field};
pub use textarea::{Textarea, textarea};
