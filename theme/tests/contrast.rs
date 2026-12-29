use tweak_theme::{Choices, Mode, PRESETS, Rgba, Role, Theme, extending, read, resolve};

fn over(top: Rgba, back: Rgba) -> Rgba {
    let mix = |a, b| a * top.a + b * (1. - top.a);
    Rgba { r: mix(top.r, back.r), g: mix(top.g, back.g), b: mix(top.b, back.b), a: 1. }
}

fn contrast(text: Rgba, back: Rgba) -> f32 {
    let luminance = |Rgba { r, g, b, .. }| {
        let [r, g, b] = [r, g, b].map(|v| if v <= 0.04045 { v / 12.92 } else { ((v + 0.055) / 1.055).powf(2.4) });
        0.2126 * r + 0.7152 * g + 0.0722 * b
    };
    let (a, b) = (luminance(over(text, back)), luminance(back));
    (a.max(b) + 0.05) / (a.min(b) + 0.05)
}

#[test]
fn contrast_linearizes_after_compositing() {
    let black = Rgba { a: 1., ..Default::default() };
    let white = Rgba { r: 1., g: 1., b: 1., a: 1. };
    assert!((contrast(white, black) - 21.).abs() < 0.001);
    assert!((contrast(Rgba { a: 0.5, ..black }, white) - 3.977).abs() < 0.001);
}

fn report(theme: &Theme, paint: impl Fn(Rgba) -> Rgba + Copy) {
    let c = theme.palette.map(paint);
    let page = paint(theme.stage.base);
    let m = &theme.material;
    let surfaces = [page, over(paint(m.panel.fill), page), over(paint(m.bar.fill), page), over(paint(m.pop.fill), page)];
    let mut below = 0;
    let mut total = 0;
    let mut worst = (f32::INFINITY, Role::Neutral, "");
    let mut check = |role, state, text, wash, under| {
        let ratio = surfaces.map(|s| contrast(text, over(wash, over(under, s)))).into_iter().fold(f32::INFINITY, f32::min);
        total += 1;
        below += usize::from(ratio < 4.5);
        if ratio < worst.0 {
            worst = (ratio, role, state);
        }
    };
    let bare = Rgba::default();
    for role in [Role::Neutral, Role::Accent, Role::Success, Role::Warning, Role::Danger, Role::Info, Role::Mark] {
        let t = c.tone(role);
        check(role, "link", t.ink, bare, bare);
        check(role, "outline hover", t.ink, c.hover, bare);
        check(role, "soft", t.ink, t.soft, bare);
        for row in [c.hover, c.selected, c.accent.soft] {
            check(role, "row badge", t.ink, t.soft, row);
        }
        check(role, "soft hover", t.ink, t.soft_hover, bare);
        check(role, "solid", t.fg, t.base, bare);
        check(role, "solid hover", t.fg, t.hover, bare);
        check(role, "callout", c.text_2, t.soft, bare);
        check(role, "pressed", c.accent.ink, t.soft, bare);
        check(role, "pressed hover", c.accent.ink, t.soft_hover, bare);
    }
    check(Role::Accent, "segment", c.accent.ink, c.accent.soft, c.hover);
    for wash in [bare, c.hover, c.selected, c.sunken, c.neutral.soft, c.accent.soft, c.accent.soft_hover] {
        for text in [c.text_2, c.text_3] {
            check(Role::Neutral, "secondary", text, wash, bare);
        }
    }
    let (ratio, role, state) = worst;
    println!("{below}/{total} below 4.5, lowest {ratio:.2}:1 ({role:?} {state})");
}

#[test]
fn preset_contrast_report() {
    for (name, _) in PRESETS {
        let (mut knobs, overrides) = read(&[&extending(name)]);
        for &mode in Mode::ALL {
            if knobs.stage.fixed_mode().is_some_and(|fixed| fixed != mode) {
                continue;
            }
            knobs.mode = mode;
            let theme = resolve(&knobs, &overrides, None);
            print!("{name} {mode:?} native: ");
            report(&theme, std::convert::identity);
            print!("{name} {mode:?} 8-bit: ");
            report(&theme, |Rgba { r, g, b, a }| {
                let [r, g, b, a] = [r, g, b, a].map(|v| (v * 255.).round() / 255.);
                Rgba { r, g, b, a }
            });
        }
    }
}
