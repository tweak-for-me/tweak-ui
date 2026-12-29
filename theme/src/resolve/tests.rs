use super::*;
use crate::{
    accent::Accent,
    knobs::{Caps, Density, Style},
    theme::Radius,
};

fn luma(Rgba { r, g, b, .. }: Rgba) -> f32 {
    0.2126 * r + 0.7152 * g + 0.0722 * b
}

fn of(knobs: Knobs) -> Theme {
    resolve(&knobs, &Overrides::default(), None)
}

#[test]
fn text_contrasts_with_the_page_in_both_modes() {
    for mode in [Mode::Dark, Mode::Light] {
        let theme = of(Knobs { mode, ..Knobs::default() });
        assert!((luma(theme.palette.text_1) - luma(theme.stage.base)).abs() > 0.6, "{mode:?}");
    }
}

#[test]
fn the_default_look_keeps_its_black_page_until_the_user_changes_mode_or_ground() {
    let (mut knobs, overrides) = crate::read(&[&crate::base()]);
    let theme = |knobs: &Knobs| resolve(knobs, &overrides, None);
    assert_eq!(theme(&knobs).stage.base, Oklch::new(0., 0., 0.).into());
    knobs.mode = Mode::Light;
    let light = theme(&knobs);
    assert!(luma(light.stage.base) - luma(light.palette.text_1) > 0.6);
    knobs.mode = Mode::Dark;
    knobs.ground = 0.;
    assert!(luma(theme(&knobs).stage.base) > 0.);
}

#[test]
fn the_snow_stage_is_dark_in_both_modes() {
    assert!(of(Knobs { mode: Mode::Light, stage: Stage::Snow, ..Knobs::default() }).dark);
}

#[test]
fn without_tint_the_backgrounds_are_grey() {
    let Rgba { r, g, b, .. } = of(Knobs { tint: 0., ..Knobs::default() }).stage.base;
    assert!((r - g).abs() < 1e-3 && (g - b).abs() < 1e-3);
}

#[test]
fn text_on_the_accent_takes_the_higher_contrast() {
    let fg = |hex| luma(of(Knobs { accent: Accent::Set(Oklch::from_hex(hex)), ..Knobs::default() }).palette.accent.fg);
    assert!(fg(0xC6FF3D) < 0.01, "black on lime");
    assert!(fg(0x3B3FA0) > 0.99, "white on indigo");
}

#[test]
fn only_glass_has_a_liquid_edge() {
    for surface in [Surface::Flat, Surface::Subtle, Surface::Glass] {
        let panel = of(Knobs { surface, ..Knobs::default() }).material.panel;
        assert_eq!(panel.backdrop.is_some_and(|filter| filter.rim > 0.), surface == Surface::Glass);
        assert!(panel.backdrop.is_none_or(|filter| filter.saturation >= 1.), "{surface:?} keeps the colors behind");
    }
}

#[test]
fn a_well_is_a_black_wash_and_the_series_are_eight_opaque_colors_told_apart() {
    for mode in [Mode::Dark, Mode::Light] {
        let c = of(Knobs { mode, ..Knobs::default() }).palette;
        assert!(c.sunken.r == 0. && c.sunken.g == 0. && c.sunken.b == 0., "{mode:?}: darkens, whatever the page");
        assert!(c.series.iter().all(|color| color.a == 1.));
        for (at, color) in c.series.iter().enumerate() {
            assert!(c.series[at + 1..].iter().all(|other| other != color), "{mode:?}: {at} repeats");
        }
    }
}

#[test]
fn the_hues_are_told_apart_and_stay_with_another_accent() {
    for mode in [Mode::Dark, Mode::Light] {
        let of = |accent| resolve(&Knobs { mode, accent, ..Knobs::default() }, &Overrides::default(), None).palette.hues;
        let hues = of(Knobs::default().accent);
        for (at, color) in hues.iter().enumerate() {
            assert!(hues[at + 1..].iter().all(|other| other != color), "{mode:?}: {at} repeats");
        }
        assert_eq!(hues, of(Accent::Set(Oklch::new(0.7, 0.2, 300.))));
    }
}

