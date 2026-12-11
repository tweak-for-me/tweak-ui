//! Edge toasts: notes that slide in from a screen's edge into a box their caller keeps (`EDGE_AREA`, room for three
//! cards) and go by themselves. They take no input but an action's and a close's: a key on one is a hint. A card has a tone's stripe, a lead (a glyph
//! or a picture), a title, a detail and a trail; a pill, for a line alone, a dot, the title and the trail.

mod card;
mod stack;

use std::{rc::Rc, sync::Arc, time::Duration};

use gpui_kit::{
    App, Context, ElementId, HoverListenerMode, Hsla, ImageSource, IntoElement, Pixels, Render, RenderImage, SharedString, Size, Task,
    Window, div, prelude::*, px,
};
use stack::Stack;

pub use card::{edge_card, edge_stack};

use crate::{
    Role, motion, tokens,
    widgets::{Side, toast::stock},
};

const TIMEOUT: Duration = Duration::from_secs(5);

/// The box the stack takes at most: three cards.
pub const EDGE_AREA: Size<Pixels> =
    Size { width: px(card::WIDTH), height: px(card::CARD * stack::LIMIT as f32 + card::GAP * (stack::LIMIT - 1) as f32) };

type Act = Rc<dyn Fn(&mut Window, &mut App)>;

#[derive(Clone)]
pub struct EdgeToast {
    title: SharedString,
    detail: Option<SharedString>,
    lead: Lead,
    tone: Tone,
    trail: Trail,
    timeout: Duration,
    look: EdgeLook,
    action: Option<(SharedString, Act)>,
    closable: bool,
}

#[derive(Clone)]
enum Lead {
    /// Its role's stock glyph, if it has one.
    Stock,
    Glyph(&'static str),
    Picture(ImageSource),
}

#[derive(Clone, Copy)]
enum Tone {
    Role(Role),
    Tint(Hsla),
}

/// What a toast ends with.
#[derive(Clone, Default)]
pub enum Trail {
    #[default]
    None,
    /// A key's hint.
    Key(SharedString),
    /// What a key does, then the key.
    Labeled(SharedString, SharedString),
    /// A count, as "12 / 40".
    Count(SharedString),
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum EdgeLook {
    /// Two lines, with a lead.
    #[default]
    Card,
    /// One line: a dot, the title, the trail.
    Pill,
}

/// An accent card with `title`, for five seconds.
pub fn edge_toast(title: impl Into<SharedString>) -> EdgeToast {
    EdgeToast {
        title: one_line(title.into()),
        detail: None,
        lead: Lead::Stock,
        tone: Tone::Role(Role::Accent),
        trail: Trail::None,
        timeout: TIMEOUT,
        look: EdgeLook::Card,
        action: None,
        closable: false,
    }
}

impl EdgeToast {
    /// A line under the title, cut to one.
    pub fn detail(mut self, detail: impl Into<SharedString>) -> Self {
        self.detail = Some(one_line(detail.into()));
        self
    }

    /// An svg of the app's assets in the lead, in the tone.
    pub fn icon(mut self, path: &'static str) -> Self {
        self.lead = Lead::Glyph(path);
        self
    }

    /// A 16:9 picture in the lead. A rendered one leaves the window once no toast holds it.
    pub fn picture(mut self, source: impl Into<ImageSource>) -> Self {
        self.lead = Lead::Picture(source.into());
        self
    }

    /// Its tone: the stripe's, the glyph's and the bar's color, and a stock glyph for success, warning, danger and info.
    pub fn role(mut self, role: Role) -> Self {
        self.tone = Tone::Role(role);
        self
    }

    /// A tone of any color, with no stock glyph.
    pub fn tint(mut self, color: Hsla) -> Self {
        self.tone = Tone::Tint(color);
        self
    }

    pub fn trail(mut self, trail: Trail) -> Self {
        self.trail = trail;
        self
    }

    /// How long it shows, once it has a place; five seconds by default.
    pub fn timeout(mut self, timeout: Duration) -> Self {
        self.timeout = timeout;
        self
    }

    pub fn look(mut self, look: EdgeLook) -> Self {
        self.look = look;
        self
    }

    /// A text button after the trail: a press runs `on_press` and the toast leaves at once. It makes the toast closable.
    pub fn action(mut self, label: impl Into<SharedString>, on_press: impl Fn(&mut Window, &mut App) + 'static) -> Self {
        self.action = Some((label.into(), Rc::new(on_press)));
        self.closable = true;
        self
    }

    /// A close button at the end. A closable toast takes the pointer over its card and waits while it is there.
    pub fn closable(mut self) -> Self {
        self.closable = true;
        self
    }

    fn color(&self, cx: &App) -> Hsla {
        let c = &tokens(cx).color;
        match self.tone {
            Tone::Tint(color) => color,
            Tone::Role(Role::Neutral) => c.text_3,
            Tone::Role(role) => c.tone(role).base,
        }
    }

    fn glyph(&self) -> Option<&'static str> {
        match (&self.lead, self.tone) {
            (Lead::Glyph(path), _) => Some(path),
            (Lead::Stock, Tone::Role(role)) => stock(role),
            (Lead::Stock, Tone::Tint(_)) | (Lead::Picture(_), _) => None,
        }
    }

