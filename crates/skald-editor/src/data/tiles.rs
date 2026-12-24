//! `tiles/<name>.toml`: Raster und Bilder eines Satzes, und was jede Kachel ist. Die Felder kommen aus der Anleitung,
//! hier steht, was sie nicht sagt: welche Zahlen ganz sind, was zur Wahl steht und womit etwas anfängt.
use super::{
    figure::RELIEF,
    kinds::{Kind, part},
    list::full,
    words,
};
use crate::{
    inspector::{
        hints::Hint::{self, *},
        schema::Field,
    },
    theme::icons,
};
use skald_edit::{Info, Project, Value, json};

pub const TILES: Kind = Kind {
    at: "tiles/",
    title: "Tile sets",
    icon: icons::GRID_FOUR,
    page: "2d",
    parts: &[part("", "2d#tiles/<name>.toml"), part("[tile.*]", "2d#tile.x")],
    own: Some("tileset"),
};

const GRIDS: Hint = Choice(&["square", "iso", "stagger", "hex", "hex_flat"]);
const PIXEL: Hint = Step(1.0, "");
/// Spalte und Reihe im Bild, Anzahl
const PLACE: Hint = Step(0.1, "");
const PLACES: Hint = Points(&["column", "row"]);
const SOLID: Hint = Either(&[
    ("no", "false"),
    ("yes", "true"),
    ("slope up to the right", r#""/""#),
    ("slope down to the right", r#""\\""#),
    ("a floor, height at both sides", "[0.5, 0.5]"),
]);
const FILL: Hint = Maybe(&Free, r#"{ "at": [0, 0] }"#);
const RULE: Hint = Maybe(&Free, r#"[{ "near": "???/.#?/???", "at": [[0, 0]] }]"#);
const DECO: Hint = Maybe(&Free, r#"[{ "near": "?.?/?#?/???", "at": [[0, 0]], "offset": [0, 1] }]"#);
/// Sechsecke haben sechs Nachbarn
const RULE_HEX: Hint = Maybe(&Free, r#"[{ "near": "??/.#?/??", "at": [[0, 0]] }]"#);
const DECO_HEX: Hint = Maybe(&Free, r#"[{ "near": "../?#?/??", "at": [[0, 0]], "offset": [0, 1] }]"#);

/// Zeichen für neue Kacheln. Punkt und Leerzeichen sind leer, Schrägstriche meinen Schrägen
const SIGNS: &str = "#=%+*~o@&$xABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnpqrstuvwyz0123456789";

/// Alle Sätze des Spiels: `cave` ist `tiles/cave.toml`
pub fn all(p: &Project) -> Vec<String> {
    let dir = p.game().join("tiles");
    let all = skald_core::files::walk(&dir).into_iter().filter(|f| f.extension().is_some_and(|e| e == "toml"));
    let name = |f: std::path::PathBuf| Some(f.strip_prefix(&dir).ok()?.with_extension("").to_str()?.replace('\\', "/"));
    let mut all: Vec<String> = all.filter_map(name).collect();
    all.sort();
    all
}
fn grid(p: &Project, file: &str) -> String {
    let v = p.root(file).and_then(|r| p.get(r, "grid"));
    v.and_then(|v| v.as_str().map(String::from)).unwrap_or_default()
}
/// Die Felder aus der Anleitung ergänzen. `at`: Weg der Tabelle im Stück `i`
pub fn refine(p: &Project, i: &Info, at: &str, out: &mut [Field]) {
    if !i.file.starts_with(TILES.at) {
        return;
    }
    let tile = full(&i.key, at).starts_with("tile.");
    let hex = grid(p, &i.file).starts_with("hex");
    let more = words::table("2d#rhombs and hexagons");
    for f in out.iter_mut() {
        let key = f.path.strip_prefix(at).unwrap_or(&f.path);
        // `rule.0.near` ist `rule.near`
        let key: Vec<&str> = key.split('.').filter(|k| !k.is_empty() && k.parse::<usize>().is_err()).collect();
        let key = key.join(".");
        // Vorgabe und Erklärung stehen in der Tabelle über die Raster
        if let Some(w) = more.iter().find(|w| !tile && w.key == key && key != "size") {
            (f.default, f.shown, f.help) = (w.default.clone(), w.default.clone(), w.help);
        }
        if tile && key == "key" {
            (f.default, f.shown) = (json!(""), json!(""));
        }
        f.hint = match (tile, key.as_str()) {
            (false, "grid") => GRIDS,
            (false, "size") => Maybe(&Whole(&PIXEL, 2), "16"),
            (false, "cell") => Maybe(&Whole(&PIXEL, 2), "[16, 16]"),
            (false, "side") => Maybe(&Whole(&PIXEL, 1), "8"),
            (false, "offset") => Whole(&PIXEL, i32::MIN),
            (false, "margin" | "spacing") => Whole(&PIXEL, 0),
            (false, "relief") => RELIEF,
            (true, "auto") => Choice(&["none", "blob", "edges"]),
            (true, "solid") => SOLID,
            (true, "shadow") => Maybe(&Auto, "true"),
            (true, "at" | "step" | "fill.at") => Whole(&PLACE, 0),
            (true, "frames" | "fill.size") => Whole(&PLACE, 1),
            (true, "deco.offset") => Whole(&PLACE, i32::MIN),
            (true, "or" | "rule.at" | "deco.at") => Whole(&PLACES, 0),
            (true, "joins" | "tags") => Words,
            (true, "fill") => FILL,
            (true, "rule") if hex => RULE_HEX,
            (true, "rule") => RULE,
            (true, "deco") if hex => DECO_HEX,
            (true, "deco") => DECO,
            _ => f.hint,
        };
    }
}
/// Eine neue Kachel ist fest und hat ein Zeichen, das noch keine hat. `None`: wie überall sonst
pub fn begin(p: &Project, file: &str, key: &str) -> Option<Value> {
    if !file.starts_with(TILES.at) || key != "tile.*" {
        return None;
    }
    let all = p.list(file).into_iter().filter(|i| i.key == "tile").filter_map(|i| p.values(i.id));
    let used: Vec<&str> = all.filter_map(|v| v.as_object()).flatten().filter_map(|(_, t)| t["key"].as_str()).collect();
    let sign = SIGNS.chars().map(String::from).find(|s| !used.contains(&s.as_str()))?;
    Some(json!({ "key": sign, "at": [0, 0], "solid": true }))
}

#[cfg(test)]
mod tests {
    use super::{super::fields::fields, *};
    use crate::inspector::value::typed;
    const FILE: &str = "tiles/cave.toml";
    fn cave() -> Project {
        let game = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../games/labor");
        let mut p = Project::new(game);
        p.open(FILE).unwrap();
        p
    }
    /// Alle Felder von `[tile.<name>]`, leer: die des Satzes
    fn of(p: &Project, name: &str) -> Vec<Field> {
        let has = |i: &Info| if name.is_empty() { i.key.is_empty() } else { p.get(i.id, name).is_some() };
        let i = p.list(FILE).into_iter().find(has).unwrap();
        fields(p, &i, name)
    }
    fn find<'a>(all: &'a [Field], path: &str) -> &'a Field {
        all.iter().find(|f| f.path == path).unwrap_or_else(|| panic!("{path} is missing"))
    }
    #[test]
    fn a_set_says_what_its_grid_may_be() {
        let set = of(&cave(), "");
        assert_eq!((find(&set, "grid").hint, &find(&set, "grid").default), (GRIDS, &json!("square")));
        assert_eq!(find(&set, "offset").default, json!([0, 0]));
        assert!(find(&set, "cell").help.contains("Width and height"));
        assert!(!find(&set, "size").title.contains("needed") && find(&set, "image").help.len() > 3);
    }
    #[test]
    fn a_tile_has_fields_for_everything_in_it() {
        let p = cave();
        let rock = of(&p, "rock");
        assert_eq!(find(&rock, "rock.auto").hint, Choice(&["none", "blob", "edges"]));
        assert_eq!(
            (find(&rock, "rock.fill.at").hint, find(&rock, "rock.fill.mix").default.clone()),
            (Whole(&PLACE, 0), json!(false),)
        );
        assert_eq!(find(&rock, "rock.deco.0.at").hint, Whole(&PLACES, 0));
        // Was fehlt, steht mit seiner Vorgabe da
        assert_eq!(find(&rock, "rock.deco.0.front").default, json!(false));
        assert_eq!(find(&rock, "rock.deco.0.chance").hint, Range(0.0, 1.0, ""));
        assert_eq!((find(&rock, "rock.rule").hint, find(&rock, "rock.solid").hint), (RULE, SOLID));
        let plank = of(&p, "plank");
        assert_eq!((find(&plank, "plank.fill").hint, find(&plank, "plank.deco").hint), (FILL, DECO));
        assert!(find(&plank, "plank.rule.1.near").part.as_deref() == Some("plank.rule.1"));
    }
    #[test]
    fn what_a_click_adds_is_right_for_the_engine() {
        for h in [FILL, RULE, DECO, RULE_HEX, DECO_HEX, RELIEF] {
            let Maybe(_, start) = h else { unreachable!() };
            assert!(typed(start).is_object() || typed(start)[0]["near"].is_string(), "{start}");
        }
        let Either(all) = SOLID else { unreachable!() };
        assert_eq!(all.iter().filter(|a| typed(a.1).is_string()).count(), 2);
        let p = cave();
        let new = begin(&p, FILE, "tile.*").unwrap();
        // `#`, `=` und `%` hat schon eine
        assert_eq!((&new["key"], &new["solid"]), (&json!("+"), &json!(true)));
        assert_eq!(begin(&p, "sprites/a.toml", "tile.*"), None);
    }
}