#[test]
fn washes_show_the_face_beneath() {
    for surface in [Surface::Flat, Surface::Subtle, Surface::Glass] {
        for mode in [Mode::Dark, Mode::Light] {
            let c = of(Knobs { surface, mode, ..Knobs::default() }).palette;
            for wash in [c.hover, c.selected, c.neutral.soft, c.accent.soft, c.stroke_1, c.sunken] {
                assert!(wash.a < 1., "{surface:?} {mode:?}");
            }
        }
    }
}

#[test]
fn bars_and_panels_are_one_material() {
    for surface in [Surface::Flat, Surface::Subtle, Surface::Glass] {
        let Material { panel, bar, .. } = of(Knobs { surface, ..Knobs::default() }).material;
        assert_eq!(bar.fill, panel.fill, "{surface:?}");
        assert_eq!(bar.backdrop.map(|filter| filter.blur), panel.backdrop.map(|filter| filter.blur), "{surface:?}");
    }
}

#[test]
fn veil_and_frost_shape_a_translucent_face() {
    let panel = |veil, frost| of(Knobs { surface: Surface::Glass, veil, frost, ..Knobs::default() }).material.panel;
    let (thin, thick) = (panel(0.2, 2.), panel(0.8, 20.));
    assert!(thin.fill.a < thick.fill.a);
    assert!(thin.backdrop.unwrap().blur < thick.backdrop.unwrap().blur);
    assert_eq!(of(Knobs { veil: 0.2, ..Knobs::default() }).material.panel.fill.a, 1.);
    let pop = |veil, pop_veil| of(Knobs { surface: Surface::Glass, veil, pop_veil, ..Knobs::default() }).material.pop.fill.a;
    assert_eq!(pop(0.1, 0.9), pop(0.9, 0.9), "a pop's veil is its own");
}

#[test]
fn sizes_follow_their_knobs() {
    let theme = of(Knobs { density: Density::Spacious, radius: 20., text: 18., ..Knobs::default() });
    let metrics = theme.metrics;
    assert_eq!((metrics.u(4.), metrics.radius(Radius::Base), metrics.text(theme.character.body)), (20., 10., 18.));
}

#[test]
fn contrast_moves_text_off_the_page() {
    for mode in [Mode::Dark, Mode::Light] {
        let gap = |contrast| {
            let theme = of(Knobs { mode, contrast, ..Knobs::default() });
            (luma(theme.palette.text_1) - luma(theme.stage.base)).abs()
        };
        assert!(gap(0.7) < gap(1.) && gap(1.) < gap(1.3), "{mode:?}");
    }
}

#[test]
fn ground_moves_the_page_and_lift_the_panels() {
    let theme = |ground, lift| of(Knobs { ground, lift, surface: Surface::Flat, ..Knobs::default() });
    let (base, darker, flat) = (theme(0., 1.), theme(-0.05, 1.), theme(0., 0.));
    assert!(luma(darker.stage.base) < luma(base.stage.base));
    let panel = |theme: &Theme| luma(theme.material.panel.fill);
    assert!(panel(&darker) < panel(&base));
    assert!((panel(&flat) - luma(flat.stage.base)).abs() < 1e-4);
}

#[test]
fn a_style_names_its_text_steps_at_its_own_body() {
    assert_eq!(of(Knobs { style: Style::Hud, text: 14., ..Knobs::default() }).metrics.text(10.5), 10.5);
    let web = of(Knobs::default());
    let roles = web.character.types;
    assert_eq!(web.metrics.text(roles.body.size), 14.);
    assert_eq!(roles.name, roles.body);
    assert_eq!(roles.group.size, roles.name.size);
    assert!(roles.group.weight > roles.name.weight);
    assert!(roles.meta.size < roles.hint.size && roles.hint.size < roles.body.size);
}

#[test]
fn compact_notes_keep_the_prose_font_and_dialog_bars_stay_below_titles() {
    for (style, caps) in [(Style::Soft, Caps::All), (Style::Hud, Caps::All), (Style::Hud, Caps::Captions)] {
        let c = Character::of(style, caps);
        let note = c.of_text(c.note);
        assert!(!note.mono && note.size <= c.body);
        assert!(c.of_text(c.dialog_bar).size < c.of_text(c.dialog_title).size);
    }
}

