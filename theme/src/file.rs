//! The theme file: a patch over a preset, kept as the user wrote it, never the resolved result, so a key left out keeps
//! following its preset.

use std::sync::OnceLock;

use serde::{Serialize, de::DeserializeOwned};
use serde_json::{Map, Value};

use crate::knobs::{Knobs, Overrides};

/// A theme file as written: `version`, `extends`, knobs and `overrides`, each key optional.
pub type Patch = Map<String, Value>;

pub const VERSION: u64 = 1;

/// A black page, an emerald accent, names in sentence case and the body at 14.8.
const OLED: (&str, &str) = ("oled", include_str!("../presets/oled.json"));

/// The same frames with names in capitals, the body at 14, a derived page and a lime accent.
const HUD: (&str, &str) = ("hud", include_str!("../presets/hud.json"));

/// Gold on a snowy night. Its panels show the snow with no blur behind them, which would be drawn anew each frame.
const WINTER: (&str, &str) = ("winter", include_str!("../presets/winter.json"));

/// Built-in looks by name, each a patch over the defaults, in the order a picker shows them.
pub const PRESETS: [(&str, &str); 4] = [OLED, HUD, ("web", "{}"), WINTER];

/// The default look: what a file that names no preset, or an unknown one, extends.
pub const BASE: &str = OLED.0;

/// A JSON object; anything else is no patch.
pub fn parse(json: &str) -> Option<Patch> {
    serde_json::from_str(json).inspect_err(|error| log::warn!("theme: not a patch: {error}")).ok()
}

/// A saved file, at the current version if it was written before `version`.
pub fn stored(json: &str) -> Option<Patch> {
    parse(json).map(upgrade)
}

/// What no file, or a broken one, is.
pub fn base() -> Patch {
    extending(BASE)
}

/// Before `version` a file was knobs over the web's defaults, `tint` on or off, a number `font` the body's size.
pub fn upgrade(mut patch: Patch) -> Patch {
    if patch.contains_key("version") {
        return patch;
    }
    if let Some(on) = patch.get("tint").and_then(Value::as_bool) {
        patch.insert("tint".into(), Value::from(if on { 1. } else { 0. }));
    }
    if let Some(size) = patch.get("font").filter(|font| font.is_number()).cloned() {
        patch.remove("font");
        patch.entry("text").or_insert(size);
    }
    patch.entry("extends").or_insert("web".into());
    patch.insert("version".into(), VERSION.into());
    patch
}

/// A new file over a preset.
pub fn extending(preset: &str) -> Patch {
    Patch::from_iter([("version".into(), VERSION.into()), ("extends".into(), preset.into())])
}

/// Normalizes a non-persistent defaults patch: strips file-level metadata so the file keeps naming the preset.
pub fn defaults(mut patch: Patch) -> Patch {
    patch.remove("version");
    patch.remove("extends");
    patch
}

struct Preset {
    name: &'static str,
    knobs: Knobs,
    overrides: Overrides,
}

fn preset(name: &str) -> &'static Preset {
    static CACHE: OnceLock<Vec<Preset>> = OnceLock::new();
    let presets = CACHE.get_or_init(|| {
        PRESETS
            .into_iter()
            .map(|(name, json)| {
                let patch = parse(json).expect("presets parse");
                let (mut knobs, mut overrides) = (Knobs::default(), Overrides::default());
                apply_patch(&patch, &mut knobs, &mut overrides);
                Preset { name, knobs, overrides }
            })
            .collect()
    });
    presets.iter().find(|preset| preset.name == name).unwrap_or_else(|| {
        log::warn!("theme: no preset {name:.64}");
        presets.iter().find(|preset| preset.name == BASE).expect("base preset exists")
    })
}

/// The preset the last layer names, over the defaults, then each layer's keys in turn; a bad or unknown value is
/// skipped with a log, so the layer below keeps that key.
pub fn read(layers: &[&Patch]) -> (Knobs, Overrides) {
    let named = layers.iter().rev().find_map(|layer| layer.get("extends")?.as_str()).unwrap_or(BASE);
    let base = preset(named);
    let (mut knobs, mut overrides) = (base.knobs.clone(), base.overrides.clone());
    for layer in layers {
        apply_patch(layer, &mut knobs, &mut overrides);
    }
    (knobs, overrides)
}

