//! Felder eines Effekts und seiner Teile. Was sie bedeuten, steht in den Tabellen von `docs/en/effects.md`.
use crate::{
    asset::AssetKind,
    data::words,
    inspector::{
        hints::Hint::{self, *},
        schema::Field,
    },
};
use skald_core::effects::{EffectDesc, EmitterDesc, FlowDesc, GlowDesc, LampsDesc, NoiseDesc, PushDesc, VolumeDesc};
use skald_edit::Value;
use std::sync::OnceLock;

/// Schlüssel, Name, Abschnitt, Aussehen
type Line = (&'static str, &'static str, &'static str, Hint);

pub const LOOKS: &[&str] = &[
    "smoke", "glow", "spark", "chunk", "flame", "drop", "leaf", "mote", "flash", "star", "shard", "paper", "bubble",
    "ring", "shell", "coin", "arc", "rune", "crack", "stain", "vortex", "zap", "haze", "shock",
];
const TOP: &[Line] = &[
    ("range", "Seen from this far away", "The whole effect", Log(5.0, 1000.0, " m")),
    ("ignites", "Sets on fire what burns", "The whole effect", Range(0.0, 10.0, " m")),
];
const EMITTER: &[Line] = &[
    ("name", "Name", "Look", Auto),
    ("look", "Kind of particle", "Look", Choice(LOOKS)),
    ("model", "Throws this model instead", "Look", Asset(AssetKind::Model)),
    ("shader", "Drawn by this shader", "Look", Shader),
    ("values", "Its values", "Look", Values),
    ("size", "Size, from – to", "Look", Step(0.0005, " m")),
    ("grow", "Size over its life", "Look", Curve(&["life", "size"], &[[0.0, 1.0], [1.0, 3.0]])),
    ("color", "Colour, brightness, cover", "Look", Bright),
    ("colors", "Colour over its life", "Look", Ramp),
    ("palette", "Each gets one of these", "Look", Colors),
    ("ground", "Takes the colour of the ground", "Look", Range(0.0, 1.0, "")),
    ("lit", "Takes light", "Look", Maybe(&Range(0.0, 2.0, ""), "1")),
    ("stretch", "Drawn out along its way", "Look", Maybe(&Step(0.0005, " s"), "0.02")),
    ("sweep", "Arc of a slash", "Look", Range(-360.0, 360.0, "°")),
    ("soft", "Soft where it meets things", "Look", Range(0.0, 2.0, " m")),
    ("rate", "Per second", "How many", Log(0.0, 2000.0, "")),
    ("burst", "At once at the start", "How many", Step(0.5, "")),
    ("per_metre", "Per metre of movement", "How many", Range(0.0, 60.0, "")),
    ("delay", "Starts after", "How many", Step(0.01, " s")),
    ("duration", "Runs for (0 = on and on)", "How many", Step(0.02, " s")),
    ("always", "Never thinned out", "How many", Auto),
    ("in_flow", "While the smoke flows", "How many", Maybe(&Choice(&["keep", "hide", "above"]), "\"keep\"")),
    ("life", "Lives, from – to", "Life", Step(0.02, " s")),
    ("fade", "Fades in, fades out", "Life", Step(0.005, "")),
    ("hit", "On solid things", "Life", Choice(&["none", "slide", "bounce", "land", "die"])),
    ("bounce", "Speed left after a bounce", "Life", Range(0.0, 1.0, "")),
    ("water", "On water", "Life", Choice(&["ignore", "die", "float"])),
    ("child", "Starts another effect", "Life", Asset(AssetKind::Effect)),
    ("child_on", "… when it", "Life", Choice(&["hit", "end"])),
    ("at", "Centre", "Where they start", Step(0.01, " m")),
    ("shape", "Shape", "Where they start", Choice(&["box", "ball", "ring", "surface"])),
    ("area", "Half size", "Where they start", Step(0.01, " m")),
    ("vel", "Speed", "Motion", Step(0.02, " m/s")),
    ("spread", "Random speed", "Motion", Range(0.0, 12.0, " m/s")),
    ("outward", "Away from the centre", "Motion", Range(-10.0, 20.0, " m/s")),
    ("inherit", "Speed taken from the source", "Motion", Range(0.0, 1.0, "")),
    ("gravity", "Falls (negative rises)", "Motion", Range(-5.0, 15.0, " m/s²")),
    ("drag", "Slowed down by the air", "Motion", Log(0.0, 20.0, "")),
    ("wind", "Moves with the wind", "Motion", Range(0.0, 1.5, "")),
    ("swirl", "Eddies", "Motion", Range(0.0, 6.0, " m/s")),
    ("swirl_size", "Size of an eddy", "Motion", Log(0.02, 20.0, " m")),
    ("spin", "Turns", "Motion", Range(0.0, 720.0, "°/s")),
    ("follow", "Moves along with it", "Held by its source", Range(0.0, 1.0, "")),
    ("pull", "Pulled towards a point", "Held by its source", Range(-30.0, 30.0, " m/s²")),
    ("orbit", "Circles around it", "Held by its source", Range(-30.0, 30.0, " m/s²")),
    ("pull_at", "The point", "Held by its source", Step(0.01, " m")),
    ("pull_range", "Reaches (0 = everywhere)", "Held by its source", Step(0.02, " m")),
    ("sink", "Gone when it arrives", "Held by its source", Auto),
    ("trail", "Reaches back", "Trail", Range(0.0, 5.0, " s")),
    ("trail_width", "Width", "Trail", Range(0.05, 3.0, "×")),
];
const LAMPS: &[Line] = &[
    ("count", "How many are lamps", "Real lamps", Step(0.05, "")),
    ("power", "Power of all together", "Real lamps", Log(0.0, 2000.0, "")),
    ("range", "Range", "Real lamps", Range(0.5, 40.0, " m")),
    ("fog", "Brightens fog", "Real lamps", Range(0.0, 2.0, "")),
];
const VOLUME: &[Line] = &[
    ("file", "File in volumes/", "Smoke and fire as a volume", Auto),
    ("at", "Centre of its foot", "Smoke and fire as a volume", Step(0.01, " m")),
    ("height", "Height", "Smoke and fire as a volume", Log(0.1, 100.0, " m")),
    ("seconds", "Length", "Smoke and fire as a volume", Log(0.1, 60.0, " s")),
    ("loops", "Again and again", "Smoke and fire as a volume", Auto),
    ("delay", "Starts after", "Smoke and fire as a volume", Step(0.01, " s")),
    ("heat", "Brightness of the fire", "Smoke and fire as a volume", Range(0.0, 5.0, "×")),
    ("density", "Thickness of the smoke", "Smoke and fire as a volume", Range(0.0, 5.0, "×")),
    ("wind", "Bends with the wind", "Smoke and fire as a volume", Range(0.0, 3.0, "×")),
    ("color", "Colour of the smoke", "Smoke and fire as a volume", Color),
    ("tint", "Colour of the fire", "Smoke and fire as a volume", Color),
];
const FLOW: &[Line] = &[
    ("at", "Where it burns", "Smoke that flows", Step(0.01, " m")),
    ("area", "Half size", "Smoke that flows", Step(0.01, " m")),
    ("shape", "Shape", "Smoke that flows", Choice(&["box", "ball", "surface"])),
    ("size", "Width of the box", "Smoke that flows", Log(0.5, 40.0, " m")),
    ("below", "Reaches below", "Smoke that flows", Step(0.02, " m")),
    ("range", "Flows up to (0 = 8 × width)", "Smoke that flows", Step(0.5, " m")),
    ("heat", "Heat", "Fire", Range(0.0, 2.0, "")),
    ("fuel", "Fuel per second", "Fire", Range(0.0, 40.0, "")),
    ("flame", "A flame lives", "Fire", Log(0.05, 4.0, " s")),
    ("ragged", "In single tongues", "Fire", Range(0.0, 1.0, "")),
    ("swell", "Expands as it burns", "Fire", Range(0.0, 3.0, "")),
    ("tint", "Colour of the fire", "Fire", Color),
    ("smoke", "Smoke per second", "Smoke", Range(0.0, 20.0, "")),
    ("soot", "Smoke of what burns", "Smoke", Range(0.0, 3.0, "")),
    ("linger", "Gone after", "Smoke", Log(0.5, 60.0, " s")),
    ("density", "Thickness", "Smoke", Range(0.0, 5.0, "×")),
    ("color", "Colour of the smoke", "Smoke", Color),
    ("vel", "Speed at the start", "Motion", Step(0.02, " m/s")),
    ("rise", "Heat rises", "Motion", Range(0.0, 3.0, "×")),
    ("swirl", "Eddies", "Motion", Range(0.0, 3.0, "×")),
    ("delay", "Starts after", "Motion", Step(0.01, " s")),
    ("seconds", "Runs for (0 = on and on)", "Motion", Step(0.02, " s")),
];
const PUSH: &[Line] = &[
    ("at", "Centre", "Shock wave", Step(0.01, " m")),
    ("radius", "How far it comes", "Shock wave", Log(0.2, 60.0, " m")),
    ("power", "Speed of the air", "Shock wave", Range(0.0, 60.0, " m/s")),
    ("life", "Calm after", "Shock wave", Range(0.05, 3.0, " s")),
    ("delay", "Starts after", "Shock wave", Step(0.01, " s")),
];
const LIGHT: &[Line] = &[
    ("at", "Place", "Light", Step(0.01, " m")),
    ("color", "Colour", "Light", Color),
    ("power", "Power", "Light", Log(0.0, 3000.0, "")),
    ("range", "Range", "Light", Range(0.5, 80.0, " m")),
    ("flicker", "Flickers", "Light", Range(0.0, 1.0, "")),
    ("life", "Out after (0 = never)", "Light", Step(0.005, " s")),
    ("delay", "Starts after", "Light", Step(0.01, " s")),
    ("fog", "Brightens fog", "Light", Range(0.0, 2.0, "")),
];
const SOUND: &[Line] = &[
    ("name", "Sound", "Sound", Asset(AssetKind::Sound)),
    ("vol", "Loudness", "Sound", Range(0.0, 2.0, "×")),
    ("range", "Carries", "Sound", Log(1.0, 500.0, " m")),
];
/// Was in der Anleitung zusammen in einer Zeile steht oder dort nur auf eine andere Seite verweist
const MORE: &[(&str, &str)] = &[
    ("count", "So many of the particles are real lamps, 16 at most"),
    ("at", "Relative to the source"),
    ("color", "Colour of the light"),
    ("power", "Brightness"),
    ("range", "Beyond this distance it lights nothing"),
    ("flicker", "How restless it is"),
    ("fog", "How much it brightens fog"),
];

fn plain<T: serde::Serialize>(v: T) -> Value {
    serde_json::to_value(v).unwrap_or_default()
}
/// `at`: Tabelle der Anleitung. `part`: Tabelle in der Tabelle, die fehlen darf
fn table(at: &str, part: Option<&str>, lines: &[Line], all: &Value) -> Vec<Field> {
    let help = |key: &str| {
        let own = words::table(at).iter().find(|w| w.key == key).map_or("", |w| w.help);
        if own.len() > 3 && !own.starts_with("As in") {
            own
        } else {
            MORE.iter().find(|m| m.0 == key).map_or("", |m| m.1)
        }
    };
    let one = |(key, title, section, hint): &Line| Field {
        path: part.map_or(key.to_string(), |p| format!("{p}.{key}")),
        title: title.to_string(),
        section: *section,
        part: part.map(String::from),
        default: all[*key].clone(),
        shown: all[*key].clone(),
        help: help(key),
        hint: *hint,
    };
    lines.iter().map(one).collect()
}
/// Felder eines Teils: `emitter`, `volume`, `push`, `light`, `sound`, leer: der ganze Effekt
pub fn of(kind: &str) -> &'static [Field] {
    static ALL: OnceLock<[Vec<Field>; 7]> = OnceLock::new();
    let all = ALL.get_or_init(|| {
        let mut emitter = table("effects#emitter", None, EMITTER, &plain(EmitterDesc::default()));
        emitter.extend(table("effects#emitter.light", Some("light"), LAMPS, &plain(LampsDesc::default())));
        let noise = NoiseDesc { name: String::new(), vol: 1.0, range: 30.0 };
        [
            table("effects#write one", None, TOP, &plain(EffectDesc::default())),
            emitter,
            table("effects#volume", None, VOLUME, &plain(VolumeDesc::default())),
            table("effects#flow", None, FLOW, &plain(FlowDesc::default())),
            table("effects#push", None, PUSH, &plain(PushDesc::default())),
            table("effects#light", None, LIGHT, &plain(GlowDesc::default())),
            table("effects#sound", None, SOUND, &plain(noise)),
        ]
    });
    let i = ["", "emitter", "volume", "flow", "push", "light", "sound"].iter().position(|k| *k == kind);
    i.map_or(&[], |i| &all[i])
}