#[test]
fn a_hud_has_no_pills() {
    let radius = |style| of(Knobs { style, radius: 4., ..Knobs::default() }).metrics.radius(Radius::Full);
    assert_eq!(radius(Style::Hud), 4.);
    assert!(radius(Style::Soft) > 999.);
}

#[test]
fn an_override_of_the_page_reaches_every_layer() {
    let page = Oklch::from_hex(0x1A1D19);
    let theme = resolve(&Knobs { ground: 0.1, ..Knobs::default() }, &Overrides { page: Some(page), ..Overrides::default() }, None);
    assert_eq!(theme.stage.base, page.into());
    assert_eq!(theme.palette.neutral.fg, page.into());
    assert!(luma(theme.material.panel.fill) > luma(page.into()), "a panel still rises off it");
}

#[test]
fn an_override_of_the_text_reaches_lesser_text() {
    let text = Oklch::from_hex(0xF2C94C);
    let theme = resolve(&Knobs::default(), &Overrides { text: Some(text), ..Overrides::default() }, None);
    let (shown, lesser) = (Rgba::from(text), theme.palette.text_3);
    assert_eq!((theme.palette.text_1, theme.palette.neutral.base), (shown, shown));
    assert_eq!((lesser.r, lesser.g, lesser.b), (shown.r, shown.g, shown.b));
    assert!(lesser.a < 1.);
}

#[test]
fn an_override_of_a_status_sets_its_tone() {
    let danger = Oklch::from_hex(0xFF2D55);
    let theme = resolve(&Knobs::default(), &Overrides { danger: Some(danger), ..Overrides::default() }, None);
    assert_eq!(theme.palette.danger.base, danger.into());
    assert_eq!(theme.palette.success.base, of(Knobs::default()).palette.success.base);
}

#[test]
fn a_media_stage_is_its_file_under_a_dim() {
    let media = Some("/art/wall.jpg".into());
    let stage = of(Knobs { stage: Stage::Image, media: media.clone(), dim: 0.4, ..Knobs::default() }).stage;
    let shown = stage.media.unwrap();
    assert_eq!((shown.source, shown.dim.a), (crate::MediaSource::Image("/art/wall.jpg".into()), 0.4));
    assert!(stage.pattern.is_none() && stage.blobs.is_empty());
    assert!(of(Knobs { stage: Stage::Clean, media, ..Knobs::default() }).stage.media.is_none());
    assert!(of(Knobs { stage: Stage::Image, ..Knobs::default() }).stage.media.is_none());
}

#[test]
fn host_artwork_ignores_the_saved_file_and_its_palette() {
    use crate::MediaSource;

    let mut k = Knobs { accent: Accent::AUTO, stage: Stage::Image, media: Some("/wall.jpg".into()), ..Knobs::default() };
    let file = of(k.clone()).stage.media.unwrap();
    k.set_stage(Stage::Artwork);
    let art = of(k.clone()).stage.media.unwrap();
    assert_eq!((art.source, art.blur, art.dim.a), (MediaSource::Artwork, 0., 0.36));
    let red = Oklch::from_hex(0xdd3344);
    let picked = Picked { media: MediaSource::Artwork, accent: Some(red) };
    assert_eq!(k.accent_color(Some(&picked)), red);
    assert_eq!(k.accent_color(Some(&Picked { media: file.source.clone(), accent: Some(red) })), k.accent_color(None));
    k.set_stage(Stage::Image);
    assert_eq!(of(k.clone()).stage.media.unwrap(), file);
    assert_eq!(k.accent_color(Some(&picked)), k.accent_color(None));
}

#[test]
fn auto_takes_the_accent_of_the_media_on_the_stage() {
    let red = Oklch::new(0.7, 0.2, 25.);
    let knobs = Knobs { accent: Accent::AUTO, stage: Stage::Image, media: Some("/a.jpg".into()), ..Knobs::default() };
    let accent = |media: &str| {
        let picked = Picked { media: crate::MediaSource::Image(media.into()), accent: Some(red) };
        resolve(&knobs, &Overrides::default(), Some(&picked)).palette.accent.base
    };
    assert_eq!(accent("/a.jpg"), red.into());
    assert_eq!(accent("/b.jpg"), of(Knobs::default()).palette.accent.base);
}
