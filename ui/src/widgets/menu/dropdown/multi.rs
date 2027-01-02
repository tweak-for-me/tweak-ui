//! A multiselect's picks: indexed membership over the options' shared snapshot, with its value and chips prepared when it
//! changes, and the select face that shows them.

use std::rc::Rc;

use gpui_kit::{AccessibleAction, App, Div, ElementId, Pixels, SharedString, Stateful, Window, div, prelude::*, px};

use super::{Dropdown, MenuEvent, options::Options};
use crate::{
    Radius, Role, Text, Tokens, tokens,
    widgets::{badge, clipped, select},
};

/// The chips a select face shows before `+N`.
const CHIPS: usize = 2;

/// What a multiselect (`Dropdown::windowed_multi`) has picked, among `options`: a bit per option, so a row asks `contains`
/// without a scan, and the value and the face's chips made when a pick changes, never at a draw. Cloning shares all of it.
/// The owner keeps one, calls `toggle` on `MenuEvent::Pick`, and resets with a new `MultiSelection` over the same `options`:
/// the same snapshot keeps the list's scroll.
#[derive(Clone)]
pub struct MultiSelection {
    options: Rc<[SharedString]>,
    empty: SharedString,
    picks: Rc<Picks>,
}

struct Picks {
    bits: Vec<u64>,
    count: usize,
    first: Option<usize>,
    chips: Vec<SharedString>,
    /// The picked options' labels in the options' order, or the empty one.
    value: SharedString,
}

impl MultiSelection {
    /// `selected` are indices into `options`, those out of range ignored. `empty` is the face's placeholder and the value
    /// while nothing is picked; it is no option.
    pub fn new(options: Rc<[SharedString]>, selected: impl IntoIterator<Item = usize>, empty: impl Into<SharedString>) -> Self {
        let mut bits = vec![0; options.len().div_ceil(64)];
        for at in selected.into_iter().filter(|&at| at < options.len()) {
            bits[at / 64] |= 1 << (at % 64);
        }
        let empty = empty.into();
        let picks = Rc::new(Picks::new(bits, &options, &empty));
        Self { options, empty, picks }
    }

    /// Picks option `at`, or takes the pick back; one out of range changes nothing.
    pub fn toggle(&mut self, at: usize) {
        if at >= self.options.len() {
            return;
        }
        let mut bits = self.picks.bits.clone();
        bits[at / 64] ^= 1 << (at % 64);
        self.picks = Rc::new(Picks::new(bits, &self.options, &self.empty));
    }

    /// Replaces the picks without resetting the list's scroll or keyboard focus.
    pub fn set_selected(&mut self, indices: impl IntoIterator<Item = usize>) {
        *self = Self::new(self.options.clone(), indices, self.empty.clone());
    }

    pub fn same_options(&self, other: &Self) -> bool {
        Rc::ptr_eq(&self.options, &other.options)
    }

    pub fn contains(&self, at: usize) -> bool {
        self.picks.bits.get(at / 64).is_some_and(|word| word >> (at % 64) & 1 == 1)
    }

    pub fn len(&self) -> usize {
        self.picks.count
    }

    pub fn is_empty(&self) -> bool {
        self.picks.count == 0
    }

    /// The picked indices, ascending.
    pub fn indices(&self) -> impl Iterator<Item = usize> + '_ {
        ones(&self.picks.bits)
    }

    /// What assistive tech reads as the field's value: the picked labels in the options' order, or `empty`.
    pub fn value(&self) -> &SharedString {
        &self.picks.value
    }

    pub(super) fn options(&self) -> &Rc<[SharedString]> {
        &self.options
    }

    /// The first pick: where the list opens.
    pub(in crate::widgets::menu) fn first(&self) -> Option<usize> {
        self.picks.first
    }

    /// The labels the face shows, and how many picks it leaves to `+N`.
    fn chips(&self) -> (&[SharedString], usize) {
        (&self.picks.chips, self.picks.count - self.picks.chips.len())
    }
}

