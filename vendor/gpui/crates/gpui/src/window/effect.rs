//! Fork: procedural layers. A renderer draws them from the window's effect clock, so they move with no view drawn again.

use super::*;
use crate::{DrawOrder, Primitive, Rgba};
use gpui_util::collections::{FxBuildHasher, FxHashMap};
use std::hash::BuildHasher as _;

/// One procedural layer. Lengths are logical pixels.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum EffectLayer {
    /// A night sky over the color `page`, with slow curtains of light.
    Sky {
        #[expect(missing_docs)]
        page: Rgba,
    },
    /// Falling flakes.
    Snow {
        #[expect(missing_docs)]
        count: u32,
        /// Tells the flakes of two layers apart.
        seed: u32,
        /// The part of the height by which they are gone; 0 never.
        melt: f32,
        /// How far down a line of lamps lights them; 0 none.
        lamps: f32,
    },
    /// Snow lying on the top edge of the bounds, whose corners are `radius` round.
    Cap {
        #[expect(missing_docs)]
        depth: Pixels,
        #[expect(missing_docs)]
        radius: Pixels,
    },
    /// A string of lights along the top edge of the bounds, hooked every `bulbs`.
    Garland {
        #[expect(missing_docs)]
        spacing: Pixels,
        #[expect(missing_docs)]
        sag: Pixels,
        #[expect(missing_docs)]
        bulbs: u32,
    },
}

/// The shader reads the number.
#[repr(u32)]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[doc(hidden)]
pub enum EffectKind {
    Sky,
    Snow,
    Cap,
    Garland,
    Shader,
}

/// Fork: a host-compiled effect. The vertex and pixel shaders share b2 (`LayerParams`).
#[derive(Clone, Debug)]
pub struct EffectShader {
    /// Locally compiled SM5 code. Never pass bytes supplied by a package.
    pub vertex: Arc<[u8]>,
    /// Returns premultiplied sRGB.
    pub pixel: Arc<[u8]>,
    /// The vertex shader places this many strips of four vertices.
    pub count: u32,
    /// Accent, page, ink and panel, straight sRGB.
    pub colors: [[f32; 4]; 4],
    /// Parameters supplied by the host.
    pub numbers: [f32; 16],
}

/// Fork: one stack of shader layers per style slot. Refresh windows when replacing it.
#[derive(Default)]
pub struct EffectShaders(pub Vec<Vec<Arc<EffectShader>>>);

impl crate::Global for EffectShaders {}

#[derive(Clone, Debug)]
#[doc(hidden)]
pub struct PaintEffect {
    pub order: DrawOrder,
    /// Its bounds with what it paints outside them.
    pub reach: Bounds<ScaledPixels>,
    pub bounds: Bounds<ScaledPixels>,
    pub content_mask: ContentMask<ScaledPixels>,
    pub kind: EffectKind,
    pub shader: Option<Arc<EffectShader>>,
    pub count: u32,
    pub params: [f32; 4],
    pub opacity: f32,
    pub scale: f32,
}

/// Where the effects of a window are in time, and the pointer that stirs them; device pixels.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
#[doc(hidden)]
pub struct EffectClock {
    pub time: f32,
    pub pointer: [f32; 2],
    pub wind: [f32; 2],
}

/// Runs only while the effects move, so they go on from where they stood.
#[derive(Default)]
pub(super) struct EffectTicker {
    clock: EffectClock,
    last: Option<Instant>,
    held: bool,
    /// How many caps of the frame being painted share an id path.
    turns: FxHashMap<u64, u32>,
}

/// The pacer drops to every second refresh of a display slower than twice this, so 60 would be 37 on a 75 Hz one.
const FRAME: Duration = Duration::from_nanos(1_000_000_000 / 75);
/// An `f32` of seconds steps coarser than a frame's motion after many hours, so the clock goes round.
const LAP: f32 = 4. * 3600.;
/// Past what effects do only once, as they start: the least a held clock shows, and where a lap begins again.
const SETTLED: f32 = 5.;
const LONGEST_TICK: f32 = 0.1;

