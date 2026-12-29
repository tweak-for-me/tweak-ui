//! The theme as CSS custom properties: the web kit's contract. It derives no color but its own Subtle and Glass
//! (`web/ui/src/surface.css`).

use crate::{
    calc::{Num, hex, num},
    knobs::Motion,
    theme::{Pattern, Radius, Shadow, StageLook, Theme},
};

/// Every property the web kit reads, `--` included, in a stable order, as a host with a resolved theme sends them.
pub fn css(theme: &Theme) -> Vec<(String, String)> {
    write(theme)
}

/// As values, or as the formulas a page computes (`live`).
pub fn write<N: Num>(theme: &Theme<N>) -> Vec<(String, String)> {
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
            put(&format!("--{role}-{part}"), N::css(color));
        }
    }
    for (i, color) in [p.text_1, p.text_2, p.text_3, p.text_4].into_iter().enumerate() {
        put(&format!("--text-{}", i + 1), N::css(color));
    }
    for (i, color) in [p.stroke_1, p.stroke_2, p.stroke_3].into_iter().enumerate() {
        put(&format!("--stroke-{}", i + 1), N::css(color));
    }
    for (name, color) in [("hover", p.hover), ("selected", p.selected), ("sunken", p.sunken), ("thumb", p.thumb), ("scrim", p.scrim)] {
        put(&format!("--{name}"), N::css(color));
    }
    for (i, color) in p.series.into_iter().enumerate() {
        put(&format!("--series-{}", i + 1), N::css(color));
    }
    for (i, color) in p.hues.into_iter().enumerate() {
        let name = format!("--hue-{}", i + 1);
        put(&name, N::css(color));
        put(&format!("{name}-soft"), N::faded(color, &name, 0.16));
        put(&format!("{name}-edge"), N::faded(color, &name, 0.55));
    }

    let faces = [("panel", &theme.material.panel), ("pop", &theme.material.pop), ("bar", &theme.material.bar)];
    for (name, face) in faces {
        put(&format!("--{name}-fill"), N::css(face.fill));
        put(&format!("--{name}-stroke"), N::css(face.stroke));
        put(&format!("--{name}-shadow"), shadows(&face.shadows));
        let backdrop = face.backdrop.map(|b| format!("blur({}) saturate({})", b.blur.px(), num(b.saturation)));
        put(&format!("--{name}-backdrop"), backdrop.unwrap_or_else(|| "none".into()));
    }
    put("--thumb-shadow", shadows(&[theme.thumb_shadow]));
    put("--stage-base", N::css(theme.stage.base));
    put("--stage", stage::<N>(&theme.stage));

    put("--unit", m.u(1.).px());
    put("--body-size", m.text(c.body).px());
    let radii = [("sm", Radius::Sm), ("md", Radius::Base), ("lg", Radius::Lg), ("xl", Radius::Xl), ("full", Radius::Full)];
    for (name, step) in radii {
        put(&format!("--radius-{name}"), m.radius(step).px());
    }
    // Inline buttons fit inside a field, outside the shared three-size control scale.
    put("--control-h-xs", 24_f32.px());
    put("--control-text-xs", m.text(c.types.tag.size).px());
    for (name, control) in ["sm", "md", "lg"].into_iter().zip(c.controls) {
        put(&format!("--control-h-{name}"), control.height.px());
        put(&format!("--control-text-{name}"), m.text(control.text).px());
    }
    put("--control-h-compact", c.compact.px());
    for (name, height) in ["sm", "md", "lg"].into_iter().zip(c.fields) {
        put(&format!("--field-h-{name}"), height.px());
    }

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
        ("note", c.of_text(c.note)),
        ("headline", t.headline),
        ("display", t.display),
        ("figure", t.figure),
        ("code", t.code),
    ];
    for (role, face) in roles {
        put(&format!("--type-{role}-size"), m.text(face.size).px());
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

/// The stage as a `background`: its pattern over the accent's soft ellipses, or an app's `--stage-image` under the page's
/// color.
fn stage<N: Num>(look: &StageLook<N::Color>) -> String {
    let mut layers = Vec::new();
    match look.pattern {
        Some(Pattern::Dots { step, color }) => {
            let (color, step) = (N::css(color), step.px());
            layers.push(format!("radial-gradient(circle, {color} 1px, transparent 1.5px) 0 0 / {step} {step}"));
        }
        Some(Pattern::Grid { step, color }) => {
            let (color, step) = (N::css(color), step.px());
            for turn in ["", "90deg, "] {
                layers.push(format!("linear-gradient({turn}{color} 1px, transparent 1px) -1px -1px / {step} {step}"));
            }
        }
        None => {}
    }
    for blob in &look.blobs {
        let [x, y, rx, ry] = [blob.at.0, blob.at.1, blob.radii.0, blob.radii.1].map(|part| num(part * 100.));
        layers.push(format!("radial-gradient(ellipse {rx}% {ry}% at {x}% {y}%, {}, transparent 70%)", N::css(blob.color)));
    }
    if let Some(media) = &look.media {
        let dim = N::css(media.dim);
        layers.push(format!("linear-gradient({dim}, {dim})"));
        layers.push("var(--stage-image, none) center / cover no-repeat".into());
    }
    layers.push("var(--stage-base)".into());
    layers.join(", ")
}

fn shadows(list: &[Shadow]) -> String {
    if list.is_empty() {
        return "none".into();
    }
    let one = |s: &Shadow| format!("{} {} {} {} {}", s.x.px(), s.y.px(), s.blur.px(), s.spread.px(), hex(s.color));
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
    use super::*;
    use crate::color::Rgba;

    #[test]
    fn css_writes_colors_as_hex_and_fonts_as_a_stack() {
        assert_eq!(hex(Rgba { r: 1., g: 0., b: 0.5, a: 1. }), "#ff0080");
        assert_eq!(hex(Rgba { r: 0., g: 0., b: 0., a: 0.04 }), "#0000000a");
        assert_eq!(stack("system-ui", &["Exo 2".into()], "sans-serif"), r#"system-ui, "Exo 2", sans-serif"#);
        assert_eq!(stack("A\"};b", &[], "monospace"), r#""A};b", monospace"#, "a name cannot end its string");
        assert_eq!(shadows(&[]), "none");
    }
}
