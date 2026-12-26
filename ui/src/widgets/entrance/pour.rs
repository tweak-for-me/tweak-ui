//! A popup that pours out of its trigger: the choreography. The renderer draws each frame of it (`Window::paint_morph`).

use std::time::Duration;

use gpui_kit::{
    App, Bounds, Morph, Pixels, Size, Window,
    base::motion::{Easing, ReducedMotion, Transition, TransitionState},
    point, px, size,
};

use crate::{
    Radius,
    motion::{full, smooth},
    tokens,
};

/// How long a way takes, in and back, and how it goes back.
pub(super) struct Pace {
    pub times: [Duration; 2],
    pub back: Easing,
}

pub(super) const WAY: Pace = Pace { times: [Duration::from_millis(400), Duration::from_millis(280)], back: Easing::EaseOut };
/// The same for one that has no way to go.
pub(super) const IN_PLACE: Pace = Pace { times: [Duration::from_millis(300), Duration::from_millis(220)], back: Easing::EaseOut };

/// A press's own size, for a popup that opens at a point.
const TOUCH: Pixels = px(14.);
/// How far the root and the drop run together.
const NECK: Pixels = px(40.);
/// How far past its end a `spring` goes, of its way, and the most an edge may.
const PAST: f32 = 0.059;
const SPILL: Pixels = px(18.);
/// A drop in flight, at least and at most, however large what it fell from.
const BEAD: [Pixels; 2] = [px(44.), px(68.)];

/// How far the popup of `state` has come, 0 to 1, by `pace`; `fresh`, it sets out now. Opening, the progress is even: the pace is
/// the way's own. Going back, its last third, which only settles, is over at once. Turned around, it goes on from where
/// it is.
pub(super) fn progress(state: &TransitionState<f32>, pace: Pace, fresh: bool, on: bool, window: &mut Window, cx: &mut App) -> f32 {
    let (time, easing) = if on { (pace.times[0], Easing::Linear) } else { (pace.times[1], pace.back) };
    // Motion turned down while it was open: it goes at once.
    let time = if full(cx) { time } else { Duration::ZERO };
    let way = Transition::new(time).easing(easing).reduced_motion(ReducedMotion::Finish);
    if fresh {
        // One that is open when first drawn comes in all the same.
        state.sample(0., way.clone(), window, cx);
    }
    state.sample(f32::from(on), way, window, cx).value
}

/// How far the popup itself has taken over from the drop.
pub(super) fn settled(t: f32) -> f32 {
    smooth((t - 0.86) / 0.14)
}

/// Goes a little past its end and comes back.
fn spring(at: f32) -> f32 {
    let at = at.clamp(0., 1.);
    let left = (-6.6 * at).exp() * ((7.4 * at).cos() + 0.6 * (7.4 * at).sin());
    1. - left * (1. - at * at * at)
}

fn between(from: Pixels, to: Pixels, at: f32) -> Pixels {
    from + (to - from) * at
}

/// `between` for an edge on a `spring`: a long way does not fling it far past its end.
fn sprung(from: Pixels, to: Pixels, at: f32) -> Pixels {
    let past = (to - from) * (at - 1.).max(0.);
    let most = (to - from).abs() * PAST;
    between(from, to, at.min(1.)) + past * if most > SPILL { SPILL / most } else { 1. }
}

/// Two edges no nearer than most of `least`: springing past their ends, those of a drop that shrinks would cross.
fn kept(low: Pixels, high: Pixels, least: Pixels) -> (Pixels, Pixels) {
    let short = (least * 0.8 - (high - low)).max(px(0.)) / 2.;
    (low - short, high + short)
}

/// Whether `to` is at a side of `from`, not over or under it.
fn beside(from: Bounds<Pixels>, to: Bounds<Pixels>) -> bool {
    to.left() >= from.right() || to.right() <= from.left()
}