impl EffectTicker {
    /// `still`: nothing in the window may move; `moving`: they do now.
    fn tick(
        &mut self,
        now: Instant,
        still: bool,
        moving: bool,
        pointer: Point<ScaledPixels>,
    ) -> EffectClock {
        let elapsed = self
            .last
            .map_or(0., |last| (now - last).as_secs_f32().min(LONGEST_TICK));
        self.last = moving.then_some(now);
        let clock = &mut self.clock;
        if still {
            clock.time = clock.time.max(SETTLED);
        } else if moving {
            clock.time += elapsed;
            if clock.time > LAP {
                clock.time += SETTLED - LAP;
            }
            let (follow, settle) = (1. - (-elapsed * 9.).exp(), (-elapsed * 1.9).exp());
            for (axis, to) in [pointer.x.0, pointer.y.0].into_iter().enumerate() {
                let step = (to - clock.pointer[axis]) * follow;
                clock.pointer[axis] += step;
                clock.wind[axis] = (clock.wind[axis] * settle + step * 0.8).clamp(-140., 140.);
            }
        }
        self.clock
    }
}

impl Window {
    /// Holds the window's effects still. They also stand still in an inactive window and with [`App::reduce_motion`].
    pub fn hold_effects(&mut self, hold: bool) {
        if self.effects.held != hold {
            self.effects.held = hold;
            self.refresh();
        }
    }

    fn effects_still(&self, cx: &App) -> bool {
        self.effects.held || cx.reduce_motion()
    }

    /// The frame is painted; the pace of its effects, `None` while they stand still.
    pub(super) fn finish_effects(&mut self, cx: &App) -> Option<Duration> {
        self.effects.turns.clear();
        self.effect_interval(cx)
    }

    fn effect_interval(&self, cx: &App) -> Option<Duration> {
        let moving = !self.rendered_frame.scene.effects.is_empty()
            && self.active.get()
            && !self.effects_still(cx);
        moving.then_some(FRAME)
    }

    pub(super) fn advance_effects(&mut self, cx: &App) {
        if self.rendered_frame.scene.effects.is_empty() {
            return;
        }
        let (still, moving) = (self.effects_still(cx), self.effect_interval(cx).is_some());
        let pointer = self.mouse_position.scale(self.scale_factor());
        self.rendered_frame.scene.effect_clock =
            self.effects
                .tick(cx.background_executor().now(), still, moving, pointer);
    }

    /// Paints a procedural layer over what is there. A renderer that cannot draw one paints nothing.
    pub fn paint_effect(&mut self, bounds: Bounds<Pixels>, layer: EffectLayer) {
        self.invalidator.debug_assert_paint();
        if bounds.is_empty() || !self.platform_window.supports_effects() {
            return;
        }
        let (kind, count, params, reach) = match layer {
            EffectLayer::Sky { page } => {
                let strips = (bounds.size.width / px(8.)).ceil();
                (
                    EffectKind::Sky,
                    strips as u32,
                    [page.r, page.g, page.b, strips],
                    Edges::default(),
                )
            }
            EffectLayer::Snow {
                count,
                seed,
                melt,
                lamps,
            } => (
                EffectKind::Snow,
                count,
                [seed as f32, melt, lamps, 0.],
                Edges::default(),
            ),
            EffectLayer::Cap { depth, radius } => {
                // Only the top edge, down to where the corners end.
                let reach = Edges {
                    top: depth + px(3.),
                    right: px(3.),
                    bottom: radius + px(11.) - bounds.size.height,
                    left: px(3.),
                };
                let (place, turn) = self.drift_place();
                (EffectKind::Cap, 1, [radius.0, depth.0, place, turn], reach)
            }
            EffectLayer::Garland {
                spacing,
                sag,
                bulbs,
            } => {
                let count = (bounds.size.width / spacing).round() as u32;
                let reach = Edges {
                    top: px(6.),
                    right: px(30.),
                    bottom: sag + px(42.),
                    left: px(30.),
                };
                (
                    EffectKind::Garland,
                    count,
                    [spacing.0, sag.0, bulbs as f32, 0.],
                    reach,
                )
            }
        };
        if count == 0 {
            return;
        }
        let painted = PaintEffect {
            order: 0,
            reach: self.cover_bounds(bounds.extend(reach)),
            bounds: self.snap_bounds(bounds),
            content_mask: self.snapped_content_mask(),
            kind,
            shader: None,
            count,
            params,
            opacity: self.element_opacity(),
            scale: self.scale_factor(),
        };
        self.next_frame
            .scene
            .insert_primitive(Primitive::Effect(painted));
    }

