//! A toast as drawn: at rest for a sample, or coming in and draining in the stack. Its heights are fixed, whatever the
//! style: the stack lays them out without a layout pass. Square, flush with the screen's edge, with no border there.

use std::rc::Rc;

use gpui_kit::{AnyElement, App, Div, Hsla, ObjectFit, SharedString, Window, div, img, prelude::*, px, relative};

use super::{EdgeLook, EdgeToast, Lead, Line, Tone, Trail};
use crate::{
    Role, Text, tokens,
    widgets::{Press, Side, Size, Variant, button, button::glyph, icon, icon_button, keycap, plate, text},
};

pub(super) const WIDTH: f32 = 300.;
pub(super) const CARD: f32 = 58.;
const PILL: f32 = 36.;
pub(super) const GAP: f32 = 8.;
const STRIPE: f32 = 3.;
const LEAD: f32 = 32.;
const GLYPH: f32 = 16.;
const PICTURE: (f32, f32) = (64., 36.);
const BAR: f32 = 2.;
const DOT: f32 = 7.;
// How far a flash spreads around the dot.
const SPREAD: f32 = 9.;
// A short value keeps the pill's width as it changes; a long one leaves the title its half.
const VALUE: (f32, f32) = (30., WIDTH / 2.);
const VALUE_HEIGHT: f32 = 18.;
pub(super) const CLOSE: f32 = 24.;
const CLOSE_GLYPH: f32 = 14.;

/// A press on a card's action (`true`) or its close. A card drawn without it (a sample) has the buttons look-only.
pub(super) type OnLeave = Rc<dyn Fn(&bool, &mut Window, &mut App)>;

/// Where a card is in its moves.
#[derive(Clone, Copy)]
pub(super) struct Pose {
    /// How far it has come in, 0 to 1.
    pub came: f32,
    /// The ends of the line at the bottom, 0 to 1.
    pub bar: Option<(f32, f32)>,
    /// How far its dot's flash has spread, 0 to 1, where it is over.
    pub flash: f32,
    /// How far its value is from its place, in its height.
    pub roll: f32,
}

impl Pose {
    pub const REST: Self = Self { came: 1., bar: None, flash: 1., roll: 0. };
}

pub(super) fn height(look: EdgeLook) -> f32 {
    match look {
        EdgeLook::Card => CARD,
        EdgeLook::Pill => PILL,
    }
}

/// `toast` at rest, its time full: what the stack shows, for a sample.
pub fn edge_card(id: u64, toast: &EdgeToast, side: Side, cx: &App) -> Div {
    let bar = match toast.line {
        Line::Time => Some((0., 1.)),
        Line::Level(level) => Some((0., level)),
        Line::Sweep => None,
    };
    card(id, toast, side, Pose { bar, ..Pose::REST }, None, cx)
}

/// `toasts` at rest, the first on top, as the stack lays them out on `side`: a sample.
pub fn edge_stack(toasts: &[EdgeToast], side: Side, cx: &App) -> Div {
    let column = div().flex().flex_col().gap(px(GAP));
    let column = if side == Side::Left { column.items_start() } else { column.items_end() };
    column.children(toasts.iter().zip(0..).map(|(toast, id)| edge_card(id, toast, side, cx)))
}

pub(super) fn card(id: u64, toast: &EdgeToast, side: Side, pose: Pose, leave: Option<&OnLeave>, cx: &App) -> Div {
    let t = tokens(cx);
    let tone = toast.color(cx);
    let root = plate(cx).rounded_none().relative().flex().flex_none().items_center().opacity(pose.came);
    let root = if side == Side::Left { root.border_l_0() } else { root.border_r_0() };
    let title = text(Text::Name, toast.title.clone(), cx).text_color(t.color.text_1);
    let root = match toast.look {
        EdgeLook::Card => {
            // It grows down once the card is mostly in.
            let grown = ((pose.came - 0.25) / 0.75).clamp(0., 1.);
            let stripe = div().absolute().left_0().top_0().w(px(STRIPE)).h(relative(grown)).bg(tone);
            let detail = toast.detail.clone().map(|detail| text(Text::Hint, detail, cx).text_color(t.color.text_3).truncate());
            // A title alone has the detail's line too.
            let title = if detail.is_some() { title.truncate() } else { title.line_clamp(2).text_ellipsis() };
            let words = div().flex_1().min_w_0().flex().flex_col().gap(px(1.)).child(title).children(detail);
            let root = root.w(px(WIDTH)).h(px(CARD)).pl(t.u(4.)).pr(t.u(3.)).gap(t.u(3.));
            root.child(stripe).children(lead(toast, tone)).child(words)
        }
        EdgeLook::Pill => {
            // A key's cap has its own margin, a value has none.
            let end = if toast.value().is_some() { 3.5 } else { 2. };
            let root = root.max_w(px(WIDTH)).h(px(PILL)).pl(t.u(3.5)).pr(t.u(end)).gap(t.u(2.5));
            root.child(dot(toast, tone, pose.flash)).child(title.truncate())
        }
    };
    let bar = pose
        .bar
        .map(|(from, to)| div().absolute().left(relative(from)).bottom_0().h(px(BAR)).w(relative(to - from)).bg(tone.opacity(0.85)));
    let (action, close) = buttons(id, toast, leave, cx);
    root.children(trail(id, toast, tone, pose.roll, cx)).children(action).children(close).children(bar)
}