/// What of a trigger a popup beside it leaves: the end next to it, as long as it is tall.
fn near_end(mut from: Bounds<Pixels>, to: Bounds<Pixels>) -> Bounds<Pixels> {
    let long = from.size.width.min(from.size.height);
    if to.left() >= from.right() {
        from.origin.x = from.right() - long;
    }
    from.size.width = long;
    from
}

/// Frame `t` of the way from `from` to `to`.
fn way(from: Bounds<Pixels>, to: Bounds<Pixels>, radii: [Pixels; 2], t: f32) -> Morph {
    let (lead, lag) = (spring(t / 0.84), spring((t - 0.12) / 0.74));
    // The edges that go outward pull the drop, those that follow them are pulled: it stretches, then catches up.
    let low = |from: Pixels, to: Pixels| sprung(from, to, if to < from { lead } else { lag });
    let high = |from: Pixels, to: Pixels| sprung(from, to, if to > from { lead } else { lag });
    let across = kept(low(from.left(), to.left()), high(from.right(), to.right()), from.size.width.min(to.size.width));
    let down = kept(low(from.top(), to.top()), high(from.bottom(), to.bottom()), from.size.height.min(to.size.height));
    let drop = Bounds::from_corners(point(across.0, down.0), point(across.1, down.1));
    let [from_radius, to_radius] = radii;
    let round = drop.size.width.min(drop.size.height) / 2.;
    let bulge = smooth(t / 0.14) * (1. - smooth((t - 0.14) / 0.46));

    let resting = between(from_radius, to_radius, smooth(t / 0.6));
    Morph {
        root: sinking(from, to, smooth(t / 0.42)),
        root_radius: from_radius,
        popup: to,
        popup_radius: to_radius,
        drop,
        drop_radius: between(resting, round.min(px(44.)), bulge),
        blend: NECK * (smooth(t / 0.08) * (1. - smooth((t - 0.34) / 0.16))),
        fill: smooth((t - 0.02) / 0.15),
        reveal: ((t - 0.04) / 0.54).clamp(0., 1.),
        heat: smooth(t / 0.1) * (1. - smooth((t - 0.34) / 0.46)),
        settle: settled(t),
        ..Default::default()
    }
}

/// What is left of the trigger `from`: it sinks into its edge that faces the popup, and the neck thins to nothing with it.
fn sinking(from: Bounds<Pixels>, to: Bounds<Pixels>, gone: f32) -> Bounds<Pixels> {
    let (sunk, thin) = (from.size.map(|side| side * gone), from.size.map(|side| side * (gone * 0.42)));
    let mut root = from;
    if beside(from, to) {
        root.size.width -= sunk.width;
        root.size.height -= thin.height * 2.;
        root.origin.y += thin.height;
        root.origin.x += if to.left() >= from.right() { sunk.width } else { px(0.) };
    } else {
        root.size.height -= sunk.height;
        root.size.width -= thin.width * 2.;
        root.origin.x += thin.width;
        root.origin.y += if to.center().y > from.center().y { sunk.height } else { px(0.) };
    }
    root
}

/// Whether `to` is too far from `from` for the two to run together.
fn far(from: Bounds<Pixels>, to: Bounds<Pixels>) -> bool {
    !from.dilate(NECK).intersects(&to)
}

