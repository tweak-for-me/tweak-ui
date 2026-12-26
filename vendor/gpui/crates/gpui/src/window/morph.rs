//! Fork: a popup that grows out of what opened it. The popup is painted in place; the renderer keeps what lay under it
//! and draws the way from one to the other.

use super::*;
use crate::{DrawOrder, Primitive};

/// One frame of the way: how it moves is the caller's, how it looks the renderer's. Lengths are logical pixels.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Morph {
    /// The box it leaves, and what of it still holds on to the drop.
    pub root: Bounds<Pixels>,
    #[expect(missing_docs)]
    pub root_radius: Pixels,
    /// The box the popup is painted in.
    pub popup: Bounds<Pixels>,
    #[expect(missing_docs)]
    pub popup_radius: Pixels,
    /// The drop now.
    pub drop: Bounds<Pixels>,
    #[expect(missing_docs)]
    pub drop_radius: Pixels,
    /// How far apart the root and the drop still run together; 0 not at all.
    pub blend: Pixels,
    /// How much of the drop is the popup's face, not glass over the page: 0 to 1.
    pub fill: f32,
    /// How far the popup's content has come into focus: 0 to 1, the rows nearest the root first.
    pub reveal: f32,
    /// How strongly the edge glows and bends the light: 0 to 1.
    pub heat: f32,
    /// How far the popup itself has taken over from the drop: 0 to 1, once the drop is where the popup is.
    pub settle: f32,
    #[expect(missing_docs)]
    pub glow: Hsla,
    /// Drawn into the root as through a funnel, not as a drop: of the above only the boxes and the popup's radius count.
    pub funnel: Option<Funnel>,
}

/// How far a popup is into its root.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Funnel {
    /// How far its sides are bent to the root's: 0 to 1.
    pub bend: f32,
    /// How far it has slid in: 0 to 1, all of it.
    pub pull: f32,
}

/// How far past the shapes the renderer draws: the bend and the shadow, the popup's own too.
const REACH: Pixels = px(128.);

#[derive(Clone, Copy, Debug)]
#[doc(hidden)]
pub struct PaintMorph {
    pub order: DrawOrder,
    pub reach: Bounds<ScaledPixels>,
    pub content_mask: ContentMask<ScaledPixels>,
    /// None: keeps what lies under the popup, which is painted next.
    pub shape: Option<MorphShape>,
}

/// `Morph` in device pixels.
#[repr(C)]
#[derive(Clone, Copy, Debug)]
#[doc(hidden)]
pub struct MorphShape {
    pub root: Bounds<ScaledPixels>,
    pub popup: Bounds<ScaledPixels>,
    pub drop: Bounds<ScaledPixels>,
    pub root_radius: ScaledPixels,
    pub popup_radius: ScaledPixels,
    pub drop_radius: ScaledPixels,
    pub blend: ScaledPixels,
    pub glow: [f32; 4],
    pub fill: f32,
    pub reveal: f32,
    pub heat: f32,
    pub settle: f32,
    pub scale: f32,
    /// Under 0: not a funnel.
    pub bend: f32,
    pub pull: f32,
    pub pad: f32,
}

impl Window {
    /// Runs `f`, a prepaint or a paint, with the focus outlines inside at `opacity`: they are drawn after all else, in
    /// place, so over what is still on its way there.
    pub fn with_outlines<R>(&mut self, opacity: f32, f: impl FnOnce(&mut Self) -> R) -> R {
        let outer = mem::replace(&mut self.outlines, opacity);
        let result = f(self);
        self.outlines = outer;
        result
    }

    /// Runs `f`, a prepaint or a paint, for elements that are drawn and take no input: the pointer finds what is under
    /// them, Tab passes them by, and no listener of theirs hears a press, a key, an action or assistive tech.
    pub fn with_inert<R>(&mut self, inert: bool, f: impl FnOnce(&mut Self) -> R) -> R {
        let outer = self.inert;
        self.inert |= inert;
        let result = f(self);
        self.inert = outer;
        result
    }

    /// The box of the control clicked, by a press or a key, while its listeners and what they defer run: for what the
    /// click opens elsewhere to come out of. None for what opens later.
    pub fn clicked_on(&self) -> Option<Bounds<Pixels>> {
        self.clicked_on
    }

    pub(crate) fn answer_click(&mut self, control: &Hitbox, cx: &mut App, listeners: impl FnOnce(&mut Self, &mut App)) {
        self.clicked_on = Some(control.bounds.intersect(&control.content_mask.bounds));
        listeners(self, cx);
        // What the listeners deferred runs first.
        self.defer(cx, |window, _| window.clicked_on = None);
    }

    /// Whether [`Self::paint_morph`] morphs here, or only paints the popup.
    pub fn draws_morphs(&self) -> bool {
        self.platform_window.supports_effects()
    }

    /// Paints `popup` as `morph` says: `popup` paints it in place, whole, and its hitboxes are where it will come to.
    /// Call it in a deferred draw of the popup's own: not in a `paint_layer`, nor in another morph.
    pub fn paint_morph(&mut self, morph: Morph, popup: impl FnOnce(&mut Self)) {
        self.invalidator.debug_assert_paint();
        if !self.draws_morphs() {
            return popup(self);
        }
        let scale = self.scale_factor();
        let reach = [morph.popup, morph.drop]
            .into_iter()
            .fold(morph.root, |all, one| all.union(&one))
            .dilate(REACH);
        let under = PaintMorph {
            order: 0,
            reach: self.cover_bounds(reach),
            content_mask: self.snapped_content_mask(),
            shape: None,
        };
        self.next_frame.scene.insert_primitive(Primitive::Morph(under));
        popup(self);
        let glow = crate::Rgba::from(morph.glow);
        let funnel = morph.funnel.unwrap_or(Funnel { bend: -1., pull: 0. });
        let shape = MorphShape {
            root: morph.root.scale(scale),
            // Where the popup's own quads end, so that the last frame is the popup's.
            popup: self.snap_bounds(morph.popup),
            drop: morph.drop.scale(scale),
            root_radius: morph.root_radius.scale(scale),
            popup_radius: morph.popup_radius.scale(scale),
            drop_radius: morph.drop_radius.scale(scale),
            blend: morph.blend.scale(scale),
            glow: [glow.r, glow.g, glow.b, glow.a],
            fill: morph.fill,
            reveal: morph.reveal,
            heat: morph.heat,
            settle: morph.settle,
            scale,
            bend: funnel.bend,
            pull: funnel.pull,
            pad: 0.,
        };
        let over = PaintMorph { shape: Some(shape), ..under };
        self.next_frame.scene.insert_primitive(Primitive::Morph(over));
    }
}
