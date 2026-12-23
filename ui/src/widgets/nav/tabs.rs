use std::rc::Rc;

use gpui_kit::base::StyledExt;
use gpui_kit::{
    AnyElement, App, Axis, BorderStyle, Corners, Div, Edges, ElementId, Orientation, Role as Aria, ScrollHandle, SharedString, Stateful,
    Window, div, prelude::*, px, quad, transparent_black,
};

use crate::{
    Radius, Text,
    motion::mix,
    tokens,
    widgets::{
        Handler, Size, clipped,
        control::control,
        dot,
        forward::{bare, element},
        icon,
        mark::Mark,
        roving,
        text::styled,
        tip::{WithTip, tip},
    },
};

const GLYPH: f32 = 14.;
const UNDERLINE: f32 = 2.;

/// The strip of a tab set, one tab shown at a time: one tab stop, at the current tab; the arrows, Home and End pick.
/// A tab's label is its identity. The panel is the caller's, drawn by the current index. A strip runs along the top, or
/// down the side as a rail (`vertical`); a tab may carry a badge. Along the top, `fill` shares the strip's width, and a
/// strip wider than its box scrolls (wheel or touch), brought to the picked tab when it first shows and when the pick
/// changes, and left where it was dragged otherwise. `compact` is the dense strip of a dialog; `boxed`, a few tabs in a
/// frame. Any tabs may lead with a live dot, and a tab may be locked: its glyph, the faintest ink, its reason as a tip,
/// no pick.
#[derive(IntoElement)]
pub struct Tabs {
    id: ElementId,
    labels: Vec<SharedString>,
    current: usize,
    on_pick: Handler<usize>,
    vertical: bool,
    fill: bool,
    compact: bool,
    boxed: bool,
    media: bool,
    icons: Vec<&'static str>,
    badges: Vec<(usize, SharedString, AnyElement)>,
    live: Vec<usize>,
    locked: Vec<(usize, &'static str, SharedString)>,
    root: Stateful<Div>,
}

pub fn tabs(
    id: impl Into<ElementId>,
    name: impl Into<SharedString>,
    labels: impl IntoIterator<Item = impl Into<SharedString>>,
    current: usize,
    on_pick: impl Fn(usize, &mut Window, &mut App) + 'static,
) -> Tabs {
    let labels = labels.into_iter().map(Into::into).collect();
    let id = id.into();
    Tabs {
        root: div().id(id.clone()).role(Aria::TabList).aria_label(name).aria_orientation(Orientation::Horizontal),
        id,
        labels,
        current,
        on_pick: Rc::new(on_pick),
        vertical: false,
        fill: false,
        compact: false,
        boxed: false,
        media: false,
        icons: Vec::new(),
        badges: Vec::new(),
        live: Vec::new(),
        locked: Vec::new(),
    }
}

impl Tabs {
    /// A rail down the side: the tabs one under another, each as wide as the rail, the picked one marked at its left.
    pub fn vertical(mut self) -> Self {
        self.vertical = true;
        self.root = self.root.aria_orientation(Orientation::Vertical);
        self
    }

    /// The tabs share the strip's width equally, each centered in its share: no room left after the last.
    pub fn fill(mut self) -> Self {
        self.fill = true;
        self
    }

    /// The strip of a dense dialog: the tabs in the tag's face, which is smaller and plainer than the label's, closer
    /// together so more fit a row, and a little taller.
    pub fn compact(mut self) -> Self {
        self.compact = true;
        self
    }

    /// A few tabs in a frame along the top, split by rules, as tall as a large control: the picked one filled, an accent
    /// line under it. It never scrolls.
    pub fn boxed(mut self) -> Self {
        self.boxed = true;
        self
    }

    /// A boxed strip over media (a banner's art): its frame takes the scrim a button over media has, so what scrolls
    /// beneath never shows bright through it.
    pub fn on_media(mut self, media: bool) -> Self {
        self.media = media;
        self
    }

    /// A glyph before each label, in tab order. A lock takes its place.
    pub fn icons(mut self, paths: impl IntoIterator<Item = &'static str>) -> Self {
        self.icons = paths.into_iter().collect();
        self
    }

    /// An accent dot before tab `at`'s label: what is running. Each call marks one more tab.
    pub fn live(mut self, at: usize) -> Self {
        if !self.live.contains(&at) {
            self.live.push(at);
        }
        self
    }

    /// Tab `at` cannot be picked: `glyph` (an svg of the app's assets) before its label, and `reason` as its tip.
    pub fn locked(mut self, at: usize, glyph: &'static str, reason: impl Into<SharedString>) -> Self {
        self.locked.push((at, glyph, reason.into()));
        self
    }