/// `way` to a popup far off, a dialog: a drop wells up on the trigger, breaks off, flies there and spreads out.
fn flight(from: Bounds<Pixels>, to: Bounds<Pixels>, radii: [Pixels; 2], t: f32) -> Morph {
    let (gone, spread) = (smooth((t - 0.06) / 0.56), spring((t - 0.3) / 0.62));
    // Drawn out along its way while it is fast, its tail behind it.
    let pull = 0.88 * gone * (1. - gone) * (1. - spread).clamp(0., 1.);
    let bead = from.size.width.min(from.size.height).max(BEAD[0]).min(BEAD[1]);
    let round = smooth(t / 0.24);
    let along = |from: Pixels, to: Pixels, way: Pixels| sprung(between(from, bead, round), to, spread) + way.abs() * pull;
    let way = to.center() - from.center();
    let size = size(along(from.size.width, to.size.width, way.x), along(from.size.height, to.size.height, way.y));
    let drop = Bounds::centered_at(from.center() + way * (gone - pull / 2.), size);
    let [from_radius, to_radius] = radii;
    let bulge = smooth(t / 0.16) * (1. - smooth((t - 0.4) / 0.42));
    let resting = between(from_radius, to_radius, smooth(t / 0.6));
    Morph {
        root: sinking(from, to, smooth(t / 0.36)),
        root_radius: from_radius,
        popup: to,
        popup_radius: to_radius,
        drop,
        drop_radius: between(resting, (size.width.min(size.height) / 2.).min(px(90.)), bulge),
        blend: NECK * (smooth(t / 0.08) * (1. - smooth((t - 0.3) / 0.12))),
        // Glass with a body to it on the way, the card's face as it spreads.
        fill: 0.45 * smooth((t - 0.02) / 0.15) + 0.55 * smooth((t - 0.26) / 0.26),
        reveal: ((t - 0.3) / 0.5).clamp(0., 1.),
        heat: smooth(t / 0.1) * (1. - smooth((t - 0.44) / 0.4)),
        settle: settled(t),
        ..Default::default()
    }
}

/// `way` with nothing to come out of: a drop wells up in the middle of `to` and spreads, sideways first.
fn welling(to: Bounds<Pixels>, radius: Pixels, t: f32) -> Morph {
    let size = size(sprung(px(0.), to.size.width, spring(t / 0.72)), sprung(px(0.), to.size.height, spring(t / 0.86)));
    let round = (size.width.min(size.height) / 2.).min(px(90.));
    Morph {
        root: Bounds::centered_at(to.center(), Size::default()),
        popup: to,
        popup_radius: radius,
        drop: Bounds::centered_at(to.center(), size),
        drop_radius: between(round, radius, smooth((t - 0.24) / 0.5)),
        fill: smooth(t / 0.2),
        reveal: ((t - 0.1) / 0.6).clamp(0., 1.),
        heat: smooth(t / 0.1) * (1. - smooth((t - 0.34) / 0.46)),
        settle: settled(t),
        ..Default::default()
    }
}

/// `morph` of a popup that comes to lie over its trigger: what is left of that would show in it as a hole.
fn rootless(morph: Morph, from: Bounds<Pixels>) -> Morph {
    Morph { root: Bounds::centered_at(from.center(), Size::default()), blend: px(0.), ..morph }
}

