//! Knobs and overrides in, every color, shadow and size out: one pure function, run on a change, never per frame.
//! Generic over what it computes in: the page's CSS (`live`) is these same formulas.

use crate::{
    accent::Picked,
    calc::{Lch, Num},
    color::{Oklch, Rgba},
    knobs::{BLUR, CONTRAST, DARK_PAGE, FPS, FROST, GROUND, Knobs, LENS, LIFT, Mode, Overrides, Stage, Surface, VEIL},
    style::Character,
    theme::{Backdrop, Blob, Face, HUES, Material, Media, Metrics, Palette, Pattern, SERIES, Shadow, StageLook, Theme, Tone},
};

#[cfg(test)]
mod tests;

/// `Palette::hues`, around the wheel from red.
const HUE: [f32; HUES] = [22., 52., 85., 130., 160., 195., 235., 268., 305., 345.];

/// The knobs the formulas compute with; the others only choose between them.
pub struct Sources<N> {
    pub accent: Lch<N>,
    pub contrast: N,
    pub tint: N,
    pub ground: N,
    pub lift: N,
    pub pop_lift: N,
    pub veil: N,
    pub pop_veil: N,
    pub frost: N,
    pub pop_frost: N,
    pub dim: N,
    pub radius: N,
    pub text: N,
}

/// `picked`: what the stage's media suggested for `accent: auto`.
pub fn resolve(knobs: &Knobs, overrides: &Overrides, picked: Option<&Picked>) -> Theme {
    let sources = Sources {
        accent: opaque(knobs.accent_color(picked)),
        contrast: within(knobs.contrast, CONTRAST),
        tint: within(knobs.tint, (0., 1.)),
        ground: within(knobs.ground, GROUND),
        lift: within(knobs.lift, LIFT),
        pop_lift: within(knobs.pop_lift, LIFT),
        veil: within(knobs.veil, VEIL),
        pop_veil: within(knobs.pop_veil, VEIL),
        frost: within(knobs.frost, FROST),
        pop_frost: within(knobs.pop_frost, FROST),
        dim: within(knobs.stage_dim(), (0., 1.)),
        radius: knobs.radius,
        text: knobs.text,
    };
    derive(knobs, overrides, sources)
}

