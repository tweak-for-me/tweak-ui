use super::*;
use crate::{
    accent::Accent,
    color::Oklch,
    knobs::{Caps, Choices, Density, Mode, Motion, Popup, Stage, Style, Surface},
};

fn knobs(json: &str) -> Knobs {
    read(&[&parse(json).unwrap()]).0
}

#[test]
fn every_preset_is_whole_knobs() {
    for (name, json) in PRESETS {
        let mut patch = parse(json).unwrap_or_else(|| panic!("{name}: not a patch"));
        let overrides = patch.remove("overrides");
        serde_json::from_value::<Knobs>(Value::Object(patch)).unwrap_or_else(|error| panic!("{name}: {error}"));
        if let Some(overrides) = overrides {
            serde_json::from_value::<Overrides>(overrides).unwrap_or_else(|error| panic!("{name}'s overrides: {error}"));
        }
    }
    let hud = read(&[&extending("hud")]).0;
    assert_eq!((hud.style, hud.radius, &*hud.font), (Style::Hud, 10., "Chakra Petch"));
}

#[test]
fn the_default_is_the_hud_with_plain_names_a_larger_body_an_emerald_accent_and_a_black_page() {
    let (oled, overrides) = read(&[&base()]);
    let (hud, none) = read(&[&extending("hud")]);
    assert_eq!((oled.style, oled.caps, oled.text), (Style::Hud, Caps::Captions, 14.8));
    assert_eq!(oled.accent, crate::accent::Accent::Set(Oklch::from_hex(0x34D399)));
    assert_eq!(oled.ground, crate::GROUND.0);
    assert_eq!(Knobs { caps: hud.caps, text: hud.text, accent: hud.accent, ground: hud.ground, ..oled }, hud, "the rest is the same");
    assert_eq!((hud.caps, none.page), (Caps::All, None));
    assert_eq!(overrides.page, None, "a fixed page would defeat light mode and the ground knob");
}

#[test]
fn the_winter_preset_keeps_the_huds_type_and_blurs_nothing_over_its_moving_stage() {
    let (winter, hud) = (read(&[&extending("winter")]).0, read(&[&extending("hud")]).0);
    assert_eq!(winter.stage, Stage::Snow);
    assert_eq!(winter.decor, crate::Decor::NewYear);
    assert_eq!((winter.frost, winter.pop_frost, winter.pop_veil), (0., 0., 1.));
    let layout = |knobs: &Knobs| (knobs.style, knobs.caps, knobs.density, knobs.radius, knobs.text, knobs.font.clone(), knobs.mono.clone());
    assert_eq!(layout(&winter), layout(&hud));
    assert_eq!(winter.fallbacks, hud.fallbacks);
}

