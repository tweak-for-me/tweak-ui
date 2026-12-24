//! The theme as CSS custom properties: the web kit's whole contract. The kit reads these names and derives no color.

use std::fmt::Write;

use crate::{
    color::Rgba,
    knobs::Motion,
    theme::{Radius, Shadow, Theme},
};

/// Every property the web kit reads, `--` included, in a stable order.
pub fn css(theme: &Theme) -> Vec<(String, String)> {
    let mut out = Vec::new();
    let mut put = |name: &str, value: String| out.push((name.to_owned(), value));
    let (p, m, c) = (&theme.palette, &theme.metrics, &theme.character);

    let tones = [
        ("accent", p.accent),
        ("neutral", p.neutral),
        ("success", p.success),
        ("warning", p.warning),
        ("danger", p.danger),
        ("info", p.info),
        ("mark", p.mark),
    ];
    for (role, t) in tones {
        let parts = [
            ("base", t.base),
            ("hover", t.hover),
            ("fg", t.fg),
            ("ink", t.ink),
            ("soft", t.soft),
            ("soft-hover", t.soft_hover),
            ("edge", t.edge),
        ];
        for (part, color) in parts {
            put(&format!("--{role}-{part}"), hex(color));
        }
    }
    for (i, color) in [p.text_1, p.text_2, p.text_3, p.text_4].into_iter().enumerate() {
        put(&format!("--text-{}", i + 1), hex(color));
    }
    for (i, color) in [p.stroke_1, p.stroke_2, p.stroke_3].into_iter().enumerate() {
        put(&format!("--stroke-{}", i + 1), hex(color));
    }
    for (name, color) in [("hover", p.hover), ("selected", p.selected), ("sunken", p.sunken), ("thumb", p.thumb), ("scrim", p.scrim)] {
        put(&format!("--{name}"), hex(color));
    }
    for (i, color) in p.series.into_iter().enumerate() {
        put(&format!("--series-{}", i + 1), hex(color));
    }
    for (i, color) in p.hues.into_iter().enumerate() {
        put(&format!("--hue-{}", i + 1), hex(color));
        put(&format!("--hue-{}-soft", i + 1), hex(Rgba { a: 0.16, ..color }));
        put(&format!("--hue-{}-edge", i + 1), hex(Rgba { a: 0.55, ..color }));
    }

    let faces = [("panel", &theme.material.panel), ("pop", &theme.material.pop), ("bar", &theme.material.bar)];
    for (name, face) in faces {
        put(&format!("--{name}-fill"), hex(face.fill));
        put(&format!("--{name}-stroke"), hex(face.stroke));
        put(&format!("--{name}-shadow"), shadows(&face.shadows));
        let backdrop = face.backdrop.map(|b| format!("blur({}) saturate({})", px(b.blur), num(b.saturation)));
        put(&format!("--{name}-backdrop"), backdrop.unwrap_or_else(|| "none".into()));
    }
    put("--thumb-shadow", shadows(&[theme.thumb_shadow]));
    put("--stage-base", hex(theme.stage.base));

    put("--unit", px(m.u(1.)));
    put("--body-size", px(m.text(c.body)));
    let radii = [("sm", Radius::Sm), ("md", Radius::Base), ("lg", Radius::Lg), ("xl", Radius::Xl), ("full", Radius::Full)];
    for (name, step) in radii {
        put(&format!("--radius-{name}"), px(m.radius(step)));
    }
    for (name, control) in ["sm", "md", "lg"].into_iter().zip(c.controls) {
        put(&format!("--control-h-{name}"), px(control.height));
        put(&format!("--control-text-{name}"), px(m.text(control.text)));
    }
    put("--control-h-compact", px(c.compact));

    let t = &c.types;
    let roles = [
        ("eyebrow", t.eyebrow),
        ("meta", t.meta),
        ("tag", t.tag),
        ("field", t.field),
        ("hint", t.hint),
        ("body", t.body),
        ("name", t.name),
        ("group", t.group),
        ("label", t.label),
        ("heading", t.heading),
        ("lead", t.lead),
        ("title", t.title),
        ("dialog", c.of_text(c.dialog_title)),
        ("headline", t.headline),
        ("display", t.display),
        ("figure", t.figure),
        ("code", t.code),
    ];
    for (role, face) in roles {
        put(&format!("--type-{role}-size"), px(m.text(face.size)));
        put(&format!("--type-{role}-weight"), num(face.weight));
        put(&format!("--type-{role}-family"), (if face.mono { "var(--font-mono)" } else { "var(--font-ui)" }).into());
        put(&format!("--type-{role}-transform"), (if face.caps { "uppercase" } else { "none" }).into());
        put(&format!("--type-{role}-tracking"), format!("{}em", num(face.tracking)));
        put(&format!("--type-{role}-leading"), num(face.leading));
    }
    put("--font-ui", stack(&theme.font, &theme.fallbacks, "sans-serif"));
    put("--font-mono", stack(&theme.mono, &theme.fallbacks, "monospace"));

    put("--color-scheme", (if theme.dark { "dark" } else { "light" }).into());
    let motion = match theme.motion {
        Motion::None => "none",
        Motion::Reduced => "reduced",
        Motion::Full => "full",
    };
    put("--motion-policy", motion.into());
    // A structural flag: a picked state solid (an off-on pair) or soft (a thumb). The kit selects on `data-pick`.
    put("--pick", (if c.solid_pick { "solid" } else { "soft" }).into());
    out
}