pub fn derive<N: Num>(knobs: &Knobs, overrides: &Overrides, sources: Sources<N>) -> Theme<N> {
    let Sources { accent, contrast: k, .. } = sources;
    let dark = knobs.stage.fixed_mode().unwrap_or(knobs.mode) == Mode::Dark;
    let glass = knobs.surface == Surface::Glass;
    let pick = |on_dark: f32, on_light: f32| if dark { on_dark } else { on_light };
    // White on dark, black on light: the overlays that lift or sink a layer, as strong as the contrast asks.
    let over = Lch::new(pick(1., 0.), 0., 0.);
    let ink = |alpha| wash(over, alpha, k).paint();

    let text = overrides.text.map(opaque).unwrap_or_else(|| {
        let l = if dark { (k * 0.35 + 0.62).min(1.) } else { (k * -0.35 + 0.57).max(0.) };
        Lch::new(0., pick(0.004, 0.005), 260.).with_l(l)
    });
    let text_1 = text.paint();
    let text = N::named(text, "--text-1");
    // Lesser text follows an override of the text; else it is the overlay's, as the page's greys are.
    let voice = |alpha| wash(overrides.text.map(opaque).unwrap_or(over), alpha, k).paint();

    // Every layer is a step off the page, so `ground` or an override of the page moves them all.
    let page = overrides.page.map(opaque).unwrap_or_else(|| {
        let l = if dark { sources.ground + DARK_PAGE } else { sources.ground * -1. + 0.978 };
        let tint = sources.tint * (accent.c * pick(0.25, 0.06)).min(pick(0.035, 0.008));
        // A black page has black's greys.
        Lch { l, c: tint * l.step(), ..accent }
    });
    let page = step(page, N::from(0.));
    let base = page.paint();
    let page = N::named(page, "--stage-base");

    let signal = |name, set: Option<Oklch>, on_dark, on_light, soft| {
        tone(set.map(opaque).unwrap_or(if dark { on_dark } else { on_light }), name, soft, k)
    };
    let (faint, line) = (if glass { 0.06 } else { 0.08 }, pick(0.15, 0.14));
    let palette = Palette {
        accent: Tone {
            base: accent.paint(),
            hover: Lch { l: accent.l * 0.9 + pick(0.1, 0.), c: accent.c * 0.9, ..accent }.paint(),
            fg: N::ink(accent),
            // Readable on the page whatever the knob's lightness.
            ink: accent.with_l(if dark { accent.l.max(0.65) } else { accent.l.min(0.52) }).paint(),
            soft: wash(accent, pick(0.2, 0.14), k).paint(),
            soft_hover: wash(accent, 0.26, k).paint(),
            edge: wash(accent, 0.4, k).paint(),
        },
        neutral: Tone {
            base: text.paint(),
            hover: text.with_a(N::from(0.88)).paint(),
            fg: page.paint(),
            ink: text.paint(),
            soft: ink(pick(0.09, 0.05)),
            soft_hover: ink(pick(0.12, 0.08)),
            edge: ink(line),
        },
        success: signal("--success-base", overrides.success, Lch::new(0.74, 0.16, 152.), Lch::new(0.6, 0.17, 152.), 0.16),
        warning: signal("--warning-base", overrides.warning, Lch::new(0.82, 0.16, 75.), Lch::new(0.72, 0.16, 70.), 0.14),
        danger: signal("--danger-base", overrides.danger, Lch::new(0.68, 0.2, 25.), Lch::new(0.56, 0.22, 25.), 0.16),
        info: signal("--info-base", overrides.info, Lch::new(0.74, 0.14, 235.), Lch::new(0.58, 0.19, 250.), 0.16),
        // The series' lightness and chroma, at a violet no signal takes.
        mark: tone(Lch::new(pick(0.72, 0.6), 0.13, 300.), "--mark-base", 0.16, k),
        scrim: page.with_a(N::from(0.75)).paint(),
        text_1,
        text_2: voice(pick(0.72, 0.66)),
        text_3: voice(pick(0.5, 0.54)),
        text_4: voice(pick(0.3, 0.32)),
        stroke_1: ink(faint),
        stroke_2: ink(line),
        stroke_3: ink(0.22),
        hover: ink(pick(0.07, 0.045)),
        selected: ink(pick(0.1, 0.07)),
        sunken: wash(Lch::new(0., 0., 0.), pick(0.35, 0.045), k).paint(),
        // Evenly around the wheel from the accent's side, at one lightness and chroma: none outshouts another.
        series: std::array::from_fn(|at| {
            let h = accent.h + (360. / SERIES as f32 * at as f32 + 40.);
            Lch { h, ..Lch::new(pick(0.72, 0.6), 0.13, 0.) }.paint()
        }),
        hues: HUE.map(|hue| Lch::<N>::new(pick(0.74, 0.6), 0.15, hue).paint()),
        thumb: Lch::<N>::new(1., 0., 0.).paint(),
    };

    // Depth: light panels lift off the page instead of resting on a hairline; glass floats.
    let contact = shadow(0., 1., 2., 0., 0.04);
    let shadows = match (glass, dark) {
        (true, true) => vec![shadow(0., 8., 24., -8., 0.4)],
        (true, false) => vec![contact, shadow(0., 12., 32., -12., 0.16)],
        (false, true) => vec![],
        (false, false) => vec![contact, shadow(0., 6., 16., -6., 0.08)],
    };
    // A translucent face is its tone (`lift`) over the frosted stage, as much as `veil` asks; glass also bends its edge,
    // whose glint is the outline: the fill covers it as much as the veil does. A pop has its own veil and frost.
    let fill = |lift: N, veil: N| {
        let tone = step(page, lift * pick(0.05, 0.022));
        if knobs.surface == Surface::Flat { tone.paint() } else { tone.with_a(veil).paint() }
    };
    let outline = |alpha, veil: N| {
        let stroke = wash(over, alpha, k);
        if glass { stroke.with_a(stroke.a * veil).paint() } else { stroke.paint() }
    };
    let behind = |blur: N| match knobs.surface {
        Surface::Flat => None,
        Surface::Subtle => (!blur.is_zero()).then_some(Backdrop { blur, saturation: 1., refraction: 0., rim: 0. }),
        Surface::Glass => Some(Backdrop { blur, saturation: 1.5, refraction: within(knobs.lens, LENS), rim: pick(0.3, 0.6) }),
    };
    let (surf, backdrop) = (fill(sources.lift, sources.veil), behind(sources.frost));
    let material = Material {
        panel: Face { fill: surf, stroke: outline(faint, sources.veil), shadows, backdrop },
        pop: Face {
            fill: fill(sources.pop_lift, sources.pop_veil),
            stroke: outline(line, sources.pop_veil),
            shadows: vec![shadow(0., 16., 40., -12., 0.45)],
            backdrop: behind(sources.pop_frost),
        },
        bar: Face {
            fill: surf,
            stroke: palette.stroke_1,
            shadows: vec![],
            backdrop: backdrop.map(|filter| Backdrop { refraction: 0., rim: 0., ..filter }),
        },
    };

    let media = knobs.stage_media().map(|source| Media {
        source,
        blur: within(knobs.stage_blur(), BLUR),
        fps: within(knobs.fps, FPS).round() as u32,
        dim: page.with_a(sources.dim).paint(),
    });
    let dots = Pattern::Dots { step: 22., color: wash(text, 0.08, k).paint() };
    let grid = Pattern::Grid { step: 32., color: wash(text, pick(0.05, 0.06), k).paint() };
    let blob = |at, radii, strength: f32| Blob { at, radii, color: accent.with_a(N::from(strength)).paint() };
    let (pattern, blobs, effect) = match knobs.stage {
        Stage::Plain | Stage::Image | Stage::Video | Stage::Artwork => (None, vec![], None),
        Stage::Clean => (Some(dots), vec![blob((0.5, 0.), (0.8, 0.6), 0.1)], None),
        Stage::Noisy => (
            Some(dots),
            vec![blob((0.2, 0.1), (0.6, 0.5), 0.28), blob((0.85, 0.8), (0.55, 0.45), 0.22), blob((0.6, 0.5), (0.4, 0.4), 0.12)],
            None,
        ),
        Stage::Snow => (None, vec![], Some(crate::Effect::Snow)),
        Stage::Grid => (Some(grid), vec![], None),
    };

    let character = Character::of(knobs.style, knobs.caps);
    let (body, pills) = (character.body, character.pills);
    Theme {
        dark,
        character,
        metrics: Metrics { unit: knobs.density.unit(), text: sources.text, body, radius: sources.radius, pills },
        font: knobs.font.clone(),
        mono: knobs.mono.clone(),
        fallbacks: knobs.fallbacks.clone(),
        palette,
        material,
        thumb_shadow: shadow(0., 1., 2., 0., 0.2),
        stage: StageLook { base, pattern, effect, blobs, media },
        decor: knobs.decor,
        nose: knobs.nose,
        popup: knobs.popup,
        motion: knobs.motion,
    }
}

