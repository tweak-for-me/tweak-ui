use std::time::Duration;

use gpui_kit::base::StyledExt;
use gpui_kit::component::progress::ProgressCircle;
use gpui_kit::{App, Div, ElementId, Hsla, Role as Aria, SharedString, Stateful, Window, div, pattern_slash, prelude::*, relative, zoom};

use crate::{
    Role,
    motion::cycle,
    scaled, tokens,
    widgets::forward::{bare, element},
};

const HEIGHT: f32 = 6.;
const THIN: f32 = 4.;
/// A hatched fill's stripes: their width and where the next begins.
const STRIPE: (f32, f32) = (3., 6.);
/// The waiting segment's width, as a share of the track, and how long it takes to cross.
const WAITING: f32 = 0.4;
const CROSSING: Duration = Duration::from_millis(1400);

/// What a part of a bar, or a legend's mark for it, is filled with.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Shade {
    Solid(Hsla),
    /// Diagonal stripes of the color on the track: what is the user's own, apart from what the app keeps.
    Hatched(Hsla),
}

impl From<Hsla> for Shade {
    fn from(color: Hsla) -> Self {
        Self::Solid(color)
    }
}

impl Shade {
    fn fill(self, cell: Div) -> Div {
        match self {
            Self::Solid(color) => cell.bg(color),
            Self::Hatched(color) => cell.bg(pattern_slash(color, STRIPE.0 * zoom(), STRIPE.1 * zoom())),
        }
    }

    /// A legend's mark: a `side` px square of it.
    pub fn square(self, side: f32) -> Div {
        self.fill(div().size(scaled(side)).flex_none())
    }
}

/// What the bar shows.
enum Bar {
    Value(f32),
    /// Shares of the whole, each in its own shade.
    Parts(Vec<(f32, Shade)>),
    Waiting,
}

/// A task's progress named `name`: a track and its fill. A value from 0 to 1, or the parts of a whole (`parts`), or a wait
/// whose end is not known (`indeterminate`).
#[derive(IntoElement)]
pub struct Progress {
    id: ElementId,
    bar: Bar,
    role: Role,
    thin: bool,
    root: Stateful<Div>,
}

pub fn progress(id: impl Into<ElementId>, name: impl Into<SharedString>, value: f32) -> Progress {
    let id = id.into();
    let root = div().id(id.clone()).role(Aria::ProgressIndicator).aria_label(name);
    Progress { root, id, bar: Bar::Value(value.clamp(0., 1.)), role: Role::Accent, thin: false }
}

/// `progress` as a ring `side` px across, filled clockwise from the top; its children stand in its middle.
pub fn progress_ring(id: impl Into<ElementId>, name: impl Into<SharedString>, value: f32, side: f32, cx: &App) -> ProgressCircle {
    let ring = ProgressCircle::new(id).accessibility_label(name).value(value * 100.);
    ring.color(tokens(cx).color.accent.base).size(scaled(side))
}

impl Progress {
    /// The fill's tone, the accent's by default.
    pub fn role(mut self, role: Role) -> Self {
        self.role = role;
        self
    }

    /// A thinner track (4 px, not 6): a bar that sits under a line of text, in a row.
    pub fn thin(mut self) -> Self {
        self.thin = true;
        self
    }

    /// The bar is a whole in parts, each a share of it in its own shade (a color, or `Shade::Hatched`), in order (a
    /// storage bar's kinds); what the shares leave over is the track. Shares past the whole are cut.
    pub fn parts(mut self, parts: impl IntoIterator<Item = (f32, impl Into<Shade>)>) -> Self {
        let mut left = 1.;
        let parts = parts
            .into_iter()
            .map(|(share, shade)| {
                let share = share.clamp(0., left);
                left -= share;
                (share, shade.into())
            })
            .collect();
        self.bar = Bar::Parts(parts);
        self
    }

    /// Its end is not known: a segment crosses the track to and fro while motion is full; else it rests in the middle.
    pub fn indeterminate(mut self) -> Self {
        self.bar = Bar::Waiting;
        self
    }
}

element!(Progress, root, stateful);

/// Where the waiting segment's left edge is, as a share of the track, for a loop at `at` (0 to 1): from just off the
/// left to just off the right.
fn sweep(at: f32) -> f32 {
    -WAITING + (1. + WAITING) * at
}

impl RenderOnce for Progress {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let Self { id, bar, role, thin, root } = self;
        let (root, style) = bare(root);
        let at = matches!(bar, Bar::Waiting).then(|| cycle((id.clone(), "wait"), CROSSING, window, cx)).flatten();
        let t = tokens(cx);
        let c = t.color;
        let height = t.px(if thin { THIN } else { HEIGHT });
        let pill = height / 2.;
        let track = root.aria_min_numeric_value(0.).aria_max_numeric_value(1.).h(height).w_full().rounded(pill).bg(c.stroke_2);
        let track = match bar {
            Bar::Value(value) => {
                track.aria_numeric_value(f64::from(value)).child(div().h_full().w(relative(value)).rounded(pill).bg(c.tone(role).base))
            }
            Bar::Parts(parts) => {
                let whole = parts.iter().map(|(share, _)| share).sum::<f32>();
                let fills = parts.into_iter().map(|(share, shade)| shade.fill(div().h_full().w(relative(share))));
                track.aria_numeric_value(f64::from(whole)).overflow_hidden().flex().children(fills)
            }
            Bar::Waiting => {
                let left = sweep(at.unwrap_or(0.5));
                let segment =
                    div().absolute().top_0().h_full().left(relative(left)).w(relative(WAITING)).rounded(pill).bg(c.tone(role).base);
                track.relative().overflow_hidden().child(segment)
            }
        };
        track.refine_style(&style)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parts_past_the_whole_are_cut_and_the_rest_is_the_track() {
        let any = Hsla::default();
        let Bar::Parts(parts) = progress("p", "Storage", 0.).parts([(0.7, any), (0.6, any), (0.3, any)]).bar else { panic!("parts") };
        let shares: Vec<f32> = parts.iter().map(|(share, _)| *share).collect();
        assert!((shares[0] - 0.7).abs() < 1e-6 && (shares[1] - 0.3).abs() < 1e-6 && shares[2].abs() < 1e-6, "{shares:?}");
    }

    #[test]
    fn a_color_is_a_solid_shade_and_a_hatched_part_keeps_its_own() {
        let any = Hsla::default();
        assert_eq!(Shade::from(any), Shade::Solid(any));
        let Bar::Parts(parts) = progress("p", "Storage", 0.).parts([(0.5, Shade::Hatched(any))]).bar else { panic!("parts") };
        assert_eq!(parts[0].1, Shade::Hatched(any));
    }

    #[test]
    fn the_waiting_segment_enters_from_off_the_left_and_leaves_off_the_right() {
        assert!(sweep(0.) + WAITING <= 0., "starts outside");
        assert!(sweep(1.) >= 1., "ends outside");
        assert!((sweep(0.5) - (1. - WAITING) / 2.).abs() < 1e-6, "and is in the middle halfway, where it rests when still");
    }
}