#[test]
fn a_stage_and_page_decor_can_be_selected_and_cleared_independently() {
    use crate::{Decor, Effect, resolve};

    let drawn = |knobs: &Knobs| resolve(knobs, &Overrides::default(), None);
    let mut own = knobs(r#"{"stage":"snow"}"#);
    assert_eq!((drawn(&own).stage.effect, drawn(&own).decor), (Some(Effect::Snow), Decor::None));
    let festive = knobs(r#"{"extends":"winter","stage":"plain","mode":"light"}"#);
    let theme = drawn(&festive);
    assert_eq!((theme.stage.effect, theme.decor, theme.dark), (None, Decor::NewYear, false));
    let change = edit(&mut own, &festive);
    assert_eq!(change["decor"], "new-year");
    assert_eq!(knobs(r#"{"extends":"winter","decor":"none"}"#).decor, Decor::None);
}

#[test]
fn the_fallbacks_are_a_list_that_a_file_replaces_whole_and_a_change_writes_whole() {
    let preset = read(&[&base()]).0;
    assert_eq!(preset.fallbacks.iter().map(|family| &**family).collect::<Vec<_>>(), ["Exo 2", "Microsoft YaHei UI"]);
    assert_eq!(knobs(r#"{ "extends": "web" }"#).fallbacks, Vec::<std::sync::Arc<str>>::new());
    let own = knobs(r#"{ "fallbacks": ["Noto Sans"] }"#);
    assert_eq!(own.fallbacks.len(), 1, "the preset's list is not added to");
    assert_eq!(knobs(r#"{ "fallbacks": "Noto Sans" }"#).fallbacks, preset.fallbacks, "not a list: skipped");
    let change = changes(&preset, &own);
    assert_eq!(change.keys().collect::<Vec<_>>(), ["fallbacks"]);
}

#[test]
fn no_file_or_an_unknown_preset_is_the_base() {
    let base = read(&[&base()]).0;
    assert!(stored("[1]").is_none());
    assert_eq!(knobs(r#"{ "extends": "impusle", "text": 17 }"#), Knobs { text: 17., ..base });
}

#[test]
fn a_patch_changes_only_its_keys() {
    assert_eq!(knobs(r#"{ "extends": "web", "surface": "glass" }"#), Knobs { surface: Surface::Glass, ..Knobs::default() });
}

#[test]
fn a_bad_value_is_skipped_and_the_rest_kept() {
    let knobs = knobs(r#"{ "extends": "web", "radius": "big", "mode": "light", "nope": 1, "accent": "lime" }"#);
    assert_eq!(knobs, Knobs { mode: Mode::Light, ..Knobs::default() });
}

#[test]
fn an_author_hears_of_every_key_that_would_be_skipped() {
    let faults = |json: &str| super::faults(&parse(json).unwrap());
    for (name, json) in PRESETS {
        assert_eq!(faults(json), Vec::<String>::new(), "{name}");
    }
    assert!(faults(r##"{"extends":"hud","ground":-0.1,"fallbacks":["Exo 2"],"overrides":{"page":"#010203"}}"##).is_empty());
    let told = faults(r#"{"extends":"hdu","surfase":"glass","stage":"cyberpunk","radius":1e100,"overrides":{"pgae":"auto"}}"#);
    for (key, why) in [
        ("extends: ", "hdu"),
        ("surfase: ", "unknown"),
        ("stage: ", "cyberpunk"),
        ("radius: ", "out of range"),
        ("overrides.pgae: ", "unknown"),
    ] {
        assert!(told.iter().any(|fault| fault.starts_with(key) && fault.contains(why)), "{key}{why}: {told:?}");
    }
}

#[test]
fn a_bad_value_in_a_layer_keeps_the_one_below() {
    let (file, session) = (parse(r#"{ "extends": "web", "radius": 4 }"#).unwrap(), parse(r#"{ "radius": "big" }"#).unwrap());
    assert_eq!(read(&[&file, &session]).0.radius, 4.);
    let session = parse(r#"{ "radius": 1e100, "mode": "light" }"#).unwrap();
    assert_eq!((read(&[&file, &session]).0.radius, read(&[&file, &session]).0.mode), (4., Mode::Light));
}

#[test]
fn a_newer_file_is_read_as_far_as_it_is_understood_and_keeps_its_version() {
    let json = r#"{ "version": 9, "extends": "web", "mode": "light", "hologram": "full" }"#;
    assert_eq!(knobs(json).mode, Mode::Light);
    assert_eq!(stored(json).unwrap()["version"], 9);
}

#[test]
fn motion_is_full_unless_the_file_says_less() {
    assert_eq!(knobs("{}").motion, Motion::Full);
    assert_eq!(knobs(r#"{ "motion": "reduced" }"#).motion, Motion::Reduced);
    assert_eq!(knobs(r#"{ "motion": "none" }"#).motion, Motion::None);
    assert_eq!(knobs(r#"{ "motion": "wild" }"#).motion, Motion::Full);
}

#[test]
fn a_popup_pours_unless_the_file_names_another_way() {
    assert_eq!(knobs("{}").popup, Popup::Pour);
    assert_eq!(knobs(r#"{ "popup": "fade" }"#).popup, Popup::Fade);
    assert_eq!(knobs(r#"{ "popup": "explode" }"#).popup, Popup::Pour);
}

#[test]
fn a_nested_key_keeps_its_siblings() {
    let before = Knobs::default().accent_color(None);
    let hue = |layers: &[&Patch]| {
        let accent = read(layers).0.accent_color(None);
        (accent.h, accent.l, accent.c)
    };
    assert_eq!(hue(&[&parse(r#"{ "extends": "web", "accent": { "h": 30 } }"#).unwrap()]), (30., before.l, before.c));
    let (auto, partial) = (parse(r#"{ "extends": "web", "accent": "auto" }"#).unwrap(), parse(r#"{ "accent": { "h": 30 } }"#).unwrap());
    assert_eq!(read(&[&auto]).0.accent, Accent::AUTO);
    assert_eq!(hue(&[&auto, &partial]), (30., before.l, before.c));
}

#[test]
fn a_first_version_file_keeps_its_look() {
    let knobs = read(&[&stored(r#"{ "mode": "light", "tint": false, "font": 18 }"#).unwrap()]).0;
    assert_eq!((knobs.mode, knobs.tint, knobs.text, &knobs.font), (Mode::Light, 0., 18., &Knobs::default().font));
    assert_eq!(&*read(&[&stored(r#"{ "font": "Inter" }"#).unwrap()]).0.font, "Inter");
}

#[test]
fn noses_are_on_unless_the_file_turns_them_off() {
    assert!(knobs("{}").nose);
    assert!(!knobs(r#"{ "nose": false }"#).nose);
    let mut patch = extending("hud");
    let before = read(&[&patch]).0;
    let delta = changes(&before, &Knobs { nose: false, ..before.clone() });
    assert_eq!(delta.keys().collect::<Vec<_>>(), ["nose"]);
    patch.extend(delta);
    assert!(!read(&[&patch]).0.nose);
}

#[test]
fn overrides_are_read_key_by_key() {
    let (_, overrides) = read(&[&parse(r##"{ "overrides": { "page": "#1A1D19", "text": "white", "bg": "#000000" } }"##).unwrap()]);
    assert_eq!(overrides, Overrides { page: Some(Oklch::from_hex(0x1A1D19)), ..Overrides::default() });
}

#[test]
fn a_change_is_only_its_keys() {
    let mut patch = extending("hud");
    let before = read(&[&patch]).0;
    let after = Knobs { radius: 4., ..before.clone() };
    let delta = changes(&before, &after);
    assert_eq!(delta.keys().collect::<Vec<_>>(), ["radius"]);
    assert_eq!(changes(&before, &Knobs { contrast: 0.816, ..before.clone() })["contrast"].to_string(), "0.816");
    patch.extend(delta);
    assert_eq!(read(&[&patch]).0, after);
}

#[test]
fn defaults_strips_version_and_extends_and_keeps_other_keys() {
    let raw = parse(r##"{ "version": 9, "extends": "web", "font": "Noto Sans", "overrides": { "page": "#111111" } }"##).unwrap();
    let cleaned = defaults(raw);
    assert!(!cleaned.contains_key("version") && !cleaned.contains_key("extends"));
    assert_eq!(cleaned["font"], "Noto Sans");
    assert_eq!(cleaned["overrides"]["page"], "#111111");
}

#[test]
fn edit_skips_invalid_values_and_accepts_valid_siblings() {
    let mut current = read(&[&extending("hud")]).0;
    let orig_contrast = current.contrast;
    let orig_accent = current.accent;
    let next = Knobs {
        contrast: f32::NAN,
        ground: f32::INFINITY,
        lift: f32::NEG_INFINITY,
        accent: Accent::Set(Oklch::new(1.5, 0.2, 30.)),
        radius: 12.,
        nose: false,
        ..current.clone()
    };
    let delta = edit(&mut current, &next);
    assert_eq!(
        (delta.len(), delta.get("radius").and_then(Value::as_f64), delta.get("nose").and_then(Value::as_bool)),
        (2, Some(12.), Some(false))
    );
    assert_eq!(current.contrast, orig_contrast);
    assert_eq!(current.accent, orig_accent);
    assert!((current.radius, current.nose) == (12., false));
}

#[test]
fn edit_matches_read_across_edits() {
    let def = defaults(parse(r##"{ "font": "Noto Sans", "fallbacks": ["Meiryo"], "overrides": { "page": "#141414" } }"##).unwrap());
    let mut file = parse(r##"{ "version": 1, "extends": "hud", "contrast": 1.1, "overrides": { "text": "#EEEEEE" } }"##).unwrap();
    let mut session = parse(r#"{ "radius": 6, "accent": { "h": 30 } }"#).unwrap();
    let (mut knobs, overrides) = read(&[&def, &file, &session]);
    let mut rng = 0x9E37_79B9_7F4A_7C15u64;
    fn next_u64(rng: &mut u64) -> u64 {
        *rng ^= *rng << 13;
        *rng ^= *rng >> 7;
        *rng ^= *rng << 17;
        *rng
    }
    fn pick_f32(rng: &mut u64, lo: f32, hi: f32) -> f32 {
        match next_u64(rng) % 12 {
            0 => f32::NAN,
            1 => f32::INFINITY,
            2 => f32::MAX,
            _ => lo + (next_u64(rng) % 10_000) as f32 / 10_000. * (hi - lo),
        }
    }
    for step in 0..80 {
        let mut candidate = knobs.clone();
        match (step + 3) % 13 {
            0 => {
                candidate.accent = if step % 2 == 1 {
                    Accent::AUTO
                } else {
                    Accent::Set(Oklch::new(pick_f32(&mut rng, 0., 1.2), pick_f32(&mut rng, 0., 0.5), pick_f32(&mut rng, -30., 400.)))
                }
            }
            1 => candidate.mode = Mode::ALL[next_u64(&mut rng) as usize % Mode::ALL.len()],
            2 => candidate.contrast = pick_f32(&mut rng, 0.5, 1.5),
            3 => {
                candidate.ground = pick_f32(&mut rng, -0.1, 0.15);
                candidate.lift = pick_f32(&mut rng, 0., 1.5);
                candidate.tint = pick_f32(&mut rng, 0., 1.);
            }
            4 => candidate.surface = Surface::ALL[next_u64(&mut rng) as usize % Surface::ALL.len()],
            5 => {
                candidate.veil = pick_f32(&mut rng, 0., 1.);
                candidate.frost = pick_f32(&mut rng, 0., 32.);
                candidate.lens = pick_f32(&mut rng, 0., 40.);
                candidate.pop_veil = pick_f32(&mut rng, 0., 1.);
                candidate.pop_frost = pick_f32(&mut rng, 0., 32.);
                candidate.pop_lift = pick_f32(&mut rng, 0., 1.5);
            }
            6 => candidate.density = Density::ALL[next_u64(&mut rng) as usize % Density::ALL.len()],
            7 => {
                candidate.radius = pick_f32(&mut rng, 0., 28.);
                candidate.text = pick_f32(&mut rng, 12., 19.);
            }
            8 => {
                candidate.font = ["Inter", "Chakra Petch", "system-ui"][next_u64(&mut rng) as usize % 3].into();
                candidate.mono = ["JetBrains Mono", "Consolas"][next_u64(&mut rng) as usize % 2].into();
                candidate.fallbacks = if step % 3 == 0 { vec![] } else { vec!["Exo 2".into(), "Noto Sans".into()] };
            }
            9 => candidate.style = Style::ALL[next_u64(&mut rng) as usize % Style::ALL.len()],
            10 => {
                candidate.stage = Stage::ALL[next_u64(&mut rng) as usize % Stage::ALL.len()];
                candidate.media = (step % 2 == 0).then(|| "/art/bg.png".into());
            }
            11 => {
                candidate.blur = pick_f32(&mut rng, 0., 48.);
                candidate.dim = pick_f32(&mut rng, 0., 1.);
                candidate.fps = pick_f32(&mut rng, 1., 60.);
            }
            _ => {
                candidate.nose = next_u64(&mut rng).is_multiple_of(2);
                candidate.popup = Popup::ALL[next_u64(&mut rng) as usize % Popup::ALL.len()];
                candidate.motion = Motion::ALL[next_u64(&mut rng) as usize % Motion::ALL.len()];
            }
        }
        let delta = edit(&mut knobs, &candidate);
        session.retain(|key, _| !delta.contains_key(key));
        file.extend(delta);
        let reloaded = read(&[&def, &file, &session]);
        assert_eq!((&knobs, &overrides), (&reloaded.0, &reloaded.1), "step {step}");
    }
}
