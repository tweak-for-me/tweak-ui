//! Primitives: every color and size they use comes from `tokens(cx)`.

mod anchor;
mod badge;
mod button;
mod clipped;
mod collapsible;
mod control;
mod dialog;
mod edge_toast;
#[cfg(test)]
mod element_tests;
mod entrance;
mod feedback;
mod form;
mod forward;
mod grip;
mod hosts;
#[cfg(test)]
mod key_tests;
mod mark;
mod menu;
mod nav;
mod pager;
mod pages;
mod place;
mod popover;
mod roving;
mod scroll;
mod side;
mod surface;
#[cfg(test)]
mod tests;
mod text;
mod tip;
mod toast;
mod viewport;

use std::rc::Rc;

use gpui_kit::{App, Window};

/// A kept callback: `Callback` takes nothing, `Handler<A>` the value it reports.
pub(crate) type Callback = Rc<dyn Fn(&mut Window, &mut App)>;
pub(crate) type Handler<A> = Rc<dyn Fn(A, &mut Window, &mut App)>;

pub(crate) use anchor::sync as sync_anchor;
pub use anchor::{Anchor, Anchored, Spotted, Target, anchor, anchor_if, spot, target};
pub use badge::{Badge, badge};
/// Built-in widget icons for `Application::with_assets`, embedded even in a browser.
pub use button::glyph::WidgetAssets;
pub use button::{
    Size, Variant, button, button_with_icon, capped, capped_with, caption, icon, icon_button, pressable, pressable_on_media, toggle,
    toggle_chip, toggle_look,
};
pub use clipped::{Clipped, clipped, keycap, keycap_button};
pub use collapsible::{Collapsible, collapsible};
pub use control::{Dismiss, KEY_CONTEXT, Press, bind_keys, control, navigable, root_context};
pub use dialog::{Dialog, DialogCard, DialogHandle, Dialogs, Modal, dialog, dialog_card, modal};
pub use edge_toast::{EDGE_AREA, EdgeLook, EdgeToast, EdgeToasts, Trail, edge_card, edge_stack, edge_toast, edge_value};
pub use entrance::{Genie, genie};
pub use feedback::{Callout, DropTarget, Progress, Shade, callout, drop_target, progress, progress_ring, spinner};
pub use form::{
    Check, CheckTile, Checkbox, Field, NumberInput, RadioGroup, RadioLook, Slider, SliderLook, Switch, TextField, Textarea, check_tile,
    checkbox, field, input, number_input, radio_group, segmented, swatch, switch, switch_pair, text_field, textarea,
};
pub use grip::{Span, grip};
pub use menu::{
    ContextMenu, Dropdown, Item, ListBox, LongList, MENU_HEAD_HEIGHT, Menu, MenuEvent, MultiSelection, drives, drives_grouped, flush_row,
    list_option, list_row, long_list, menu_control, menu_head, menu_meta, menu_row, quiet_select, select, setting_row,
};
pub use nav::{Tabs, separator, steps, tabs, toolbar};
pub use pager::{PAGER_CONTEXT, Pager, pager};
pub use pages::{Pages, pages};
pub use popover::{Popover, PopoverHandle, popover, popover_at};
pub use scroll::{ScrollArea, scroll_area};
pub use side::Side;
pub use surface::{
    Edge, MeasuredRows, Row, Rows, bar, brackets, chrome, frame, grid, guides, indent, overlay, panel, panel_inner_radius, plate, pop,
    pop_inner_radius, pop_toward, rounded_grid, rows, rule, well,
};
pub use text::{cover, dot, eyebrow, figure, hint, markdown, markdown_as, name, readout, ring, styled, text, tile, title};
pub use tip::{Pinned, Tip, TipLayer, Tipped, WithTip, pinned, tip, tipped};
pub use toast::{Spot, Toast, ToastHandle, ToastLook, Toasts, note, toast};
pub use viewport::RowOffsets;