    /// Fork: paint a host's shader stack in order, between the fill and content of a styled face.
    pub fn paint_shaders(&mut self, bounds: Bounds<Pixels>, radius: Pixels, slot: u8, cx: &App) {
        self.invalidator.debug_assert_paint();
        let Some(layers) = cx
            .try_global::<EffectShaders>()
            .and_then(|all| all.0.get(slot as usize))
        else {
            return;
        };
        if bounds.is_empty() || layers.is_empty() || !self.platform_window.supports_effects() {
            return;
        }
        let bounds = self.snap_bounds(bounds);
        let content_mask = self.snapped_content_mask();
        for shader in layers {
            let effect = PaintEffect {
                order: 0,
                reach: bounds,
                bounds,
                content_mask,
                kind: EffectKind::Shader,
                count: shader.count,
                shader: Some(shader.clone()),
                params: [radius.0, 0., 0., 0.],
                opacity: self.element_opacity(),
                scale: self.scale_factor(),
            };
            self.next_frame
                .scene
                .insert_primitive(Primitive::Effect(effect));
        }
    }

    /// The element's id path and its turn among the caps that share it: a drift told apart by these keeps its shape
    /// through a resize, a scroll or a new neighbor.
    fn drift_place(&mut self) -> (f32, f32) {
        let place = FxBuildHasher.hash_one(self.element_id_stack.hash()) % 4096;
        // Counted here, not in the scene, which drops what is scrolled away.
        let next = self.effects.turns.entry(place).or_default();
        let turn = mem::replace(next, *next + 1);
        (place as f32, turn as f32)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{IntoElement, PrimitiveBatch, Render, Scene, TestAppContext, div, rgb};

    /// Two boxes with no id under snow, after `buttons` snowed ones and before a box over them all.
    struct Drifts {
        buttons: usize,
        width: f32,
    }

    impl Render for Drifts {
        fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
            let row = |at| div().id(("button", at)).size(px(10.)).snow(px(4.));
            let face = || div().w(px(self.width)).h(px(20.)).bg(rgb(1)).snow(px(8.));
            div()
                .size_full()
                .relative()
                .children((0..self.buttons).map(row))
                .child(face())
                .child(face())
                .child(div().absolute().inset_0().bg(rgb(2)))
        }
    }

    fn faces(scene: &Scene) -> Vec<[f32; 4]> {
        scene
            .effects
            .iter()
            .map(|cap| cap.params)
            .filter(|params| params[1] == 8.)
            .collect()
    }

    #[gpui::test]
    fn a_drift_lies_between_its_box_and_what_covers_it_and_keeps_its_place(
        cx: &mut TestAppContext,
    ) {
        let (view, cx) = cx.add_window_view(|_, _| Drifts {
            buttons: 0,
            width: 40.,
        });
        let before = cx.update(|window, cx| {
            window.draw(cx).clear(cx);
            let scene = &window.rendered_frame.scene;
            let mut replay = Scene::default();
            replay.replay(0..scene.len(), scene);
            replay.finish();
            for scene in [scene, &replay] {
                let caps: Vec<_> = scene
                    .batches()
                    .map(|batch| matches!(batch, PrimitiveBatch::Effect(_)))
                    .collect();
                assert_eq!(caps, [false, true, true, false]);
            }
            faces(scene)
        });
        assert_ne!(
            before[0], before[1],
            "siblings with no id differ by their turn"
        );
        view.update(cx, |drifts, cx| {
            (drifts.buttons, drifts.width) = (3, 60.);
            cx.notify();
        });
        cx.update(|window, cx| {
            window.draw(cx).clear(cx);
            assert_eq!(window.rendered_frame.scene.effects.len(), 5);
            assert_eq!(faces(&window.rendered_frame.scene), before);
        });
    }

