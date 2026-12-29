//! The web kit's `theme.generated.css`: the resolver's own formulas as CSS, over a property per knob, so a page that sets
//! `--accent` or `data-surface` needs no engine. Written and checked by the tests here; nothing of it ships.

use std::{collections::HashSet, fs, path::Path};

use serde_json::json;

use crate::{
    calc::{Num, hex},
    color::Oklch,
    css::write,
    file::{extending, read},
    live::css::Css,
    resolve::{Sources, derive},
};

mod css;

type Vars = Vec<(String, String)>;
/// Attributes of an element: `data-<name>="<value>"`.
type Look = Vec<(&'static str, &'static str)>;

const LIGHT: (&str, &str) = ("mode", "light");
/// The options that differ from `web`'s own. `stage` lists them all, as a preset has its own.
const AXES: [(&str, &[&str]); 4] = [
    ("theme", &["hud", "oled"]),
    ("surface", &["subtle", "glass"]),
    ("density", &["compact", "spacious"]),
    ("stage", &["plain", "clean", "noisy", "grid", "image"]),
];

/// Every property under `look`: the knobs, then what derives from them.
fn vars(look: &[(&str, &str)]) -> Vars {
    let of = |name| look.iter().find(|(key, _)| *key == name).map(|(_, value)| *value);
    let mut patch = extending(of("theme").unwrap_or("web"));
    patch.extend(look.iter().filter(|(key, _)| *key != "theme").map(|(key, value)| (key.to_string(), json!(value))));
    // An image stage without a file is a plain one.
    patch.insert("media".into(), json!(""));
    let (knobs, overrides) = read(&[&patch]);

    let mut out = Vars::new();
    let mut knob = |name: &'static str, value: String| {
        out.push((name.into(), value));
        Css::var(name)
    };
    let sources = Sources {
        accent: {
            let accent = knobs.accent_color(None);
            knob("--accent", hex(accent.into()));
            Css::named(accent.into(), "--accent")
        },
        contrast: knob("--contrast", knobs.contrast.to_string()),
        tint: knob("--tint", knobs.tint.to_string()),
        ground: knob("--ground", knobs.ground.to_string()),
        lift: knob("--lift", knobs.lift.to_string()),
        pop_lift: knob("--pop-lift", knobs.pop_lift.to_string()),
        veil: knob("--veil", knobs.veil.to_string()),
        pop_veil: knob("--pop-veil", knobs.pop_veil.to_string()),
        frost: knob("--frost", knobs.frost.px()),
        pop_frost: knob("--pop-frost", knobs.pop_frost.px()),
        dim: knob("--dim", knobs.dim.to_string()),
        radius: knob("--radius", knobs.radius.px()),
        text: knob("--text", knobs.text.px()),
    };
    out.extend(write(&derive(&knobs, &overrides, sources)));
    out
}

/// What an element under `look` computes: of the rules that match it, the last to set a name.
fn cascade(rules: &[(Look, Vars)], look: &[(&str, &str)]) -> Vars {
    let mut out = rules[0].1.clone();
    for (_, set) in rules[1..].iter().filter(|(on, _)| on.iter().all(|part| look.contains(part))) {
        for (name, value) in set {
            out.iter_mut().find(|(known, _)| known == name).expect("every look has every name").1.clone_from(value);
        }
    }
    out
}

fn differ(from: &Vars, to: Vars) -> Vars {
    to.into_iter().zip(from).filter(|(new, old)| new != *old).map(|(new, _)| new).collect()
}

fn rules() -> Vec<(Look, Vars)> {
    let base = vars(&[]);
    let mut rules = vec![(vec![], base.clone()), (vec![LIGHT], differ(&base, vars(&[LIGHT])))];
    for (axis, options) in AXES {
        // An option sets all its axis can change: another axis may have moved it off the default.
        let own: Vec<_> = options.iter().map(|&option| vars(&[(axis, option)])).collect();
        let moved: HashSet<_> = own.iter().flat_map(|own| differ(&base, own.clone())).map(|(name, _)| name).collect();
        for (&option, own) in options.iter().zip(own) {
            rules.push((vec![(axis, option)], own.into_iter().filter(|(name, _)| moved.contains(name)).collect()));
        }
        for &option in options {
            let look = vec![(axis, option), LIGHT];
            let own = differ(&cascade(&rules, &look), vars(&look));
            rules.push((look, own));
        }
    }
    rules.retain(|(_, set)| !set.is_empty());
    rules
}

