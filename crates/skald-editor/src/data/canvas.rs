//! Tabellen einer 2D-Szene: Bild, Ebenen, Karten, Wasser, Luft, Gelenke. Die Felder kommen aus der Anleitung. Nennt sie
//! für eine Vorgabe nur ein Wort wie „grau-blau“, kommt der Wert aus den Typen der Engine, damit das Feld ihn zeigt.
use super::{fields::hint, tiles, words, world::FLAT};
use crate::inspector::{
    hints::Hint::{self, *},
    schema::Field,
};
use skald_core::scene::flat2d::{
    AirDesc, CanvasDesc, FollowDesc, JointDesc, LayerDesc, PoolDesc, SunDesc, tiles::MapDesc,
};
use skald_edit::{Info, Project, Value, json};
use std::sync::OnceLock;

const METRES: Hint = Step(0.05, " m");
/// Farben, denen man es am Namen nicht ansieht
const COLORS: [&str; 7] = ["back", "ambient", "haze", "deep", "foam", "shadows", "lights"];

fn engine() -> &'static Value {
    static ALL: OnceLock<Value> = OnceLock::new();
    ALL.get_or_init(|| {
        let mut canvas = json!(CanvasDesc::default());
        canvas["sun"] = json!(SunDesc::default());
        canvas["follow"] = json!(FollowDesc::default());
        neat(json!({
            "canvas": canvas,
            "layer": LayerDesc::default(),
            "map": MapDesc::default(),
            "pool": PoolDesc::default(),
            "air": AirDesc::default(),
            "link": JointDesc::default(),
        }))
    })
}
/// 0.05 soll nicht als 0.05000000074505806 dastehen
fn neat(v: Value) -> Value {
    match v {
        Value::Array(a) => Value::Array(a.into_iter().map(neat).collect()),
        Value::Object(o) => Value::Object(o.into_iter().map(|(k, v)| (k, neat(v))).collect()),
        Value::Number(n) if n.is_f64() => json!((n.as_f64().unwrap_or(0.0) * 1e4).round() / 1e4),
        v => v,
    }
}
/// Ebenen der Szene, zu der diese Datei gehört, hinten zuerst
fn layers(p: &Project, file: &str) -> Vec<&'static str> {
    let own = file.strip_prefix(FLAT.at).and_then(|f| f.strip_suffix(".toml")).unwrap_or_default();
    // `scenes/cave/lamps.toml` gehört zu `scenes/cave.toml`
    let above = own.split('/').next().unwrap_or_default();
    let main = format!("{}{above}.toml", FLAT.at);
    let scene = if p.files().any(|f| f == main) { above } else { own };
    let all = p.scene(scene).into_iter().filter(|i| p.info(*i).is_some_and(|i| i.key == "layer"));
    let name = |v: Value| v.as_str().map(words::keep);
    let mut all: Vec<&'static str> = all.filter_map(|i| p.get(i, "name").and_then(name)).collect();
    if !all.contains(&"main") {
        all.push("main");
    }
    all
}
/// Die Felder aus der Anleitung ergänzen, `i` ist eine ganze Tabelle der Szene
pub fn refine(p: &Project, i: &Info, out: &mut [Field]) {
    let Some(own) = engine().get(&i.key).filter(|_| i.file.starts_with(FLAT.at)) else { return };
    for f in out.iter_mut() {
        let key = f.path.rsplit('.').next().unwrap_or_default();
        let whole = f.path.split('.').try_fold(own, |v, k| v.get(k));
        let known = whole.filter(|v| v.is_number() || v.is_string() || v.as_array().is_some_and(|a| !a.is_empty()));
        let now = p.get(i.id, &f.path);
        if let Some(v) = known.filter(|_| f.default.is_null()) {
            // Einen Namen hat etwas nur, wenn man ihm einen gibt
            let v = if key == "name" { json!("") } else { v.clone() };
            if now.is_none() && f.hint == Free {
                f.hint = hint(&i.file, key, &v, f.help);
            }
            (f.default, f.shown) = (v.clone(), v);
        }
        let numbers = |v: &Value| v.as_array().is_some_and(|a| a.len() == 3 && a.iter().all(|x| x.is_number()));
        if COLORS.contains(&key) && numbers(now.as_ref().unwrap_or(&f.default)) {
            f.hint = Color;
        }
        if key == "layer" {
            (f.default, f.shown) = (json!("main"), json!("main"));
        }
        f.hint = match (i.key.as_str(), f.path.as_str()) {
            ("canvas", "follow.who") | ("link", "a" | "b") => Thing,
            ("canvas", "bounds") => Maybe(&METRES, "[0, 0, 40, 20]"),
            ("canvas", "at") | ("map", "pos") | ("pool", "area") | ("link", "at_a" | "at_b") => METRES,
            ("canvas", "look.iris_at") => Maybe(&METRES, "[10, 5]"),
            ("layer", "sort") => Choice(&["order", "y"]),
            ("layer", "mirror") => Choice(words::keep_list(layers(p, &i.file))),
            ("layer", "mirror_at") => Maybe(&METRES, "0"),
            ("map" | "pool" | "air" | "link", "layer") => Choice(words::keep_list(layers(p, &i.file))),
            ("map", "tiles") => {
                Choice(words::keep_list(tiles::all(p).iter().map(|t| words::keep(t)).collect::<Vec<_>>()))
            }
            ("map", "tint") => Maybe(&Color, "[1, 1, 1]"),
            ("map", "rows") => Text,
            ("map", "texels") => Maybe(&Step(1.0, ""), "16"),
            ("air", "between") => Maybe(&METRES, "[0, 4]"),
            ("link", "at") => Maybe(&METRES, "[0, 0]"),
            ("link", "length") => Maybe(&METRES, "3"),
            ("link", "limits") => Maybe(&Step(0.5, ""), "[-45, 45]"),
            _ => f.hint,
        };
    }
}