    #[gpui::test]
    fn a_replayed_face_keeps_its_program_and_opacity_after_a_stack_change(cx: &mut TestAppContext) {
        struct Face;
        impl Render for Face {
            fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
                let mut face = div().size(px(40.)).bg(rgb(1));
                face.style().effect_slot = Some(0);
                div().opacity(0.5).child(face)
            }
        }
        let (_, cx) = cx.add_window_view(|_, _| Face);
        cx.update(|window, cx| {
            let shader = Arc::new(EffectShader {
                vertex: Arc::from([0]),
                pixel: Arc::from([1]),
                count: 8,
                colors: [[0.; 4]; 4],
                numbers: [0.; 16],
            });
            cx.set_global(EffectShaders(vec![vec![shader.clone()]]));
            window.draw(cx).clear(cx);
            let mut replay = Scene::default();
            let scene = &window.rendered_frame.scene;
            replay.replay(0..scene.len(), scene);
            replay.finish();
            cx.set_global(EffectShaders::default());
            window.draw(cx).clear(cx);
            assert!(window.rendered_frame.scene.effects.is_empty());
            let face = &replay.effects[0];
            assert!(Arc::ptr_eq(face.shader.as_ref().unwrap(), &shader));
            assert_eq!((face.count, face.opacity), (8, 0.5));
        });
    }

    #[gpui::test]
    fn frames_are_asked_for_only_while_effects_may_move(cx: &mut TestAppContext) {
        let (view, cx) = cx.add_window_view(|_, _| Drifts {
            buttons: 0,
            width: 40.,
        });
        let paced = |cx: &mut crate::VisualTestContext| {
            cx.update(|window, cx| {
                window.draw(cx).clear(cx);
                window.scene_animation_interval.get()
            })
        };
        cx.update(|window, _| window.active.set(true));
        assert_eq!(paced(cx), Some(FRAME));
        cx.update(|window, _| window.hold_effects(true));
        assert_eq!(paced(cx), None, "held");
        cx.update(|window, _| {
            window.hold_effects(false);
            window.active.set(false);
        });
        assert_eq!(paced(cx), None, "behind another window");
        cx.update(|window, _| window.active.set(true));
        view.update(cx, |drifts, cx| {
            drifts.width = 0.;
            cx.notify();
        });
        assert_eq!(paced(cx), None, "nothing to draw");
    }

    #[test]
    fn the_clock_stops_with_the_effects_and_a_held_one_is_settled() {
        let start = Instant::now();
        let at = |seconds: f32| start + Duration::from_secs_f32(seconds);
        let nowhere = Point::default();
        let mut ticker = EffectTicker::default();
        assert_eq!(
            ticker.tick(at(0.), false, false, nowhere).time,
            0.,
            "not before the window is first active"
        );
        ticker.tick(at(5.), false, true, nowhere);
        let ran = ticker.tick(at(5.05), false, true, nowhere).time;
        assert!((ran - 0.05).abs() < 1e-3);
        ticker.tick(at(6.), false, false, nowhere);
        assert_eq!(
            ticker.tick(at(9.), false, true, nowhere).time,
            ran,
            "it goes on from where it stood"
        );
        assert_eq!(ticker.tick(at(9.1), true, false, nowhere).time, SETTLED);
        ticker.clock.time = LAP;
        ticker.tick(at(9.2), false, true, nowhere);
        let round = ticker.tick(at(9.25), false, true, nowhere).time;
        assert!(
            (SETTLED..SETTLED + 1.).contains(&round),
            "a new lap starts past what happens once"
        );
    }
}
