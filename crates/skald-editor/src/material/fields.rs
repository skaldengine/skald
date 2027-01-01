use crate::{
    asset::AssetKind,
    inspector::{
        help::help,
        hints::Hint::{self, *},
        schema::Field,
    },
};
use skald_edit::Value;
use skald_render::{BurnDesc, FabricDesc, GroomDesc, LayerDesc, MaterialDesc, PaintDesc, SkinDesc, StackDesc};
use std::sync::OnceLock;

type Line = (&'static str, &'static str, &'static str, Hint);
const OWN: &[Line] = &[
    ("special", "Kind of surface", "Look", Choice(SPECIAL)),
    ("blend", "Edge between base and second", "Look", Range(0.1, 20.0, "")),
    ("two_sided", "Visible from both sides", "Look", Auto),
    ("cutout", "Picture cuts out the shape", "Look", Auto),
    ("keep_normals", "Same light on both sides", "Look", Auto),
    ("mirror_reach", "Mirrors this far", "Look", Log(0.0, 20000.0, " m")),
    ("sticker", "Thin part that stays in front", "Look", Auto),
    ("cloth", "Cloth", "Look", Auto),
    ("fur", "Fur", "Look", Auto),
    ("grain", "Wood grain along each beam", "Look", Auto),
    ("metres", "Keeps its size on stretched things", "Look", Auto),
    ("vary", "Every thing a bit different", "Look", Range(0.0, 1.0, "")),
    ("folds", "Wrinkles", "Look", Range(0.0, 3.0, "")),
    ("emissive", "Glows in", "Light", Color),
    ("glow_mask", "Where it glows", "Light", Range(-1.0, 1.0, "")),
    ("sss", "Light enters the surface", "Light", Range(0.0, 1.0, "")),
    ("pane", "Cloudy pane, light comes through", "Light", Range(0.0, 1.0, "")),
    ("sparkle", "Sparkling crystals", "Light", Range(0.0, 1.0, "")),
    ("wear", "Dirt and rubbed edges", "Age and weather", Range(0.0, 1.0, "")),
    ("moss", "Moss and lichen", "Age and weather", Range(0.0, 1.0, "")),
    ("contact", "Ground climbs up on it", "Age and weather", Range(0.0, 1.0, "")),
    ("snow", "Snow stays on it", "Age and weather", Range(0.0, 1.0, "")),
    ("rain", "Rain makes it wet", "Age and weather", Range(0.0, 1.0, "")),
    ("cracks", "Tar over the cracks of a road", "Age and weather", Range(0.0, 1.0, "")),
    ("evergreen", "Stays green in autumn", "Age and weather", Auto),
    ("shader", "Shader of the game", "Own shader", Shader),
    ("shader_paints", "Paints the whole surface", "Own shader", Auto),
    ("values", "Its values", "Own shader", Values),
    ("reach", "Moves points this far at most", "Own shader", Log(0.0, 20.0, " m")),
];
const SPECIAL: &[&str] =
    &["", "terrain", "mountain", "road", "runes", "gem", "ember", "skin", "eye", "hair", "teeth", "paint"];
const PAINT: &[(&str, &str, Hint)] = &[
    ("color", "Colour", Color),
    ("flip", "Colour at the edge of a curve", Color),
    ("metal", "Metal", Range(0.0, 1.0, "")),
    ("rough", "Roughness of the colour", Range(0.0, 1.0, "")),
    ("flakes", "Glittering flakes", Range(0.0, 1.0, "")),
    ("flake_size", "Size of a flake", Log(0.0001, 0.02, " m")),
    ("coat_rough", "Roughness of the clear coat", Range(0.0, 0.6, "")),
    ("peel", "Waves in the clear coat", Range(0.0, 1.0, "")),
    ("coat", "How much the clear coat mirrors", Range(0.04, 0.09, "")),
    ("sun_rough", "Least width of the sun on it", Range(0.0, 0.1, "")),
];
const FABRIC: &[(&str, &str, Hint)] = &[
    ("color", "Colour", Color),
    ("fuzz", "Fuzz that catches light at the edge", Range(0.0, 1.0, "")),
    ("sheen", "Colour of the fuzz", Color),
    ("soft", "Matt, like felt", Range(0.0, 1.0, "")),
    ("drape", "Long folds that hang down", Range(0.0, 1.0, "")),
    ("weave", "Threads", Choice(&["none", "plain", "twill", "satin", "knit"])),
    ("thread", "Thickness of a thread", Log(0.0002, 0.05, " m")),
    ("neutral", "Coloured light does not colour it", Auto),
];
const BURNS: &[(&str, &str, Hint)] = &[
    ("after", "Catches fire after", Log(0.1, 120.0, " s")),
    ("seconds", "One spot burns for", Log(1.0, 1200.0, " s")),
    ("spread", "Fire runs over it", Log(0.005, 3.0, " m/s")),
    ("heat", "Height of the flames", Range(0.1, 4.0, "")),
    ("char", "How black it gets", Range(0.0, 1.0, "")),
    ("away", "Burns away completely", Auto),
    ("effect", "Effect on it", Asset(AssetKind::Effect)),
];
const GROOM: &[(&str, &str, Hint)] = &[
    ("density", "Hairs per square centimetre", Log(0.1, 1000.0, "")),
    ("length", "Length", Log(0.001, 2.0, " m")),
    ("vary", "How much shorter others are", Range(0.0, 1.0, "")),
    ("width", "Thickness", Log(0.00002, 0.01, " m")),
    ("taper", "Thinner at the tip", Range(0.0, 1.0, "")),
    ("comb", "Combed towards", Auto),
    ("lift", "Stands up", Range(0.0, 1.0, "")),
    ("bend", "Bends towards the comb", Range(0.0, 1.0, "")),
    ("fall", "Hangs down", Range(0.0, 1.0, "")),
    ("curl", "Radius of the curls", Range(0.0, 0.2, " m")),
    ("turns", "Turns of a curl", Range(0.0, 50.0, "")),
    ("clump", "Tips run together", Range(0.0, 1.0, "")),
    ("clump_size", "Distance of the locks", Log(0.001, 0.5, " m")),
    ("frizz", "Disorder", Range(0.0, 1.0, "")),
    ("under", "Share of underwool", Range(0.0, 1.0, "")),
    ("root", "Colour at the root", Color),
    ("tip", "Colour at the tip", Color),
    ("stiff", "Stiff", Range(0.0, 1.0, "")),
    ("damp", "Comes to rest", Range(0.0, 1.0, "")),
    ("weight", "Weight", Range(0.0, 50.0, "×")),
    ("wind", "Moved by wind", Range(0.0, 50.0, "×")),
    ("mask", "Vertex colour that sets the length", Choice(&["none", "red", "green", "blue", "alpha"])),
];
const SKIN: &[(&str, &str, Hint)] = &[
    ("pores", "Depth of the pores", Range(0.0, 1.0, "")),
    ("pore_size", "Distance of the pores", Log(0.0001, 0.02, " m")),
    ("lines", "Fine crossing lines", Range(0.0, 1.0, "")),
    ("mottle", "Uneven blood", Range(0.0, 1.0, "")),
    ("oil", "Shiny patches", Range(0.0, 1.0, "")),
    ("sweat", "Beads of sweat", Range(0.0, 1.0, "")),
];
const LAYER: &[(&str, &str, Hint)] = &[
    ("set", "Texture", Asset(AssetKind::Texture)),
    ("size", "Size of one tile", Log(0.02, 40.0, " m")),
    ("tint", "Tint", Color),
    ("rough", "Roughness", Range(0.0, 3.0, "×")),
    ("metal", "Metal", Range(0.0, 1.0, "×")),
    ("bump", "Relief", Range(0.0, 3.0, "×")),
    ("bump_far", "Relief ends at", Log(1.0, 1000.0, " m")),
    ("depth", "Visible depth", Range(0.0, 0.2, " m")),
    ("relief", "Stands out as real geometry", Range(0.0, 0.5, " m")),
    ("detail", "Fine structure and blotches", Range(0.0, 2.0, "")),
    ("uv", "Uses the UVs of the model", Auto),
    ("hex", "Pattern without repetition", Range(-1.0, 1.0, "")),
];
const STACK: &[(&str, &str, Hint)] = &[
    ("amount", "Hides what is below", Range(0.0, 1.0, "")),
    ("blend", "Sharpness of the edge", Range(0.1, 20.0, "")),
    ("coat", "Shiny film on top", Range(0.0, 1.0, "")),
    ("lip", "Looks thick at its edge", Range(0.0, 1.0, "")),
    ("cloth", "Soft sheen", Auto),
    ("far", "Ends at", Log(1.0, 1000.0, " m")),
];
const TABLES: [(&str, &str); 3] = [("a", "Base layer"), ("b", "Second layer"), ("c", "Rock on slopes, fine structure")];

pub(super) fn plain<T: serde::Serialize>(v: T) -> Value {
    serde_json::to_value(v).unwrap_or_default()
}
fn field(kind: &str, at: &str, (key, title, section, hint): Line, all: &Value) -> Field {
    let default = all[key].clone();
    Field {
        path: format!("{at}{key}"),
        title: title.into(),
        section,
        part: None,
        shown: if default.is_null() { automatic(key) } else { default.clone() },
        default,
        help: help(kind, key).unwrap_or_default(),
        hint,
    }
}
fn automatic(key: &str) -> Value {
    match key {
        "wear" => 0.6.into(),
        "contact" => 1.into(),
        "flip" => serde_json::json!([0.2, 0.2, 0.2]),
        "hex" => (-1).into(),
        "sheen" => serde_json::json!([0.6, 0.6, 0.6]),
        "weave" => "none".into(),
        _ => 0.into(),
    }
}
pub fn own() -> &'static [Field] {
    static ALL: OnceLock<Vec<Field>> = OnceLock::new();
    ALL.get_or_init(|| {
        let (all, one) = (plain(MaterialDesc::default()), plain(LayerDesc::default()));
        let mut v = vec![];
        for (t, section) in TABLES {
            for (key, title, hint) in LAYER {
                let mut f = field("layers", &format!("{t}."), (key, title, section, *hint), &one);
                f.part = (t != "a").then(|| t.to_string());
                v.push(f);
            }
        }
        v.extend(OWN.iter().map(|l| field("materials", "", *l, &all)));
        let more = [
            ("paint", "Car paint", PAINT, plain(PaintDesc::default())),
            ("fabric", "Fabric", FABRIC, plain(FabricDesc::default())),
            ("burns", "Fire", BURNS, plain(BurnDesc::default())),
            ("groom", "Hair and fur", GROOM, plain(GroomDesc::default())),
            ("skin", "Skin close up", SKIN, plain(SkinDesc::default())),
        ];
        for (table, section, rows, all) in more.into_iter().chain(super::clear::tables()) {
            v.extend(rows.iter().map(|(key, title, hint)| {
                let f = field(table, &format!("{table}."), (key, title, section, *hint), &all);
                Field { part: Some(table.into()), ..f }
            }));
        }
        v
    })
}
pub fn layer(at: &str) -> Vec<Field> {
    static ALL: OnceLock<[Value; 2]> = OnceLock::new();
    let [one, all] = ALL.get_or_init(|| [plain(LayerDesc::default()), plain(StackDesc::default())]);
    let tex = LAYER.iter().map(|(k, t, h)| field("layers", &format!("{at}.a."), (k, t, "", *h), one));
    tex.chain(STACK.iter().map(|(k, t, h)| field("layers", &format!("{at}."), (k, t, "", *h), all))).collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn every_key_of_the_engine_has_a_field() {
        let keys = |v: Value| v.as_object().unwrap().keys().cloned().collect::<Vec<_>>();
        let have = |p: String| own().iter().any(|f| f.path == p);
        let elsewhere =
            ["a", "b", "c", "layers", "paint", "fabric", "burns", "groom", "skin", "glass", "veil", "decal"];
        for (table, _, _, all) in super::super::clear::tables() {
            for k in keys(all) {
                assert!(have(format!("{table}.{k}")), "{table}.{k} needs a line in material/clear.rs");
            }
        }
        for k in keys(plain(PaintDesc::default())) {
            assert!(have(format!("paint.{k}")), "{k} needs a line in PAINT");
        }
        for k in keys(plain(FabricDesc::default())) {
            assert!(have(format!("fabric.{k}")), "{k} needs a line in FABRIC");
        }
        for k in keys(plain(BurnDesc::default())) {
            assert!(have(format!("burns.{k}")), "{k} needs a line in BURNS");
        }
        for k in keys(plain(SkinDesc::default())) {
            assert!(have(format!("skin.{k}")), "{k} needs a line in SKIN");
        }
        for k in keys(plain(GroomDesc::default())) {
            assert!(k == "spots" || have(format!("groom.{k}")), "{k} needs a line in GROOM");
        }
        for k in keys(plain(MaterialDesc::default())) {
            assert!(have(k.clone()) || elsewhere.contains(&k.as_str()), "{k} needs a line in OWN");
        }
        let stack = layer("layers.0");
        for k in keys(plain(LayerDesc::default())) {
            assert!(have(format!("a.{k}")) && have(format!("c.{k}")), "{k} needs a line in LAYER");
            assert!(stack.iter().any(|f| f.path == format!("layers.0.a.{k}")));
        }
        for k in keys(plain(StackDesc::default())) {
            let known = stack.iter().any(|f| f.path == format!("layers.0.{k}"));
            assert!(known || ["a", "where"].contains(&k.as_str()), "{k} needs a line in STACK");
        }
    }
    #[test]
    fn the_manual_explains_every_field() {
        let stack = layer("layers.0");
        let dumb: Vec<_> = own().iter().chain(&stack).filter(|f| f.help.is_empty()).map(|f| &f.path).collect();
        assert!(dumb.is_empty(), "{dumb:?} are in no table of docs/en");
    }
}
