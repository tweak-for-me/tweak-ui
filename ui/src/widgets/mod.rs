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
mod media;
mod menu;
mod nav;
mod pager;
mod pages;
mod pinned_rows;
mod place;
mod popover;
mod reach;
mod roving;
mod scroll;
mod side;
mod sortable;
mod stat;
mod strict;
mod surface;
mod table;
#[cfg(test)]
mod tests;
mod text;
mod tiles;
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
    Size, Variant, busy_button, button, button_with_icon, capped, capped_with, caption, icon, icon_button, pressable, pressable_on_media,
    toggle, toggle_chip, toggle_look,
};
pub use clipped::{Clipped, clipped, keycap, keycap_button};
pub use collapsible::{Collapsible, collapsible};
pub use control::{Dismiss, KEY_CONTEXT, Press, bind_keys, control, navigable, root_context};
pub use dialog::{Dialog, DialogCard, DialogHandle, Dialogs, Modal, dialog, dialog_card, modal};
pub use edge_toast::{EDGE_AREA, EdgeLook, EdgeToast, EdgeToasts, Trail, edge_card, edge_stack, edge_toast, edge_value};
pub use entrance::{Genie, genie};
pub use feedback::{
    Callout, DropTarget, Empty, Progress, Shade, StatusCell, StatusStrip, callout, drop_target, empty, progress, progress_ring, spinner,
    status_strip,
};
pub use form::{
    Check, CheckTile, Checkbox, ChipRow, Field, NumberInput, RadioGroup, RadioLook, Slider, SliderLook, Stepper, Switch, SwitchRow,
    TextField, Textarea, check_tile, checkbox, chip, chip_row, field, input, number_input, radio_group, segmented, stepper, swatch, switch,
    switch_pair, switch_row, text_field, textarea,
};
pub use grip::{Span, grip};
pub use media::{
    MediaRow, Picture, PictureTile, add_tile, media_row, media_row_skeleton, miniature, picture, picture_tile, picture_tile_skeleton,
    skeleton,
};
pub use menu::{
    ContextMenu, Dropdown, Item, ListBox, LongList, Menu, MenuEvent, MultiSelection, drives, drives_grouped, flush_row, list_option,
    list_row, long_list, menu_control, menu_head, menu_meta, menu_row, quiet_select, select, setting_row,
};
pub use nav::{HOLD, Hint, Hints, Tabs, hints, round_keycap, separator, steps, tabs, toolbar};
pub use pager::{PAGER_CONTEXT, Pager, pager};
pub use pages::{Pages, pages};
pub use pinned_rows::PinnedRows;
pub use popover::{Popover, PopoverHandle, popover, popover_at};
pub use reach::Reach;
pub use scroll::{ScrollArea, scroll_area};
pub use side::Side;
pub use sortable::{SortRow, Sortable, sortable};
pub use stat::{Stat, stat};
pub use strict::{StrictMarkdown, strict_markdown};
pub use surface::{
    Card, Divider, Edge, MeasuredRows, Row, Rows, bar, brackets, card, chrome, divider, frame, grid, guides, indent, overlay, panel,
    panel_inner_radius, plate, pop, pop_inner_radius, pop_toward, rounded_grid, rows, rule, well,
};
pub use table::{ColumnGrid, Columns, Direction, DragCard, Dragging, GroupRow, columns, drag_card, group_row};
pub use text::{dot, eyebrow, figure, hint, markdown, markdown_as, name, readout, ring, styled, text, tile, title};
pub use tiles::Tiles;
pub use tip::{Pinned, Tip, TipLayer, Tipped, WithTip, pinned, tip, tipped};
pub use toast::{Spot, Toast, ToastHandle, ToastLook, Toasts, note, toast};