/// `:where`: a rule of the app's own wins whatever its order. A `data-theme` below the root computes everything anew.
fn sheet(rules: &[(Look, Vars)]) -> String {
    let mut out = "/* Written by `TWEAK_BLESS=1 cargo test -p tweak-theme css`: the theme's formulas over its knobs. */\n".to_owned();
    for (look, set) in rules {
        let on: String = look.iter().map(|(name, value)| format!("[data-{name}=\"{value}\"]")).collect();
        let on = if on.is_empty() { ":root, [data-theme]".into() } else { on };
        let set: String = set.iter().map(|(name, value)| format!("  {name}: {value};\n")).collect();
        out += &format!(":where({on}) {{\n{set}}}\n");
    }
    out
}

#[test]
fn css_in_the_web_kit_is_these_formulas() {
    let written = sheet(&rules());
    let path = Path::new(env!("CARGO_MANIFEST_DIR")).join("../web/ui/src/theme.generated.css");
    if std::env::var_os("TWEAK_BLESS").is_some() {
        fs::write(&path, &written).unwrap();
    }
    let kept = fs::read_to_string(&path).unwrap_or_default().replace("\r\n", "\n");
    assert!(kept == written, "{} is stale: TWEAK_BLESS=1 cargo test -p tweak-theme css", path.display());
}

#[test]
fn any_attributes_together_compute_what_the_resolver_does() {
    let rules = rules();
    let mut looks: Vec<Look> = vec![vec![], vec![LIGHT]];
    for (axis, options) in AXES {
        looks = looks
            .into_iter()
            .flat_map(|look| {
                let with = options.iter().map(|option| [look.clone(), vec![(axis, *option)]].concat()).collect::<Vec<_>>();
                std::iter::once(look).chain(with)
            })
            .collect();
    }
    assert_eq!(looks.len(), 2 * 3 * 3 * 3 * 6);
    for look in looks {
        assert_eq!(differ(&cascade(&rules, &look), vars(&look)), [], "{look:?}");
    }
}

#[test]
fn every_property_comes_down_to_the_knobs() {
    let vars = vars(&[("surface", "glass"), ("stage", "image")]);
    assert_eq!(vars.iter().map(|(name, _)| name).collect::<HashSet<_>>().len(), vars.len());
    assert!(vars.iter().all(|(_, value)| !value.is_empty() && !value.contains([';', '{', '}'])));
    // The app's own; it has a fallback.
    let mut known = HashSet::from(["--stage-image"]);
    let mut left: Vec<_> = vars.iter().collect();
    while !left.is_empty() {
        let (ready, rest): (Vec<_>, _) = left
            .into_iter()
            .partition(|(_, value)| value.split("var(").skip(1).all(|read| known.contains(read.split([')', ',']).next().unwrap())));
        assert!(!ready.is_empty(), "unknown or in a circle: {rest:?}");
        known.extend(ready.iter().map(|(name, _)| name.as_str()));
        left = rest;
    }
}

#[test]
fn a_formula_reads_as_css() {
    let accent = Css::named(Oklch::new(0.7, 0.1, 20.).into(), "--accent");
    let css = |color| Css::css(Css::paint(color));
    assert_eq!(css(accent), "var(--accent)");
    assert_eq!(css(accent.with_l(accent.l * 0.9 + 0.1)), "oklch(from var(--accent) calc(l * 0.9 + 0.1) c h)");
    assert_eq!(
        css(accent.with_a((Css::var("--contrast") * 0.4).min(1.))),
        "oklch(from var(--accent) l c h / min(var(--contrast) * 0.4, 1))"
    );
    assert_eq!(css(Oklch::new(1., 0., 0.).into()), "#ffffff");
    assert_eq!((Css::var("--text") * 13. / 14.).px(), "calc(var(--text) * 13 / 14)");
    assert_eq!((Css::from(0.5) * 2.).px(), "1px");
}