#[cfg(test)]
mod tests {
    use super::*;
    use skald_edit::json;

    /// Kommt in der Engine ein Schlüssel dazu, fehlt er hier nicht lange
    #[test]
    fn every_key_of_the_engine_has_a_field() {
        let noise = json!({ "name": "", "vol": 1, "range": 30 });
        let all = [
            ("", plain(EffectDesc::default())),
            ("emitter", plain(EmitterDesc::default())),
            ("volume", plain(VolumeDesc::default())),
            ("flow", plain(FlowDesc::default())),
            ("push", plain(PushDesc::default())),
            ("light", plain(GlowDesc::default())),
            ("sound", noise),
        ];
        for (kind, v) in all {
            for k in v.as_object().unwrap().keys() {
                let part =
                    kind.is_empty() && !["range", "ignites"].contains(&k.as_str()) || kind == "emitter" && k == "light";
                assert!(
                    part || of(kind).iter().any(|f| f.path == *k),
                    "[{kind}] {k} needs a line in effects/fields.rs"
                );
            }
        }
        for k in plain(LampsDesc::default()).as_object().unwrap().keys() {
            assert!(of("emitter").iter().any(|f| f.path == format!("light.{k}")), "light.{k}");
        }
    }
    #[test]
    fn the_manual_explains_every_field() {
        for kind in ["", "emitter", "volume", "flow", "push", "light", "sound"] {
            let dumb: Vec<_> = of(kind).iter().filter(|f| f.help.is_empty()).map(|f| &f.path).collect();
            assert!(dumb.is_empty(), "[{kind}] {dumb:?} are in no table of docs/en/effects.md");
        }
    }
    #[test]
    fn every_look_exists() {
        for l in LOOKS {
            assert!(toml::from_str::<EmitterDesc>(&format!("look = \"{l}\"")).is_ok(), "{l}");
        }
    }
}