/// What `read` would skip in `patch`, each with why: for the author of a look, who should hear of a typo.
pub fn faults(patch: &Patch) -> Vec<String> {
    let unknown = patch.get("extends").and_then(Value::as_str).filter(|name| PRESETS.iter().all(|(preset, _)| preset != name));
    let mut faults: Vec<_> = unknown.map(|name| format!("extends: no preset {name}")).into_iter().collect();
    lay(patch, &mut Knobs::default(), &mut Overrides::default(), &mut |fault| faults.push(fault));
    faults
}

fn apply_patch(patch: &Patch, knobs: &mut Knobs, overrides: &mut Overrides) {
    lay(patch, knobs, overrides, &mut |fault| log::warn!("theme: skipped {fault:.200}"));
}

fn lay(patch: &Patch, knobs: &mut Knobs, overrides: &mut Overrides, skip: &mut dyn FnMut(String)) {
    for (key, value) in patch {
        let laid = match (key.as_str(), value) {
            ("version", _) | ("extends", Value::String(_)) => Ok(()),
            ("extends", _) => Err("not a name".into()),
            ("overrides", Value::Object(set)) => {
                set.iter().filter_map(|(key, value)| Some((key, trial(overrides, key, value).err()?))).for_each(|(key, why)| {
                    skip(format!("overrides.{key}: {why}"));
                });
                Ok(())
            }
            ("overrides", _) => Err("not an object".into()),
            _ => trial(knobs, key, value),
        };
        if let Err(why) = laid {
            skip(format!("{key}: {why}"));
        }
    }
}

/// Each knob `after` changes from `before`, whole: what a change writes, so the rest keeps following the preset.
pub fn changes(before: &Knobs, after: &Knobs) -> Patch {
    let (Value::Object(before), Value::Object(after)) = (object(before), object(after)) else { return Patch::new() };
    after.into_iter().filter(|(key, value)| before.get(key) != Some(value)).collect()
}

/// Validates only the knobs `next` changes from `current` with `read`'s acceptance, updates `current` with accepted
/// values, and returns their patch; any value whose JSON round trip fails is skipped and logged.
pub fn edit(current: &mut Knobs, next: &Knobs) -> Patch {
    let mut delta = Patch::new();
    if current == next {
        return delta;
    }
    macro_rules! check {
        ($($field:ident),+ $(,)?) => {
            let Knobs { $($field),+ } = current;
            $(
                if *$field != next.$field {
                    let encoded = object(&next.$field);
                    match round_trip(encoded.clone()) {
                        Ok(read) => {
                            *$field = read;
                            delta.insert(stringify!($field).into(), encoded);
                        }
                        Err(why) => log::warn!("theme: skipped {}: {why:.200}", stringify!($field)),
                    }
                }
            )+
        };
    }
    check!(
        accent, mode, contrast, ground, lift, tint, surface, veil, frost, lens, pop_veil, pop_frost, pop_lift, density, radius, text, font,
        mono, fallbacks, style, caps, stage, decor, media, blur, dim, art_blur, art_dim, fps, nose, popup, motion,
    );
    delta
}

/// `over` laid on `into`; objects merge key by key.
fn merge(into: &mut Value, over: Value) {
    match (into, over) {
        (Value::Object(into), Value::Object(over)) => {
            for (key, value) in over {
                merge(into.entry(key).or_insert(Value::Null), value);
            }
        }
        (into, over) => *into = over,
    }
}

/// `key` laid on `into`, kept only if the whole still reads.
fn trial<T: Serialize + DeserializeOwned + Default>(into: &mut T, key: &str, value: &Value) -> Result<(), String> {
    let mut whole = object(into);
    if let Value::Object(fields) = &mut whole {
        let slot = fields.entry(key).or_insert(Value::Null);
        // A partial object over a whole value (`"accent": "auto"`) lands on the default's.
        if value.is_object() && !slot.is_object() {
            *slot = object(&T::default()).get(key).cloned().unwrap_or(Value::Null);
        }
        merge(slot, value.clone());
    }
    *into = round_trip(whole)?;
    Ok(())
}

fn round_trip<T: Serialize + DeserializeOwned>(value: Value) -> Result<T, String> {
    let read = serde_json::from_value::<T>(value).map_err(|error| error.to_string())?;
    // A number past f32 reads as infinity, which writes as null: only a round trip shows it.
    serde_json::from_value::<T>(object(&read)).map_err(|_| "out of range")?;
    Ok(read)
}

/// Through text, so a knob's f32 is read as it prints: `0.816`, not its f64 widening `0.8159999847412109`.
fn object(data: &impl Serialize) -> Value {
    serde_json::to_string(data).ok().and_then(|json| serde_json::from_str(&json).ok()).expect("plain data serializes")
}

#[cfg(test)]
mod tests;