fn within(value: f32, (least, most): (f32, f32)) -> f32 {
    value.clamp(least, most)
}

/// A fill and the ink on it are picked as a pair, so nothing beneath may show.
fn opaque<N: Num>(color: Oklch) -> Lch<N> {
    Oklch { a: 1., ..color }.into()
}

/// `by` off the page's lightness. White stays white: no tint survives at full lightness.
fn step<N: Num>(page: Lch<N>, by: N) -> Lch<N> {
    let l = (page.l + by).min(1.);
    Lch { l, c: page.c * (l * -1. + 1.).step(), ..page }
}

fn tone<N: Num>(own: Lch<N>, name: &'static str, soft: f32, contrast: N) -> Tone<N::Color> {
    let base = N::named(own, name);
    Tone {
        base: own.paint(),
        hover: base.with_l(base.l + 0.04).paint(),
        fg: N::ink(base),
        ink: base.paint(),
        soft: wash(base, soft, contrast).paint(),
        soft_hover: wash(base, 0.26, contrast).paint(),
        edge: wash(base, 0.4, contrast).paint(),
    }
}

/// A translucent `color` as strong as the contrast asks.
fn wash<N: Num>(color: Lch<N>, alpha: f32, contrast: N) -> Lch<N> {
    color.with_a((contrast * alpha).min(1.))
}

fn shadow(x: f32, y: f32, blur: f32, spread: f32, alpha: f32) -> Shadow {
    Shadow { x, y, blur, spread, color: Rgba { a: alpha, ..Rgba::default() } }
}