impl Picks {
    fn new(bits: Vec<u64>, options: &[SharedString], empty: &SharedString) -> Self {
        let picked = || ones(&bits).map(|at| &options[at]);
        let count = picked().count();
        let value = match count {
            0 => empty.clone(),
            _ => picked().map(|label| &**label).collect::<Vec<&str>>().join(", ").into(),
        };
        let (first, chips) = (ones(&bits).next(), picked().take(CHIPS).cloned().collect());
        Self { first, chips, count, value, bits }
    }
}

/// The set bits' places, ascending.
fn ones(bits: &[u64]) -> impl Iterator<Item = usize> + '_ {
    bits.iter().enumerate().flat_map(|(word, &bits)| {
        let mut rest = bits;
        std::iter::from_fn(move || {
            (rest != 0).then(|| {
                let at = word * 64 + rest.trailing_zeros() as usize;
                rest &= rest - 1;
                at
            })
        })
    })
}

impl Dropdown {
    /// A multiselect: a `select` face of the picks' chips over a list of checkbox rows for `selection`'s options, as
    /// `windowed` shares them. A press, Enter or Space on a row sends `Pick(at)` and leaves the focus, the scroll and the
    /// list: the owner toggles `selection` (a `MultiSelection` made again over the same options keeps the list's scroll)
    /// and closes it by `Open(false)` only. No row is the current one; the list opens on the first pick.
    pub fn windowed_multi(
        id: impl Into<ElementId>,
        name: impl Into<SharedString>,
        selection: MultiSelection,
        width: Pixels,
        on_event: impl Fn(MenuEvent, &mut Window, &mut App) + 'static,
        cx: &App,
    ) -> Self {
        let trigger = face(id.into(), &selection, width, cx);
        Self::multi(trigger, name, selection, width, on_event)
    }

    /// Like `windowed_multi`, on the caller's own trigger (a `quiet_select` in a row).
    pub fn multi(
        trigger: Stateful<Div>,
        name: impl Into<SharedString>,
        selection: MultiSelection,
        width: Pixels,
        on_event: impl Fn(MenuEvent, &mut Window, &mut App) + 'static,
    ) -> Self {
        let options = Options::Shared(selection.options().clone(), width);
        let mut dropdown = Self::make(move |_| trigger, name.into(), options, None, on_event);
        dropdown.width = Some(width);
        dropdown.shown.multi = Some(selection);
        dropdown
    }
}

pub(super) fn actions(trigger: Stateful<Div>, open: bool, on_event: super::Handler<MenuEvent>) -> Stateful<Div> {
    let action = if open { AccessibleAction::Collapse } else { AccessibleAction::Expand };
    trigger.on_a11y_action(action, move |_, window, cx| on_event(MenuEvent::Open(!open), window, cx))
}

/// The multiselect's trigger: a `select` of up to two clipped chips and `+N` for the rest, or the placeholder. Chips are
/// plain text, no buttons: the field is one control.
pub(super) fn face(id: ElementId, selection: &MultiSelection, width: Pixels, cx: &App) -> Stateful<Div> {
    let t = tokens(cx);
    let row = div().flex().items_center().gap(t.u(1.)).min_w_0();
    if selection.is_empty() {
        let row = row.child(clipped("empty", Text::Field, selection.empty.clone()).text_color(t.color.text_3));
        return select(id, row, cx).w(width);
    }
    let (shown, more) = selection.chips();
    let slots = chip_slots(width, t);
    let more = more + shown.len().saturating_sub(slots);
    let shown = &shown[..shown.len().min(slots)];
    let wash = t.color.tone(Role::Neutral).soft;
    let chip = |(n, label): (usize, &SharedString)| {
        let chip = clipped(("chip", n), Text::Tag, label.clone()).min_w_0().px(t.u(2.)).py(px(1.));
        chip.rounded(t.radius(Radius::Full)).bg(wash).text_color(t.color.text_2)
    };
    let row = row.children(shown.iter().enumerate().map(chip)).when(more > 0, |row| row.child(badge(format!("+{more}"), Role::Neutral)));
    select(id, row, cx).w(width)
}

/// How many chips a face `width` wide shows before `+N`: none when narrow, one when middling.
fn chip_slots(width: Pixels, t: &Tokens) -> usize {
    if width < t.u(25.) {
        0
    } else if width < t.u(42.) {
        1
    } else {
        CHIPS
    }
}

#[cfg(test)]
mod tests;