    /// `badge`, a count or a mark, at the end of tab `at`; `description` is what it says to assistive tech.
    pub fn badge(mut self, at: usize, description: impl Into<SharedString>, badge: impl IntoElement) -> Self {
        self.badges.push((at, description.into(), badge.into_any_element()));
        self
    }
}

element!(Tabs, root, stateful);

impl RenderOnce for Tabs {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let Self { id, labels, current, on_pick, vertical, fill, compact, boxed, media, icons, badges, live, locked, root } = self;
        let rail = vertical && !boxed;
        let (root, style) = bare(root);
        let locked = Rc::new(locked);
        let lock = |at: usize| locked.iter().find(|(locked, ..)| *locked == at);
        // A locked tab takes the focus, never the pick.
        let on_pick: Handler<usize> = match locked.is_empty() {
            true => on_pick,
            false => {
                let locks = locked.clone();
                Rc::new(move |at, window, cx| {
                    if !locks.iter().any(|(locked, ..)| *locked == at) {
                        on_pick(at, window, cx);
                    }
                })
            }
        };
        let axis = if rail { Axis::Vertical } else { Axis::Horizontal };
        let mark = Mark::of(&id, current, labels.len(), axis, window, cx);
        let handles = roving::stops(id.clone(), labels.iter().cloned().map(ElementId::from), Some(current), window, cx);
        let mut by_tab = if badges.is_empty() {
            Vec::new()
        } else {
            let mut slots: Vec<Option<(SharedString, AnyElement)>> = std::iter::repeat_with(|| None).take(labels.len()).collect();
            for (at, description, badge) in badges {
                // Keep the first badge per tab index, matching linear scan order.
                if let Some(slot) = slots.get_mut(at)
                    && slot.is_none()
                {
                    *slot = Some((description, badge));
                }
            }
            slots
        };
        let t = tokens(cx);
        let c = t.color;
        let sizing = t.character.controls[if boxed { Size::Lg } else { Size::Md } as usize];
        // A strip of words, not a row of buttons: a few pixels more than a control's height, which follows the style.
        let (role, pad, height) = match (compact, boxed) {
            (true, _) => (Text::Tag, 2.5, sizing.height + 10.),
            (false, true) => (Text::Label, 3.5, sizing.height - 2.),
            (false, false) => (Text::Label, 3., sizing.height),
        };
        let last = labels.len().saturating_sub(1);
        let line = px(UNDERLINE);
        // The frame clips square: the picked tab's wash rounds its own outer corners, inside the frame's hairline.
        let inner = (t.radius(Radius::Base) - px(1.)).max(px(0.));
        let tabs = labels.into_iter().zip(&handles).enumerate().map(|(index, (label, handle))| {
            let picked = index == current;
            let badge = by_tab.get_mut(index).and_then(Option::take);
            let lock = lock(index);
            let rest = match (lock.is_some(), boxed) {
                (true, _) => c.text_4,
                (false, true) => c.text_3,
                (false, false) => c.text_2,
            };
            let leading = lock.map(|(_, glyph, _)| *glyph).or_else(|| icons.get(index).copied());
            // The mark runs over a locked tab without lighting it.
            let covered = if picked || lock.is_none() { mark.covers(index) } else { 0. };
            let ink = mix(rest, if rail { c.accent.ink } else { c.text_1 }, covered);
            let tab = styled(div(), role, t)
                .id(label.clone())
                .flex()
                .items_center()
                .gap(t.u(2.))
                .h(px(height))
                .px(t.u(pad))
                .when(!compact, |tab| tab.text_size(t.text(sizing.text)))
                .when(lock.is_none(), |tab| tab.cursor_pointer())
                .text_color(ink)
                .when(!picked && lock.is_none(), |tab| {
                    tab.hover(move |style| {
                        let style = style.text_color(c.text_1);
                        if rail { style.bg(c.hover) } else { style }
                    })
                })
                .map(|tab| match (boxed, vertical, fill) {
                    (true, ..) => tab
                        .when(index > 0, |tab| tab.border_l_1().border_color(c.stroke_2))
                        // A corner rounds by at most half its box: an outer tab is never narrower than its corners.
                        .when(index == 0 || index == last, |tab| tab.min_w(inner * 2.)),
                    // Padded by the mark's line.
                    (false, true, _) => {
                        let tab = tab.h(px(height) + t.u(2.)).min_h(px(sizing.height)).gap(t.u(2.5));
                        tab.rounded(t.radius(Radius::Sm)).pl(t.u(pad) + line)
                    }
                    (false, false, true) => tab.flex_1().min_w_0().justify_center().pb(line),
                    (false, false, false) => tab.pb(line),
                })
                .when(live.contains(&index), |tab| tab.child(dot(c.accent.base, f32::from(t.u(1.5)), cx)))
                .when_some(leading, |tab, glyph| tab.child(icon(glyph, if rail { 16. } else { GLYPH }, ink)));
            let tab = match (rail, lock) {
                (false, _) => tab.child(label.clone()),
                // Only the lock reason should take the tip.
                (true, Some(_)) => tab.child(div().min_w_0().flex_1().truncate().child(label.clone())),
                (true, None) => tab.child(
                    clipped("label", role, label.clone()).min_w_0().flex_1().when(!compact, |word| word.text_size(t.text(sizing.text))),
                ),
            };
            let description = badge.as_ref().map(|(description, _)| description.clone());
            let tab = match badge {
                Some((_, badge)) => tab.child(badge),
                None => tab,
            };
            let tab = control(mark.item(index, tab), Aria::Tab, label, cx).aria_selected(picked);
            let tab = match description {
                Some(description) => tab.aria_description(description),
                None => tab,
            };
            let tab = roving::pick_item(tab, handle, index, &on_pick);
            match lock {
                Some((_, _, reason)) => tab.aria_disabled(true).tip(tip(reason.clone())).into_any_element(),
                None => tab.into_any_element(),
            }
        });
        // Made before the scroll state takes the context the theme is read from.
        let tabs: Vec<_> = tabs.collect();
        let accent = c.accent.base;
        // The hairline is the first child, so the picked tab's mark paints over it: a border would paint after them.
        let hairline = div().absolute().bg(c.stroke_1);
        if boxed {
            let frame = root
                .aria_orientation(Orientation::Horizontal)
                .flex()
                .flex_none()
                .self_start()
                .border_1()
                .border_color(c.stroke_2)
                .rounded(t.radius(Radius::Base))
                .when(media, |frame| frame.bg(c.scrim))
                .overflow_hidden();
            let (near, far, wash) = (inner * mark.covers(0), inner * mark.covers(last), c.selected);
            // The underline is the wash's bottom border, so it follows the frame's corners.
            let mark = mark.drawn(px(0.), move |at| {
                let corners = Corners { top_left: near, bottom_left: near, top_right: far, bottom_right: far };
                let under = Edges { bottom: line, ..Default::default() };
                quad(at, corners, wash, under, accent, BorderStyle::Solid)
            });
            return roving::pick_keys(frame.refine_style(&style).child(mark).children(tabs), handles, on_pick);
        }
        let gap = t.u(1.);
        if vertical {
            let strip = root.flex().flex_col().gap(gap).overflow_y_scroll();
            let (radius, wash) = (t.radius(Radius::Sm), c.accent.soft);
            let mark = mark.drawn(px(0.), move |at| {
                let side = Edges { left: line, ..Default::default() };
                quad(at, radius, wash, side, accent, BorderStyle::Solid)
            });
            return roving::pick_keys(strip.refine_style(&style).child(mark).children(tabs), handles, on_pick);
        }
        // The hairline stays put while the tabs scroll under it.
        let scroller = div().id((id.clone(), "scroll")).flex().flex_1().min_w_0().gap(gap);
        // A filled strip shares its width and never scrolls, however narrow.
        let scroller = match fill {
            true => scroller,
            false => {
                let handle = scroll_to(&id, Some(current).filter(|at| *at <= last), window, cx);
                scroller.overflow_x_scroll().track_scroll(&handle)
            }
        };
        let mark = mark.drawn(px(0.), move |at| {
            let under = Edges { bottom: line, ..Default::default() };
            quad(at, px(0.), transparent_black(), under, accent, BorderStyle::Solid)
        });
        let strip =
            root.relative().flex().child(hairline.left_0().right_0().bottom_0().h(px(1.))).child(scroller.children(tabs).child(mark));
        roving::pick_keys(strip.refine_style(&style), handles, on_pick)
    }
}

/// The scroll handle of strip `id`, asked to reveal tab `current` the first time and whenever the pick changes: a drag
/// away from an unchanged pick is left alone.
fn scroll_to(id: &ElementId, current: Option<usize>, window: &mut Window, cx: &mut App) -> ScrollHandle {
    let state = window.use_keyed_state((id.clone(), "scroll"), cx, |_, _| (ScrollHandle::new(), None));
    state.update(cx, |(handle, seen), _| {
        if *seen != current {
            *seen = current;
            if let Some(at) = current {
                handle.scroll_to_item(at);
            }
        }
        handle.clone()
    })
}

#[cfg(test)]
mod tests {
    use super::tabs;

    #[test]
    fn each_live_call_marks_one_more_tab_once() {
        let strip = tabs("engines", "Engines", ["A", "B", "C"], 0, |_, _, _| {}).live(2).live(0).live(2);
        assert_eq!(strip.live.len(), 2);
        assert!(strip.live.contains(&0) && strip.live.contains(&2));
    }
}