/// The frame `at` of the way from the trigger `from`, if there is one, to the popup `to`, whose corners are `pop`.
pub(super) fn frame(from: Option<Bounds<Pixels>>, to: Bounds<Pixels>, pop: Pixels, at: f32, cx: &App) -> Morph {
    let t = tokens(cx);
    let (base, glow) = (t.radius(Radius::Base), t.color.accent.base);
    let Some(from) = from else { return Morph { glow, ..welling(to, pop, at) } };
    let point_like = from.size.width < TOUCH;
    let from = match from {
        from if point_like => from.dilate(TOUCH / 2.),
        from if beside(from, to) => near_end(from, to),
        from => from,
    };
    let moves = if far(from, to) { flight } else { way };
    let morph = moves(from, to, [if point_like { TOUCH } else { base }, pop], at);
    Morph { glow, ..if !point_like && to.contains(&from.center()) { rootless(morph, from) } else { morph } }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_way_starts_at_the_trigger_and_ends_as_the_popup() {
        let from = Bounds::new(point(px(100.), px(100.)), size(px(80.), px(30.)));
        let below = Bounds::new(point(px(100.), px(138.)), size(px(200.), px(300.)));
        let above = Bounds::new(point(px(40.), px(10.)), size(px(200.), px(84.)));
        let right = Bounds::new(point(px(190.), px(96.)), size(px(200.), px(84.)));
        let dialog = Bounds::new(point(px(400.), px(300.)), size(px(560.), px(240.)));
        for (moves, to) in [(way as fn(_, _, _, _) -> _, below), (way, above), (way, right), (flight, dialog)] {
            let radii = [px(6.), px(10.)];
            let (start, end): (Morph, Morph) = (moves(from, to, radii, 0.), moves(from, to, radii, 1.));
            assert_eq!(far(from, to), to == dialog);
            assert_eq!((start.drop, start.root, start.drop_radius), (from, from, px(6.)));
            assert_eq!((start.fill, start.reveal, start.heat, start.settle), (0., 0., 0., 0.));
            assert_eq!((end.drop, end.drop_radius, end.blend), (to, px(10.), px(0.)));
            assert_eq!((end.fill, end.reveal, end.heat, end.settle), (1., 1., 0., 1.));
        }
    }

    #[test]
    fn a_drop_with_no_trigger_wells_up_in_the_middle_and_ends_as_the_popup() {
        let to = Bounds::new(point(px(400.), px(300.)), size(px(560.), px(240.)));
        let (start, end) = (welling(to, px(10.), 0.), welling(to, px(10.), 1.));
        assert_eq!((start.drop, start.fill, start.settle), (Bounds::centered_at(to.center(), Size::default()), 0., 0.));
        assert_eq!((end.drop, end.drop_radius, end.fill, end.reveal, end.heat, end.settle), (to, px(10.), 1., 1., 0., 1.));
        for step in 0..=100 {
            let morph = welling(to, px(10.), step as f32 / 100.);
            assert!(morph.drop.center() == to.center() && morph.blend == px(0.), "{step}: {morph:?}");
        }
    }

    #[test]
    fn a_drop_much_narrower_than_its_trigger_does_not_turn_inside_out() {
        let trigger = Bounds::new(point(px(0.), px(100.)), size(px(1000.), px(30.)));
        let popup = Bounds::new(point(px(0.), px(138.)), size(px(40.), px(84.)));
        for (from, to) in [(trigger, popup), (popup, trigger)] {
            for step in 0..=100 {
                let drop = way(from, to, [px(6.), px(10.)], step as f32 / 100.).drop;
                assert!(drop.size.width > px(30.) && drop.size.height > px(20.), "{step}: {drop:?}");
            }
        }
    }

    #[test]
    fn a_large_popup_stays_by_its_edges_and_has_no_hole_where_its_trigger_was() {
        let cx = crate::testing::app();
        let picture = Bounds::new(point(px(1100.), px(300.)), size(px(280.), px(200.)));
        let window = Bounds::new(point(px(40.), px(40.)), size(px(1360.), px(940.)));
        for from in [Some(picture), None] {
            for step in 0..=100 {
                let morph = cx.update(|cx| frame(from, window, px(0.), step as f32 / 100., cx));
                assert!(morph.blend == px(0.) && morph.root.size == Size::default(), "{step}: {morph:?}");
                assert!(step > 0 || from.is_none_or(|from| morph.drop == from));
                assert!(window.dilate(SPILL + px(1.)).contains(&morph.drop.origin), "{step}: {morph:?}");
            }
        }
    }

    #[test]
    fn a_popup_beside_a_row_leaves_the_rows_near_end() {
        let row = Bounds::new(point(px(100.), px(100.)), size(px(200.), px(30.)));
        let (right, left) = (row.right() + px(11.), row.left() - px(11.) - px(180.));
        for (x, end) in [(right, px(270.)), (left, px(100.))] {
            let to = Bounds::new(point(x, px(95.)), size(px(180.), px(120.)));
            let from = near_end(row, to);
            assert_eq!(from, Bounds::new(point(end, px(100.)), size(px(30.), px(30.))));
            let root = way(from, to, [px(6.), px(10.)], 0.3).root;
            let (faced, kept) = if x == right { (from.right(), root.right()) } else { (from.left(), root.left()) };
            assert_eq!(faced, kept, "it sinks into the edge that faces the popup");
            assert!(root.size.width < from.size.width && root.center().y == from.center().y);
        }
    }
}