    fn rendered(&self) -> Option<&Arc<RenderImage>> {
        match &self.lead {
            Lead::Picture(ImageSource::Render(image)) => Some(image),
            _ => None,
        }
    }
}

/// `toast` drawn as a card on `side`, come in as far as `came`, with no bar: for a host of its own (the window's `Toasts`).
pub(crate) fn face(id: u64, toast: &EdgeToast, side: Side, came: f32, cx: &App) -> gpui_kit::Div {
    card::card(id, toast, side, came, None, None, cx)
}

/// A cut text still breaks at a newline, past the card's fixed height.
fn one_line(text: SharedString) -> SharedString {
    if text.contains(['\r', '\n']) { text.replace(['\r', '\n'], " ").into() } else { text }
}

/// The stack: drawn in the box its caller keeps, flush with its `Left` or right side. Its time runs on deadlines,
/// drawn or not; a bar drains a frame at a time only at full motion.
pub struct EdgeToasts {
    stack: Stack,
    side: Side,
    wake: Option<Task<()>>,
    /// Pictures of toasts gone, to leave the window at its next draw.
    stale: Vec<Arc<RenderImage>>,
}

impl Default for EdgeToasts {
    fn default() -> Self {
        Self { stack: Stack::default(), side: Side::Right, wake: None, stale: Vec::new() }
    }
}

impl EdgeToasts {
    /// Shows `toast` over the others, or once there is a place; the one with `key`, shown or waiting, is replaced in
    /// place, its time anew.
    pub fn push(&mut self, key: impl Into<SharedString>, toast: EdgeToast, cx: &mut Context<Self>) {
        let old = self.stack.push(key.into(), toast, cx.background_executor().now());
        self.retire(old);
        self.changed(cx);
    }

    /// The toast with `key` leaves, or no longer waits.
    pub fn dismiss(&mut self, key: &str, cx: &mut Context<Self>) {
        let old = self.stack.dismiss(key, cx.background_executor().now());
        self.retire(old);
        self.changed(cx);
    }

    /// Every toast goes at once.
    pub fn clear(&mut self, cx: &mut Context<Self>) {
        if !self.stack.is_empty() {
            let gone = self.stack.clear();
            self.retire(gone);
            self.changed(cx);
        }
    }

    pub fn is_empty(&self) -> bool {
        self.stack.is_empty()
    }

    pub fn side(&self) -> Side {
        self.side
    }

    pub fn set_side(&mut self, side: Side, cx: &mut Context<Self>) {
        if self.side != side {
            self.side = side;
            cx.notify();
        }
    }

    /// The shown toast `id` leaves, for a press on its action or its close: whether this press made it.
    fn leave(&mut self, id: u64, cx: &mut Context<Self>) -> bool {
        let first = self.stack.dismiss_shown(id, cx.background_executor().now());
        if first {
            self.changed(cx);
        }
        first
    }

    /// The pointer came onto or left a closable toast: its time waits meanwhile.
    fn hold(&mut self, id: u64, on: bool, cx: &mut Context<Self>) {
        self.stack.hold(id, on, cx.background_executor().now());
        self.changed(cx);
    }

    fn changed(&mut self, cx: &mut Context<Self>) {
        self.wake = self.stack.deadline().map(|at| {
            cx.spawn(async move |host, cx| {
                let wait = at.saturating_duration_since(cx.background_executor().now());
                cx.background_executor().timer(wait).await;
                host.update(cx, |host, cx| {
                    let gone = host.stack.advance(cx.background_executor().now());
                    host.retire(gone);
                    host.changed(cx);
                })
                .ok();
            })
        });
        cx.notify();
    }

    fn retire(&mut self, gone: impl IntoIterator<Item = EdgeToast>) {
        self.stale.extend(gone.into_iter().filter_map(|toast| toast.rendered().cloned()));
    }
}

impl Render for EdgeToasts {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        // One pushed again since keeps its place in the window.
        for image in self.stale.drain(..) {
            if !self.stack.toasts().any(|kept| kept.rendered().is_some_and(|kept| Arc::ptr_eq(kept, &image))) {
                window.drop_image(image).ok();
            }
        }
        let (now, full, side) = (cx.background_executor().now(), motion::full(cx), self.side);
        let mut top = 0.;
        let mut root = div().relative().size_full();
        for shown in &self.stack.shown {
            let came = motion::arrive(ElementId::from(("edge-toast", shown.id)), shown.gone.is_none(), window, cx).progress;
            let at = motion::slide_to(ElementId::from(("edge-toast-top", shown.id)), top, window, cx);
            top += card::height(shown.toast.look) + card::GAP;
            let away = px(-(1. - came) * card::WIDTH);
            let (id, closable) = (shown.id, shown.toast.closable);
            let act = shown.toast.action.as_ref().map(|(_, act)| act.clone());
            // A leaving card's buttons are no stops: what they would dismiss is gone.
            let leave = (closable && shown.gone.is_none()).then(|| -> card::OnLeave {
                Rc::new(cx.listener(move |host, run: &bool, window, cx| {
                    // After the toast is leaving: the action may push to this host, which is busy now.
                    if host.leave(id, cx)
                        && *run
                        && let Some(act) = act.clone()
                    {
                        window.defer(cx, move |window, cx| act(window, cx));
                    }
                }))
            });
            let card = card::card(id, &shown.toast, side, came, full.then(|| shown.left(now)), leave.as_ref(), cx);
            // A plain card's hover state must not carry over to a closable one pushed in its place.
            let card = card.id(ElementId::from((if closable { "edge-toast-held" } else { "edge-toast-card" }, id))).absolute().top(px(at));
            // Only these cards take the pointer: the rest of the host lets it through.
            let card = card.when(closable, |card| {
                card.occlude()
                    .hover_listener_mode(HoverListenerMode::InputModalityIndependent)
                    .on_hover(cx.listener(move |host, on: &bool, _, cx| host.hold(id, *on, cx)))
            });
            root = root.child(match side {
                Side::Left => card.left(away),
                _ => card.right(away),
            });
        }
        if full && self.stack.shown.iter().any(|shown| shown.gone.is_none()) {
            window.request_animation_frame();
        }
        root
    }
}

#[cfg(test)]
mod tests;