/// `vars` as one CSS rule: a static `theme.css`.
pub fn sheet(selector: &str, vars: &[(String, String)]) -> String {
    let mut out = format!("{selector} {{\n");
    for (name, value) in vars {
        let _ = writeln!(out, "  {name}: {value};");
    }
    out + "}\n"
}

fn hex(Rgba { r, g, b, a }: Rgba) -> String {
    let [r, g, b, a] = [r, g, b, a].map(|v| (v.clamp(0., 1.) * 255.).round() as u8);
    if a == 255 { format!("#{r:02x}{g:02x}{b:02x}") } else { format!("#{r:02x}{g:02x}{b:02x}{a:02x}") }
}

/// At most 3 decimals, none trailing.
fn num(v: f32) -> String {
    ((v * 1000.).round() / 1000.).to_string()
}

fn px(v: f32) -> String {
    format!("{}px", num(v))
}

fn shadows(list: &[Shadow]) -> String {
    if list.is_empty() {
        return "none".into();
    }
    let one = |s: &Shadow| format!("{} {} {} {} {}", px(s.x), px(s.y), px(s.blur), px(s.spread), hex(s.color));
    list.iter().map(one).collect::<Vec<_>>().join(", ")
}

/// CSS's generic families go bare; a name is quoted, stripped of what would end its string.
const GENERIC: [&str; 9] =
    ["serif", "sans-serif", "monospace", "system-ui", "ui-serif", "ui-sans-serif", "ui-monospace", "ui-rounded", "emoji"];

/// `face`, then the fallbacks for the scripts it lacks, then `generic` for a face the page does not have.
fn stack(face: &str, fallbacks: &[std::sync::Arc<str>], generic: &str) -> String {
    let name = |n: &str| {
        if GENERIC.contains(&n) {
            return n.to_owned();
        }
        format!("\"{}\"", n.chars().filter(|ch| !matches!(ch, '"' | '\\') && !ch.is_control()).collect::<String>())
    };
    let mut names: Vec<String> = std::iter::once(face).chain(fallbacks.iter().map(|f| &**f)).map(name).collect();
    if !names.iter().any(|n| n == generic) {
        names.push(generic.into());
    }
    names.join(", ")
}

#[cfg(test)]
mod tests {
    use std::{collections::HashSet, fs, path::Path};

    use super::*;
    use crate::{
        file::{extending, read},
        knobs::Mode,
        resolve::resolve,
    };

    fn web(mode: Mode) -> Vec<(String, String)> {
        let (knobs, overrides) = read(&[&extending("web")]);
        css(&resolve(&crate::Knobs { mode, ..knobs }, &overrides, None))
    }

    #[test]
    fn css_names_are_unique_and_values_stay_inside_their_declaration() {
        let vars = web(Mode::Dark);
        assert_eq!(vars.iter().map(|(name, _)| name).collect::<HashSet<_>>().len(), vars.len());
        for (name, value) in &vars {
            assert!(name.starts_with("--") && !value.is_empty() && !value.contains([';', '{', '}']), "{name}: {value}");
        }
    }

    #[test]
    fn css_writes_colors_as_hex_and_fonts_as_a_stack() {
        assert_eq!(hex(Rgba { r: 1., g: 0., b: 0.5, a: 1. }), "#ff0080");
        assert_eq!(hex(Rgba { r: 0., g: 0., b: 0., a: 0.04 }), "#0000000a");
        assert_eq!(stack("system-ui", &["Exo 2".into()], "sans-serif"), r#"system-ui, "Exo 2", sans-serif"#);
        assert_eq!(stack("A\"};b", &[], "monospace"), r#""A};b", monospace"#, "a name cannot end its string");
        assert_eq!(shadows(&[]), "none");
    }

    /// The kit's defaults: `TWEAK_BLESS=1 cargo test -p tweak-theme css` rewrites them.
    #[test]
    fn css_defaults_in_the_web_kit_are_the_web_preset() {
        let (dark, light) = (web(Mode::Dark), web(Mode::Light));
        let changed: Vec<_> = light.into_iter().filter(|var| !dark.contains(var)).collect();
        let written = format!(
            "/* Written by `TWEAK_BLESS=1 cargo test -p tweak-theme css`: the `web` preset, dark then light. */\n{}{}",
            sheet(":root", &dark),
            sheet("[data-mode=\"light\"]", &changed)
        );
        let path = Path::new(env!("CARGO_MANIFEST_DIR")).join("../web/ui/src/theme.generated.css");
        if std::env::var_os("TWEAK_BLESS").is_some() {
            fs::create_dir_all(path.parent().unwrap()).unwrap();
            fs::write(&path, &written).unwrap();
        }
        let kept = fs::read_to_string(&path).unwrap_or_default().replace("\r\n", "\n");
        assert!(kept == written, "{} is stale: TWEAK_BLESS=1 cargo test -p tweak-theme css", path.display());
    }
}