fn dot(toast: &EdgeToast, tone: Hsla, flash: f32) -> Div {
    let hollow = matches!(toast.tone, Tone::Role(Role::Neutral));
    let face = div().absolute().inset_0();
    let face = if hollow { face.border_1().border_color(tone) } else { face.bg(tone) };
    let halo = (flash < 1.).then(|| div().absolute().inset(px(-SPREAD * flash)).bg(tone.opacity(0.6 * (1. - flash))));
    div().relative().flex_none().size(px(DOT)).children(halo).child(face)
}

/// The action and the close after the trail. A press leaves the focus where the app has it: the toast goes with it.
fn buttons(id: u64, toast: &EdgeToast, leave: Option<&OnLeave>, cx: &App) -> (Option<impl IntoElement>, Option<impl IntoElement>) {
    let action = toast.action.as_ref().map(|(label, _)| {
        let face = button(("edge-toast-act", id), label.clone(), Variant::Ghost, Role::Neutral, Size::Sm, cx);
        match leave.cloned() {
            Some(leave) => face.keeps_focus().on_press(move |_, window, cx| leave(&true, window, cx)),
            None => face,
        }
    });
    let close = toast.closable.then(|| {
        let glyph = icon(glyph::X, CLOSE_GLYPH, tokens(cx).color.text_3);
        let face = icon_button(("edge-toast-close", id), "Dismiss", glyph, CLOSE, cx);
        match leave.cloned() {
            Some(leave) => face.keeps_focus().on_press(move |_, window, cx| leave(&false, window, cx)),
            None => face,
        }
    });
    (action, close)
}

fn lead(toast: &EdgeToast, tone: Hsla) -> Option<AnyElement> {
    if let Lead::Picture(source) = &toast.lead {
        let picture = img(source.clone()).flex_none().w(px(PICTURE.0)).h(px(PICTURE.1)).object_fit(ObjectFit::Cover);
        return Some(picture.into_any_element());
    }
    let glyph = toast.glyph()?;
    let well = div().flex_none().size(px(LEAD)).flex().items_center().justify_center();
    Some(well.bg(tone.opacity(0.12)).border_1().border_color(tone.opacity(0.38)).child(icon(glyph, GLYPH, tone)).into_any_element())
}

fn trail(id: u64, toast: &EdgeToast, tone: Hsla, roll: f32, cx: &App) -> Option<Div> {
    let t = tokens(cx);
    let cap = |key: &SharedString| keycap(("edge-toast-key", id), key.clone(), cx);
    let row = div().flex_none().flex().items_center().gap(t.u(2.));
    match &toast.trail {
        Trail::None => None,
        Trail::Key(key) => Some(row.child(cap(key))),
        Trail::Labeled(label, key) => Some(row.child(text(Text::Eyebrow, label.clone(), cx).text_color(t.color.text_3)).child(cap(key))),
        Trail::Count(count) => Some(row.child(text(Text::Meta, count.clone(), cx).text_color(t.color.text_2))),
        Trail::Value(value) => {
            let value = text(Text::Meta, value.clone(), cx).text_color(tone).truncate().relative().top(px(roll * VALUE_HEIGHT));
            let row = row.min_w(px(VALUE.0)).max_w(px(VALUE.1)).h(px(VALUE_HEIGHT)).justify_end().overflow_hidden();
            Some(row.child(value.opacity(1. - roll.abs())))
        }
    }
}
