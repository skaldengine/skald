//! Wofür ein Shader taugt, was sein Kopf vorschlägt, und die Bühne, auf der man ihn sieht: Text für das Studio, der sonst nirgends steht.
use crate::{
    asset::AssetKind,
    preview::{BALL, CUBE, GROUND, TRIAL, Trial},
    theme::icons,
};
use serde_json::{Map, Value, json};
use skald_render::Does;
use skald_start::shaders::usage;

pub type Table = Map<String, Value>;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Role {
    /// Ein Material, auch eines mit `veil`
    Thing,
    Decal,
    Water,
    Screen,
    /// In ein eigenes Bild
    Draw,
    Light,
    Particle,
    Ribbon,
    /// Ein Schritt mit Speicher, mit oder ohne Teilchen
    Cell,
    /// Ein Stück der Oberfläche
    Panel,
}
use Role::*;
/// Alles, wofür er taugt, das Wichtigste zuerst
pub fn roles(d: Does) -> Vec<Role> {
    let all = [
        (d.things(), Thing),
        (d.decal, Decal),
        (d.water, Water),
        (d.screen, Screen),
        (d.draw, Draw),
        (d.light, Light),
        (d.particle && !d.cell, Particle),
        (d.ribbon, Ribbon),
        (d.cell, Cell),
        (d.ui, Panel),
    ];
    all.into_iter().filter(|r| r.0).map(|r| r.1).collect()
}
impl Role {
    pub fn title(self) -> (&'static str, &'static str) {
        match self {
            Thing => (icons::PALETTE, "Surface"),
            Decal => (icons::STICKER, "Decal"),
            Water => (icons::WAVES, "Water"),
            Screen => (icons::FRAME_CORNERS, "The picture"),
            Draw => (icons::IMAGE, "A picture of its own"),
            Light => (icons::SUN, "The light"),
            Particle => (icons::SPARKLE, "Particles"),
            Ribbon => (icons::LINE_SEGMENTS, "Trails"),
            Cell => (icons::GRID_FOUR, "With a memory"),
            Panel => (icons::APP_WINDOW, "The interface"),
        }
    }
    /// Warum es hier kein Bild gibt
    pub fn unseen(self) -> Option<&'static str> {
        match self {
            Ribbon => Some("Scripts draw trails. Play the scene to see it, and change the values here meanwhile"),
            Draw => Some("It draws a picture that other shaders read. Add both to the scene to see it"),
            Cell => Some("It computes a memory that other shaders read. Add it to the scene, and the picture shows it"),
            Panel => Some("Scripts draw it with `ui:shader`. Play the scene to see it"),
            _ => None,
        }
    }
}
/// Woran ein Material gezeigt wird
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Shape {
    #[default]
    Ball,
    Cube,
    Ground,
    /// Das ausgewählte Ding der Szene
    Chosen,
}
/// Modell eines Dings der Szene und die Materialien, die es trägt: Name im Modell und Tabelle
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Model {
    pub name: String,
    pub worn: Vec<(String, Table)>,
}