#[cfg(test)]
mod tests {
    use super::{super::fields::fields, *};
    fn scene(name: &str) -> (Project, String) {
        let game = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../games/labor");
        let (mut p, file) = (Project::new(game), format!("scenes/{name}.toml"));
        p.open(&file).unwrap();
        (p, file)
    }
    /// Alle Felder der ersten Tabelle mit diesem Namen
    fn of(name: &str, key: &str) -> Vec<Field> {
        let (p, file) = scene(name);
        let i = p.list(&file).into_iter().find(|i| i.key == key).unwrap();
        fields(&p, &i, "")
    }
    fn find<'a>(all: &'a [Field], path: &str) -> &'a Field {
        all.iter().find(|f| f.path == path).unwrap_or_else(|| panic!("{path} is missing"))
    }
    #[test]
    fn colours_of_a_scene_are_colours() {
        let c = of("flach_pixel", "canvas");
        assert_eq!((find(&c, "ambient").hint, find(&c, "sun.color").hint), (Color, Color));
        assert_eq!((find(&c, "haze").hint, &find(&c, "haze").default), (Color, &json!([0.05, 0.07, 0.1])));
        // Vier Farben von oben nach unten sind keine eine Farbe
        assert_ne!(find(&c, "back").hint, Color);
        assert_eq!(find(&c, "look.lights").hint, Color);
        assert_eq!(find(&c, "follow.who").hint, Thing);
        assert_eq!(find(&c, "light_steps").default, json!(0));
        let pool = of("flach_wasser", "pool");
        assert_eq!((find(&pool, "deep").hint, find(&pool, "foam").hint), (Color, Color));
    }
    #[test]
    fn a_map_offers_layers_and_tile_sets() {
        let m = of("flach_pixel", "map");
        assert!(matches!(find(&m, "layer").hint, Choice(c) if c.contains(&"wall") && c.contains(&"main")));
        assert!(matches!(find(&m, "tiles").hint, Choice(c) if c.contains(&"cave")));
        assert_eq!((&find(&m, "layer").default, &find(&m, "name").default), (&json!("main"), &json!("")));
        assert_eq!(find(&m, "pos").hint, METRES);
        let l = of("flach_pixel", "layer");
        assert!(find(&l, "haze").default.is_number() && find(&l, "haze").hint != Color);
        assert_eq!(find(&l, "tint").hint, Tint);
    }
}