/// Eine Tabelle, die der Kopf dieses Shaders zeigt, siehe [`skald_start::shaders`]. `key`: `screen`, `draw`, `water`,
/// `compute`, `emitter`, leer: ein Material
pub fn said(name: &str, text: &str, key: &str) -> Table {
    let base = |n: &str| n.split(':').next().unwrap_or_default().to_string();
    let fits = |t: &toml::Table| t.get("shader").and_then(|s| s.as_str()).is_some_and(|s| base(s) == base(name));
    let own = usage(text).into_iter().find(|(k, t)| kind(k, t) == key && fits(t));
    own.and_then(|o| serde_json::to_value(o.1).ok()?.as_object().cloned()).unwrap_or_default()
}
/// Art so einer Tabelle, wie [`said`] sie nennt
fn kind(k: &str, t: &toml::Table) -> &'static str {
    match k {
        "screen" if t.contains_key("picture") => "draw",
        "screen" => "screen",
        "water" => "water",
        "compute" => "compute",
        "emitter" => "emitter",
        _ => "",
    }
}
/// Schritte im Kopf, die ein anderer Teil des Shaders liest: Rechenschritte und eigene Bilder. `key`: ohne diesen Teil
pub fn helpers(text: &str, key: &str) -> Vec<(&'static str, Table)> {
    let all = usage(text).into_iter().filter_map(|(k, t)| {
        let table = match kind(&k, &t) {
            k if k == key => return None,
            "draw" => "screen",
            "compute" => "compute",
            _ => return None,
        };
        Some((table, serde_json::to_value(t).ok()?.as_object()?.clone()))
    });
    all.collect()
}
/// Werte, mit denen sein Kopf ihn zeigt
pub fn values(name: &str, text: &str) -> Table {
    let all = ["", "screen", "draw", "water", "compute", "emitter"].map(|k| said(name, text, k));
    all.iter().find_map(|t| t.get("values")?.as_object().cloned()).unwrap_or_default()
}
/// Was außer Namen und Werten in das Material eines Shaders gehört. Sein Kopf darf es vorschlagen, den Rest verlangen seine
/// Funktionen. `known`: Diesen Textursatz gibt es
pub fn table(name: &str, text: &str, d: Does, known: impl Fn(&str) -> bool) -> Table {
    let mut out = said(name, text, "");
    out.retain(|k, _| k != "shader" && k != "values");
    // Der Kopf nennt nur ein Beispiel, seine Textur hat nicht jedes Spiel
    for k in ["a", "b", "c"] {
        if out.get(k).and_then(|l| l["set"].as_str()).is_some_and(|s| !known(s)) {
            out.remove(k);
        }
    }
    if !d.things() && d.decal && !out.contains_key("decal") {
        out.insert("decal".into(), json!({}));
    }
    let only_surface = d.surface && !d.moves && !d.holes;
    let solid = ["veil", "decal"].iter().all(|k| !out.contains_key(*k));
    if only_surface && solid && text.contains("s.opacity") {
        out.insert("veil".into(), json!({ "opacity": 0.6 }));
    }
    if d.moves && !out.contains_key("reach") {
        out.insert("reach".into(), json!(0.3));
    }
    out
}
/// Dasselbe Material mit diesem Shader und diesen Werten
pub fn with(mut t: Table, name: &str, values: &Table) -> Table {
    t.insert("shader".into(), name.into());
    t.remove("values");
    if !values.is_empty() {
        t.insert("values".into(), Value::Object(values.clone()));
    }
    t
}
/// `mat`: das ganze Material. `chosen`: nur für [`Shape::Chosen`]. `None`: Das kann das Studio nicht zeigen
pub fn stage(
    role: Role,
    (name, text): (&str, &str),
    (mat, values): (&Table, &Table),
    (shape, chosen): (Shape, Option<&Model>),
) -> Option<(AssetKind, Trial)> {
    // Was sich nie ändert, muss auch nicht neu gezeichnet werden
    let alive = [".time", ".age"].iter().any(|w| text.contains(w)) || role == Water;
    let mut t = Trial { alive, ..Default::default() };
    let on = |m: &str| format!("[[entity]]\nmodel = \"{m}\"\npaint = {{ {m} = \"{TRIAL}\" }}\n");
    let step = |more: &[(&str, Value)]| {
        let mut all = Table::from_iter([("shader".to_string(), Value::from(name))]);
        if !values.is_empty() {
            all.insert("values".into(), Value::Object(values.clone()));
        }
        all.extend(more.iter().map(|(k, v)| (k.to_string(), v.clone())));
        lines(&all)
    };
    let at = |m: &str, x: f32| format!("[[entity]]\nmodel = \"{m}\"\npos = [{x:?}, 0, 0]\nrot = [0, 30, 0]\n\n");
    let things = at(BALL, -1.1) + &at(CUBE, 1.1);
    match role {
        Thing => match (shape, chosen) {
            (Shape::Chosen, Some(m)) => {
                let mut paint = Table::new();
                for (k, (slot, worn)) in m.worn.iter().enumerate() {
                    let own = format!("{TRIAL}_{k}");
                    // Seine Texturen bleiben, der Shader kommt dazu
                    let mut all = worn.clone();
                    all.extend(mat.iter().filter(|(k, _)| *k != "a").map(|(k, v)| (k.clone(), v.clone())));
                    if !mat.contains_key("values") {
                        all.remove("values");
                    }
                    t.materials += &format!("[{own}]\n{}\n", lines(&all));
                    paint.insert(slot.clone(), own.into());
                }
                let it = Table::from_iter([
                    ("model".to_string(), Value::from(m.name.as_str())),
                    ("paint".to_string(), Value::Object(paint)),
                ]);
                t.scene = format!("[[entity]]\n{}", lines(&it));
            }
            (Shape::Cube, _) => t.scene = on(CUBE),
            (Shape::Ground, _) => t.scene = on(GROUND),
            _ => t.scene = on(BALL),
        },
        Decal => {
            t.scene = format!(
                "[[entity]]\nmodel = \"{GROUND}\"\n\n[[decal]]\nmaterial = \"{TRIAL}\"\npos = [0, 0.1, 0]\n\
                 size = [2.4, 2.4, 0.6]\n"
            );
        }
        Water => {
            let more = [("pos", json!([0, 0.9, 0])), ("size", json!([7, 7]))];
            t.scene = format!("[[entity]]\nmodel = \"{BALL}\"\n\n[[water]]\n{}", step(&more));
        }
        Screen => t.scene = format!("{things}\n[[screen]]\n{}", step(&[])),
        Light => t.scene = format!("{things}\n[[screen]]\n{}", step(&[("at", json!("light"))])),
        Particle => {
            let more = [
                ("rate", json!(14)),
                ("life", json!([0.9, 1.7])),
                ("size", json!([0.12, 0.2])),
                ("vel", json!([0, 0.5, 0])),
                ("spread", json!(0.25)),
            ];
            t.effect = format!("range = 60\n\n[[emitter]]\n{}", step(&more));
            t.scene = format!("[[entity]]\nname = \"it\"\neffect = \"{TRIAL}\"\n");
            return Some((AssetKind::Effect, t));
        }
        Ribbon | Cell | Draw | Panel => return None,
    }
    // Bilder und Speicher, aus denen er liest, stehen vor ihm
    let before: String = helpers(text, "").iter().map(|(k, t)| format!("[[{k}]]\n{}\n", lines(t))).collect();
    t.scene = before + &t.scene;
    if t.materials.is_empty() && [Thing, Decal].contains(&role) {
        t.materials = format!("[{TRIAL}]\n{}", lines(mat));
    }
    Some((AssetKind::Material, t))
}
/// Je Schlüssel eine Zeile TOML
fn lines(t: &Table) -> String {
    t.iter().filter(|(_, v)| !v.is_null()).map(|(k, v)| format!("{} = {}\n", quote(k), inline(v))).collect()
}
/// Worte von JSON sind auch welche von TOML
fn quote(t: &str) -> String {
    Value::from(t).to_string()
}
fn inline(v: &Value) -> String {
    match v {
        Value::Array(a) => format!("[{}]", a.iter().map(inline).collect::<Vec<_>>().join(", ")),
        Value::Object(o) => {
            let all = o.iter().filter(|(_, v)| !v.is_null()).map(|(k, v)| format!("{} = {}", quote(k), inline(v)));
            format!("{{ {} }}", all.collect::<Vec<_>>().join(", "))
        }
        v => v.to_string(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    fn read(t: &str) -> toml::Table {
        t.parse().unwrap_or_else(|e| panic!("{e}\n{t}"))
    }
    #[test]
    fn every_stage_is_text_that_can_be_read() {
        let values = Table::from_iter([("a\"b".to_string(), json!([0.5, 1, 1e-7]))]);
        let mat = with(Table::from_iter([("a".to_string(), json!({ "set": "x", "tint": null }))]), "s:v", &values);
        let m =
            Model { name: "chair".into(), worn: vec![("wood.1".into(), mat.clone()), ("cloth".into(), Table::new())] };
        for role in [Thing, Decal, Water, Screen, Light, Particle] {
            for shape in [Shape::Ball, Shape::Cube, Shape::Ground, Shape::Chosen] {
                let (_, t) = stage(role, ("s:v", "p.time"), (&mat, &values), (shape, Some(&m))).unwrap();
                assert!(t.alive && read(&t.scene).contains_key("entity"));
                let named = read(&t.materials).len() + read(&t.effect).len() + read(&t.scene).len();
                assert!(named > 1, "{role:?} {t:?}");
            }
        }
        assert!(stage(Cell, ("s", ""), (&mat, &values), (Shape::Ball, None)).is_none());
    }
    #[test]
    fn a_shader_brings_what_its_material_needs() {
        let d = Does { surface: true, ..Default::default() };
        let head = "// Ice\n//     [ice]\n//     a = { set = \"stone\" }\n//     moss = 0.5\n//     shader = \"ice\"\n";
        assert!(said("ice", head, "screen").is_empty() && values("ice", head).is_empty());
        assert_eq!(values("fog", "//     [[screen]]\n//     shader = \"fog\"\n//     values = { far = 2 }")["far"], 2);
        let t = table("ice:old", head, d, |s| s == "stone");
        assert_eq!((t["a"]["set"].as_str(), t["moss"].as_f64()), (Some("stone"), Some(0.5)));
        assert!(!t.contains_key("shader"));
        assert!(!table("ice", head, d, |_| false).contains_key("a"));
        assert!(table("glow", "s.opacity *= 1;", d, |_| true).contains_key("veil"));
        assert!(table("wave", "", Does { moves: true, ..d }, |_| true).contains_key("reach"));
        assert!(table("rune", "", Does { decal: true, ..Default::default() }, |_| true)["decal"].is_object());
    }
    #[test]
    fn roles_begin_with_the_surface() {
        let d = Does { surface: true, cell: true, particle: true, speck: true, ..Default::default() };
        assert_eq!(roles(d), [Thing, Cell]);
    }
}
